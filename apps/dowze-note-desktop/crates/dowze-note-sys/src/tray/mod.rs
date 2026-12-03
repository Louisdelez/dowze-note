//! Icône de barre des menus (macOS) / zone de notification (Windows, Linux).
//!
//! * macOS, Windows : `tray-icon` 0.26 + `muda` 0.21. À créer **sur le fil principal, une
//!   fois la boucle d'événements lancée** (macOS : NSApp doit tourner ; Windows : la file de
//!   messages Win32 du fil principal, celle de winit, sert l'icône). Avec Slint : depuis
//!   `slint::invoke_from_event_loop` ou un `slint::Timer` posé avant `run()`.
//! * Linux : `ksni` (StatusNotifierItem sur D-Bus, sans GTK) ; un fil D-Bus propre à `ksni`,
//!   aucune contrainte de fil.
//!
//! Les clics remontent en [`SysEvent::Tray`](crate::SysEvent::Tray) depuis le fil de la
//! plateforme : l'[`EventSink`] doit relayer vers la boucle de l'app.
//!
//! **Cohabitation avec la barre de menus de Slint** : Slint 1.18 (`MenuBar`) utilise `muda`
//! 0.19 et pose le gestionnaire global `MenuEvent::set_event_handler` (un `OnceCell`) de
//! *cette* version. `dowze-note-sys` utilise `muda` 0.21 : crate distincte, statiques distinctes,
//! classes Objective-C aux noms générés (`…MudaMenuDelegate0.21.2`), donc pas de conflit. Si
//! un jour les deux versions de `muda` coïncident, le premier qui pose le gestionnaire reçoit
//! **tous** les événements : il faudra alors faire passer ceux de Slint par ici (les ids
//! inconnus sont ignorés) ou l'inverse. Voir le README.

pub mod model;

pub use model::{build_menu, tooltip, tray_title, Meeting, MenuEntry, TrayAction, TrayLabels, TrayState};

use std::marker::PhantomData;

use crate::{AppIdentity, Error, EventSink, Result};

#[cfg(all(unix, not(target_os = "macos")))]
mod linux;
#[cfg(all(unix, not(target_os = "macos")))]
use linux as platform;

#[cfg(any(target_os = "macos", windows))]
mod native;
#[cfg(any(target_os = "macos", windows))]
use native as platform;

/// Image RGBA 8 bits non prémultipliée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrayImage {
    /// Pixels, `width * height * 4` octets.
    pub rgba: Vec<u8>,
    /// Largeur en pixels.
    pub width: u32,
    /// Hauteur en pixels.
    pub height: u32,
}

impl TrayImage {
    /// Image depuis des pixels RGBA.
    pub fn from_rgba(rgba: Vec<u8>, width: u32, height: u32) -> Result<Self> {
        if rgba.len() != (width as usize) * (height as usize) * 4 {
            return Err(Error::platform("taille RGBA incohérente"));
        }
        Ok(TrayImage { rgba, width, height })
    }

    /// Image depuis un PNG (8 bits, RGB(A), niveaux de gris ou palette).
    pub fn from_png(bytes: &[u8]) -> Result<Self> {
        let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
        let mut reader = decoder.read_info().map_err(Error::platform)?;
        let mut buf = vec![0; reader.output_buffer_size().ok_or_else(|| Error::platform("PNG trop grand"))?];
        let info = reader.next_frame(&mut buf).map_err(Error::platform)?;
        buf.truncate(info.buffer_size());
        let rgba = match info.color_type {
            png::ColorType::Rgba => buf,
            png::ColorType::GrayscaleAlpha => buf.as_chunks::<2>().0.iter().flat_map(|&[l, a]| [l, l, l, a]).collect(),
            other => return Err(Error::platform(format!("PNG : couleurs {other:?} non gérées"))),
        };
        TrayImage::from_rgba(rgba, info.width, info.height)
    }

    /// Pixels ARGB32 en ordre réseau (format StatusNotifierItem).
    #[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
    pub(crate) fn to_argb_be(&self) -> Vec<u8> {
        self.rgba.as_chunks::<4>().0.iter().flat_map(|&[r, g, b, a]| [a, r, g, b]).collect()
    }
}

