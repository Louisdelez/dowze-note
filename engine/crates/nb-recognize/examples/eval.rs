//! Banc de mesure de nb-recognize : précision (CER/WER), latence par ligne, rattachement des
//! mots aux traits, OCR et maths, sur de l'encre **synthétique** (polices du système).
//!
//! ```sh
//! sh crates/nb-recognize/fetch-models.sh all
//! cargo run --release -p nb-recognize --example eval --features synth,onnx,ocrs,vision -- [models_dir]
//! ```

// Sans les fonctions des moteurs, une partie du banc est inutilisée.
#![allow(dead_code, unused_variables, unused_imports)]

use std::time::Instant;

use nb_recognize::engine::Recognizer;
use nb_recognize::lang::Language;
use nb_recognize::synth::{print_image, system_fonts, SynthFont, Writer};
use nb_recognize::{HandwritingRecognizer, InkStroke};

/// Phrases de test (écrites pour ce banc).
const EN: &[&str] = &[
    "the quick brown fox jumps over the lazy dog",
    "meeting notes for monday morning",
    "buy milk eggs and bread",
    "chapter three covers cell biology",
    "the mitochondria is the powerhouse of the cell",
    "remember to call the dentist",
    "photosynthesis converts light into energy",
    "final exam on the twelfth of june",
    "write the summary before friday",
    "water boils at one hundred degrees",
    "the treaty was signed in paris",
    "review lecture slides and practice problems",
    "deadline moved to next week",
    "gravity pulls objects toward the earth",
    "ask the professor about the project",
    "my favourite colour is green",
    "plant cells have a rigid wall",
    "the stock market closed higher today",
    "read pages forty to fifty two",
    "democracy depends on informed citizens",
];

/// Pages imprimées accentuées pour l'OCR (écrites pour ce banc).
const OCR_FR: &[&str] = &[
    "Les élèves révisent le cours de français à la bibliothèque.",
    "Où est passé le cahier de géométrie ? Il était là hier.",
    "La réunion du conseil d'école aura lieu jeudi à 18 h.",
    "Ça m'a coûté très cher : 42,50 € pour deux billets.",
    "Noël approche ; n'oubliez pas les crêpes et la bûche.",
    "L'œuvre de Molière reste étudiée au lycée.",
];
const OCR_DE: &[&str] = &[
    "Die Schüler lernen für die Prüfung am Freitag.",
    "Größere Änderungen müssen vorher besprochen werden.",
    "Über die Brücke fährt täglich ein Zug nach Köln.",
    "Das Mädchen öffnet die Tür und grüßt höflich.",
    "Wir treffen uns um drei Uhr im Büro.",
    "Straße, Fuß und Maß werden mit ß geschrieben.",
];
const OCR_PL: &[&str] = &[
    "Spotkanie zaczyna się o dziewiątej w środę.",
    "Nie zapomnij kupić chleba i świeżego mleka.",
    "Egzamin z matematyki odbędzie się w piątek.",
    "Zażółć gęślą jaźń to znane polskie zdanie.",
    "Uczniowie piszą wypracowanie o przyjaźni.",
    "Łódź leży w centralnej części kraju.",
];
const OCR_TR: &[&str] = &[
    "Toplantı saat dokuzda başlıyor.",
    "Ekmek ve süt almayı unutma lütfen.",
    "Sınav cuma günü öğleden sonra yapılacak.",
    "Öğrenciler kütüphanede çalışıyorlar.",
    "Şehir merkezine gitmek için otobüse bin.",
    "Çarşamba günü ödevini teslim etmelisin.",
];
const OCR_RU: &[&str] = &[
    "Собрание начинается в девять часов.",
    "Не забудь купить хлеб и молоко.",
    "Экзамен по истории будет в пятницу.",
];

