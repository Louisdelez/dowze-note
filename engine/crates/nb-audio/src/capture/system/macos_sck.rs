//! macOS 13+ (secours) : ScreenCaptureKit en audio seul.
//!
//! Filtre sur l'écran principal, `capturesAudio`, `excludesCurrentProcessAudio` (le son de Dowze Note,
//! par exemple la relecture, n'est pas réenregistré), 48 kHz stéréo ; la vidéo est réduite à
//! 2×2 px à 1 image/s et aucune sortie vidéo n'est branchée. Les `CMSampleBuffer` audio
//! (`f32` planaire) sont entrelacés et passés au rappel sur une file GCD dédiée.
//!
//! Permission « Enregistrement de l'écran » : `CGPreflightScreenCaptureAccess` sans invite,
//! `CGRequestScreenCaptureAccess` pour l'invite ; refusée → [`AudioError::PermissionDenied`].

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::Mutex;
use std::time::Duration;

use block2::RcBlock;
use dispatch2::{DispatchQueue, DispatchRetained};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{define_class, msg_send, AnyThread, DefinedClass};
use objc2_core_audio_types::{AudioBuffer, AudioBufferList, AudioStreamBasicDescription};
use objc2_core_graphics::{CGPreflightScreenCaptureAccess, CGRequestScreenCaptureAccess};
use objc2_core_media::{CMAudioFormatDescriptionGetStreamBasicDescription, CMBlockBuffer, CMSampleBuffer, CMTime};
use objc2_foundation::{NSArray, NSError, NSObject, NSObjectProtocol};
use objc2_screen_capture_kit::{SCContentFilter, SCShareableContent, SCStream, SCStreamConfiguration, SCStreamOutput, SCStreamOutputType, SCWindow};

use super::{DataCallback, SystemAudioPermission, SystemAudioStream};
use crate::error::{AudioError, Result};

/// Nom du moteur.
pub const BACKEND: &str = "screencapturekit";

static REQUESTED: AtomicBool = AtomicBool::new(false);
/// `SCStreamErrorUserDeclined`.
const USER_DECLINED: isize = -3801;

/// Permission « Enregistrement de l'écran », sans invite.
pub fn permission() -> SystemAudioPermission {
    if CGPreflightScreenCaptureAccess() {
        SystemAudioPermission::Granted
    } else if REQUESTED.load(Ordering::Relaxed) {
        SystemAudioPermission::Denied
    } else {
        SystemAudioPermission::NotDetermined
    }
}

/// Affiche l'invite du système (une fois par lancement ; ensuite, Réglages).
pub fn request_permission() {
    REQUESTED.store(true, Ordering::Relaxed);
    let _ = CGRequestScreenCaptureAccess();
}

struct OutputState {
    cb: DataCallback,
    scratch: Vec<f32>,
}

/// Ivars de l'objet de sortie.
struct Ivars {
    state: Mutex<OutputState>,
}

define_class!(
    // SAFETY: NSObject n'a pas d'exigence de sous-classe ; pas de Drop particulier.
    #[unsafe(super(NSObject))]
    #[name = "DowzeNoteSystemAudioOutput"]
    #[ivars = Ivars]
    struct AudioOutput;

    unsafe impl NSObjectProtocol for AudioOutput {}

    unsafe impl SCStreamOutput for AudioOutput {
        #[unsafe(method(stream:didOutputSampleBuffer:ofType:))]
        fn stream_did_output(&self, _stream: &SCStream, sample: &CMSampleBuffer, kind: SCStreamOutputType) {
            if kind != SCStreamOutputType::Audio {
                return;
            }
            if let Ok(mut st) = self.ivars().state.lock() {
                deliver(sample, &mut st);
            }
        }
    }
);

impl AudioOutput {
    fn new(cb: DataCallback) -> Retained<Self> {
        let this = Self::alloc().set_ivars(Ivars { state: Mutex::new(OutputState { cb, scratch: Vec::with_capacity(8192) }) });
        // SAFETY: `init` de NSObject.
        unsafe { msg_send![super(this), init] }
    }
}

/// Liste de deux tampons (stéréo planaire), même disposition qu'`AudioBufferList`.
#[repr(C)]
struct BufferList2 {
    n: u32,
    bufs: [AudioBuffer; 2],
}

fn deliver(sample: &CMSampleBuffer, st: &mut OutputState) {
    // SAFETY: lecture d'un CMSampleBuffer audio valide pendant le rappel ; le bloc retenu est
    // relâché à la fin.
    unsafe {
        let Some(fd) = sample.format_description() else { return };
        let asbd: *const AudioStreamBasicDescription = CMAudioFormatDescriptionGetStreamBasicDescription(&fd);
        if asbd.is_null() {
            return;
        }
        let asbd = *asbd;
        let mut list = BufferList2 { n: 0, bufs: [AudioBuffer { mNumberChannels: 0, mDataByteSize: 0, mData: std::ptr::null_mut() }; 2] };
        let mut block: *mut CMBlockBuffer = std::ptr::null_mut();
        let status = sample.audio_buffer_list_with_retained_block_buffer(
            std::ptr::null_mut(),
            &mut list as *mut BufferList2 as *mut AudioBufferList,
            std::mem::size_of::<BufferList2>(),
            None,
            None,
            0,
            &mut block,
        );
        if status != 0 {
            return;
        }
        let rate = asbd.mSampleRate.round() as u32;
        let n = (list.n as usize).min(2);
        if n == 1 {
            let b = &list.bufs[0];
            if !b.mData.is_null() {
                let data = std::slice::from_raw_parts(b.mData as *const f32, b.mDataByteSize as usize / 4);
                (st.cb)(data, b.mNumberChannels.max(1) as u16, rate);
            }
        } else if n == 2 {
            let frames = list.bufs[0].mDataByteSize as usize / 4;
            st.scratch.clear();
            st.scratch.reserve(frames * 2);
            let (l, r) = (list.bufs[0].mData as *const f32, list.bufs[1].mData as *const f32);
            if !l.is_null() && !r.is_null() {
                for i in 0..frames {
                    st.scratch.push(*l.add(i));
                    st.scratch.push(*r.add(i));
                }
                let OutputState { cb, scratch } = st;
                cb(scratch, 2, rate);
            }
        }
        if !block.is_null() {
            objc2_core_foundation::CFRetained::from_raw(std::ptr::NonNull::new_unchecked(block as *mut c_void as *mut CMBlockBuffer));
        }
    }
}

