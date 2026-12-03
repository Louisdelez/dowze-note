//! Windows : toasts WinRT (`tauri-winrt-notification`).
//!
//! L'AUMID est celui que `VelopackApp::run` a posé sur le processus (le même que celui du
//! raccourci du menu Démarrer créé par l'installeur : `velopack.<packId>` sauf réglage) ;
//! hors installation, celui de PowerShell (toasts visibles mais attribués à PowerShell).

use tauri_winrt_notification::{Toast, ToastDismissalReason};

use super::{response, Notification, NotificationAction, NotifierLabels, NotifyBackend};
use crate::{AppIdentity, Error, EventSink, Result};

pub(super) struct Imp {
    aumid: String,
    labels: NotifierLabels,
    sink: EventSink,
}

fn process_aumid() -> Option<String> {
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::GetCurrentProcessExplicitAppUserModelID;
    let mut p: windows_sys::core::PWSTR = std::ptr::null_mut();
    // SAFETY: pointeur de sortie valide ; la chaîne est libérée par CoTaskMemFree.
    let hr = unsafe { GetCurrentProcessExplicitAppUserModelID(&mut p) };
    if hr < 0 || p.is_null() {
        return None;
    }
    // SAFETY: chaîne UTF-16 terminée par 0 allouée par le système.
    let s = unsafe {
        let len = (0..).take_while(|&i| *p.add(i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    };
    // SAFETY: allouée par CoTaskMemAlloc.
    unsafe { CoTaskMemFree(p as *const _) };
    Some(s).filter(|s| !s.is_empty())
}

impl Imp {
    pub(super) fn new(_identity: &AppIdentity, labels: NotifierLabels, sink: EventSink) -> Result<Imp> {
        let aumid = process_aumid().unwrap_or_else(|| Toast::POWERSHELL_APP_ID.to_string());
        Ok(Imp { aumid, labels, sink })
    }

    pub(super) fn backend(&self) -> NotifyBackend {
        NotifyBackend::WinToast
    }

    pub(super) fn request_authorization(&self, on_result: Box<dyn Fn(bool) + Send + Sync>) {
        on_result(true)
    }

    pub(super) fn show(&self, key: &str, n: &Notification) -> Result<()> {
        let mut toast = Toast::new(&self.aumid).title(&n.title).text1(&n.body);
        for a in n.kind.buttons() {
            // L'argument du bouton porte l'action et la clé : `record|dowze-note|meeting|…`.
            toast = toast.add_button(self.labels.label(*a), &format!("{}|{key}", a.id()));
        }
        let (sink, key_owned) = (self.sink.clone(), key.to_string());
        let toast = toast.on_activated(move |arg: Option<String>| {
            let (action, k) = match arg.as_deref().and_then(|s| s.split_once('|')) {
                Some((a, k)) => (NotificationAction::from_id(a).unwrap_or(NotificationAction::Default), k.to_string()),
                None => (NotificationAction::Default, key_owned.clone()),
            };
            if let Some(e) = response(&k, action) {
                sink.emit(e);
            }
            Ok(())
        });
        let (sink, key_owned) = (self.sink.clone(), key.to_string());
        let toast = toast.on_dismissed(move |reason| {
            if matches!(reason, Some(ToastDismissalReason::UserCanceled)) {
                if let Some(e) = response(&key_owned, NotificationAction::Dismissed) {
                    sink.emit(e);
                }
            }
            Ok(())
        });
        toast.show().map_err(Error::platform)
    }
}