const OTHER: &[(&str, &[&str])] = &[
    ("fr", &["les élèves révisent le cours de français", "rendez-vous à la bibliothèque à midi", "la cellule végétale possède une paroi"]),
    ("de", &["die Schüler lernen für die Prüfung", "das Wetter ist heute sehr schön", "wir treffen uns um drei Uhr"]),
    ("es", &["la reunión empieza a las nueve", "el corazón bombea la sangre", "mañana estudiamos historia"]),
    ("it", &["la lezione di oggi è annullata", "comprare pane e latte", "il compito è per venerdì"]),
    ("pt", &["a aula começa às oito horas", "não esqueça o caderno", "a fotossíntese produz oxigênio"]),
    ("nl", &["de vergadering begint om negen uur", "vergeet je boeken niet", "het water kookt bij honderd graden"]),
    ("sv", &["mötet börjar klockan nio", "glöm inte att köpa mjölk", "läxan ska vara klar på fredag"]),
    ("da", &["mødet starter klokken ni", "husk at købe brød", "eleverne læser til eksamen"]),
    ("nb", &["møtet starter klokka ni", "husk å kjøpe melk", "elevene leser til eksamen"]),
    ("pl", &["spotkanie zaczyna się o dziewiątej", "nie zapomnij kupić chleba", "egzamin jest w piątek"]),
    ("tr", &["toplantı saat dokuzda başlıyor", "ekmek ve süt almayı unutma", "sınav cuma günü"]),
    ("id", &["rapat dimulai pukul sembilan", "jangan lupa membeli roti", "ujian akhir pada hari jumat"]),
    ("ms", &["mesyuarat bermula pukul sembilan", "jangan lupa beli roti", "peperiksaan pada hari jumaat"]),
    ("fil", &["magsisimula ang pulong ng alas nuwebe", "huwag kalimutang bumili ng tinapay", "ang pagsusulit ay sa biyernes"]),
    ("vi", &["cuộc họp bắt đầu lúc chín giờ", "đừng quên mua bánh mì", "bài kiểm tra vào thứ sáu"]),
    ("ru", &["собрание начинается в девять", "не забудь купить хлеб", "экзамен в пятницу"]),
    ("uk", &["зустріч починається о дев'ятій", "не забудь купити хліб", "іспит у пʼятницю"]),
    ("ja", &["会議は九時に始まります", "牛乳とパンを買う", "試験は金曜日です"]),
    ("ko", &["회의는 아홉 시에 시작합니다", "우유와 빵을 사세요", "시험은 금요일입니다"]),
    ("zh-Hans", &["会议九点开始", "记得买牛奶和面包", "考试在星期五"]),
    ("zh-Hant", &["會議九點開始", "記得買牛奶和麵包", "考試在星期五"]),
    ("th", &["การประชุมเริ่มเก้าโมง", "อย่าลืมซื้อขนมปัง", "สอบวันศุกร์"]),
];

fn lev<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + usize::from(a[i - 1] != b[j - 1]));
        }
        prev = cur;
    }
    prev[b.len()]
}

fn norm(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| !c.is_ascii_punctuation() || *c == '\'').collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// (erreurs de caractères, caractères, erreurs de mots, mots).
fn score(truth: &str, hyp: &str, spaced: bool) -> (usize, usize, usize, usize) {
    let (t, h) = (norm(truth), norm(hyp));
    let (tc, hc): (Vec<char>, Vec<char>) = if spaced { (t.chars().collect(), h.chars().collect()) } else { (t.chars().filter(|c| !c.is_whitespace()).collect(), h.chars().filter(|c| !c.is_whitespace()).collect()) };
    let (tw, hw): (Vec<&str>, Vec<&str>) = (t.split(' ').collect(), h.split(' ').collect());
    (lev(&tc, &hc), tc.len(), lev(&tw, &hw), tw.len())
}

#[derive(Default)]
struct Acc {
    ce: usize,
    cn: usize,
    we: usize,
    wn: usize,
    ms: Vec<f64>,
    map_ok: usize,
    map_n: usize,
    lines: usize,
}

