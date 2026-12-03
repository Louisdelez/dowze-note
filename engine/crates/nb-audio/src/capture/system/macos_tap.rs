//! macOS 14.2+ : prise de processus Core Audio (« process tap »).
//!
//! 1. description de prise stéréo **globale sauf Dowze Note** (`CATapDescription
//!    initStereoGlobalTapButExcludeProcesses:` avec l'objet processus de Dowze Note), privée ;
//! 2. `AudioHardwareCreateProcessTap` ;
//! 3. appareil agrégé **privé** dont la sortie par défaut est l'horloge maîtresse et la prise
//!    l'unique entrée (`kAudioAggregateDeviceTapListKey`, compensation de dérive) ;
//! 4. procédure d'E/S sur l'appareil agrégé : le PCM `f32` est passé au rappel (entrelacé ; un
//!    tampon planaire est entrelacé dans un tampon préalloué, sans allocation).
//!
//! Permission « audio du système » : demandée par le système au premier démarrage
//! (`NSAudioCaptureUsageDescription` dans l'Info.plist). Refusée, la prise livre du silence :
//! la coquille le détecte par le niveau (état `Unverified` tant qu'aucun son n'a été vu).

use std::ffi::{c_void, CStr};
use std::ptr::NonNull;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::AnyThread;
use objc2_core_audio::{
    kAudioAggregateDeviceIsPrivateKey, kAudioAggregateDeviceIsStackedKey, kAudioAggregateDeviceMainSubDeviceKey, kAudioAggregateDeviceNameKey,
    kAudioAggregateDeviceSubDeviceListKey, kAudioAggregateDeviceTapAutoStartKey, kAudioAggregateDeviceTapListKey, kAudioAggregateDeviceUIDKey,
    kAudioDevicePropertyDeviceUID, kAudioHardwarePropertyDefaultSystemOutputDevice, kAudioHardwarePropertyTranslatePIDToProcessObject, kAudioObjectPropertyElementMain,
    kAudioObjectPropertyScopeGlobal, kAudioObjectSystemObject, kAudioSubDeviceUIDKey, kAudioSubTapDriftCompensationKey, kAudioSubTapUIDKey, kAudioTapPropertyFormat,
    AudioDeviceCreateIOProcID, AudioDeviceDestroyIOProcID, AudioDeviceIOProcID, AudioDeviceStart, AudioDeviceStop, AudioHardwareCreateAggregateDevice,
    AudioHardwareCreateProcessTap, AudioHardwareDestroyAggregateDevice, AudioHardwareDestroyProcessTap, AudioObjectGetPropertyData, AudioObjectID,
    AudioObjectPropertyAddress, AudioObjectPropertySelector, CATapDescription,
};
use objc2_core_audio_types::{kAudioFormatFlagIsFloat, AudioBufferList, AudioStreamBasicDescription, AudioTimeStamp};
use objc2_core_foundation::CFDictionary;
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSOperatingSystemVersion, NSProcessInfo, NSString, NSUUID};

use super::{DataCallback, SystemAudioStream};
use crate::error::{AudioError, Result};

/// Nom du moteur.
pub const BACKEND: &str = "core-audio-tap";

/// macOS 14.2 ou plus et classe `CATapDescription` présente.
pub fn is_available() -> bool {
    let v = NSOperatingSystemVersion { majorVersion: 14, minorVersion: 2, patchVersion: 0 };
    NSProcessInfo::processInfo().isOperatingSystemAtLeastVersion(v) && objc2::runtime::AnyClass::get(c"CATapDescription").is_some()
}

fn addr(sel: AudioObjectPropertySelector) -> AudioObjectPropertyAddress {
    AudioObjectPropertyAddress { mSelector: sel, mScope: kAudioObjectPropertyScopeGlobal, mElement: kAudioObjectPropertyElementMain }
}

fn check(status: i32, what: &str) -> Result<()> {
    if status == 0 {
        Ok(())
    } else {
        let code = status.to_be_bytes();
        let fourcc = if code.iter().all(|c| c.is_ascii_graphic()) { format!(" « {} »", String::from_utf8_lossy(&code)) } else { String::new() };
        Err(AudioError::CouldNotStart(format!("{what} : OSStatus {status}{fourcc}")))
    }
}

/// Lit une propriété de taille fixe.
///
/// # Safety
/// `T` doit correspondre au type de la propriété et accepter la valeur tout à zéro.
unsafe fn get_prop<T: Copy>(obj: AudioObjectID, sel: AudioObjectPropertySelector, qualifier: Option<&[u8]>) -> Result<T> {
    let mut a = addr(sel);
    // SAFETY: types POD de Core Audio (entiers, pointeurs, structures C).
    let mut v: T = unsafe { std::mem::zeroed() };
    let mut size = std::mem::size_of::<T>() as u32;
    let (qs, qp) = qualifier.map(|q| (q.len() as u32, q.as_ptr() as *const c_void)).unwrap_or((0, std::ptr::null()));
    // SAFETY: pointeurs valides pour la durée de l'appel ; `T` a la taille annoncée.
    let st = unsafe { AudioObjectGetPropertyData(obj, NonNull::from(&mut a), qs, qp, NonNull::from(&mut size), NonNull::from(&mut v).cast()) };
    check(st, "AudioObjectGetPropertyData")?;
    Ok(v)
}

