//! `s2-canvas` : application (par défaut), `golden`, `bench`.

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info,wgpu_core=warn,wgpu_hal=warn,naga=warn")).init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |f: &str| args.iter().any(|a| a == f);
    let value = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1)).cloned();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("golden");
    match args.first().map(String::as_str) {
        Some("golden") => match s2_canvas::golden::run(&dir, has("--check")) {
            Ok(0) => {}
            Ok(n) => {
                eprintln!("{n} image(s) différente(s)");
                std::process::exit(1)
            }
            Err(e) => {
                eprintln!("erreur : {e}");
                std::process::exit(2)
            }
        },
        Some("bench") => {
            let a = s2_canvas::bench::BenchArgs {
                strokes: value("--strokes").and_then(|v| v.parse().ok()).unwrap_or(10_000),
                frames: value("--frames").and_then(|v| v.parse().ok()).unwrap_or(240),
                recording: value("--replay"),
            };
            if let Err(e) = s2_canvas::bench::run(a) {
                eprintln!("erreur : {e}");
                std::process::exit(2)
            }
        }
        Some("help") | Some("--help") => {
            println!("usage : s2-canvas [run] [--vsync] [--direct] [--stress] [--replay] [--quit-after s] | golden [--check] | bench [--strokes N] [--frames N] [--replay fichier]");
        }
        _ => s2_canvas::shell::run(s2_canvas::shell::Options { vsync: has("--vsync"), direct: has("--direct"), stress: has("--stress"),
            force_webgl: false,
            auto_replay: has("--replay"),
            quit_after_s: value("--quit-after").and_then(|v| v.parse().ok()).unwrap_or(0.0),
        }),
    }
}