fn ns_error(e: *mut NSError) -> AudioError {
    if e.is_null() {
        return AudioError::CouldNotStart("ScreenCaptureKit : erreur inconnue".into());
    }
    // SAFETY: NSError valide pendant le rappel.
    let e = unsafe { &*e };
    if e.code() == USER_DECLINED {
        AudioError::PermissionDenied
    } else {
        AudioError::CouldNotStart(format!("ScreenCaptureKit : {} ({})", e.localizedDescription(), e.code()))
    }
}

/// Flux ScreenCaptureKit en cours.
pub struct SckStream {
    stream: Retained<SCStream>,
    _output: Retained<AudioOutput>,
    _queue: DispatchRetained<DispatchQueue>,
    stopped: bool,
}

impl SckStream {
    /// Démarre (bloque au plus 10 s le fil appelant, qui ne doit pas être la file principale
    /// GCD si celle-ci est occupée).
    pub fn start(cb: DataCallback) -> Result<Self> {
        if !CGPreflightScreenCaptureAccess() {
            return Err(AudioError::PermissionDenied);
        }
        let (tx, rx) = channel::<std::result::Result<Retained<SCShareableContent>, AudioError>>();
        let tx = Mutex::new(Some(tx));
        let handler = RcBlock::new(move |content: *mut SCShareableContent, err: *mut NSError| {
            let r = if content.is_null() {
                Err(ns_error(err))
            } else {
                // SAFETY: objet valide rendu par ScreenCaptureKit ; on le retient.
                unsafe { Retained::retain(content) }.ok_or_else(|| AudioError::CouldNotStart("contenu vide".into()))
            };
            if let Some(tx) = tx.lock().ok().and_then(|mut t| t.take()) {
                let _ = tx.send(r);
            }
        });
        // SAFETY: appel asynchrone documenté ; le bloc est copié par ScreenCaptureKit.
        unsafe { SCShareableContent::getShareableContentWithCompletionHandler(&handler) };
        let content = rx.recv_timeout(Duration::from_secs(10)).map_err(|_| AudioError::CouldNotStart("ScreenCaptureKit ne répond pas".into()))??;
        // SAFETY: appels ScreenCaptureKit sur des objets valides.
        unsafe {
            let displays = content.displays();
            let display = displays.firstObject().ok_or(AudioError::Unsupported("aucun écran à capturer"))?;
            let none: Retained<NSArray<SCWindow>> = NSArray::new();
            let filter = SCContentFilter::initWithDisplay_excludingWindows(SCContentFilter::alloc(), &display, &none);
            let config = SCStreamConfiguration::new();
            config.setCapturesAudio(true);
            config.setExcludesCurrentProcessAudio(true);
            config.setSampleRate(48_000);
            config.setChannelCount(2);
            config.setWidth(2);
            config.setHeight(2);
            config.setMinimumFrameInterval(CMTime::new(1, 1));
            config.setShowsCursor(false);
            let stream = SCStream::initWithFilter_configuration_delegate(SCStream::alloc(), &filter, &config, None);
            let output = AudioOutput::new(cb);
            let queue = DispatchQueue::new("dowzeNote.nb-audio.system-audio", None);
            stream
                .addStreamOutput_type_sampleHandlerQueue_error(ProtocolObject::from_ref(&*output), SCStreamOutputType::Audio, Some(&queue))
                .map_err(|e| ns_error(Retained::as_ptr(&e) as *mut NSError))?;
            let (stx, srx) = channel::<std::result::Result<(), AudioError>>();
            let stx = Mutex::new(Some(stx));
            let done = RcBlock::new(move |err: *mut NSError| {
                let r = if err.is_null() { Ok(()) } else { Err(ns_error(err)) };
                if let Some(tx) = stx.lock().ok().and_then(|mut t| t.take()) {
                    let _ = tx.send(r);
                }
            });
            stream.startCaptureWithCompletionHandler(Some(&done));
            srx.recv_timeout(Duration::from_secs(10)).map_err(|_| AudioError::CouldNotStart("ScreenCaptureKit : démarrage sans réponse".into()))??;
            Ok(SckStream { stream, _output: output, _queue: queue, stopped: false })
        }
    }
}

impl SystemAudioStream for SckStream {
    fn format(&self) -> (u32, u16) {
        (48_000, 2)
    }

    fn stop(&mut self) {
        if !self.stopped {
            self.stopped = true;
            // SAFETY: flux démarré par `start`.
            unsafe { self.stream.stopCaptureWithCompletionHandler(None) };
        }
    }
}

impl Drop for SckStream {
    fn drop(&mut self) {
        self.stop();
    }
}