/// Configuration de l'icône.
#[derive(Clone, Debug)]
pub struct TrayConfig {
    /// Image de l'icône. macOS : 18×18 pt (36 px pour Retina), monochrome avec
    /// `icon_is_template` ; Windows : 16/32 px en couleurs ; Linux : 22–48 px.
    pub icon: TrayImage,
    /// macOS : image « modèle » (noire + alpha, recolorée par le système en clair/sombre).
    pub icon_is_template: bool,
    /// Libellés.
    pub labels: TrayLabels,
}

/// Icône active. Non `Send` : à garder sur le fil qui l'a créée (fil principal).
/// La détruire retire l'icône.
pub struct Tray {
    imp: platform::Imp,
    labels: TrayLabels,
    menu: Vec<MenuEntry>,
    title: Option<String>,
    tooltip: String,
    _not_send: PhantomData<*const ()>,
}

impl Tray {
    /// Crée l'icône avec un état initial vide (pas de réunion, pas d'enregistrement).
    pub fn new(identity: &AppIdentity, config: TrayConfig, sink: EventSink) -> Result<Tray> {
        let state = TrayState::default();
        let now = now_unix();
        let menu = build_menu(&state, &config.labels, now);
        let title = tray_title(&state, &config.labels, now);
        let tooltip = tooltip(&state, &config.labels, now);
        let imp = platform::Imp::new(identity, &config, sink, &menu, title.as_deref(), &tooltip)?;
        Ok(Tray { imp, labels: config.labels, menu, title, tooltip, _not_send: PhantomData })
    }

    /// Applique un nouvel état (à rappeler toutes les 30 s pour les comptes à rebours). Ne
    /// reconstruit le menu natif que s'il a changé, pour ne pas fermer un menu ouvert.
    pub fn update(&mut self, state: &TrayState) -> Result<()> {
        self.update_at(state, now_unix())
    }

    /// [`Tray::update`] à une heure donnée (secondes Unix).
    pub fn update_at(&mut self, state: &TrayState, now_unix: i64) -> Result<()> {
        let menu = build_menu(state, &self.labels, now_unix);
        if menu != self.menu {
            self.imp.set_menu(&menu)?;
            self.menu = menu;
        }
        let title = tray_title(state, &self.labels, now_unix);
        if title != self.title {
            self.imp.set_title(title.as_deref())?;
            self.title = title;
        }
        let tip = tooltip(state, &self.labels, now_unix);
        if tip != self.tooltip {
            self.imp.set_tooltip(&tip)?;
            self.tooltip = tip;
        }
        Ok(())
    }

    /// Change l'image (par exemple pendant un enregistrement).
    pub fn set_icon(&mut self, icon: TrayImage, is_template: bool) -> Result<()> {
        self.imp.set_icon(&icon, is_template)
    }

    /// Affiche ou masque l'icône sans la détruire.
    pub fn set_visible(&mut self, visible: bool) -> Result<()> {
        self.imp.set_visible(visible)
    }

    /// Menu actuellement affiché.
    pub fn menu(&self) -> &[MenuEntry] {
        &self.menu
    }

    /// Titre actuellement affiché à côté de l'icône (macOS).
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    /// Accès à l'objet natif (diagnostic).
    #[cfg(any(target_os = "macos", windows))]
    pub fn native(&self) -> &tray_icon::TrayIcon {
        &self.imp.icon
    }

    /// Menu `muda` courant (tests de bout en bout : déclencher un élément sans souris).
    #[cfg(any(target_os = "macos", windows))]
    #[doc(hidden)]
    pub fn native_menu(&self) -> &tray_icon::menu::Menu {
        &self.imp.menu
    }
}

fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_decode_and_argb() {
        // PNG 1×1 RGBA (rouge semi-transparent) encodé par la crate png.
        let mut bytes = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut bytes, 1, 1);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header().unwrap().write_image_data(&[255, 0, 0, 128]).unwrap();
        }
        let img = TrayImage::from_png(&bytes).unwrap();
        assert_eq!((img.width, img.height, img.rgba.as_slice()), (1, 1, &[255, 0, 0, 128][..]));
        assert_eq!(img.to_argb_be(), vec![128, 255, 0, 0]);
        assert!(TrayImage::from_rgba(vec![0; 3], 1, 1).is_err());
    }
}
