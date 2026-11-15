//! Sortie audio native (cpal) du [`PlaybackEngine`].
//!
//! Un fil d'alimentation fait tourner le moteur (décodage, WSOLA, effets) et remplit un tampon
//! circulaire de ~100 ms ; le rappel temps réel ne fait que le vider. Un saut ou une pause
//! vide le tampon (compteur de génération), pour une réaction immédiate.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use crate::error::{AudioError, Result};
use crate::player::PlaybackEngine;

/// Lecteur natif.
pub struct RealtimePlayer {
    engine: Arc<Mutex<PlaybackEngine>>,
    _stream: cpal::Stream,
    running: Arc<AtomicBool>,
    flush_gen: Arc<AtomicU64>,
    buffered: Arc<AtomicU64>,
    feeder: Option<JoinHandle<()>>,
    rate: u32,
    channels: u16,
    device: String,
}

impl std::fmt::Debug for RealtimePlayer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RealtimePlayer").field("rate", &self.rate).field("channels", &self.channels).field("device", &self.device).finish()
    }
}

/// Sorties disponibles (`recordingOutputDevice`).
pub fn output_devices() -> Result<Vec<crate::capture::InputDeviceInfo>> {
    let host = cpal::default_host();
    let default = host.default_output_device().and_then(|d| d.id().ok()).map(|i| i.to_string());
    let devs = host.output_devices().map_err(|e| AudioError::CouldNotStart(e.to_string()))?;
    Ok(devs
        .map(|d| {
            let id = d.id().map(|i| i.to_string()).unwrap_or_default();
            crate::capture::InputDeviceInfo { is_default: Some(&id) == default.as_ref(), name: d.description().map(|x| x.name().to_string()).unwrap_or_default(), id }
        })
        .collect())
}

impl RealtimePlayer {
    /// Ouvre la sortie (`None` = défaut du système) et lance le fil d'alimentation. Le moteur
    /// est réglé à la fréquence du périphérique.
    pub fn new(mut engine: PlaybackEngine, device: Option<&str>) -> Result<Self> {
        let host = cpal::default_host();
        let dev = match device {
            Some(w) => host
                .output_devices()
                .ok()
                .and_then(|mut it| it.find(|d| d.id().map(|i| i.to_string()).ok().as_deref() == Some(w)))
                .or_else(|| host.default_output_device()),
            None => host.default_output_device(),
        }
        .ok_or_else(|| AudioError::CouldNotStart("aucune sortie audio".into()))?;
        let sup = dev.default_output_config().map_err(|e| AudioError::CouldNotStart(e.to_string()))?;
        let mut config = sup.config();
        let (rate, channels) = (config.sample_rate, config.channels);
        config.buffer_size = cpal::BufferSize::Default;
        engine.set_out_rate(rate);
        let engine = Arc::new(Mutex::new(engine));
        let cap = (rate as usize / 10) * channels as usize;
        let (mut prod, mut cons) = rtrb::RingBuffer::<f32>::new(cap);
        let flush_gen = Arc::new(AtomicU64::new(0));
        let buffered = Arc::new(AtomicU64::new(0));
        let running = Arc::new(AtomicBool::new(true));

        let fg = flush_gen.clone();
        let buf_cb = buffered.clone();
        let mut seen = 0u64;
        let data = move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
            let g = fg.load(Ordering::Acquire);
            if g != seen {
                seen = g;
                let n = cons.slots();
                if let Ok(c) = cons.read_chunk(n) {
                    c.commit_all();
                }
            }
            let n = out.len().min(cons.slots());
            if let Ok(c) = cons.read_chunk(n) {
                let (a, b) = c.as_slices();
                out[..a.len()].copy_from_slice(a);
                out[a.len()..a.len() + b.len()].copy_from_slice(b);
                c.commit_all();
            }
            out[n..].fill(0.0);
            buf_cb.store(cons.slots() as u64, Ordering::Release);
        };
        let stream = dev
            .build_output_stream::<f32, _, _>(config, data, |e| log_error(&e), Some(Duration::from_secs(5)))
            .map_err(|e| AudioError::CouldNotStart(e.to_string()))?;
        stream.play().map_err(|e| AudioError::CouldNotStart(e.to_string()))?;

        let eng = engine.clone();
        let run = running.clone();
        let fg2 = flush_gen.clone();
        let feeder = std::thread::Builder::new()
            .name("nb-audio-play".into())
            .spawn(move || {
                let block = (rate as usize / 100) * channels as usize; // 10 ms
                let mut tmp = vec![0f32; block];
                let mut gen = fg2.load(Ordering::Acquire);
                while run.load(Ordering::Acquire) {
                    let g = fg2.load(Ordering::Acquire);
                    if g != gen {
                        gen = g;
                    }
                    if prod.slots() < block {
                        std::thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                    let playing = match eng.lock() {
                        Ok(mut e) => {
                            let p = e.is_playing();
                            if p {
                                e.render(&mut tmp, channels as usize);
                            }
                            p
                        }
                        Err(_) => false,
                    };
                    // Un saut a eu lieu pendant le rendu : ce bloc est périmé.
                    if !playing || fg2.load(Ordering::Acquire) != gen {
                        std::thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                    if let Ok(c) = prod.write_chunk_uninit(block) {
                        c.fill_from_iter(tmp.iter().copied());
                    }
                }
            })
            .map_err(AudioError::Io)?;
        let device = dev.description().map(|d| d.name().to_string()).unwrap_or_default();
        Ok(RealtimePlayer { engine, _stream: stream, running, flush_gen, buffered, feeder: Some(feeder), rate, channels, device })
    }

    /// Accès au moteur (commandes). Toute commande qui déplace la position doit passer par
    /// [`RealtimePlayer::control`] pour vider le tampon.
    pub fn engine(&self) -> MutexGuard<'_, PlaybackEngine> {
        self.engine.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Applique une commande et vide le tampon de sortie (saut, pause, vitesse…).
    pub fn control<R>(&self, f: impl FnOnce(&mut PlaybackEngine) -> R) -> R {
        let mut e = self.engine();
        let r = f(&mut e);
        self.flush_gen.fetch_add(1, Ordering::AcqRel);
        r
    }

    /// Position audible (ms) : position du moteur moins le tampon de sortie.
    pub fn position_ms(&self) -> u64 {
        let e = self.engine();
        let frames = self.buffered.load(Ordering::Acquire) as f64 / self.channels.max(1) as f64;
        let ms = frames * 1000.0 / self.rate as f64 * e.speed() as f64;
        (e.position_ms() as f64 - ms).max(0.0) as u64
    }

    /// Nom de la sortie.
    pub fn device(&self) -> &str {
        &self.device
    }
}

impl Drop for RealtimePlayer {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Release);
        if let Some(h) = self.feeder.take() {
            let _ = h.join();
        }
    }
}

fn log_error(e: &cpal::Error) {
    // Le moteur continue ; la coquille voit l'absence de progression. Pas de journal global ici.
    let _ = e;
}
