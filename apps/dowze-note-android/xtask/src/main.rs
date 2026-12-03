//! `cargo xtask <commande>` : construction de Dowze Note Android sans Gradle ni source Java.
//!
//! ```text
//! cargo xtask dex                       classes.dex généré en Rust (dexgen) → target/android/
//! cargo xtask apk [--release] [--abi arm64-v8a,x86_64] [--debug-key]
//! cargo xtask aab [--release]           Android App Bundle (format protobuf d'aapt2)
//! cargo xtask install [apk]             adb install -r
//! cargo xtask run                       lance l'activité
//! cargo xtask shot <nom>                capture de l'émulateur → captures/<nom>.png
//! ```
//!
//! Outils : SDK (`ANDROID_HOME`, défaut `~/Library/Android/sdk`), NDK (`ANDROID_NDK_ROOT`, défaut
//! le plus récent du SDK), build-tools (aapt2, zipalign, apksigner), plate-forme android-35,
//! JDK 17 (`JAVA_HOME`) — exigé par le backend Android de Slint, qui compile son propre fichier
//! Java, et par apksigner. Signature : clé de débogage du SDK par défaut ; en production
//! `DOWZE_NOTE_ANDROID_KEYSTORE`, `DOWZE_NOTE_ANDROID_KEY_ALIAS` et le mot de passe dans
//! `DOWZE_NOTE_ANDROID_KEYSTORE_PASS` (lu par apksigner depuis l'environnement, jamais en clair).

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use dexgen::{acc, ClassDef, Code, FieldRef, Insn, MethodDef, MethodRef};
use dowze_note_android_core::jclasses::{self, Body, Ctor, CLASSES};
use dowze_note_android_core::manifest::{manifest, ManifestOptions};

type R<T> = Result<T, String>;

const MIN_SDK: u32 = 26;
const TARGET_SDK: u32 = 35;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn out_dir() -> PathBuf {
    root().join("target/android")
}

fn newest_dir(p: &Path) -> Option<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(p).ok()?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect();
    v.sort();
    v.pop()
}

struct Tools {
    sdk: PathBuf,
    ndk: PathBuf,
    build_tools: PathBuf,
    android_jar: PathBuf,
    java_home: PathBuf,
}

impl Tools {
    fn find() -> R<Self> {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        let sdk = std::env::var_os("ANDROID_HOME").or_else(|| std::env::var_os("ANDROID_SDK_ROOT")).map(PathBuf::from).unwrap_or(home.join("Library/Android/sdk"));
        if !sdk.exists() {
            return Err(format!("SDK Android introuvable ({})", sdk.display()));
        }
        let ndk = match std::env::var_os("ANDROID_NDK_ROOT").map(PathBuf::from) {
            Some(n) => n,
            None => newest_dir(&sdk.join("ndk")).ok_or("NDK introuvable (sdkmanager \"ndk;27.2.12479018\")")?,
        };
        let build_tools = newest_dir(&sdk.join("build-tools")).ok_or("build-tools introuvables")?;
        let android_jar = sdk.join(format!("platforms/android-{TARGET_SDK}/android.jar"));
        if !android_jar.exists() {
            return Err(format!("{} manquant (sdkmanager \"platforms;android-{TARGET_SDK}\")", android_jar.display()));
        }
        let java_home = std::env::var_os("JAVA_HOME").map(PathBuf::from).filter(|p| p.join("bin/javac").exists()).or_else(|| {
            ["/usr/local/opt/openjdk@17", "/opt/homebrew/opt/openjdk@17"].iter().map(PathBuf::from).find(|p| p.join("bin/javac").exists())
        });
        let java_home = java_home.ok_or("JDK 17 introuvable (JAVA_HOME)")?;
        Ok(Self { sdk, ndk, build_tools, android_jar, java_home })
    }

    fn bt(&self, tool: &str) -> PathBuf {
        self.build_tools.join(tool)
    }

