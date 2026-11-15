//! Capture native par cpal (CoreAudio, WASAPI, ALSA/PulseAudio/PipeWire, AAudio).
//!
//! Le rappel temps réel copie les échantillons (convertis en `f32`) dans un tampon circulaire
//! sans verrou (`rtrb`, 4 s). Un fil d'encodage le vide toutes les 10 ms dans la
//! [`RecordingSession`] (resampling, vumètre, Opus, Ogg, fichier) : la capture continue quand
//! l'interface est en arrière-plan ou ne dessine plus. Le flux cpal lui-même reste sur le fil
//! qui l'a créé (il n'est pas `Send` sur toutes les plateformes).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample};

use super::mix::{MeetingMixer, SourceSelection};
use super::system::{platform_system_audio, SystemAudioCapture, SystemAudioStatus, SystemAudioStream};
use super::{ActiveRecorder, CompletedRecording, InputDeviceInfo, RecorderEvent, RecorderFactory, RecorderStatus, StartRequest};
use crate::error::{AudioError, Result};
use crate::session::{RecordingSession, SessionState};
use crate::store::{FileStream, FileStreamStore};

/// Horloge murale (ms Unix).
pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

fn map_err(e: cpal::Error) -> AudioError {
    match e.kind() {
        ErrorKind::PermissionDenied => AudioError::PermissionDenied,
        ErrorKind::DeviceBusy => AudioError::DeviceBusy,
        ErrorKind::DeviceNotAvailable => AudioError::DeviceLost,
        ErrorKind::UnsupportedConfig => AudioError::UnsupportedFormat(e.to_string()),
        _ => AudioError::CouldNotStart(e.to_string()),
    }
}

fn device_name(d: &cpal::Device) -> String {
    d.description().map(|x| x.name().to_string()).unwrap_or_else(|_| d.to_string())
}

fn device_id(d: &cpal::Device) -> String {
    d.id().map(|x| x.to_string()).unwrap_or_else(|_| device_name(d))
}

/// Trouve un micro par identifiant ou nom (`None` = défaut du système).
fn find_input(host: &cpal::Host, wanted: Option<&str>) -> Result<cpal::Device> {
    if let Some(w) = wanted {
        if let Ok(devs) = host.input_devices() {
            for d in devs {
                if device_id(&d) == w || device_name(&d) == w {
                    return Ok(d);
                }
            }
        }
    }
    host.default_input_device().ok_or(AudioError::NoInputDevice)
}

/// Flux d'entrée ouvert + format.
struct Input {
    stream: cpal::Stream,
    rate: u32,
    channels: u16,
    name: String,
}

fn build<T>(device: &cpal::Device, config: cpal::StreamConfig, mut prod: rtrb::Producer<f32>, lost: Arc<AtomicBool>, events: Sender<RecorderEvent>) -> Result<cpal::Stream>
where
    T: SizedSample + Send + 'static,
    f32: FromSample<T>,
{
    let data = move |data: &[T], _: &cpal::InputCallbackInfo| {
        // Tampon plein (fil d'encodage bloqué) : on perd le surplus plutôt que de bloquer.
        let n = data.len().min(prod.slots());
        if let Ok(chunk) = prod.write_chunk_uninit(n) {
            chunk.fill_from_iter(data[..n].iter().map(|&s| <f32 as FromSample<T>>::from_sample_(s)));
        }
    };
    let err = move |e: cpal::Error| match e.kind() {
        ErrorKind::DeviceChanged => {
            let _ = events.send(RecorderEvent::InputSwitched(String::new()));
        }
        ErrorKind::DeviceNotAvailable | ErrorKind::StreamInvalidated => {
            lost.store(true, Ordering::SeqCst);
        }
        ErrorKind::Xrun => {}
        _ => {
            let _ = events.send(RecorderEvent::Error(e.to_string()));
        }
    };
    device.build_input_stream::<T, _, _>(config, data, err, Some(Duration::from_secs(5))).map_err(map_err)
}