impl Acc {
    fn add(&mut self, s: (usize, usize, usize, usize)) {
        self.ce += s.0;
        self.cn += s.1;
        self.we += s.2;
        self.wn += s.3;
        self.lines += 1;
    }
    fn row(&self, name: &str) -> String {
        let mut ms = self.ms.clone();
        ms.sort_by(|a, b| a.total_cmp(b));
        let med = ms.get(ms.len() / 2).copied().unwrap_or(0.0);
        let p90 = ms.get(ms.len() * 9 / 10).copied().unwrap_or(0.0);
        let map = if self.map_n > 0 { format!("{:.0} %", 100.0 * self.map_ok as f64 / self.map_n as f64) } else { "—".into() };
        format!(
            "| {name} | {} | {:.1} % | {:.1} % | {:.0} ms | {:.0} ms | {map} |",
            self.lines,
            100.0 * self.ce as f64 / self.cn.max(1) as f64,
            100.0 * self.we as f64 / self.wn.max(1) as f64,
            med,
            p90
        )
    }
}

/// Rattachement : parmi les mots dont le texte est juste, part de ceux dont les traits sont
/// exactement ceux de la vérité terrain.
fn mapping(rec: &nb_recognize::PageRecognition, truth: &[(String, Vec<nb_model::ids::EntityId>)]) -> (usize, usize) {
    let words: Vec<_> = rec.lines.iter().flat_map(|l| &l.words).collect();
    let mut ok = 0;
    let mut n = 0;
    for (t, ids) in truth {
        if let Some(w) = words.iter().find(|w| norm(&w.text) == norm(t)) {
            n += 1;
            let mut a = w.strokes.clone();
            a.sort();
            let mut b = ids.clone();
            b.sort();
            if a == b {
                ok += 1;
            }
        }
    }
    (ok, n)
}

fn run_backend(name: &str, backend: Box<dyn HandwritingRecognizer>, corpus: &[(Language, Vec<InkStroke>, Vec<(String, Vec<nb_model::ids::EntityId>)>, String)], out: &mut Vec<String>) {
    let mut r = Recognizer::new(backend);
    let mut acc = Acc::default();
    let mut by_lang: std::collections::BTreeMap<&str, Acc> = Default::default();
    let mut samples = Vec::new();
    for (lang, strokes, truth, text) in corpus {
        if !r.backend.supports(lang) {
            continue;
        }
        let t = Instant::now();
        let res = match r.recognize(strokes, lang) {
            Ok(x) => x,
            Err(e) => {
                eprintln!("{name} {} : {e}", lang.tag);
                continue;
            }
        };
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let hyp = res.text().replace('\n', " ");
        let s = score(text, &hyp, lang.script.spaces_between_words());
        let (ok, n) = mapping(&res, truth);
        let a = if lang.tag == "en" { &mut acc } else { by_lang.entry(lang.tag).or_default() };
        a.add(s);
        a.ms.push(ms);
        a.map_ok += ok;
        a.map_n += n;
        if samples.len() < 4 || (lang.tag != "en" && samples.len() < 40) {
            samples.push(format!("  [{}] « {} » → « {} »", lang.tag, text, hyp));
        }
    }
    out.push(acc.row(&format!("{name} — en")));
    eprintln!("{}", out.last().unwrap());
    for (l, a) in &by_lang {
        out.push(a.row(&format!("{name} — {l}")));
        eprintln!("{}", out.last().unwrap());
    }
    for s in samples {
        eprintln!("{s}");
    }
}

fn font_for(tag: &str, handwriting: &str) -> Option<SynthFont> {
    let fallback = match tag {
        "ja" => "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "zh-Hans" | "zh-Hant" => "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "ko" => "/System/Library/Fonts/AppleSDGothicNeo.ttc",
        "th" => "/System/Library/Fonts/Supplemental/Ayuthaya.ttf",
        _ => "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
    };
    let f = SynthFont::load(handwriting, 0)?;
    Some(f).filter(|f| OTHER.iter().find(|(t, _)| *t == tag).is_none_or(|(_, l)| l.iter().all(|s| f.covers(s)))).or_else(|| SynthFont::load(fallback, 0))
}

