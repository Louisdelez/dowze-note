//! Contenu validé sur le GPU : maillages rangés par couche dans des « blocs » (chunks) de
//! tampons, ajout en fin de tampon, suppression logique et **compactage** : quand plus de la
//! moitié des sommets d'un bloc fermé sont morts, ses traits vivants sont recopiés côte à côte
//! (copie GPU → GPU des sommets, indices reconstruits depuis les indices locaux gardés en
//! mémoire centrale) et l'ancien bloc est libéré.
//!
//! Un tracé ne dessine que les blocs et les traits dont la boîte coupe la zone ; les traits
//! voisins dans le tampon sont fusionnés en un seul `draw_indexed`.

use crate::mesh::{Mesh, Vertex};
use nb_ink::{Layer, Rect};
use std::collections::HashMap;
use std::ops::Range;

/// Capacité d'un bloc (sommets). Un trait plus gros obtient un bloc à sa taille.
const CHUNK_VERTICES: u32 = 1 << 16;
const CHUNK_INDICES: u32 = CHUNK_VERTICES * 3;
/// Compactage quand la part de sommets vivants d'un bloc fermé passe sous ce seuil.
const COMPACT_BELOW: f32 = 0.5;
const VSIZE: u64 = core::mem::size_of::<Vertex>() as u64;

/// Profondeur d'un trait validé : couche puis ordre d'ajout (identifiant). Plus petit = dessus.
/// Deux pas de 2⁻²⁴ par trait (2²¹ traits par couche) : le second sert aux sous-couches d'un
/// même objet (contour d'une forme au-dessus de son remplissage, `Vertex::z = 1`). La couche
/// en direct utilise les profondeurs < 0,25.
pub fn stroke_depth(layer: Layer, id: u64) -> f32 {
    let rank = match layer {
        Layer::Highlight => 0u32,
        Layer::Ink => 1,
        Layer::Tape => 2,
    };
    1.0 - (rank * (1 << 22) + (id as u32 & ((1 << 21) - 1)) * 2 + 2) as f32 / (1u32 << 24) as f32
}

const SUB_STEP: f32 = 1.0 / (1u32 << 24) as f32;

#[derive(Clone, Debug)]
struct Entry {
    bbox: Rect,
    chunk: usize,
    vstart: u32,
    vcount: u32,
    indices: Range<u32>,
    /// Indices relatifs au premier sommet du trait (reconstruction au compactage).
    local: Vec<u32>,
}

struct Chunk {
    layer: Layer,
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    vlen: u32,
    ilen: u32,
    vcap: u32,
    icap: u32,
    bbox: Rect,
    entries: Vec<u64>,
    alive_vertices: u32,
}

/// Statistiques mémoire.
#[derive(Clone, Copy, Debug, Default)]
pub struct StoreStats {
    pub strokes: usize,
    pub chunks: usize,
    pub vertices: u64,
    pub alive_vertices: u64,
    pub indices: u64,
    pub gpu_bytes: u64,
    pub compactions: u64,
}

/// Traits validés sur le GPU.
#[derive(Default)]
pub struct CommittedStore {
    entries: HashMap<u64, Entry>,
    chunks: Vec<Option<Chunk>>,
    open: HashMap<Layer, usize>,
    compactions: u64,
}

