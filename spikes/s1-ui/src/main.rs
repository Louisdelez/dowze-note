//! Desktop entry point of spike S1.
//!
//! Flags: `--bench <secs>` `--stress <n strokes>` `--split` `--ui-anim` `--editor`
//! `--exit-after-first-frame`.

fn main() -> Result<(), slint::PlatformError> {
    let mut opts = dowze_note_s1_ui::Options::default();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--bench" => opts.bench_secs = args.next().and_then(|v| v.parse().ok()).or(Some(5.0)),
            "--stress" => opts.stress = args.next().and_then(|v| v.parse().ok()).unwrap_or(2000),
            "--split" => opts.split = true,
            "--ui-anim" => opts.ui_anim = true,
            "--editor" => opts.open_editor = true,
            "--shots" => opts.shots = args.next().map(Into::into),
            "--exit-after-first-frame" => opts.exit_after_first_frame = true,
            other => eprintln!("unknown flag {other}"),
        }
    }
    dowze_note_s1_ui::run(opts)
}
