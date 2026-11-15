//! Tuiles de 512 px des fonds PDF, à tout zoom, rendues en arrière-plan.
//!
//! * **Niveaux** : échelle `2^(n/2)` pixels par point, comme `nb-render` (niveau courant = plus
//!   petit niveau dont l'échelle ≥ zoom ; réduction ≤ ×1,41 au compositage).
//! * **Repère** : une tuile `(x, y)` du niveau `n` couvre, dans la page de note affichée, le
//!   carré `[x·512, (x+1)·512) × [y·512, (y+1)·512)` en pixels du niveau.
//! * **Contenu** : la page PDF placée selon `LayoutBehavior` et la rotation de la page
//!   ([`crate::geom::placement`]), sur fond blanc dans la zone visible, transparente ailleurs
//!   (le papier de la note se voit dessous), inversée en mode nuit.
//! * **Ordonnancement** : file à priorités partagée par N fils ; demandes identiques fusionnées ;
//!   annulation par jeton (une tuile sortie de l'écran n'est pas rendue) ; sur wasm, rendu
//!   synchrone.
//! * **Mémoire** : cache LRU borné en octets ([`TileCache`]) ; les documents eux-mêmes sont
//!   paresseux (`hayro-syntax` / pdfium ne chargent que les pages touchées).

use std::collections::{BinaryHeap, HashMap};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Condvar, Mutex};

use nb_model::values::{PageBackground, Size};

use crate::backend::{Bitmap, CancelToken, PdfDocument, RenderRequest};
use crate::geom::{placement, Affine, Placement, RectF};
use crate::night::{invert, Inversion};
use crate::PdfError;

/// Côté d'une tuile en pixels.
pub const TILE_SIZE: u32 = 512;

/// Taille d'une tuile en octets (RGBA 8 bits) : 1 Mio.
pub const TILE_BYTES: usize = (TILE_SIZE * TILE_SIZE * 4) as usize;

/// Budget par défaut du cache de tuiles, selon la plateforme : 48 Mio sur le web (la mémoire wasm
/// ne se rend pas au navigateur), 96 Mio sur iOS et Android, 160 Mio sur les postes de travail
/// (160 tuiles, comme `nb-render`). Réglable à l'exécution ([`TileRenderer::set_cache_budget`]).
#[cfg(target_arch = "wasm32")]
pub const DEFAULT_CACHE_BYTES: usize = 48 * TILE_BYTES;
/// Budget par défaut du cache de tuiles (voir la version wasm).
#[cfg(all(not(target_arch = "wasm32"), any(target_os = "ios", target_os = "android")))]
pub const DEFAULT_CACHE_BYTES: usize = 96 * TILE_BYTES;
/// Budget par défaut du cache de tuiles (voir la version wasm).
#[cfg(all(not(target_arch = "wasm32"), not(any(target_os = "ios", target_os = "android"))))]
pub const DEFAULT_CACHE_BYTES: usize = 160 * TILE_BYTES;

const _: () = assert!(DEFAULT_CACHE_BYTES >= 48 * TILE_BYTES);

/// Plus petit niveau dont l'échelle est ≥ `zoom` (pixels par point).
pub fn level_for_zoom(zoom: f32) -> i32 {
    (2.0 * zoom.max(1e-3).log2() - 1e-4).ceil() as i32
}

/// Échelle (pixels par point) d'un niveau.
pub fn level_scale(level: i32) -> f32 {
    2f32.powf(level as f32 / 2.0)
}

/// Tuiles d'un niveau qui recoupent `viewport` (pt, page de note affichée).
pub fn visible_tiles(page_size: Size, level: i32, viewport: &RectF) -> Vec<(i32, i32)> {
    let s = level_scale(level);
    let page = RectF::from_xywh(0.0, 0.0, page_size.width, page_size.height);
    let v = viewport.intersect(&page);
    if v.is_empty() {
        return Vec::new();
    }
    let t = TILE_SIZE as f32;
    let (x0, y0) = ((v.x0 * s / t).floor() as i32, (v.y0 * s / t).floor() as i32);
    let (x1, y1) = (((v.x1 * s / t).ceil() as i32).max(x0 + 1), ((v.y1 * s / t).ceil() as i32).max(y0 + 1));
    let mut out = Vec::with_capacity(((x1 - x0) * (y1 - y0)) as usize);
    for y in y0..y1 {
        for x in x0..x1 {
            out.push((x, y));
        }
    }
    out
}