fn open_input(host: &cpal::Host, wanted: Option<&str>, prod: rtrb::Producer<f32>, lost: Arc<AtomicBool>, events: Sender<RecorderEvent>) -> Result<Input> {
    let device = find_input(host, wanted)?;
    let sup = device.default_input_config().map_err(map_err)?;
    let config = sup.config();
    let (rate, channels) = (config.sample_rate, config.channels);
    let stream = match sup.sample_format() {
        SampleFormat::F32 => build::<f32>(&device, config, prod, lost, events)?,
        SampleFormat::I16 => build::<i16>(&device, config, prod, lost, events)?,
        SampleFormat::I32 => build::<i32>(&device, config, prod, lost, events)?,
        SampleFormat::U16 => build::<u16>(&device, config, prod, lost, events)?,
        SampleFormat::U8 => build::<u8>(&device, config, prod, lost, events)?,
        SampleFormat::F64 => build::<f64>(&device, config, prod, lost, events)?,
        other => return Err(AudioError::UnsupportedFormat(format!("{other:?}"))),
    };
    stream.play().map_err(map_err)?;
    Ok(Input { stream, rate, channels, name: device_name(&device) })
}

enum Ctl {
    Pause(i64),
    Resume(i64),
    NewInput { cons: rtrb::Consumer<f32>, rate: u32, channels: u16 },
    AddTap(crate::tap::PcmTap),
    Stop(i64),
}

/// Enregistreur natif : flux cpal + fil d'encodage.
pub struct CpalRecorder {
    host: cpal::Host,
    input: Option<Input>,
    system: Option<Box<dyn SystemAudioStream>>,
    ctl: Sender<Ctl>,
    status: Arc<Mutex<RecorderStatus>>,
    events: Receiver<RecorderEvent>,
    events_tx: Sender<RecorderEvent>,
    lost: Arc<AtomicBool>,
    worker: Option<JoinHandle<Result<crate::session::FinishedRecording>>>,
    store: FileStreamStore,
    stream_id: String,
}

impl std::fmt::Debug for CpalRecorder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CpalRecorder").field("device", &self.input.as_ref().map(|i| i.name.clone())).field("stream_id", &self.stream_id).finish()
    }
}

const RING: usize = 48_000 * 2 * 4;

/// Entrée lue par le fil d'encodage : tampon, canaux, fréquence.
struct Feed {
    cons: rtrb::Consumer<f32>,
    channels: u16,
    rate: u32,
}

impl Feed {
    fn drain(&mut self, buf: &mut Vec<f32>) -> bool {
        let n = self.cons.slots();
        let n = n - n % self.channels.max(1) as usize;
        if n == 0 {
            return false;
        }
        let Ok(chunk) = self.cons.read_chunk(n) else { return false };
        buf.clear();
        let (a, b) = chunk.as_slices();
        buf.extend_from_slice(a);
        buf.extend_from_slice(b);
        chunk.commit_all();
        true
    }
}

