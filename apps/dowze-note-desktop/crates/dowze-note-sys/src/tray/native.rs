//! macOS et Windows : `tray-icon` + `muda` (0.21).

use std::sync::{Mutex, Once};

use tray_icon::menu::{IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

use super::{MenuEntry, TrayAction, TrayConfig, TrayImage};
use crate::{AppIdentity, Error, EventSink, Result, SysEvent};

/// Destination courante des événements. Les gestionnaires globaux de `muda` / `tray-icon` ne
/// se posent qu'une fois (`OnceCell`) : ils lisent ce verrou, remplacé à chaque `Tray::new`.
static SINK: Mutex<Option<EventSink>> = Mutex::new(None);
static HANDLERS: Once = Once::new();

fn emit(action: TrayAction) {
    let sink = SINK.lock().ok().and_then(|s| s.clone());
    if let Some(sink) = sink {
        sink.emit(SysEvent::Tray(action));
    }
}

fn install_handlers() {
    HANDLERS.call_once(|| {
        MenuEvent::set_event_handler(Some(|e: MenuEvent| {
            match TrayAction::from_menu_id(e.id().as_ref()) {
                Some(action) => emit(action),
                None => log::debug!("dowze-note-sys: élément de menu inconnu {:?}", e.id()),
            }
        }));
        TrayIconEvent::set_event_handler(Some(|e: TrayIconEvent| {
            // Le menu s'ouvre au clic gauche et droit ; seul le double clic (Windows) a un sens
            // propre : ouvrir l'app.
            if let TrayIconEvent::DoubleClick { .. } = e {
                emit(TrayAction::IconActivated);
            }
        }));
    });
}

pub(super) struct Imp {
    pub(super) icon: TrayIcon,
    /// Menu natif courant (gardé pour les tests de bout en bout).
    pub(super) menu: Menu,
}

fn to_icon(img: &TrayImage) -> Result<Icon> {
    Icon::from_rgba(img.rgba.clone(), img.width, img.height).map_err(Error::platform)
}

fn build_native_menu(entries: &[MenuEntry]) -> Result<Menu> {
    let menu = Menu::new();
    let mut counter = 0usize;
    for e in entries {
        let item = native_item(e, &mut counter)?;
        menu.append(item.as_ref()).map_err(Error::platform)?;
    }
    Ok(menu)
}

fn native_item(entry: &MenuEntry, counter: &mut usize) -> Result<Box<dyn IsMenuItem>> {
    Ok(match entry {
        MenuEntry::Separator => Box::new(PredefinedMenuItem::separator()),
        MenuEntry::Item { label, action: Some(action) } => {
            Box::new(MenuItem::with_id(action.menu_id(), label, true, None))
        }
        MenuEntry::Item { label, action: None } => {
            *counter += 1;
            Box::new(MenuItem::with_id(format!("dowzeNote.tray.label.{counter}"), label, false, None))
        }
        MenuEntry::Submenu { label, items } => {
            let sub = Submenu::new(label, true);
            for e in items {
                sub.append(native_item(e, counter)?.as_ref()).map_err(Error::platform)?;
            }
            Box::new(sub)
        }
    })
}

impl Imp {
    pub(super) fn new(
        identity: &AppIdentity,
        config: &TrayConfig,
        sink: EventSink,
        menu: &[MenuEntry],
        title: Option<&str>,
        tooltip: &str,
    ) -> Result<Imp> {
        #[cfg(target_os = "macos")]
        if objc2_foundation::MainThreadMarker::new().is_none() {
            return Err(Error::NotMainThread);
        }
        *SINK.lock().map_err(Error::platform)? = Some(sink);
        install_handlers();
        let native_menu = build_native_menu(menu)?;
        let builder = TrayIconBuilder::new()
            .with_id(identity.app_id.as_str())
            .with_menu(Box::new(native_menu.clone()))
            .with_tooltip(tooltip)
            .with_menu_on_left_click(true)
            .with_menu_on_right_click(true);
        let icon = to_icon(&config.icon)?;
        #[cfg(target_os = "macos")]
        let builder = if config.icon_is_template { builder.with_icon_templated(icon) } else { builder.with_icon(icon) };
        #[cfg(not(target_os = "macos"))]
        let builder = builder.with_icon(icon);
        let mut builder = if cfg!(windows) { builder.with_guid(identity.tray_guid) } else { builder };
        if let Some(title) = title {
            builder = builder.with_title(title);
        }
        let icon = builder.build().map_err(Error::platform)?;
        Ok(Imp { icon, menu: native_menu })
    }

    pub(super) fn set_menu(&mut self, menu: &[MenuEntry]) -> Result<()> {
        self.menu = build_native_menu(menu)?;
        self.icon.set_menu(Some(Box::new(self.menu.clone())));
        Ok(())
    }

    pub(super) fn set_title(&mut self, title: Option<&str>) -> Result<()> {
        self.icon.set_title(title);
        Ok(())
    }

    pub(super) fn set_tooltip(&mut self, tooltip: &str) -> Result<()> {
        self.icon.set_tooltip(Some(tooltip)).map_err(Error::platform)
    }

    pub(super) fn set_icon(&mut self, icon: &TrayImage, is_template: bool) -> Result<()> {
        let icon = Some(to_icon(icon)?);
        #[cfg(target_os = "macos")]
        if is_template {
            return self.icon.set_icon_templated(icon).map_err(Error::platform);
        }
        let _ = is_template;
        self.icon.set_icon(icon).map_err(Error::platform)
    }

    pub(super) fn set_visible(&mut self, visible: bool) -> Result<()> {
        self.icon.set_visible(visible).map_err(Error::platform)
    }
}