    fn llvm_bin(&self) -> PathBuf {
        let host = if cfg!(target_os = "macos") { "darwin-x86_64" } else if cfg!(windows) { "windows-x86_64" } else { "linux-x86_64" };
        self.ndk.join("toolchains/llvm/prebuilt").join(host).join("bin")
    }

    fn adb(&self) -> PathBuf {
        self.sdk.join("platform-tools/adb")
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Abi {
    Arm64,
    X86_64,
}

impl Abi {
    fn parse(s: &str) -> R<Self> {
        match s {
            "arm64-v8a" | "arm64" | "aarch64" => Ok(Abi::Arm64),
            "x86_64" | "x64" => Ok(Abi::X86_64),
            _ => Err(format!("ABI inconnue : {s}")),
        }
    }
    fn name(self) -> &'static str {
        match self {
            Abi::Arm64 => "arm64-v8a",
            Abi::X86_64 => "x86_64",
        }
    }
    fn triple(self) -> &'static str {
        match self {
            Abi::Arm64 => "aarch64-linux-android",
            Abi::X86_64 => "x86_64-linux-android",
        }
    }
    fn pdfium_dir(self) -> &'static str {
        match self {
            Abi::Arm64 => "android-arm64",
            Abi::X86_64 => "android-x64",
        }
    }
}

fn run(cmd: &mut Command) -> R<()> {
    eprintln!("$ {:?}", cmd);
    let st = cmd.status().map_err(|e| format!("{:?} : {e}", cmd.get_program()))?;
    if st.success() {
        Ok(())
    } else {
        Err(format!("échec ({st}) : {:?}", cmd.get_program()))
    }
}

// ------------------------------------------------------------------------------- dex

/// The APK's classes, from the shared table (`dowze_note_android_core::jclasses`).
fn class_defs() -> Vec<ClassDef> {
    CLASSES
        .iter()
        .map(|c| {
            let desc = c.descriptor();
            let sup = format!("L{};", c.superclass);
            let mut d = ClassDef::new(&desc, &sup).load_library(jclasses::LIB_NAME);
            for i in c.interfaces {
                d = d.interface(&format!("L{i};"));
            }
            d = match c.ctor {
                Ctor::Default => d.default_constructor(),
                Ctor::StoreLong(field) => d.field(field, "J").method(MethodDef {
                    name: "<init>".into(),
                    ret: "V".into(),
                    params: vec!["J".into()],
                    flags: acc::PUBLIC | acc::CONSTRUCTOR,
                    code: Some(Code {
                        registers: 3,
                        ins: 3,
                        outs: 1,
                        insns: vec![Insn::InvokeDirect(MethodRef::new(&sup, "<init>", "V", &[]), vec![0]), Insn::IputWide(1, 0, FieldRef::new(&desc, field, "J")), Insn::ReturnVoid],
                    }),
                }),
            };
            for m in c.methods {
                d = d.method(match m.body {
                    Body::Native => MethodDef::native(m.name, m.ret, m.params),
                    Body::ReturnTrue => MethodDef {
                        name: m.name.into(),
                        ret: m.ret.into(),
                        params: m.params.iter().map(|s| s.to_string()).collect(),
                        flags: acc::PUBLIC,
                        code: Some(Code { registers: 2, ins: 1, outs: 0, insns: vec![Insn::Const4(0, 1), Insn::Return(0)] }),
                    },
                });
            }
            d
        })
        .collect()
}

fn write_dex() -> R<PathBuf> {
    let bytes = dexgen::write_dex(&class_defs()).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(out_dir()).map_err(|e| e.to_string())?;
    let p = out_dir().join("classes.dex");
    std::fs::write(&p, bytes).map_err(|e| e.to_string())?;
    eprintln!("→ {} ({} octets)", p.display(), std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0));
    Ok(p)
}

// ------------------------------------------------------------------------------- icon