/// Fond PDF d'une page de note, prêt à rendre.
#[derive(Clone)]
pub struct TileSource {
    /// Document.
    pub doc: Arc<dyn PdfDocument>,
    /// Page PDF (base 0).
    pub page: usize,
    /// Placement dans la page de note.
    pub placement: Placement,
    /// Mode nuit.
    pub inversion: Inversion,
    /// Dessiner les annotations et champs du PDF.
    pub annotations: bool,
}

impl TileSource {
    /// Source d'une page de note : `pdf_page` est la page PDF affichée
    /// ([`NoteState::pdf_page_index`](nb_model::state::NoteState::pdf_page_index)).
    pub fn for_page(doc: Arc<dyn PdfDocument>, pdf_page: u32, bg: &PageBackground, inversion: Inversion) -> Result<Self, PdfError> {
        let page = pdf_page as usize;
        let info = doc.page_info(page)?;
        let placement = placement(bg, &info).ok_or_else(|| PdfError::Render("page sans fond PDF".into()))?;
        Ok(TileSource { doc, page, placement, inversion, annotations: true })
    }

    /// Clé de cache d'une tuile.
    pub fn key(&self, level: i32, x: i32, y: i32) -> TileKey {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for v in self.placement.transform.0 {
            v.to_bits().hash(&mut h);
        }
        for v in [self.placement.clip.x0, self.placement.clip.y0, self.placement.clip.x1, self.placement.clip.y1] {
            v.to_bits().hash(&mut h);
        }
        TileKey {
            doc: self.doc.id(),
            page: self.page as u32,
            placement: h.finish(),
            level,
            x,
            y,
            inversion: self.inversion,
            annotations: self.annotations,
        }
    }

    /// Demande de rendu d'une zone quelconque (pixels) de la page de note à l'échelle `scale`.
    pub fn request(&self, scale: f32, origin_px: (f32, f32), size_px: (u32, u32)) -> RenderRequest {
        let t = self
            .placement
            .transform
            .then(&Affine::scale(scale as f64, scale as f64))
            .then(&Affine::translate(-origin_px.0 as f64, -origin_px.1 as f64));
        RenderRequest { page: self.page, transform: t, width: size_px.0, height: size_px.1, page_background: Some([255, 255, 255]), annotations: self.annotations }
    }

    /// Rend une zone (pixels) : rendu, découpe à la zone visible, inversion.
    pub fn render_region(&self, scale: f32, origin_px: (f32, f32), size_px: (u32, u32), cancel: &CancelToken) -> Result<Bitmap, PdfError> {
        let req = self.request(scale, origin_px, size_px);
        let mut bmp = self.doc.render(&req, cancel)?;
        let clip = RectF::new(
            self.placement.clip.x0 * scale - origin_px.0,
            self.placement.clip.y0 * scale - origin_px.1,
            self.placement.clip.x1 * scale - origin_px.0,
            self.placement.clip.y1 * scale - origin_px.1,
        );
        clip_outside(&mut bmp, &clip);
        invert(&mut bmp, self.inversion);
        Ok(bmp)
    }

    /// Rend une tuile.
    pub fn render_tile(&self, level: i32, x: i32, y: i32, cancel: &CancelToken) -> Result<Bitmap, PdfError> {
        let t = TILE_SIZE as f32;
        self.render_region(level_scale(level), (x as f32 * t, y as f32 * t), (TILE_SIZE, TILE_SIZE), cancel)
    }

    /// Rend toute la page de note à l'échelle donnée (vignettes, export d'images).
    pub fn render_page(&self, scale: f32, cancel: &CancelToken) -> Result<Bitmap, PdfError> {
        let w = (self.placement.page_size.width * scale).ceil().max(1.0) as u32;
        let h = (self.placement.page_size.height * scale).ceil().max(1.0) as u32;
        self.render_region(scale, (0.0, 0.0), (w, h), cancel)
    }
}

