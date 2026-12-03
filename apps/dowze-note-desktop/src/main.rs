//! Dowze Note pour ordinateur : coquille Slint (moteur Skia sur wgpu) au-dessus de `nb-app`.
//!
//! Options : `--memory` (stockage en mémoire), `--db <fichier>`, `--demo` (bibliothèque de
//! démonstration), `--shots <dossier>` (captures scriptées, voir `shots.rs`),
//! `--exit-after-first-frame`.

mod input;
mod platform;
mod shots;
mod window;

slint::include_modules!();

use std::path::PathBuf;

#[derive(Clone, Debug, Default)]
pub struct Options {
    pub memory: bool,
    pub db: Option<PathBuf>,
    pub demo: bool,
    pub shots: Option<PathBuf>,
    pub exit_after_first_frame: bool,
}

/// Emplacement de pdfium : variable déjà posée, sinon `Contents/Frameworks` du paquet `.app`,
/// sinon la copie de développement de `nb-pdf` (macOS x64).
fn locate_pdfium() {
    if std::env::var_os("PDFIUM_DYNAMIC_LIB_PATH").is_some() {
        return;
    }
    let exe = std::env::current_exe().ok();
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(dir) = exe.as_ref().and_then(|e| e.parent()) {
        candidates.push(dir.join("../Frameworks"));
        candidates.push(dir.to_path_buf());
        candidates.push(dir.join("lib"));
    }
    candidates.push(PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../engine/crates/nb-pdf/vendor/pdfium/mac-x64/lib")));
    for c in candidates {
        let lib = if cfg!(target_os = "macos") { "libpdfium.dylib" } else if cfg!(windows) { "pdfium.dll" } else { "libpdfium.so" };
        if c.join(lib).exists() {
            std::env::set_var("PDFIUM_DYNAMIC_LIB_PATH", &c);
            return;
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    // 1. Velopack en tout premier : peut appliquer une mise à jour et relancer, ou sortir.
    let _startup = dowze_note_sys::update::run_startup_hooks_with(
        |_v| {
            #[cfg(windows)]
            {
                let id = dowze_note_sys::AppIdentity::dowze_note();
                let _ = dowze_note_sys::windows::register_url_scheme(&id);
                let _ = dowze_note_sys::windows::register_file_types(&id);
            }
        },
        |_v| {
            #[cfg(windows)]
            {
                let _ = dowze_note_sys::windows::unregister(&dowze_note_sys::AppIdentity::dowze_note());
            }
        },
    );
    let mut opts = Options::default();
    // Arguments transmis à `dowze-note-sys` : liens `dowze-note://`, fichiers, `--opened-at-login`.
    let mut rest: Vec<String> = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--memory" => opts.memory = true,
            "--db" => opts.db = args.next().map(Into::into),
            "--demo" => opts.demo = true,
            "--shots" => opts.shots = args.next().map(Into::into),
            "--exit-after-first-frame" => opts.exit_after_first_frame = true,
            other if other.starts_with("--") && other != dowze_note_sys::OPENED_AT_LOGIN_ARG => eprintln!("option inconnue : {other}"),
            other => rest.push(other.to_string()),
        }
    }
    if opts.shots.is_some() {
        opts.memory = true;
        opts.demo = true;
    }
    // Services système (instance unique, icône, notifications, mises à jour) : pas pour les
    // captures scriptées ni les essais sur une autre base.
    let services = opts.shots.is_none() && !opts.memory && opts.db.is_none() && !opts.exit_after_first_frame && std::env::var_os("DOWZE_NOTE_NO_SYSTEM_SERVICES").is_none();
    // 2. Instance unique : un second lancement transmet ses arguments puis sort.
    let identity = window::sys_ui::identity();
    let primary = if services {
        match dowze_note_sys::instance::acquire(&identity, &rest) {
            Ok(dowze_note_sys::instance::Instance::Secondary) => return Ok(()),
            Ok(dowze_note_sys::instance::Instance::Primary(p)) => Some(p),
            Err(e) => {
                eprintln!("instance unique indisponible : {e}");
                None
            }
        }
    } else {
        None
    };
    let first = dowze_note_sys::launch::parse_args(&rest, std::env::current_dir().ok().as_deref(), &identity.url_scheme, dowze_note_sys::launch::LaunchSource::CommandLine);
    locate_pdfium();
    // Dates de la bibliothèque à l'heure locale.
    nb_app::library::set_utc_offset_minutes(platform::local_utc_offset_minutes());
    // 3. Slint (crée la boucle winit et le délégué de NSApp).
    slint::BackendSelector::new()
        .require_wgpu_30(slint::wgpu_30::WGPUConfiguration::default())
        .backend_name("winit".into())
        .renderer_name(std::env::var("DOWZE_NOTE_RENDERER").unwrap_or_else(|_| if opts.shots.is_some() && cfg!(feature = "femtovg") { "femtovg-wgpu".into() } else { "skia-wgpu".into() }))
        .select()?;

    let server = if opts.memory {
        nb_app::store::memory_server()
    } else {
        let path = opts.db.clone().unwrap_or_else(|| dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("Dowze Note").join("dowze-note.sqlite"));
        match nb_app::store::sqlite_server(&path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Base {} inutilisable ({e}) : stockage en mémoire.", path.display());
                nb_app::store::memory_server()
            }
        }
    };
    window::set_server(server);
    // Audio : un service pour l'app (micro synthétique pour les captures scriptées).
    window::init_audio(opts.shots.is_some() || std::env::var_os("DOWZE_NOTE_AUDIO_SYNTHETIC").is_some());
    window::init_recognize(opts.shots.is_some());
    if opts.demo {
        shots::seed_demo(&window::client());
    }
    // 4. Un seul relais pour tout ce qui vient de l'OS ; ouverture par le Finder, notifications,
    //    mises à jour, puis l'icône (boucle lancée).
    let sink = window::sys_ui::install(services);
    let _instance_guard = primary.map(|p| p.listen(sink.clone()));
    // 5. Fenêtre (sauf lancement à l'ouverture de session : l'icône suffit), puis ce que demandait
    //    la ligne de commande (notes, fichiers, liens `dowze-note://`).
    if !first.opened_at_login || !window::sys_ui::tray_wanted() {
        let win = window::open_window(None, &opts)?;
        if let Some(dir) = opts.shots.clone() {
            shots::start(win, dir);
        }
    }
    window::sys_ui::handle_launch(first);
    slint::run_event_loop_until_quit()?;
    window::shutdown();
    Ok(())
}