/// Launcher icon (192 px): drawn in Rust, written as a PNG with stored zlib blocks.
fn icon_png(size: u32) -> Vec<u8> {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let s = size as f32;
    for y in 0..size {
        for x in 0..size {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            // Rounded square background (Dowze Note blue-black ink), white "page", ink stroke.
            let r = s * 0.22;
            let inside = |fx: f32, fy: f32, x0: f32, y0: f32, x1: f32, y1: f32, r: f32| {
                let cx = fx.clamp(x0 + r, x1 - r);
                let cy = fy.clamp(y0 + r, y1 - r);
                (fx - cx).powi(2) + (fy - cy).powi(2) <= r * r
            };
            let mut c = [0u8, 0, 0, 0];
            if inside(fx, fy, 0.0, 0.0, s, s, r) {
                c = [0x23, 0x2f, 0x5c, 255];
            }
            if inside(fx, fy, s * 0.22, s * 0.16, s * 0.78, s * 0.84, s * 0.05) {
                c = [0xfa, 0xf8, 0xf2, 255];
                // Wavy stroke across the page.
                let t = (fx - s * 0.3) / (s * 0.4);
                if (0.0..=1.0).contains(&t) {
                    let wy = s * 0.5 + (t * std::f32::consts::TAU * 1.2).sin() * s * 0.08;
                    let w = s * (0.018 + 0.02 * (t * std::f32::consts::PI).sin());
                    if (fy - wy).abs() <= w {
                        c = [0x23, 0x2f, 0x5c, 255];
                    }
                }
            }
            let i = ((y * size + x) * 4) as usize;
            rgba[i..i + 4].copy_from_slice(&c);
        }
    }
    png_rgba(size, size, &rgba)
}

fn png_rgba(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    fn crc32(data: &[u8]) -> u32 {
        let mut c = 0xffff_ffffu32;
        for &b in data {
            c ^= b as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
            }
        }
        !c
    }
    fn chunk(out: &mut Vec<u8>, ty: &[u8], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut c = ty.to_vec();
        c.extend_from_slice(data);
        out.extend_from_slice(&c);
        out.extend_from_slice(&crc32(&c).to_be_bytes());
    }
    let mut raw = Vec::with_capacity((w * h * 4 + h) as usize);
    for y in 0..h as usize {
        raw.push(0);
        raw.extend_from_slice(&rgba[y * w as usize * 4..(y + 1) * w as usize * 4]);
    }
    let mut z = vec![0x78, 0x01];
    for (i, block) in raw.chunks(65535).enumerate() {
        let last = (i + 1) * 65535 >= raw.len();
        z.push(last as u8);
        z.extend_from_slice(&(block.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(block.len() as u16)).to_le_bytes());
        z.extend_from_slice(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

/// Compiles the resources (icon) with aapt2 → list of .flat files.
fn compile_resources(t: &Tools) -> R<Vec<PathBuf>> {
    let res = out_dir().join("res/mipmap-xxxhdpi");
    std::fs::create_dir_all(&res).map_err(|e| e.to_string())?;
    std::fs::write(res.join("ic_launcher.png"), icon_png(192)).map_err(|e| e.to_string())?;
    let flat = out_dir().join("res-flat");
    std::fs::create_dir_all(&flat).map_err(|e| e.to_string())?;
    run(Command::new(t.bt("aapt2")).arg("compile").arg("-o").arg(&flat).arg(res.join("ic_launcher.png")))?;
    Ok(std::fs::read_dir(&flat).map_err(|e| e.to_string())?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "flat")).collect())
}

// ------------------------------------------------------------------------------- build

