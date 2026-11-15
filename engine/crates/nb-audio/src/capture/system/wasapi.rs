//! Windows 10+ : WASAPI en boucle (« loopback ») sur la sortie par défaut.
//!
//! Fil dédié (COM multithread) : `IMMDeviceEnumerator::GetDefaultAudioEndpoint(eRender)` →
//! `IAudioClient::Initialize(SHARED, LOOPBACK, 200 ms)` au format de mixage du système
//! (`f32`, ou PCM 16/32 bits converti) → `IAudioCaptureClient` relu toutes les 10 ms. Aucune
//! permission n'est demandée. Quand rien ne joue, WASAPI ne livre aucun paquet : le mixeur le
//! traite comme un silence. Écrit et vérifié par le compilateur pour `x86_64-pc-windows-msvc` ;
//! jamais exécuté ici.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use ::windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
};
use ::windows::Win32::Media::KernelStreaming::WAVE_FORMAT_EXTENSIBLE;
use ::windows::Win32::Media::Multimedia::{KSDATAFORMAT_SUBTYPE_IEEE_FLOAT, WAVE_FORMAT_IEEE_FLOAT};
use ::windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED};

use super::{DataCallback, PermissionPane, SystemAudioCapture, SystemAudioPermission, SystemAudioStatus, SystemAudioStream};
use crate::error::{AudioError, Result};

/// Nom du moteur.
pub const BACKEND: &str = "wasapi-loopback";

/// Capture en boucle WASAPI.
#[derive(Debug, Default, Clone, Copy)]
pub struct WasapiLoopback;

#[derive(Clone, Copy)]
enum SampleKind {
    F32,
    I16,
    I32,
}

/// Flux en cours.
pub struct WasapiStream {
    run: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
    rate: u32,
    channels: u16,
}

impl SystemAudioCapture for WasapiLoopback {
    fn status(&self) -> SystemAudioStatus {
        SystemAudioStatus { backend: BACKEND, permission: SystemAudioPermission::Granted, pane: PermissionPane::None, detail: None }
    }

    fn start(&mut self, on_data: DataCallback) -> Result<Box<dyn SystemAudioStream>> {
        let run = Arc::new(AtomicBool::new(true));
        let r2 = run.clone();
        let (tx, rx) = channel::<Result<(u32, u16)>>();
        let handle = std::thread::Builder::new().name("nb-audio-loopback".into()).spawn(move || capture_thread(on_data, r2, tx)).map_err(AudioError::Io)?;
        match rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok((rate, channels))) => Ok(Box::new(WasapiStream { run, handle: Some(handle), rate, channels })),
            Ok(Err(e)) => Err(e),
            Err(_) => {
                run.store(false, Ordering::Release);
                Err(AudioError::CouldNotStart("WASAPI : démarrage sans réponse".into()))
            }
        }
    }
}

fn win(e: ::windows::core::Error) -> AudioError {
    AudioError::CouldNotStart(format!("WASAPI : {e}"))
}

fn capture_thread(mut cb: DataCallback, run: Arc<AtomicBool>, ready: std::sync::mpsc::Sender<Result<(u32, u16)>>) {
    // SAFETY: COM initialisé sur ce fil et libéré à la fin ; pointeurs WASAPI utilisés selon la
    // documentation (GetBuffer / ReleaseBuffer appariés, format libéré par CoTaskMemFree).
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let setup = || -> Result<(IAudioClient, IAudioCaptureClient, u32, u16, SampleKind)> {
            let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(win)?;
            let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).map_err(win)?;
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None).map_err(win)?;
            let fmt: *mut WAVEFORMATEX = client.GetMixFormat().map_err(win)?;
            let f = std::ptr::read_unaligned(fmt);
            let (rate, channels, bits, tag) = (f.nSamplesPerSec, f.nChannels, f.wBitsPerSample, f.wFormatTag as u32);
            let is_float = tag == WAVE_FORMAT_IEEE_FLOAT || (tag == WAVE_FORMAT_EXTENSIBLE && { std::ptr::read_unaligned(fmt as *const WAVEFORMATEXTENSIBLE).SubFormat } == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT);
            let kind = match (is_float, bits) {
                (true, 32) => SampleKind::F32,
                (false, 16) => SampleKind::I16,
                (false, 32) => SampleKind::I32,
                _ => {
                    CoTaskMemFree(Some(fmt as *const _));
                    return Err(AudioError::UnsupportedFormat(format!("WASAPI : {bits} bits")));
                }
            };
            let init = client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 2_000_000, 0, fmt, None);
            CoTaskMemFree(Some(fmt as *const _));
            init.map_err(win)?;
            let capture: IAudioCaptureClient = client.GetService().map_err(win)?;
            client.Start().map_err(win)?;
            Ok((client, capture, rate, channels, kind))
        };
        let (client, capture, rate, channels, kind) = match setup() {
            Ok(v) => v,
            Err(e) => {
                let _ = ready.send(Err(e));
                CoUninitialize();
                return;
            }
        };
        let _ = ready.send(Ok((rate, channels)));
        let mut conv: Vec<f32> = Vec::with_capacity(48_000 * channels as usize);
        while run.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(10));
            loop {
                match capture.GetNextPacketSize() {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                let mut data: *mut u8 = std::ptr::null_mut();
                let mut frames = 0u32;
                let mut flags = 0u32;
                if capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None).is_err() {
                    break;
                }
                let n = frames as usize * channels as usize;
                conv.clear();
                if flags & (AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 || data.is_null() {
                    conv.resize(n, 0.0);
                } else {
                    match kind {
                        SampleKind::F32 => conv.extend_from_slice(std::slice::from_raw_parts(data as *const f32, n)),
                        SampleKind::I16 => conv.extend(std::slice::from_raw_parts(data as *const i16, n).iter().map(|&s| s as f32 / 32768.0)),
                        SampleKind::I32 => conv.extend(std::slice::from_raw_parts(data as *const i32, n).iter().map(|&s| s as f32 / 2_147_483_648.0)),
                    }
                }
                let _ = capture.ReleaseBuffer(frames);
                cb(&conv, channels, rate);
            }
        }
        let _ = client.Stop();
        drop(capture);
        drop(client);
        CoUninitialize();
    }
}

impl SystemAudioStream for WasapiStream {
    fn format(&self) -> (u32, u16) {
        (self.rate, self.channels)
    }

    fn stop(&mut self) {
        self.run.store(false, Ordering::Release);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for WasapiStream {
    fn drop(&mut self) {
        self.stop();
    }
}