fn main() {
    let models = std::env::args().nth(1).unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/../../models").into());
    let fonts = system_fonts();
    if fonts.is_empty() {
        eprintln!("aucune police manuscrite : banc impossible ici");
        return;
    }
    // Corpus : chaque phrase anglaise écrite avec chaque police ; autres langues avec la
    // première police qui couvre leurs caractères.
    let mut corpus = Vec::new();
    let en = Language::from_tag("en").unwrap();
    for (fi, (path, idx)) in fonts.iter().enumerate() {
        let Some(font) = SynthFont::load(path, *idx) else { continue };
        let mut w = Writer::new(font, 11 + fi as u32);
        for (k, s) in EN.iter().enumerate() {
            let (strokes, truth) = w.write_line(s, (40.0, 60.0 + k as f32 * 3.0), 18.0 + (k % 3) as f32 * 3.0);
            corpus.push((en, strokes, truth, (*s).to_owned()));
        }
    }
    for (tag, lines) in OTHER {
        let lang = Language::from_tag(tag).unwrap();
        let Some(font) = font_for(tag, fonts[0].0) else { continue };
        let mut w = Writer::new(font, 99);
        for s in lines.iter() {
            let (strokes, truth) = w.write_line(s, (40.0, 60.0), 22.0);
            corpus.push((lang, strokes, truth, (*s).to_owned()));
        }
    }
    let n_en = corpus.iter().filter(|c| c.0.tag == "en").count();
    eprintln!("corpus : {} lignes ({} en anglais, {} polices)", corpus.len(), n_en, fonts.len());

    // Segmentation : mots trouvés vs vérité.
    let mut seg_ok = 0;
    let mut seg_n = 0;
    for (_, strokes, truth, _) in &corpus {
        let seg = nb_recognize::segment::segment(strokes, &Default::default());
        seg_n += 1;
        if seg.lines.len() == 1 && seg.lines[0].words.len() == truth.len() {
            seg_ok += 1;
        }
    }
    let mut table = vec![
        format!("Segmentation : {seg_ok}/{seg_n} lignes avec le bon nombre de mots ({:.0} %)", 100.0 * seg_ok as f64 / seg_n as f64),
        String::new(),
        "| Moteur | Lignes | CER | WER | Latence méd. | p90 | Traits ↔ mots |".into(),
        "|---|---|---|---|---|---|---|".into(),
    ];

    #[cfg(all(feature = "vision", target_os = "macos"))]
    if std::env::var("EVAL_SKIP").map_or(true, |v| !v.split(',').any(|x| x == "vision")) {
        use nb_recognize::backends::vision::{supported_language_codes, VisionMode, VisionRecognizer};
        eprintln!("Vision : langues {:?}", supported_language_codes());
        run_backend("Vision (ligne)", Box::new(VisionRecognizer::new(VisionMode::Line)), &corpus, &mut table);
        run_backend("Vision (page)", Box::new(VisionRecognizer::new(VisionMode::Page)), &corpus, &mut table);
    }
    #[cfg(feature = "trocr-research")]
    {
        use nb_recognize::backends::onnx::{DirSource, TrocrRecognizer};
        // Sous-ensemble pour les modèles lents (EVAL_TROCR_LINES, défaut : tout).
        let limit: usize = std::env::var("EVAL_TROCR_LINES").ok().and_then(|v| v.parse().ok()).unwrap_or(usize::MAX);
        for (dir, label) in [("trocr-small-handwritten", "TrOCR small f32"), ("trocr-small-handwritten-q", "TrOCR small int8"), ("trocr-base-handwritten-q", "TrOCR base int8")] {
            if std::env::var("EVAL_SKIP").is_ok_and(|v| v.split(',').any(|x| x == dir)) {
                continue;
            }
            let src = DirSource(std::path::Path::new(&models).join(dir));
            let t = Instant::now();
            match TrocrRecognizer::load(&src, dir) {
                Ok(m) => {
                    eprintln!("{label} : {:.0} Mo, chargé en {:.0} ms", m.size_bytes() as f64 / 1e6, t.elapsed().as_secs_f64() * 1e3);
                    let en_only: Vec<_> = corpus.iter().filter(|c| c.0.tag == "en").take(if dir.ends_with("-q") { limit.min(20) } else { limit }).cloned().collect();
                    run_backend(label, Box::new(m), &en_only, &mut table);
                }
                Err(e) => eprintln!("{label} : {e}"),
            }
        }
    }

    // Reconnaisseur PP-OCRv5 seul sur les lignes manuscrites rendues (repli permissif).
    #[cfg(feature = "onnx")]
    if std::env::var("EVAL_SKIP").map_or(true, |v| !v.split(',').any(|x| x == "pp-hw")) {
        use nb_recognize::backends::onnx::{DirSource, PaddleHandwriting, PaddleRec};
        for (group, label) in [("latin", "PP-OCRv5 rec latin"), ("english", "PP-OCRv5 rec english"), ("eslav", "PP-OCRv5 rec eslav")] {
            match PaddleRec::load(&DirSource(std::path::Path::new(&models).join("ppocrv5/languages").join(group)), group) {
                Ok(r) => run_backend(label, Box::new(PaddleHandwriting::new(r)), &corpus, &mut table),
                Err(e) => eprintln!("{label} : {e}"),
            }
        }
    }

    // OCR (texte imprimé).
    #[cfg(feature = "synth")]
    {
        table.push(String::new());
        table.push("| OCR | Lignes | CER | WER | Latence / page |".into());
        table.push("|---|---|---|---|---|".into());
        let font = SynthFont::load("/System/Library/Fonts/Supplemental/Arial Unicode.ttf", 0).or_else(|| SynthFont::load("/System/Library/Fonts/Helvetica.ttc", 0));
        if let Some(font) = font {
            let pages: Vec<(&str, Vec<&str>)> = vec![("en", EN[..10].to_vec()), ("fr", OCR_FR.to_vec()), ("de", OCR_DE.to_vec()), ("pl", OCR_PL.to_vec()), ("tr", OCR_TR.to_vec()), ("ru", OCR_RU.to_vec())];
            #[allow(unused_mut)]
            let mut engines: Vec<(String, Box<dyn nb_recognize::ocr::OcrEngine>)> = Vec::new();
            #[cfg(feature = "ocrs")]
            match nb_recognize::backends::onnx::OcrsEngine::load(&nb_recognize::backends::onnx::DirSource(std::path::Path::new(&models).join("ocrs"))) {
                Ok(e) => {
                    eprintln!("ocrs : {:.1} Mo", e.size_bytes as f64 / 1e6);
                    engines.push(("ocrs".into(), Box::new(e)));
                }
                Err(e) => eprintln!("ocrs : {e}"),
            }
            #[cfg(feature = "onnx")]
            for (det, label) in [("v5", "PP-OCRv5 (dét. serveur v5)"), ("v5-mobile", "PP-OCRv5 (dét. mobile v5)"), ("v3", "PP-OCRv5 (dét. mobile v3)")] {
                use nb_recognize::backends::onnx::{DirSource, PaddleOcr};
                let base = std::path::Path::new(&models).join("ppocrv5");
                let d = DirSource(base.join("detection").join(det));
                let lat = DirSource(base.join("languages/latin"));
                let sl = DirSource(base.join("languages/eslav"));
                let t = Instant::now();
                match PaddleOcr::load(&d, &[("latin", &lat), ("eslav", &sl)]) {
                    Ok(e) => {
                        eprintln!("{label} : {:.1} Mo, chargé en {:.0} ms", e.size_bytes() as f64 / 1e6, t.elapsed().as_secs_f64() * 1e3);
                        engines.push((label.into(), Box::new(e)));
                    }
                    Err(e) => eprintln!("{label} : {e}"),
                }
            }
            #[cfg(all(feature = "vision", target_os = "macos"))]
            engines.push(("Vision".into(), Box::new(nb_recognize::backends::vision::VisionOcr)));
            for (name, mut eng) in engines {
                for (tag, lines) in &pages {
                    let img = print_image(&font, lines, 28.0, 1400);
                    let rgb = img.to_rgb();
                    let lang = Language::from_tag(tag).unwrap();
                    let t = Instant::now();
                    let res = eng.recognize(&nb_recognize::ocr::RgbImage { width: img.width, height: img.height, data: &rgb }, &[lang]);
                    let ms = t.elapsed().as_secs_f64() * 1e3;
                    match res {
                        Ok(out) => {
                            let hyp = nb_recognize::ocr::plain_text(&out).replace('\n', " ");
                            let s = score(&lines.join(" "), &hyp, true);
                            table.push(format!("| {name} — {tag} | {} | {:.1} % | {:.1} % | {:.0} ms |", lines.len(), 100.0 * s.0 as f64 / s.1 as f64, 100.0 * s.2 as f64 / s.3 as f64, ms));
                            eprintln!("{}", table.last().unwrap());
                            eprintln!("  ocr {name} {tag} → « {hyp} »");
                        }
                        Err(e) => eprintln!("{name} {tag} : {e}"),
                    }
                }
            }
        }
    }

    // Maths manuscrites.
    #[cfg(feature = "onnx")]
    {
        use nb_recognize::backends::onnx::{DirSource, MfrRecognizer};
        use nb_recognize::math::{render_formula, MathRecognizer};
        let src = DirSource(std::path::Path::new(&models).join("pix2text-mfr-1.5"));
        let t = Instant::now();
        match MfrRecognizer::load(&src) {
            Ok(mut m) => {
                eprintln!("Pix2Text MFR : {:.0} Mo, chargé en {:.0} ms", m.size_bytes() as f64 / 1e6, t.elapsed().as_secs_f64() * 1e3);
                let font = SynthFont::load(fonts[0].0, 0).unwrap();
                let mut w = Writer::new(font, 5);
                let mut ok = 0;
                let mut ms = Vec::new();
                let mut graphable = 0;
                let formulas = math_corpus();
                for (latex, build) in &formulas {
                    let strokes = build(&mut w);
                    let img = render_formula(&strokes);
                    let t = Instant::now();
                    let r = m.recognize(&img);
                    ms.push(t.elapsed().as_secs_f64() * 1e3);
                    match r {
                        Ok(r) => {
                            let same = canon(&r.latex) == canon(latex);
                            ok += usize::from(same);
                            let plot = nb_plot::function_from_recognized(&r.latex).is_ok();
                            graphable += usize::from(plot);
                            eprintln!("  math « {latex} » → « {} » {} (conf {:.2}){}", r.latex, if same { "✓" } else { "✗" }, r.confidence.unwrap_or(0.0), if plot { " [traçable]" } else { "" });
                        }
                        Err(e) => eprintln!("  math {latex} : {e}"),
                    }
                }
                ms.sort_by(|a, b| a.total_cmp(b));
                table.push(String::new());
                table.push(format!(
                    "Maths (Pix2Text MFR 1.5) : {ok}/{} formules exactes (forme canonique), {graphable} traçables par nb-plot ; latence médiane {:.0} ms",
                    formulas.len(),
                    ms[ms.len() / 2]
                ));
            }
            Err(e) => eprintln!("MFR : {e}"),
        }
    }
    println!("{}", table.join("\n"));
}