fn cargo_build(t: &Tools, abi: Abi, release: bool, features: &[String]) -> R<PathBuf> {
    let triple = abi.triple();
    let bin = t.llvm_bin();
    let clang = bin.join(format!("{triple}{MIN_SDK}-clang"));
    let clangxx = bin.join(format!("{triple}{MIN_SDK}-clang++"));
    let up = triple.to_uppercase().replace('-', "_");
    let low = triple.replace('-', "_");
    // libgcc → libunwind (the NDK no longer ships libgcc; some build scripts still ask for it).
    let link_dir = out_dir().join("link");
    std::fs::create_dir_all(&link_dir).map_err(|e| e.to_string())?;
    std::fs::write(link_dir.join("libgcc.a"), "INPUT(-lunwind)").map_err(|e| e.to_string())?;
    let mut cmd = Command::new(std::env::var("CARGO").unwrap_or("cargo".into()));
    cmd.current_dir(root()).args(["build", "-p", "dowze-note-android", "--lib", "--target", triple]);
    if release {
        cmd.arg("--release");
    }
    if !features.is_empty() {
        cmd.arg("--features").arg(features.join(","));
    }
    cmd.env(format!("CARGO_TARGET_{up}_LINKER"), &clang)
        .env(format!("CARGO_TARGET_{up}_RUSTFLAGS"), format!("-Lnative={} -Clink-arg=-Wl,-z,max-page-size=16384", link_dir.display()))
        .env(format!("CC_{low}"), &clang)
        .env(format!("CXX_{low}"), &clangxx)
        .env(format!("AR_{low}"), bin.join("llvm-ar"))
        .env(format!("RANLIB_{low}"), bin.join("llvm-ranlib"))
        .env("ANDROID_HOME", &t.sdk)
        .env("ANDROID_SDK_ROOT", &t.sdk)
        .env("ANDROID_NDK", &t.ndk)
        .env("ANDROID_NDK_ROOT", &t.ndk)
        .env("ANDROID_NDK_HOME", &t.ndk)
        .env("ANDROID_JAR", &t.android_jar)
        // bindgen (whisper-rs-sys) : en-têtes de la cible, pas ceux de l'hôte.
        .env(format!("BINDGEN_EXTRA_CLANG_ARGS_{low}"), format!("--sysroot={} --target={triple}{MIN_SDK}", bin.parent().unwrap().join("sysroot").display()))
        .env("JAVA_HOME", &t.java_home)
        .env("SLINT_EMIT_DEBUG_INFO", "1");
    run(&mut cmd)?;
    let so = root().join("target").join(triple).join(if release { "release" } else { "debug" }).join("libdowze_note_android.so");
    if !so.exists() {
        return Err(format!("{} absent", so.display()));
    }
    Ok(so)
}

/// Native libraries of an ABI: ours (stripped in release), pdfium, and libc++_shared if a
/// dependency needs it.
fn native_libs(t: &Tools, abi: Abi, so: &Path, release: bool) -> R<Vec<(String, PathBuf)>> {
    let mut libs = Vec::new();
    let staged = out_dir().join("lib").join(abi.name());
    std::fs::create_dir_all(&staged).map_err(|e| e.to_string())?;
    let ours = staged.join("libdowze_note_android.so");
    // DWARF removed in every build (symbols kept: readable native backtraces); the unstripped
    // library stays in target/<triple>/ for ndk-stack / addr2line.
    let _ = release;
    run(Command::new(t.llvm_bin().join("llvm-strip")).arg("--strip-debug").arg("-o").arg(&ours).arg(so))?;
    libs.push(("libdowze_note_android.so".to_string(), ours.clone()));
    let pdfium = root().join("../../engine/crates/nb-pdf/vendor/pdfium").join(abi.pdfium_dir()).join("lib/libpdfium.so");
    if pdfium.exists() {
        libs.push(("libpdfium.so".into(), pdfium));
    } else {
        eprintln!("! pdfium absent pour {} (engine/crates/nb-pdf/scripts/fetch-pdfium.sh {}) : repli hayro", abi.name(), abi.pdfium_dir());
    }
    let needed = Command::new(t.llvm_bin().join("llvm-readelf")).arg("-d").arg(&ours).output().map_err(|e| e.to_string())?;
    if String::from_utf8_lossy(&needed.stdout).contains("libc++_shared.so") {
        let host = t.llvm_bin().parent().unwrap().to_path_buf();
        let p = host.join("sysroot/usr/lib").join(abi.triple()).join("libc++_shared.so");
        libs.push(("libc++_shared.so".into(), p));
    }
    Ok(libs)
}