/// UID (CFString) d'un appareil.
fn device_uid(dev: AudioObjectID) -> Result<Retained<NSString>> {
    // SAFETY: la propriété est une CFStringRef rendue retenue (règle « Copy » de Core Audio).
    let ptr: usize = unsafe { get_prop(dev, kAudioDevicePropertyDeviceUID, None)? };
    let p = ptr as *mut NSString;
    // SAFETY: CFString et NSString sont pontés sans frais ; on prend possession de la référence.
    unsafe { Retained::from_raw(p) }.ok_or_else(|| AudioError::CouldNotStart("UID de sortie absent".into()))
}

fn key(k: &CStr) -> Retained<NSString> {
    NSString::from_str(k.to_str().unwrap_or_default())
}

fn dict(pairs: &[(&CStr, &AnyObject)]) -> Retained<NSDictionary<NSString, AnyObject>> {
    let keys: Vec<Retained<NSString>> = pairs.iter().map(|(k, _)| key(k)).collect();
    let krefs: Vec<&NSString> = keys.iter().map(|k| &**k).collect();
    let vals: Vec<&AnyObject> = pairs.iter().map(|(_, v)| *v).collect();
    NSDictionary::from_slices(&krefs, &vals)
}

struct TapState {
    cb: DataCallback,
    scratch: Vec<f32>,
    rate: u32,
}

unsafe extern "C-unwind" fn io_proc(
    _dev: AudioObjectID,
    _now: NonNull<AudioTimeStamp>,
    input: NonNull<AudioBufferList>,
    _input_time: NonNull<AudioTimeStamp>,
    _output: NonNull<AudioBufferList>,
    _output_time: NonNull<AudioTimeStamp>,
    client: *mut c_void,
) -> i32 {
    if client.is_null() {
        return 0;
    }
    // SAFETY: `client` est le `TapState` enregistré, vivant jusqu'à `AudioDeviceDestroyIOProcID`.
    let st = unsafe { &mut *(client as *mut TapState) };
    // SAFETY: liste fournie par Core Audio pour la durée de l'appel.
    let list = unsafe { input.as_ref() };
    let n = list.mNumberBuffers as usize;
    if n == 0 {
        return 0;
    }
    // SAFETY: `mBuffers` est un tableau de longueur variable de `mNumberBuffers` éléments.
    let bufs = unsafe { std::slice::from_raw_parts(list.mBuffers.as_ptr(), n) };
    if n == 1 {
        let b = &bufs[0];
        if b.mData.is_null() {
            return 0;
        }
        // SAFETY: tampon de `mDataByteSize` octets de `f32`.
        let data = unsafe { std::slice::from_raw_parts(b.mData as *const f32, b.mDataByteSize as usize / 4) };
        (st.cb)(data, b.mNumberChannels.max(1) as u16, st.rate);
    } else {
        // Planaire : entrelacé dans le tampon préalloué (au plus sa capacité).
        let frames = (bufs[0].mDataByteSize as usize / 4).min(st.scratch.capacity() / n);
        st.scratch.clear();
        for f in 0..frames {
            for b in bufs {
                let v = if b.mData.is_null() { 0.0 } else { unsafe { *(b.mData as *const f32).add(f) } };
                st.scratch.push(v);
            }
        }
        let rate = st.rate;
        let TapState { cb, scratch, .. } = st;
        cb(scratch, n as u16, rate);
    }
    0
}

/// Prise en cours.
pub struct TapStream {
    tap: AudioObjectID,
    agg: AudioObjectID,
    proc_id: AudioDeviceIOProcID,
    state: *mut TapState,
    rate: u32,
    channels: u16,
    stopped: bool,
}

// SAFETY: les identifiants Core Audio sont utilisables depuis n'importe quel fil ; `state` n'est
// touché que par la procédure d'E/S jusqu'à l'arrêt, puis libéré par `stop`.
unsafe impl Send for TapStream {}

