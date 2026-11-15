//! Linux : `ksni` (StatusNotifierItem / AppIndicator sur D-Bus, sans GTK). Pris en charge
//! nativement par KDE, XFCE, Cinnamon, Budgie, LXQt ; GNOME demande l'extension
//! « AppIndicator and KStatusNotifierItem Support » (installée par défaut sur Ubuntu et
//! Fedora Workstation récents). Sous Flatpak : nom D-Bus désactivé (`disable_dbus_name`) et
//! `--talk-name=org.kde.StatusNotifierWatcher` dans le manifeste.

use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{StandardItem, SubMenu};

use super::{MenuEntry, TrayAction, TrayConfig, TrayImage};
use crate::{AppIdentity, Error, EventSink, Result, SysEvent};

struct KsniTray {
    id: String,
    name: String,
    title: String,
    tooltip: String,
    icon: TrayImage,
    menu: Vec<MenuEntry>,
    sink: EventSink,
}

fn to_ksni(entry: &MenuEntry) -> ksni::MenuItem<KsniTray> {
    match entry {
        MenuEntry::Separator => ksni::MenuItem::Separator,
        MenuEntry::Item { label, action } => {
            let action = action.clone();
            StandardItem {
                // `_` introduit un raccourci clavier dans la spec DBusMenu : le doubler.
                label: label.replace('_', "__"),
                enabled: action.is_some(),
                activate: Box::new(move |t: &mut KsniTray| {
                    if let Some(a) = &action {
                        t.sink.emit(SysEvent::Tray(a.clone()));
                    }
                }),
                ..Default::default()
            }
            .into()
        }
        MenuEntry::Submenu { label, items } => SubMenu {
            label: label.replace('_', "__"),
            submenu: items.iter().map(to_ksni).collect(),
            ..Default::default()
        }
        .into(),
    }
}

impl ksni::Tray for KsniTray {
    fn id(&self) -> String {
        self.id.clone()
    }
    fn title(&self) -> String {
        if self.title.is_empty() {
            self.name.clone()
        } else {
            self.title.clone()
        }
    }
    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![ksni::Icon { width: self.icon.width as i32, height: self.icon.height as i32, data: self.icon.to_argb_be() }]
    }
    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip { title: self.tooltip.clone(), ..Default::default() }
    }
    fn activate(&mut self, _x: i32, _y: i32) {
        self.sink.emit(SysEvent::Tray(TrayAction::IconActivated));
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        self.menu.iter().map(to_ksni).collect()
    }
}

pub(super) struct Imp {
    handle: Option<Handle<KsniTray>>,
    snapshot: Option<KsniTray>,
}

fn spawn(tray: KsniTray) -> Result<Handle<KsniTray>> {
    let sandboxed = std::env::var_os("FLATPAK_ID").is_some();
    tray.disable_dbus_name(sandboxed).spawn().map_err(Error::platform)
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
        let tray = KsniTray {
            id: identity.app_id.clone(),
            name: identity.name.clone(),
            title: title.unwrap_or_default().to_string(),
            tooltip: tooltip.to_string(),
            icon: config.icon.clone(),
            menu: menu.to_vec(),
            sink,
        };
        Ok(Imp { handle: Some(spawn(tray)?), snapshot: None })
    }

    fn with(&mut self, f: impl FnOnce(&mut KsniTray)) -> Result<()> {
        match (&self.handle, &mut self.snapshot) {
            (Some(h), _) => {
                h.update(f).ok_or_else(|| Error::platform("service de l'icône arrêté"))?;
            }
            (None, Some(t)) => f(t),
            (None, None) => {}
        }
        Ok(())
    }

    pub(super) fn set_menu(&mut self, menu: &[MenuEntry]) -> Result<()> {
        let menu = menu.to_vec();
        self.with(|t| t.menu = menu)
    }

    pub(super) fn set_title(&mut self, title: Option<&str>) -> Result<()> {
        let title = title.unwrap_or_default().to_string();
        self.with(|t| t.title = title)
    }

    pub(super) fn set_tooltip(&mut self, tooltip: &str) -> Result<()> {
        let tooltip = tooltip.to_string();
        self.with(|t| t.tooltip = tooltip)
    }

    pub(super) fn set_icon(&mut self, icon: &TrayImage, _is_template: bool) -> Result<()> {
        let icon = icon.clone();
        self.with(|t| t.icon = icon)
    }

    /// Masquer = arrêter le service D-Bus (l'hôte retire l'élément) en gardant l'état ;
    /// afficher = le relancer.
    pub(super) fn set_visible(&mut self, visible: bool) -> Result<()> {
        match (visible, self.handle.take()) {
            (false, Some(h)) => {
                let snapshot = h.update(|t| KsniTray {
                    id: t.id.clone(),
                    name: t.name.clone(),
                    title: t.title.clone(),
                    tooltip: t.tooltip.clone(),
                    icon: t.icon.clone(),
                    menu: t.menu.clone(),
                    sink: t.sink.clone(),
                });
                h.shutdown().wait();
                self.snapshot = snapshot;
            }
            (true, None) => {
                if let Some(t) = self.snapshot.take() {
                    self.handle = Some(spawn(t)?);
                }
            }
            (_, h) => self.handle = h,
        }
        Ok(())
    }
}

impl Drop for Imp {
    fn drop(&mut self) {
        if let Some(h) = self.handle.take() {
            h.shutdown().wait();
        }
    }
}