/// Efface les pixels hors du rectangle (pixels entiers ; bords anticrénelés par le moteur).
fn clip_outside(bmp: &mut Bitmap, r: &RectF) {
    let (w, h) = (bmp.width as i64, bmp.height as i64);
    let x0 = (r.x0.floor() as i64).clamp(0, w);
    let x1 = (r.x1.ceil() as i64).clamp(0, w);
    let y0 = (r.y0.floor() as i64).clamp(0, h);
    let y1 = (r.y1.ceil() as i64).clamp(0, h);
    if x0 == 0 && y0 == 0 && x1 == w && y1 == h {
        return;
    }
    for y in 0..h {
        let row = &mut bmp.data[(y * w * 4) as usize..((y + 1) * w * 4) as usize];
        if y < y0 || y >= y1 {
            row.fill(0);
        } else {
            row[..(x0 * 4) as usize].fill(0);
            row[(x1 * 4) as usize..].fill(0);
        }
    }
}

/// Clé de tuile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TileKey {
    /// Document ([`PdfDocument::id`]).
    pub doc: u64,
    /// Page PDF.
    pub page: u32,
    /// Empreinte du placement.
    pub placement: u64,
    /// Niveau.
    pub level: i32,
    /// Colonne.
    pub x: i32,
    /// Ligne.
    pub y: i32,
    /// Mode nuit.
    pub inversion: Inversion,
    /// Annotations.
    pub annotations: bool,
}

/// Cache LRU de tuiles borné en octets, **commun à tous les documents** : la tuile la moins
/// récemment lue est évincée d'abord, quel que soit son document.
pub struct TileCache {
    budget: usize,
    used: usize,
    tick: u64,
    map: HashMap<TileKey, (Arc<Bitmap>, u64)>,
}

impl TileCache {
    /// Cache de `budget` octets (une tuile pèse 1 Mo).
    pub fn new(budget: usize) -> Self {
        TileCache { budget, used: 0, tick: 0, map: HashMap::new() }
    }
    /// Octets occupés.
    pub fn used_bytes(&self) -> usize {
        self.used
    }
    /// Budget en octets.
    pub fn budget(&self) -> usize {
        self.budget
    }
    /// Change le budget ; évince tout de suite ce qui dépasse.
    pub fn set_budget(&mut self, budget: usize) {
        self.budget = budget;
        self.evict_to_budget(None);
    }
    fn evict_to_budget(&mut self, keep: Option<TileKey>) {
        while self.used > self.budget && !self.map.is_empty() {
            let Some((&victim, _)) = self.map.iter().filter(|(k, _)| Some(**k) != keep).min_by_key(|(_, (_, t))| *t) else { break };
            if let Some((b, _)) = self.map.remove(&victim) {
                self.used -= b.byte_size();
            }
        }
    }
    /// Nombre de tuiles.
    pub fn len(&self) -> usize {
        self.map.len()
    }
    /// Vide ?
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    /// Lit (et rafraîchit) une tuile.
    pub fn get(&mut self, k: &TileKey) -> Option<Arc<Bitmap>> {
        self.tick += 1;
        let t = self.tick;
        self.map.get_mut(k).map(|e| {
            e.1 = t;
            e.0.clone()
        })
    }
    /// Ajoute une tuile, en évinçant les plus anciennes au-delà du budget.
    pub fn insert(&mut self, k: TileKey, bmp: Arc<Bitmap>) {
        self.tick += 1;
        self.used += bmp.byte_size();
        if let Some((old, _)) = self.map.insert(k, (bmp, self.tick)) {
            self.used -= old.byte_size();
        }
        // La tuile qu'on vient d'ajouter reste, même si elle dépasse seule le budget.
        self.evict_to_budget(Some(k));
    }
    /// Retire les tuiles d'un document (document fermé ou formulaire modifié).
    pub fn evict_doc(&mut self, doc: u64) {
        let used = &mut self.used;
        self.map.retain(|k, (b, _)| {
            let keep = k.doc != doc;
            if !keep {
                *used -= b.byte_size();
            }
            keep
        });
    }
    /// Vide le cache.
    pub fn clear(&mut self) {
        self.map.clear();
        self.used = 0;
    }
}

type Callback = Box<dyn FnOnce(TileKey, Result<Arc<Bitmap>, PdfError>) + Send>;

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
struct Job {
    priority: i32,
    seq: u64,
    key: TileKey,
}