/// Forme canonique pour comparer du LaTeX (espaces, accolades autour d'un seul caractère).
fn canon(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    let mut out = String::new();
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '{' && i + 2 < cs.len() && cs[i + 2] == '}' {
            out.push(cs[i + 1]);
            i += 3;
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    out.replace("\\left(", "(").replace("\\right)", ")").replace("\\cdot", "*").replace("\\times", "*")
}

type Build = Box<dyn Fn(&mut Writer) -> Vec<InkStroke>>;

/// Formules manuscrites synthétiques : texte en ligne, exposants (plus petits, relevés),
/// fractions (barre tracée), racines (crochet tracé).
fn math_corpus() -> Vec<(&'static str, Build)> {
    fn line(w: &mut Writer, s: &str, x: f32, y: f32, size: f32) -> (Vec<InkStroke>, f32) {
        let (st, _) = w.write_line(s, (x, y), size);
        let x1 = st.iter().flat_map(|s| s.points.iter().map(|p| p.x)).fold(x, f32::max);
        (st, x1)
    }
    fn bar(w: &mut Writer, x0: f32, x1: f32, y: f32) -> InkStroke {
        let id = nb_model::ids::EntityId::new(nb_model::ids::SiteId(8), (x0 * 10.0) as u32 + (y * 1000.0) as u32);
        let _ = w;
        InkStroke::from_xy(id, &[(x0, y), ((x0 + x1) / 2.0, y + 0.6), (x1, y - 0.3)])
    }
    let mut v: Vec<(&'static str, Build)> = Vec::new();
    v.push(("x^{2}+2x+1", Box::new(|w| {
        let (mut a, x1) = line(w, "x", 0.0, 60.0, 30.0);
        let (b, x2) = line(w, "2", x1 + 3.0, 42.0, 18.0);
        let (c, _) = line(w, "+2x+1", x2 + 6.0, 60.0, 30.0);
        a.extend(b);
        a.extend(c);
        a
    })));
    v.push(("y=3x-5", Box::new(|w| line(w, "y=3x-5", 0.0, 60.0, 30.0).0)));
    v.push(("a^{2}+b^{2}=c^{2}", Box::new(|w| {
        let mut out = Vec::new();
        let mut x = 0.0;
        for (base, tail) in [("a", "+"), ("b", "="), ("c", "")] {
            let (s, x1) = line(w, base, x, 60.0, 30.0);
            out.extend(s);
            let (s, x2) = line(w, "2", x1 + 3.0, 42.0, 18.0);
            out.extend(s);
            x = x2 + 6.0;
            if !tail.is_empty() {
                let (s, x3) = line(w, tail, x, 60.0, 30.0);
                out.extend(s);
                x = x3 + 6.0;
            }
        }
        out
    })));
    v.push(("\\frac{1}{x}", Box::new(|w| {
        let (mut a, _) = line(w, "1", 12.0, 40.0, 28.0);
        let (b, _) = line(w, "x", 10.0, 86.0, 28.0);
        a.push(bar(w, 0.0, 40.0, 50.0));
        a.extend(b);
        a
    })));
    v.push(("\\frac{a+b}{2}", Box::new(|w| {
        let (mut a, _) = line(w, "a+b", 0.0, 40.0, 28.0);
        let (b, _) = line(w, "2", 25.0, 86.0, 28.0);
        a.push(bar(w, -4.0, 70.0, 50.0));
        a.extend(b);
        a
    })));
    v.push(("\\sqrt{x}", Box::new(|w| {
        let (mut a, x1) = line(w, "x", 30.0, 60.0, 30.0);
        let id = nb_model::ids::EntityId::new(nb_model::ids::SiteId(8), 999);
        a.push(InkStroke::from_xy(id, &[(0.0, 45.0), (8.0, 42.0), (16.0, 66.0), (26.0, 28.0), (x1 + 6.0, 28.0)]));
        a
    })));
    v.push(("2x+3=7", Box::new(|w| line(w, "2x+3=7", 0.0, 60.0, 30.0).0)));
    v.push(("x^{3}-x", Box::new(|w| {
        let (mut a, x1) = line(w, "x", 0.0, 60.0, 30.0);
        let (b, x2) = line(w, "3", x1 + 3.0, 42.0, 18.0);
        let (c, _) = line(w, "-x", x2 + 6.0, 60.0, 30.0);
        a.extend(b);
        a.extend(c);
        a
    })));
    v.push(("f(x)=x+1", Box::new(|w| line(w, "f(x)=x+1", 0.0, 60.0, 30.0).0)));
    v.push(("e^{x}", Box::new(|w| {
        let (mut a, x1) = line(w, "e", 0.0, 60.0, 30.0);
        let (b, _) = line(w, "x", x1 + 3.0, 42.0, 18.0);
        a.extend(b);
        a
    })));
    v
}