fn zip_copy(src: &Path, out: &mut zip::ZipWriter<std::fs::File>, prefix_map: &dyn Fn(&str) -> Option<String>) -> R<()> {
    let f = std::fs::File::open(src).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        let Some(name) = prefix_map(e.name()) else { continue };
        let mut buf = Vec::new();
        e.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        // resources.arsc must stay uncompressed (and 4-byte aligned by zipalign) from API 30.
        let method = if name.ends_with("resources.arsc") || name.ends_with(".png") { zip::CompressionMethod::Stored } else { zip::CompressionMethod::Deflated };
        out.start_file(name, zip::write::SimpleFileOptions::default().compression_method(method)).map_err(|e| e.to_string())?;
        out.write_all(&buf).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn zip_add(out: &mut zip::ZipWriter<std::fs::File>, name: &str, path: &Path) -> R<()> {
    let bytes = std::fs::read(path).map_err(|e| format!("{} : {e}", path.display()))?;
    out.start_file(name, zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated)).map_err(|e| e.to_string())?;
    out.write_all(&bytes).map_err(|e| e.to_string())
}

struct Opts {
    release: bool,
    abis: Vec<Abi>,
    features: Vec<String>,
    debug_key: bool,
}

fn parse_opts(args: &[String]) -> R<Opts> {
    let mut o = Opts { release: false, abis: vec![Abi::Arm64, Abi::X86_64], features: Vec::new(), debug_key: false };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--release" => o.release = true,
            "--debug-key" => o.debug_key = true,
            "--abi" => o.abis = it.next().ok_or("--abi <liste>")?.split(',').map(Abi::parse).collect::<R<_>>()?,
            "--features" => o.features = it.next().ok_or("--features <liste>")?.split(',').map(String::from).collect(),
            other => return Err(format!("option inconnue : {other}")),
        }
    }
    Ok(o)
}

fn manifest_file(release: bool) -> R<PathBuf> {
    let m = manifest(&ManifestOptions { debuggable: !release, icon: Some("@mipmap/ic_launcher".into()), min_sdk: MIN_SDK, target_sdk: TARGET_SDK, ..Default::default() });
    let p = out_dir().join("AndroidManifest.xml");
    std::fs::create_dir_all(out_dir()).map_err(|e| e.to_string())?;
    std::fs::write(&p, m).map_err(|e| e.to_string())?;
    Ok(p)
}

fn sign(t: &Tools, input: &Path, output: &Path, release: bool, debug_key: bool, jar: bool) -> R<()> {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let prod = std::env::var_os("DOWZE_NOTE_ANDROID_KEYSTORE").filter(|_| release && !debug_key);
    let (ks, alias, pass_env) = match &prod {
        Some(ks) => (PathBuf::from(ks), std::env::var("DOWZE_NOTE_ANDROID_KEY_ALIAS").unwrap_or("dowze-note".into()), Some("DOWZE_NOTE_ANDROID_KEYSTORE_PASS")),
        None => (home.join(".android/debug.keystore"), "androiddebugkey".to_string(), None),
    };
    if !ks.exists() {
        return Err(format!("magasin de clés absent : {}", ks.display()));
    }
    if prod.is_none() && release {
        eprintln!("! version signée avec la clé de DÉBOGAGE (DOWZE_NOTE_ANDROID_KEYSTORE non défini)");
    }
    if jar {
        // AAB: JAR signature (jarsigner, JDK).
        let mut c = Command::new(t.java_home.join("bin/jarsigner"));
        c.arg("-keystore").arg(&ks).arg("-signedjar").arg(output);
        match pass_env {
            Some(v) => c.arg("-storepass:env").arg(v),
            None => c.arg("-storepass").arg("android"), // public, well-known debug keystore password
        };
        c.arg(input).arg(&alias);
        return run(&mut c);
    }
    let mut c = Command::new(t.bt("apksigner"));
    c.env("JAVA_HOME", &t.java_home).env("PATH", format!("{}:{}", t.java_home.join("bin").display(), std::env::var("PATH").unwrap_or_default()));
    c.arg("sign").arg("--ks").arg(&ks).arg("--ks-key-alias").arg(&alias);
    match pass_env {
        Some(v) => c.arg("--ks-pass").arg(format!("env:{v}")),
        None => c.arg("--ks-pass").arg("pass:android"), // public, well-known debug keystore password
    };
    c.arg("--out").arg(output).arg(input);
    run(&mut c)
}