impl PartialEq for Job {
    fn eq(&self, o: &Self) -> bool {
        self.priority == o.priority && self.seq == o.seq
    }
}
impl Eq for Job {}
impl PartialOrd for Job {
    fn partial_cmp(&self, o: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Job {
    fn cmp(&self, o: &Self) -> core::cmp::Ordering {
        // Priorité haute d'abord, puis la plus ancienne demande.
        self.priority.cmp(&o.priority).then(o.seq.cmp(&self.seq))
    }
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
struct Pending {
    source: TileSource,
    cancel: CancelToken,
    callbacks: Vec<Callback>,
}

struct State {
    queue: BinaryHeap<Job>,
    pending: HashMap<TileKey, Pending>,
    seq: u64,
    shutdown: bool,
    rendered: u64,
    cancelled: u64,
}

struct Shared {
    state: Mutex<State>,
    cv: Condvar,
    cache: Mutex<TileCache>,
}

/// Ticket d'une demande : permet de l'annuler.
#[derive(Clone, Debug)]
pub struct Ticket {
    /// Tuile.
    pub key: TileKey,
    cancel: CancelToken,
}

impl Ticket {
    /// Annule la demande (si le rendu n'a pas commencé, il n'aura pas lieu ; les rappels
    /// reçoivent [`PdfError::Cancelled`]).
    pub fn cancel(&self) {
        self.cancel.cancel();
    }
}

/// Compteurs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TileStats {
    /// Tuiles rendues.
    pub rendered: u64,
    /// Demandes annulées avant rendu.
    pub cancelled: u64,
    /// Demandes en attente.
    pub queued: usize,
    /// Octets en cache.
    pub cache_bytes: usize,
}

/// Rendu de tuiles en arrière-plan.
pub struct TileRenderer {
    shared: Arc<Shared>,
    #[cfg(not(target_arch = "wasm32"))]
    workers: Vec<std::thread::JoinHandle<()>>,
}

impl TileRenderer {
    /// `threads` fils de rendu (0 = synchrone : le rendu a lieu dans [`TileRenderer::request`]) ;
    /// cache de `cache_bytes` octets.
    pub fn new(threads: usize, cache_bytes: usize) -> Self {
        let shared = Arc::new(Shared {
            state: Mutex::new(State { queue: BinaryHeap::new(), pending: HashMap::new(), seq: 0, shutdown: false, rendered: 0, cancelled: 0 }),
            cv: Condvar::new(),
            cache: Mutex::new(TileCache::new(cache_bytes)),
        });
        #[cfg(not(target_arch = "wasm32"))]
        {
            let workers = (0..threads)
                .map(|i| {
                    let s = shared.clone();
                    std::thread::Builder::new()
                        .name(format!("nb-pdf-tiles-{i}"))
                        .spawn(move || worker(s))
                        .expect("fil de rendu")
                })
                .collect();
            TileRenderer { shared, workers }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = threads;
            TileRenderer { shared }
        }
    }

    /// Réglage par défaut : jusqu'à 4 fils (aucun sur wasm), cache de [`DEFAULT_CACHE_BYTES`].
    pub fn with_defaults() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let n = std::thread::available_parallelism().map(|n| n.get().saturating_sub(1)).unwrap_or(1).clamp(1, 4);
        #[cfg(target_arch = "wasm32")]
        let n = 0;
        Self::new(n, DEFAULT_CACHE_BYTES)
    }

    /// Budget du cache en octets.
    pub fn cache_budget(&self) -> usize {
        lock(&self.shared.cache).budget()
    }

    /// Change le budget du cache (pression mémoire, réglage de l'hôte) ; l'éviction est immédiate.
    pub fn set_cache_budget(&self, bytes: usize) {
        lock(&self.shared.cache).set_budget(bytes);
    }

    fn sync(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.workers.is_empty()
        }
        #[cfg(target_arch = "wasm32")]
        {
            true
        }
    }

    /// Tuile en cache, sans rendu.
    pub fn cached(&self, key: &TileKey) -> Option<Arc<Bitmap>> {
        lock(&self.shared.cache).get(key)
    }

