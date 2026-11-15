//! Linux : source « monitor » du puits par défaut, par le protocole PulseAudio (serveur
//! PulseAudio ou `pipewire-pulse`, présent sur les distributions récentes), via l'hôte
//! `PulseAudio` de cpal (client pur Rust, sans bibliothèque C). La source s'appelle
//! `<puits>.monitor`. Aucune permission. Écrit et vérifié par le compilateur pour
//! `x86_64-unknown-linux-gnu` ; jamais exécuté ici.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{HostId, SampleFormat};

use super::{DataCallback, PermissionPane, SystemAudioCapture, SystemAudioPermission, SystemAudioStatus, SystemAudioStream};
use crate::error::{AudioError, Result};

/// Nom du moteur.
pub const BACKEND: &str = "pulse-monitor";

/// Capture du moniteur PulseAudio / PipeWire.
#[derive(Debug, Default, Clone, Copy)]
pub struct PulseMonitor;

/// Flux en cours.
pub struct MonitorStream {
    stream: cpal::Stream,
    rate: u32,
    channels: u16,
}

fn available() -> bool {
    cpal::available_hosts().contains(&HostId::PulseAudio)
}

fn err(e: impl std::fmt::Display) -> AudioError {
    AudioError::CouldNotStart(format!("moniteur PulseAudio : {e}"))
}

impl SystemAudioCapture for PulseMonitor {
    fn status(&self) -> SystemAudioStatus {
        if available() {
            SystemAudioStatus { backend: BACKEND, permission: SystemAudioPermission::Granted, pane: PermissionPane::None, detail: None }
        } else {
            SystemAudioStatus {
                backend: BACKEND,
                permission: SystemAudioPermission::Unsupported,
                pane: PermissionPane::None,
                detail: Some("aucun serveur PulseAudio ni pipewire-pulse".into()),
            }
        }
    }

    fn start(&mut self, mut on_data: DataCallback) -> Result<Box<dyn SystemAudioStream>> {
        if !available() {
            return Err(AudioError::Unsupported("son système Linux : PulseAudio ou pipewire-pulse requis"));
        }
        let host = cpal::host_from_id(HostId::PulseAudio).map_err(err)?;
        let sink = host.default_output_device().and_then(|d| d.id().ok()).map(|id| id.id().to_string());
        let wanted = sink.map(|s| format!("{s}.monitor"));
        let devices: Vec<cpal::Device> = host.input_devices().map_err(err)?.collect();
        let monitor = devices
            .iter()
            .find(|d| d.id().ok().map(|i| i.id().to_string()) == wanted)
            .or_else(|| devices.iter().find(|d| d.id().map(|i| i.id().ends_with(".monitor")).unwrap_or(false)))
            .cloned()
            .ok_or_else(|| err("aucune source « monitor »"))?;
        let sup = monitor.default_input_config().map_err(err)?;
        let config = sup.config();
        let (rate, channels) = (config.sample_rate, config.channels);
        let on_err = |_e: cpal::Error| {};
        let stream = match sup.sample_format() {
            SampleFormat::F32 => monitor.build_input_stream::<f32, _, _>(config, move |d: &[f32], _: &cpal::InputCallbackInfo| on_data(d, channels, rate), on_err, None),
            SampleFormat::I16 => {
                let mut conv: Vec<f32> = Vec::with_capacity(48_000 * channels as usize);
                monitor.build_input_stream::<i16, _, _>(
                    config,
                    move |d: &[i16], _: &cpal::InputCallbackInfo| {
                        conv.clear();
                        conv.extend(d.iter().take(conv.capacity()).map(|&s| s as f32 / 32768.0));
                        on_data(&conv, channels, rate)
                    },
                    on_err,
                    None,
                )
            }
            other => return Err(AudioError::UnsupportedFormat(format!("moniteur : {other:?}"))),
        }
        .map_err(err)?;
        stream.play().map_err(err)?;
        Ok(Box::new(MonitorStream { stream, rate, channels }))
    }
}

impl SystemAudioStream for MonitorStream {
    fn format(&self) -> (u32, u16) {
        (self.rate, self.channels)
    }

    fn stop(&mut self) {
        let _ = self.stream.pause();
    }
}