fn worker(mut session: RecordingSession<FileStream>, mut mic: Option<Feed>, mut sys: Option<Feed>, mut mixer: MeetingMixer, ctl: Receiver<Ctl>, status: Arc<Mutex<RecorderStatus>>, events: Sender<RecorderEvent>) -> Result<crate::session::FinishedRecording> {
    let mut buf: Vec<f32> = Vec::with_capacity(RING);
    let mut mixed: Vec<f32> = Vec::with_capacity(RING);
    loop {
        let mut stop_at = None;
        while let Ok(c) = ctl.try_recv() {
            match c {
                Ctl::Pause(t) => session.pause(t)?,
                Ctl::Resume(t) => session.resume(t)?,
                Ctl::NewInput { cons, rate, channels } => mic = Some(Feed { cons, channels, rate }),
                Ctl::AddTap(tap) => session.attach_tap(tap),
                Ctl::Stop(t) => stop_at = Some(t),
            }
        }
        // Son système d'abord : le micro (horloge maîtresse) déclenche le mixage.
        if let Some(f) = sys.as_mut() {
            if f.drain(&mut buf) {
                mixer.push_system(&buf, f.channels as usize, f.rate);
            }
        }
        if let Some(f) = mic.as_mut() {
            if f.drain(&mut buf) {
                mixer.push_mic(&buf, f.channels as usize, f.rate);
            }
        }
        mixed.clear();
        mixer.mix(&mut mixed);
        if !mixed.is_empty() {
            if let Err(e) = session.push(&mixed, 1, now_ms()) {
                let _ = events.send(RecorderEvent::Error(e.to_string()));
            }
        }
        for w in session.take_warnings() {
            let _ = events.send(RecorderEvent::Warning(w));
        }
        if let Some(msg) = session.error() {
            let _ = events.send(RecorderEvent::Error(msg.to_string()));
        }
        if let Ok(mut s) = status.lock() {
            let sel = mixer.selection();
            s.state = session.state();
            s.elapsed_ms = session.elapsed_ms();
            s.level = session.meter().level();
            s.last_push_ms = session.last_push_ms();
            s.mic_level = mixer.mic_level();
            s.system_level = sel.wants_system().then(|| mixer.system_level());
            s.mix = (sel == SourceSelection::Both).then(|| mixer.stats());
        }
        if let Some(t) = stop_at {
            let (fin, _) = session.stop(t)?;
            return Ok(fin);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

impl ActiveRecorder for CpalRecorder {
    fn status(&self) -> RecorderStatus {
        self.status.lock().map(|s| s.clone()).unwrap_or_else(|p| p.into_inner().clone())
    }

    fn pause(&mut self, now_ms: i64) -> Result<()> {
        if let Some(i) = &self.input {
            let _ = i.stream.pause();
        }
        self.ctl.send(Ctl::Pause(now_ms)).map_err(|_| AudioError::CouldNotStart("fil d'encodage arrêté".into()))
    }

    fn resume(&mut self, now_ms: i64) -> Result<()> {
        if let Some(i) = &self.input {
            i.stream.play().map_err(map_err)?;
        }
        self.ctl.send(Ctl::Resume(now_ms)).map_err(|_| AudioError::CouldNotStart("fil d'encodage arrêté".into()))
    }

    fn poll(&mut self, _now_ms: i64) -> Vec<RecorderEvent> {
        let mut out: Vec<RecorderEvent> = self.events.try_iter().collect();
        for e in &mut out {
            if let RecorderEvent::InputSwitched(name) = e {
                if name.is_empty() {
                    *name = self.host.default_input_device().map(|d| device_name(&d)).unwrap_or_default();
                }
            }
        }
        if self.lost.swap(false, Ordering::SeqCst) {
            out.push(RecorderEvent::DeviceLost);
        }
        out
    }

    fn switch_input(&mut self, device: Option<&str>) -> Result<String> {
        if self.input.is_none() {
            return Err(AudioError::InvalidArgument("enregistrement sans micro".into()));
        }
        let (prod, cons) = rtrb::RingBuffer::new(RING);
        let input = open_input(&self.host, device, prod, self.lost.clone(), self.events_tx.clone())?;
        self.ctl
            .send(Ctl::NewInput { cons, rate: input.rate, channels: input.channels })
            .map_err(|_| AudioError::CouldNotStart("fil d'encodage arrêté".into()))?;
        let name = input.name.clone();
        // L'ancien flux est fermé en étant remplacé.
        self.input = Some(input);
        if let Ok(mut s) = self.status.lock() {
            s.device = name.clone();
        }
        Ok(name)
    }

    fn subscribe_pcm(&mut self, capacity: usize) -> Result<crate::tap::PcmTapReader> {
        // Prise créée ici (allocation hors du fil d'encodage), confiée au fil d'encodage.
        let (tap, reader) = crate::tap::pcm_tap(capacity);
        self.ctl.send(Ctl::AddTap(tap)).map_err(|_| AudioError::CouldNotStart("fil d'encodage arrêté".into()))?;
        Ok(reader)
    }

    fn stream_id(&self) -> Option<String> {
        Some(self.stream_id.clone())
    }

    fn stop(mut self: Box<Self>, now_ms: i64) -> Result<CompletedRecording> {
        if let Some(i) = &self.input {
            let _ = i.stream.pause();
        }
        if let Some(mut sys) = self.system.take() {
            sys.stop();
        }
        self.ctl.send(Ctl::Stop(now_ms)).map_err(|_| AudioError::CouldNotStart("fil d'encodage arrêté".into()))?;
        let handle = self.worker.take().ok_or_else(|| AudioError::InvalidArgument("déjà arrêté".into()))?;
        let finished = handle.join().map_err(|_| AudioError::CouldNotStart("fil d'encodage en panique".into()))??;
        let bytes = self.store.read_audio(&self.stream_id)?;
        Ok(CompletedRecording { finished, bytes })
    }
}

/// Fabrique native : micros cpal, flux dans un dossier.
pub struct CpalFactory {
    host: cpal::Host,
    store: FileStreamStore,
    system: Box<dyn SystemAudioCapture>,
}

impl std::fmt::Debug for CpalFactory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CpalFactory").field("dir", &self.store.dir()).finish()
    }
}

impl CpalFactory {
    /// Hôte par défaut, flux rangés dans `dir` (ex. `<données>/audio-streams`).
    pub fn new(dir: impl Into<std::path::PathBuf>) -> Result<Self> {
        Ok(CpalFactory { host: cpal::default_host(), store: FileStreamStore::new(dir)?, system: platform_system_audio() })
    }

    /// Dossier des flux.
    pub fn store(&self) -> &FileStreamStore {
        &self.store
    }
}

impl RecorderFactory for CpalFactory {
    fn input_devices(&self) -> Result<Vec<InputDeviceInfo>> {
        let default = self.host.default_input_device().map(|d| device_id(&d));
        let devs = self.host.input_devices().map_err(map_err)?;
        Ok(devs
            .map(|d| {
                let id = device_id(&d);
                InputDeviceInfo { is_default: Some(&id) == default.as_ref(), name: device_name(&d), id }
            })
            .collect())
    }

    fn start(&mut self, req: &StartRequest) -> Result<Box<dyn ActiveRecorder>> {
        let lost = Arc::new(AtomicBool::new(false));
        let (etx, erx) = channel();
        let mut sources = req.sources;
        // Son système d'abord : s'il manque, « les deux » devient « micro seul » (le micro
        // continue, écran 26 §6) ; « système seul » échoue.
        let mut system: Option<(Box<dyn SystemAudioStream>, Feed)> = None;
        if sources.wants_system() {
            let (mut prod, cons) = rtrb::RingBuffer::<f32>::new(RING);
            let cb: super::system::DataCallback = Box::new(move |data: &[f32], _ch, _rate| {
                let n = data.len().min(prod.slots());
                if let Ok(chunk) = prod.write_chunk_uninit(n) {
                    chunk.fill_from_iter(data[..n].iter().copied());
                }
            });
            match self.system.start(cb) {
                Ok(stream) => {
                    let (rate, channels) = stream.format();
                    system = Some((stream, Feed { cons, channels, rate }));
                }
                Err(e) if sources == SourceSelection::System => return Err(e),
                Err(e) => {
                    let _ = etx.send(RecorderEvent::SystemAudioUnavailable(e.to_string()));
                    sources = SourceSelection::Microphone;
                }
            }
        }
        let input = if sources.wants_mic() {
            let (prod, cons) = rtrb::RingBuffer::new(RING);
            let input = open_input(&self.host, req.device.as_deref(), prod, lost.clone(), etx.clone())?;
            let feed = Feed { cons, channels: input.channels, rate: input.rate };
            Some((input, feed))
        } else {
            None
        };
        let file = self.store.create(&req.stream_id)?;
        let session = RecordingSession::start(file, &req.stream_id, &req.note_id, req.start_time, crate::pcm::SAMPLE_RATE)?;
        let device = input.as_ref().map(|(i, _)| i.name.clone()).unwrap_or_else(|| "Son de l'ordinateur".into());
        let status = Arc::new(Mutex::new(RecorderStatus { start_time: req.start_time, last_push_ms: req.start_time, state: SessionState::Recording, sources, ..RecorderStatus::stopped(&device) }));
        let (ctx, crx) = channel();
        let st = status.clone();
        let ev = etx.clone();
        let (input, mic_feed) = match input {
            Some((i, f)) => (Some(i), Some(f)),
            None => (None, None),
        };
        let (system, sys_feed) = match system {
            Some((s, f)) => (Some(s), Some(f)),
            None => (None, None),
        };
        let mixer = MeetingMixer::new(sources, req.mix);
        let handle = std::thread::Builder::new()
            .name("nb-audio-encode".into())
            .spawn(move || worker(session, mic_feed, sys_feed, mixer, crx, st, ev))
            .map_err(AudioError::Io)?;
        Ok(Box::new(CpalRecorder {
            host: cpal::default_host(),
            input,
            system,
            ctl: ctx,
            status,
            events: erx,
            events_tx: etx,
            lost,
            worker: Some(handle),
            store: self.store.clone(),
            stream_id: req.stream_id.clone(),
        }))
    }

    fn system_audio_status(&self) -> SystemAudioStatus {
        self.system.status()
    }

    fn request_system_audio_permission(&mut self) -> SystemAudioStatus {
        self.system.request_permission()
    }

    fn recover(&mut self, now_ms: i64) -> Result<Vec<CompletedRecording>> {
        let mut out = Vec::new();
        for finished in self.store.ready_streams(now_ms, &[])? {
            let bytes = self.store.read_audio(&finished.meta.id)?;
            out.push(CompletedRecording { finished, bytes });
        }
        Ok(out)
    }

    fn release(&mut self, stream_id: &str) -> Result<()> {
        self.store.remove(stream_id)
    }
}