    /// Demande une tuile. Le rappel est appelé sur un fil de rendu (ou tout de suite si la tuile
    /// est en cache, ou en mode synchrone). Plus `priority` est grand, plus tôt elle est rendue.
    pub fn request(
        &self,
        source: &TileSource,
        level: i32,
        x: i32,
        y: i32,
        priority: i32,
        callback: impl FnOnce(TileKey, Result<Arc<Bitmap>, PdfError>) + Send + 'static,
    ) -> Ticket {
        let key = source.key(level, x, y);
        if let Some(b) = self.cached(&key) {
            callback(key, Ok(b));
            return Ticket { key, cancel: CancelToken::new() };
        }
        if self.sync() {
            let cancel = CancelToken::new();
            let r = source.render_tile(level, x, y, &cancel).map(Arc::new);
            if let Ok(b) = &r {
                lock(&self.shared.cache).insert(key, b.clone());
                lock(&self.shared.state).rendered += 1;
            }
            callback(key, r);
            return Ticket { key, cancel };
        }
        let mut st = lock(&self.shared.state);
        if let Some(p) = st.pending.get_mut(&key) {
            p.callbacks.push(Box::new(callback));
            if p.cancel.is_cancelled() {
                // Une nouvelle demande ressuscite une tuile annulée.
                p.cancel = CancelToken::new();
            }
            let cancel = p.cancel.clone();
            st.seq += 1;
            let seq = st.seq;
            st.queue.push(Job { priority, seq, key });
            self.shared.cv.notify_one();
            return Ticket { key, cancel };
        }
        let cancel = CancelToken::new();
        st.pending.insert(key, Pending { source: source.clone(), cancel: cancel.clone(), callbacks: vec![Box::new(callback)] });
        st.seq += 1;
        let seq = st.seq;
        st.queue.push(Job { priority, seq, key });
        drop(st);
        self.shared.cv.notify_one();
        Ticket { key, cancel }
    }

    /// Annule toutes les demandes dont la clé ne satisfait pas `keep` (changement de vue).
    pub fn retain(&self, keep: impl Fn(&TileKey) -> bool) {
        let st = lock(&self.shared.state);
        for (k, p) in st.pending.iter() {
            if !keep(k) {
                p.cancel.cancel();
            }
        }
    }

    /// Rend une tuile tout de suite sur le fil appelant (et la met en cache).
    pub fn render_now(&self, source: &TileSource, level: i32, x: i32, y: i32) -> Result<Arc<Bitmap>, PdfError> {
        let key = source.key(level, x, y);
        if let Some(b) = self.cached(&key) {
            return Ok(b);
        }
        let b = Arc::new(source.render_tile(level, x, y, &CancelToken::new())?);
        lock(&self.shared.cache).insert(key, b.clone());
        Ok(b)
    }

    /// Retire du cache les tuiles d'un document.
    pub fn evict_doc(&self, doc: u64) {
        lock(&self.shared.cache).evict_doc(doc);
    }

    /// Compteurs.
    pub fn stats(&self) -> TileStats {
        let st = lock(&self.shared.state);
        TileStats { rendered: st.rendered, cancelled: st.cancelled, queued: st.pending.len(), cache_bytes: lock(&self.shared.cache).used_bytes() }
    }

    /// Attend que la file soit vide (tests, export).
    pub fn wait_idle(&self) {
        let mut st = lock(&self.shared.state);
        while !st.pending.is_empty() {
            st = self.shared.cv.wait(st).unwrap_or_else(|e| e.into_inner());
        }
    }
}