impl CommittedStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn contains(&self, id: u64) -> bool {
        self.entries.contains_key(&id)
    }
    pub fn bounds_of(&self, id: u64) -> Option<Rect> {
        self.entries.get(&id).map(|e| e.bbox)
    }

    fn new_chunk(device: &wgpu::Device, layer: Layer, vcap: u32, icap: u32) -> Chunk {
        let vbuf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("nb-render bloc sommets"),
            size: vcap as u64 * VSIZE,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let ibuf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("nb-render bloc indices"),
            size: icap as u64 * 4,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Chunk { layer, vbuf, ibuf, vlen: 0, ilen: 0, vcap, icap, bbox: Rect::EMPTY, entries: Vec::new(), alive_vertices: 0 }
    }

    fn place(&mut self, slot: Chunk) -> usize {
        match self.chunks.iter().position(Option::is_none) {
            Some(free) => {
                self.chunks[free] = Some(slot);
                free
            }
            None => {
                self.chunks.push(Some(slot));
                self.chunks.len() - 1
            }
        }
    }

    /// Ajoute (ou remplace) un trait.
    pub fn insert(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, id: u64, layer: Layer, bbox: Rect, mesh: &Mesh) {
        if self.entries.contains_key(&id) {
            self.remove(device, queue, id);
        }
        if mesh.is_empty() {
            return;
        }
        let nv = mesh.vertices.len() as u32;
        let ni = mesh.indices.len() as u32;
        let ci = match self.open.get(&layer).copied() {
            Some(ci) if self.chunks[ci].as_ref().is_some_and(|c| c.vlen + nv <= c.vcap && c.ilen + ni <= c.icap) => ci,
            _ => {
                let chunk = Self::new_chunk(device, layer, CHUNK_VERTICES.max(nv), CHUNK_INDICES.max(ni));
                let ci = self.place(chunk);
                self.open.insert(layer, ci);
                ci
            }
        };
        let chunk = self.chunks[ci].as_mut().unwrap();
        let base = chunk.vlen;
        let idx: Vec<u32> = mesh.indices.iter().map(|i| i + base).collect();
        let z = stroke_depth(layer, id);
        let verts: Vec<Vertex> = mesh.vertices.iter().map(|v| Vertex { z: z - v.z.clamp(0.0, 1.0) * SUB_STEP, ..*v }).collect();
        queue.write_buffer(&chunk.vbuf, base as u64 * VSIZE, bytemuck::cast_slice(&verts));
        queue.write_buffer(&chunk.ibuf, chunk.ilen as u64 * 4, bytemuck::cast_slice(&idx));
        let entry = Entry { bbox, chunk: ci, vstart: base, vcount: nv, indices: chunk.ilen..chunk.ilen + ni, local: mesh.indices.clone() };
        chunk.vlen += nv;
        chunk.ilen += ni;
        chunk.alive_vertices += nv;
        chunk.bbox = chunk.bbox.union(&bbox);
        chunk.entries.push(id);
        self.entries.insert(id, entry);
    }

    /// Supprime un trait (et compacte son bloc si besoin). Renvoie sa boîte.
    pub fn remove(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, id: u64) -> Option<Rect> {
        let e = self.entries.remove(&id)?;
        let ci = e.chunk;
        let mut compact = false;
        if let Some(chunk) = self.chunks[ci].as_mut() {
            chunk.alive_vertices -= e.vcount;
            chunk.entries.retain(|x| *x != id);
            let is_open = self.open.get(&chunk.layer) == Some(&ci);
            if chunk.entries.is_empty() && !is_open {
                self.chunks[ci] = None;
            } else if !is_open && (chunk.alive_vertices as f32) < chunk.vlen as f32 * COMPACT_BELOW && chunk.vlen > 1024 {
                compact = true;
            }
        }
        if compact {
            self.compact_chunk(device, queue, ci);
        }
        Some(e.bbox)
    }

    /// Recopie les traits vivants d'un bloc dans un bloc neuf, à la bonne taille.
    fn compact_chunk(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, ci: usize) {
        let Some(old) = self.chunks[ci].take() else { return };
        let ids = old.entries.clone();
        let nv: u32 = ids.iter().map(|id| self.entries[id].vcount).sum();
        let ni: u32 = ids.iter().map(|id| self.entries[id].local.len() as u32).sum();
        let mut fresh = Self::new_chunk(device, old.layer, nv.max(256), ni.max(768));
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("nb-render compactage") });
        let mut indices: Vec<u32> = Vec::with_capacity(ni as usize);
        let mut bbox = Rect::EMPTY;
        // L'emplacement libéré est réutilisé pour le bloc compacté.
        let new_ci = ci;
        for id in &ids {
            let e = self.entries.get_mut(id).unwrap();
            enc.copy_buffer_to_buffer(&old.vbuf, e.vstart as u64 * VSIZE, &fresh.vbuf, fresh.vlen as u64 * VSIZE, e.vcount as u64 * VSIZE);
            let start = indices.len() as u32;
            indices.extend(e.local.iter().map(|i| i + fresh.vlen));
            e.vstart = fresh.vlen;
            e.indices = start..indices.len() as u32;
            e.chunk = new_ci;
            fresh.vlen += e.vcount;
            bbox = bbox.union(&e.bbox);
        }
        queue.write_buffer(&fresh.ibuf, 0, bytemuck::cast_slice(&indices));
        queue.submit(Some(enc.finish()));
        fresh.ilen = indices.len() as u32;
        fresh.alive_vertices = fresh.vlen;
        fresh.bbox = bbox;
        fresh.entries = ids;
        self.chunks[new_ci] = Some(fresh);
        self.compactions += 1;
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.chunks.clear();
        self.open.clear();
    }

    pub fn stats(&self) -> StoreStats {
        let mut s = StoreStats { strokes: self.len(), compactions: self.compactions, ..Default::default() };
        for c in self.chunks.iter().flatten() {
            s.chunks += 1;
            s.vertices += c.vlen as u64;
            s.alive_vertices += c.alive_vertices as u64;
            s.indices += c.ilen as u64;
            s.gpu_bytes += c.vbuf.size() + c.ibuf.size();
        }
        s
    }

    /// Un trait de la couche `layer` coupe-t-il `area` ?
    pub fn any_in(&self, layer: Layer, area: &Rect) -> bool {
        self.chunks.iter().flatten().filter(|c| c.layer == layer && c.bbox.intersects(area)).any(|c| c.entries.iter().any(|id| self.entries[id].bbox.intersects(area)))
    }

    /// Dessine des traits précis (ajout incrémental dans une tuile).
    pub fn draw_ids<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, ids: &[u64]) -> u32 {
        let mut draws = 0;
        for id in ids {
            let Some(e) = self.entries.get(id) else { continue };
            let Some(chunk) = self.chunks[e.chunk].as_ref() else { continue };
            pass.set_vertex_buffer(0, chunk.vbuf.slice(..chunk.vlen.max(1) as u64 * VSIZE));
            pass.set_index_buffer(chunk.ibuf.slice(..chunk.ilen.max(1) as u64 * 4), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(e.indices.clone(), 0, 0..1);
            draws += 1;
        }
        draws
    }

    /// Dessine la couche `layer` restreinte à `area`. Renvoie le nombre d'appels de tracé.
    pub fn draw<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, layer: Layer, area: &Rect) -> u32 {
        let mut draws = 0;
        for chunk in self.chunks.iter().flatten() {
            if chunk.layer != layer || !chunk.bbox.intersects(area) || chunk.entries.is_empty() {
                continue;
            }
            pass.set_vertex_buffer(0, chunk.vbuf.slice(..chunk.vlen as u64 * VSIZE));
            pass.set_index_buffer(chunk.ibuf.slice(..chunk.ilen as u64 * 4), wgpu::IndexFormat::Uint32);
            let mut ranges: Vec<Range<u32>> = chunk.entries.iter().map(|id| &self.entries[id]).filter(|e| e.bbox.intersects(area)).map(|e| e.indices.clone()).collect();
            ranges.sort_by_key(|r| r.start);
            let mut run: Option<Range<u32>> = None;
            for r in ranges {
                run = match run {
                    Some(cur) if cur.end == r.start => Some(cur.start..r.end),
                    Some(cur) => {
                        pass.draw_indexed(cur, 0, 0..1);
                        draws += 1;
                        Some(r)
                    }
                    None => Some(r),
                };
            }
            if let Some(r) = run {
                pass.draw_indexed(r, 0, 0..1);
                draws += 1;
            }
        }
        draws
    }
}