impl TapStream {
    /// Crée la prise, l'appareil agrégé, et démarre.
    pub fn start(cb: DataCallback) -> Result<Self> {
        if !is_available() {
            return Err(AudioError::Unsupported("prise Core Audio : macOS 14.2 ou plus"));
        }
        // SAFETY: suite d'appels Core Audio documentés ; chaque ressource créée est libérée en
        // cas d'échec ou dans `stop`.
        unsafe {
            let pid = NSProcessInfo::processInfo().processIdentifier();
            let own: AudioObjectID = get_prop(kAudioObjectSystemObject as AudioObjectID, kAudioHardwarePropertyTranslatePIDToProcessObject, Some(&pid.to_ne_bytes())).unwrap_or(0);
            let exclude: Retained<NSArray<NSNumber>> = if own != 0 { NSArray::from_retained_slice(&[NSNumber::new_u32(own)]) } else { NSArray::new() };
            let desc = CATapDescription::initStereoGlobalTapButExcludeProcesses(CATapDescription::alloc(), &exclude);
            desc.setPrivate(true);
            desc.setName(&NSString::from_str("Dowze Note — audio de réunion"));
            let mut tap: AudioObjectID = 0;
            check(AudioHardwareCreateProcessTap(Some(&desc), &mut tap), "AudioHardwareCreateProcessTap")?;
            let fmt: AudioStreamBasicDescription = match get_prop(tap, kAudioTapPropertyFormat, None) {
                Ok(f) => f,
                Err(e) => {
                    AudioHardwareDestroyProcessTap(tap);
                    return Err(e);
                }
            };
            if fmt.mFormatFlags & kAudioFormatFlagIsFloat == 0 || fmt.mBitsPerChannel != 32 {
                AudioHardwareDestroyProcessTap(tap);
                return Err(AudioError::UnsupportedFormat(format!("prise Core Audio : format {:?}", fmt.mFormatFlags)));
            }
            let tap_uid = desc.UUID().UUIDString();
            let out_dev: AudioObjectID = get_prop(kAudioObjectSystemObject as AudioObjectID, kAudioHardwarePropertyDefaultSystemOutputDevice, None).unwrap_or(0);
            let out_uid = device_uid(out_dev).ok();
            let agg_uid = NSUUID::new().UUIDString();
            let yes = NSNumber::new_bool(true);
            let no = NSNumber::new_bool(false);
            let name = NSString::from_str("Dowze Note — prise audio");
            let tap_entry = dict(&[(kAudioSubTapUIDKey, &tap_uid), (kAudioSubTapDriftCompensationKey, &yes)]);
            let taps = NSArray::from_retained_slice(&[tap_entry]);
            let mut pairs: Vec<(&CStr, &AnyObject)> = vec![
                (kAudioAggregateDeviceNameKey, &name),
                (kAudioAggregateDeviceUIDKey, &agg_uid),
                (kAudioAggregateDeviceIsPrivateKey, &yes),
                (kAudioAggregateDeviceIsStackedKey, &no),
                (kAudioAggregateDeviceTapAutoStartKey, &yes),
                (kAudioAggregateDeviceTapListKey, &taps),
            ];
            let sub_list;
            if let Some(u) = &out_uid {
                let sub = dict(&[(kAudioSubDeviceUIDKey, &**u)]);
                sub_list = NSArray::from_retained_slice(&[sub]);
                pairs.push((kAudioAggregateDeviceMainSubDeviceKey, &**u));
                pairs.push((kAudioAggregateDeviceSubDeviceListKey, &sub_list));
            }
            let d = dict(&pairs);
            // SAFETY: NSDictionary et CFDictionary sont pontés sans frais.
            let cfd: &CFDictionary = &*(Retained::as_ptr(&d) as *const CFDictionary);
            let mut agg: AudioObjectID = 0;
            if let Err(e) = check(AudioHardwareCreateAggregateDevice(cfd, NonNull::from(&mut agg)), "AudioHardwareCreateAggregateDevice") {
                AudioHardwareDestroyProcessTap(tap);
                return Err(e);
            }
            let rate = fmt.mSampleRate.round() as u32;
            let channels = fmt.mChannelsPerFrame.max(1) as u16;
            let state = Box::into_raw(Box::new(TapState { cb, scratch: Vec::with_capacity(16_384 * channels as usize), rate }));
            let mut proc_id: AudioDeviceIOProcID = None;
            let st = AudioDeviceCreateIOProcID(agg, Some(io_proc), state as *mut c_void, NonNull::from(&mut proc_id));
            if let Err(e) = check(st, "AudioDeviceCreateIOProcID") {
                AudioHardwareDestroyAggregateDevice(agg);
                AudioHardwareDestroyProcessTap(tap);
                drop(Box::from_raw(state));
                return Err(e);
            }
            if let Err(e) = check(AudioDeviceStart(agg, proc_id), "AudioDeviceStart") {
                AudioDeviceDestroyIOProcID(agg, proc_id);
                AudioHardwareDestroyAggregateDevice(agg);
                AudioHardwareDestroyProcessTap(tap);
                drop(Box::from_raw(state));
                return Err(e);
            }
            Ok(TapStream { tap, agg, proc_id, state, rate, channels, stopped: false })
        }
    }
}

impl SystemAudioStream for TapStream {
    fn format(&self) -> (u32, u16) {
        (self.rate, self.channels)
    }

    fn stop(&mut self) {
        if self.stopped {
            return;
        }
        self.stopped = true;
        // SAFETY: ressources créées par `start`, détruites une fois ; la procédure d'E/S est
        // retirée avant de libérer son état.
        unsafe {
            AudioDeviceStop(self.agg, self.proc_id);
            AudioDeviceDestroyIOProcID(self.agg, self.proc_id);
            AudioHardwareDestroyAggregateDevice(self.agg);
            AudioHardwareDestroyProcessTap(self.tap);
            drop(Box::from_raw(self.state));
        }
    }
}

impl Drop for TapStream {
    fn drop(&mut self) {
        self.stop();
    }
}