fn build_apk(o: &Opts) -> R<PathBuf> {
    let t = Tools::find()?;
    let dex = write_dex()?;
    let man = manifest_file(o.release)?;
    let flats = compile_resources(&t)?;
    let base = out_dir().join("base.apk");
    let mut link = Command::new(t.bt("aapt2"));
    link.arg("link").arg("-o").arg(&base).arg("--manifest").arg(&man).arg("-I").arg(&t.android_jar).arg("--auto-add-overlay");
    for f in &flats {
        link.arg(f);
    }
    run(&mut link)?;
    let mut libs = Vec::new();
    for abi in &o.abis {
        let so = cargo_build(&t, *abi, o.release, &o.features)?;
        for (name, p) in native_libs(&t, *abi, &so, o.release)? {
            libs.push((format!("lib/{}/{}", abi.name(), name), p));
        }
    }
    let unaligned = out_dir().join("dowze-note-unaligned.apk");
    {
        let f = std::fs::File::create(&unaligned).map_err(|e| e.to_string())?;
        let mut z = zip::ZipWriter::new(f);
        zip_copy(&base, &mut z, &|n| Some(n.to_string()))?;
        zip_add(&mut z, "classes.dex", &dex)?;
        for (name, p) in &libs {
            zip_add(&mut z, name, p)?;
        }
        z.finish().map_err(|e| e.to_string())?;
    }
    let aligned = out_dir().join("dowze-note-aligned.apk");
    run(Command::new(t.bt("zipalign")).args(["-P", "16", "-f", "4"]).arg(&unaligned).arg(&aligned))?;
    let suffix = if o.abis.len() == 1 { o.abis[0].name().to_string() } else { "universal".into() };
    let out = out_dir().join(format!("dowze-note-{}-{suffix}.apk", if o.release { "release" } else { "debug" }));
    sign(&t, &aligned, &out, o.release, o.debug_key, false)?;
    let _ = std::fs::remove_file(&unaligned);
    let _ = std::fs::remove_file(&aligned);
    eprintln!("→ {} ({:.1} Mo)", out.display(), std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0) as f64 / 1e6);
    Ok(out)
}

/// Minimal `BundleConfig.pb`: `bundletool { version: "1.17.2" }`.
fn bundle_config() -> Vec<u8> {
    let v = b"1.17.2";
    let mut inner = vec![0x12, v.len() as u8];
    inner.extend_from_slice(v);
    let mut out = vec![0x0a, inner.len() as u8];
    out.extend_from_slice(&inner);
    out
}