impl Drop for TileRenderer {
    fn drop(&mut self) {
        lock(&self.shared.state).shutdown = true;
        self.shared.cv.notify_all();
        #[cfg(not(target_arch = "wasm32"))]
        for w in self.workers.drain(..) {
            let _ = w.join();
        }
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(not(target_arch = "wasm32"))]
fn worker(shared: Arc<Shared>) {
    loop {
        // Prochaine tâche encore attendue.
        let (key, source, cancel) = {
            let mut st = lock(&shared.state);
            loop {
                if st.shutdown {
                    return;
                }
                match st.queue.pop() {
                    Some(job) => {
                        let Some(p) = st.pending.get(&job.key) else { continue };
                        if p.cancel.is_cancelled() {
                            let p = st.pending.remove(&job.key).expect("présent");
                            st.cancelled += 1;
                            drop(st);
                            for cb in p.callbacks {
                                cb(job.key, Err(PdfError::Cancelled));
                            }
                            shared.cv.notify_all();
                            st = lock(&shared.state);
                            continue;
                        }
                        break (job.key, p.source.clone(), p.cancel.clone());
                    }
                    None => st = shared.cv.wait(st).unwrap_or_else(|e| e.into_inner()),
                }
            }
        };
        let cached = lock(&shared.cache).get(&key);
        let result = match cached {
            Some(b) => Ok(b),
            None => source.render_tile(key.level, key.x, key.y, &cancel).map(Arc::new),
        };
        if let Ok(b) = &result {
            lock(&shared.cache).insert(key, b.clone());
        }
        let callbacks = {
            let mut st = lock(&shared.state);
            match &result {
                Ok(_) => st.rendered += 1,
                Err(PdfError::Cancelled) => st.cancelled += 1,
                Err(_) => {}
            }
            st.pending.remove(&key).map(|p| p.callbacks).unwrap_or_default()
        };
        for cb in callbacks {
            cb(key, result.clone());
        }
        shared.cv.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels() {
        assert_eq!(level_for_zoom(1.0), 0);
        assert_eq!(level_for_zoom(1.2), 1);
        assert_eq!(level_for_zoom(2.0), 2);
        assert_eq!(level_for_zoom(0.5), -2);
        assert!((level_scale(3) - 2.828).abs() < 0.01);
        for z in [0.3f32, 0.9, 1.0, 1.7, 3.3, 12.0] {
            let l = level_for_zoom(z);
            assert!(level_scale(l) >= z * 0.9999 && level_scale(l - 1) < z, "{z}");
        }
    }

    #[test]
    fn visible_grid() {
        let t = visible_tiles(Size::new(612.0, 792.0), 2, &RectF::new(0.0, 0.0, 612.0, 792.0));
        // 1224 × 1584 px → 3 × 4 tuiles.
        assert_eq!(t.len(), 12);
        let part = visible_tiles(Size::new(612.0, 792.0), 2, &RectF::new(300.0, 300.0, 310.0, 310.0));
        assert_eq!(part, vec![(1, 1)]);
    }

    #[test]
    fn lru_across_documents_and_budget_change() {
        let k = |doc, x| TileKey { doc, page: 0, placement: 0, level: 0, x, y: 0, inversion: Inversion::None, annotations: true };
        let mut c = TileCache::new(4 * 16);
        c.insert(k(1, 0), Arc::new(Bitmap::new(2, 2)));
        c.insert(k(2, 0), Arc::new(Bitmap::new(2, 2)));
        c.insert(k(1, 1), Arc::new(Bitmap::new(2, 2)));
        c.insert(k(3, 0), Arc::new(Bitmap::new(2, 2)));
        assert!(c.get(&k(1, 0)).is_some()); // le document 1 redevient récent
        c.insert(k(3, 1), Arc::new(Bitmap::new(2, 2))); // évince le plus ancien : document 2
        assert!(c.get(&k(2, 0)).is_none());
        assert_eq!(c.len(), 4);
        c.set_budget(2 * 16); // garde les deux plus récents
        assert_eq!(c.len(), 2);
        assert!(c.get(&k(1, 0)).is_some() && c.get(&k(3, 1)).is_some());
        assert_eq!(c.used_bytes(), 32);
        // Une tuile plus grosse que le budget reste (seule).
        c.insert(k(4, 0), Arc::new(Bitmap::new(4, 4)));
        assert_eq!(c.len(), 1);
    }

    #[test]
    fn cache_budget() {
        let mut c = TileCache::new(3 * 16);
        let k = |x| TileKey { doc: 1, page: 0, placement: 0, level: 0, x, y: 0, inversion: Inversion::None, annotations: true };
        for x in 0..5 {
            c.insert(k(x), Arc::new(Bitmap::new(2, 2)));
            if x == 2 {
                assert!(c.get(&k(0)).is_some()); // rafraîchit 0
            }
        }
        assert_eq!(c.len(), 3);
        assert!(c.get(&k(0)).is_some());
        assert!(c.get(&k(1)).is_none());
        assert_eq!(c.used_bytes(), 48);
        c.evict_doc(1);
        assert!(c.is_empty());
    }
}