fn build_aab(o: &Opts) -> R<PathBuf> {
    let t = Tools::find()?;
    let dex = write_dex()?;
    let man = manifest_file(o.release)?;
    let flats = compile_resources(&t)?;
    let proto = out_dir().join("base-proto.zip");
    let mut link = Command::new(t.bt("aapt2"));
    link.arg("link").arg("--proto-format").arg("-o").arg(&proto).arg("--manifest").arg(&man).arg("-I").arg(&t.android_jar).arg("--auto-add-overlay");
    for f in &flats {
        link.arg(f);
    }
    run(&mut link)?;
    let unsigned = out_dir().join("dowze-note-unsigned.aab");
    {
        let f = std::fs::File::create(&unsigned).map_err(|e| e.to_string())?;
        let mut z = zip::ZipWriter::new(f);
        zip_copy(&proto, &mut z, &|n| {
            Some(match n {
                "AndroidManifest.xml" => "base/manifest/AndroidManifest.xml".to_string(),
                "resources.pb" => "base/resources.pb".to_string(),
                other => format!("base/{other}"),
            })
        })?;
        zip_add(&mut z, "base/dex/classes.dex", &dex)?;
        for abi in &o.abis {
            let so = cargo_build(&t, *abi, o.release, &o.features)?;
            for (name, p) in native_libs(&t, *abi, &so, o.release)? {
                zip_add(&mut z, &format!("base/lib/{}/{}", abi.name(), name), &p)?;
            }
        }
        z.start_file("BundleConfig.pb", zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
        z.write_all(&bundle_config()).map_err(|e| e.to_string())?;
        z.finish().map_err(|e| e.to_string())?;
    }
    let out = out_dir().join(format!("dowze-note-{}.aab", if o.release { "release" } else { "debug" }));
    sign(&t, &unsigned, &out, o.release, o.debug_key, true)?;
    let _ = std::fs::remove_file(&unsigned);
    eprintln!("→ {}", out.display());
    Ok(out)
}

fn latest_apk() -> R<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(out_dir()).map_err(|e| e.to_string())?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "apk") && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("dowze-note-") && !n.to_string_lossy().contains("align"))).collect();
    v.sort_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok());
    v.pop().ok_or("aucun APK (cargo xtask apk)".into())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = match args.first().map(String::as_str) {
        Some("dex") => write_dex().map(|_| ()),
        Some("manifest") => manifest_file(false).map(|p| eprintln!("→ {}", p.display())),
        Some("apk") => parse_opts(&args[1..]).and_then(|o| build_apk(&o)).map(|_| ()),
        Some("aab") => parse_opts(&args[1..]).and_then(|o| build_aab(&o)).map(|_| ()),
        Some("install") => Tools::find().and_then(|t| {
            let apk = args.get(1).map(PathBuf::from).map(Ok).unwrap_or_else(latest_apk)?;
            run(Command::new(t.adb()).args(["install", "-r", "-t", "-g"]).arg(apk))
        }),
        Some("run") => Tools::find().and_then(|t| run(Command::new(t.adb()).args(["shell", "am", "start", "-W", "-n", "dev.dowzenote.android/.DowzeNoteActivity"]))),
        Some("shot") => Tools::find().and_then(|t| {
            let name = args.get(1).ok_or("shot <nom>")?;
            let dir = root().join("captures");
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let o = Command::new(t.adb()).args(["exec-out", "screencap", "-p"]).output().map_err(|e| e.to_string())?;
            let p = dir.join(format!("{name}.png"));
            std::fs::write(&p, o.stdout).map_err(|e| e.to_string())?;
            eprintln!("→ {}", p.display());
            Ok(())
        }),
        _ => Err("commandes : dex | manifest | apk | aab | install | run | shot <nom>".into()),
    };
    if let Err(e) = r {
        eprintln!("erreur : {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dex_has_all_classes() {
        let defs = class_defs();
        assert_eq!(defs.len(), CLASSES.len());
        let bytes = dexgen::write_dex(&defs).unwrap();
        assert_eq!(&bytes[..4], b"dex\n");
    }

    #[test]
    fn icon_is_png() {
        let p = icon_png(48);
        assert_eq!(&p[..8], b"\x89PNG\r\n\x1a\n");
    }
}
