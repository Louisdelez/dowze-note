//! Blocs mathématiques : LaTeX → mise en page → glyphes et tracés.
//!
//! Choix (ADR-005) : le moteur mathématique de **Typst** (pur Rust, table OpenType MATH,
//! compilé en wasm32 par typst.app), alimenté par une conversion LaTeX → syntaxe mathématique
//! Typst écrite ici ([`latex_to_typst`]), avec la police Libertinus Math (OFL) embarquée.
//! ReX (abandonné, police TeX propre) et une mise en page maison ont été écartés.
//!
//! Sans la fonctionnalité `math`, [`MathRenderer::render`] renvoie une erreur et l'interface
//! affiche la source LaTeX en chasse fixe (repli documenté).

use std::fmt::Write as _;

use nb_model::values::Color;

use crate::display::DisplayList;

/// Formule mise en page.
#[derive(Clone, Debug, PartialEq)]
pub struct MathLayout {
    /// Éléments (glyphes de Libertinus Math, filets de fraction, radicaux).
    pub display: DisplayList,
    /// Largeur.
    pub width: f32,
    /// Hauteur.
    pub height: f32,
    /// Ligne de base depuis le haut.
    pub baseline: f32,
    /// Source Typst produite (diagnostic).
    pub typst: String,
}

/// Erreur de rendu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MathError {
    /// Fonctionnalité `math` absente.
    Unavailable,
    /// LaTeX non converti (commande inconnue…).
    Latex(String),
    /// Erreur de compilation Typst.
    Layout(String),
    /// Police mathématique pas encore chargée (Web : paquet `math`, voir
    /// [`crate::fonts::register_pack_font`]).
    FontMissing,
}

impl std::fmt::Display for MathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MathError::Unavailable => write!(f, "rendu mathématique indisponible"),
            MathError::Latex(m) => write!(f, "LaTeX : {m}"),
            MathError::Layout(m) => write!(f, "mise en page : {m}"),
            MathError::FontMissing => write!(f, "police mathématique non chargée"),
        }
    }
}

impl std::error::Error for MathError {}

// ------------------------------------------------------------ LaTeX → Typst

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Cmd(String),
    Ch(char),
    Open,
    Close,
    Sup,
    Sub,
    Amp,
    NewRow,
    Raw(String),
}

const TEXT_CMDS: &[&str] = &["text", "textrm", "mbox", "textnormal", "textbf", "textit", "operatorname"];

fn lex(src: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let cs: Vec<char> = src.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        match c {
            '\\' => {
                i += 1;
                if i >= cs.len() {
                    break;
                }
                if cs[i] == '\\' {
                    out.push(Tok::NewRow);
                    i += 1;
                } else if cs[i].is_ascii_alphabetic() {
                    let s = i;
                    while i < cs.len() && cs[i].is_ascii_alphabetic() {
                        i += 1;
                    }
                    let name: String = cs[s..i].iter().collect();
                    let is_text = TEXT_CMDS.contains(&name.as_str());
                    out.push(Tok::Cmd(name));
                    // Texte brut : les espaces comptent.
                    let mut j = i;
                    while is_text && j < cs.len() && cs[j] == ' ' {
                        j += 1;
                    }
                    if is_text && j < cs.len() && cs[j] == '{' {
                        let mut depth = 0;
                        let mut raw = String::new();
                        i = j;
                        while i < cs.len() {
                            match cs[i] {
                                '{' => {
                                    depth += 1;
                                    if depth > 1 {
                                        raw.push('{');
                                    }
                                }
                                '}' => {
                                    depth -= 1;
                                    if depth == 0 {
                                        i += 1;
                                        break;
                                    }
                                    raw.push('}');
                                }
                                '\\' if i + 1 < cs.len() => {
                                    i += 1;
                                    raw.push(cs[i]);
                                }
                                c => raw.push(c),
                            }
                            i += 1;
                        }
                        out.push(Tok::Raw(raw));
                    }
                    continue;
                } else {
                    out.push(Tok::Cmd(cs[i].to_string()));
                    i += 1;
                }
                continue;
            }
            '{' => out.push(Tok::Open),
            '}' => out.push(Tok::Close),
            '^' => out.push(Tok::Sup),
            '_' => out.push(Tok::Sub),
            '&' => out.push(Tok::Amp),
            '%' => {
                while i < cs.len() && cs[i] != '\n' {
                    i += 1;
                }
            }
            c if c.is_whitespace() => {}
            c => out.push(Tok::Ch(c)),
        }
        i += 1;
    }
    out
}

fn symbol(cmd: &str) -> Option<&'static str> {
    Some(match cmd {
        "alpha" => "α", "beta" => "β", "gamma" => "γ", "delta" => "δ", "epsilon" => "ϵ", "varepsilon" => "ε",
        "zeta" => "ζ", "eta" => "η", "theta" => "θ", "vartheta" => "ϑ", "iota" => "ι", "kappa" => "κ",
        "lambda" => "λ", "mu" => "μ", "nu" => "ν", "xi" => "ξ", "pi" => "π", "varpi" => "ϖ", "rho" => "ρ",
        "varrho" => "ϱ", "sigma" => "σ", "varsigma" => "ς", "tau" => "τ", "upsilon" => "υ", "phi" => "ϕ",
        "varphi" => "φ", "chi" => "χ", "psi" => "ψ", "omega" => "ω",
        "Gamma" => "Γ", "Delta" => "Δ", "Theta" => "Θ", "Lambda" => "Λ", "Xi" => "Ξ", "Pi" => "Π",
        "Sigma" => "Σ", "Upsilon" => "Υ", "Phi" => "Φ", "Psi" => "Ψ", "Omega" => "Ω",
        "infty" => "∞", "partial" => "∂", "nabla" => "∇", "forall" => "∀", "exists" => "∃", "nexists" => "∄",
        "emptyset" => "∅", "varnothing" => "∅", "in" => "∈", "notin" => "∉", "ni" => "∋",
        "subset" => "⊂", "supset" => "⊃", "subseteq" => "⊆", "supseteq" => "⊇", "cup" => "∪", "cap" => "∩",
        "setminus" => "∖", "wedge" => "∧", "land" => "∧", "vee" => "∨", "lor" => "∨", "neg" => "¬", "lnot" => "¬",
        "leq" => "≤", "le" => "≤", "geq" => "≥", "ge" => "≥", "neq" => "≠", "ne" => "≠", "approx" => "≈",
        "equiv" => "≡", "sim" => "∼", "simeq" => "≃", "cong" => "≅", "propto" => "∝", "ll" => "≪", "gg" => "≫",
        "pm" => "±", "mp" => "∓", "times" => "×", "div" => "÷", "cdot" => "⋅", "ast" => "∗", "star" => "⋆",
        "circ" => "∘", "bullet" => "∙", "oplus" => "⊕", "otimes" => "⊗", "perp" => "⊥", "parallel" => "∥", "mid" => "∣",
        "to" => "→", "rightarrow" => "→", "leftarrow" => "←", "gets" => "←", "leftrightarrow" => "↔",
        "Rightarrow" => "⇒", "Leftarrow" => "⇐", "Leftrightarrow" => "⇔", "iff" => "⟺", "implies" => "⟹",
        "mapsto" => "↦", "uparrow" => "↑", "downarrow" => "↓", "longrightarrow" => "⟶", "longleftarrow" => "⟵",
        "ldots" => "…", "dots" => "…", "cdots" => "⋯", "vdots" => "⋮", "ddots" => "⋱", "prime" => "′",
        "angle" => "∠", "triangle" => "△", "degree" => "°", "hbar" => "ℏ", "ell" => "ℓ", "Re" => "ℜ", "Im" => "ℑ",
        "aleph" => "ℵ", "langle" => "⟨", "rangle" => "⟩", "lfloor" => "⌊", "rfloor" => "⌋", "lceil" => "⌈",
        "rceil" => "⌉", "vert" => "|", "Vert" => "‖", "lvert" => "|", "rvert" => "|", "lVert" => "‖", "rVert" => "‖",
        "sum" => "∑", "prod" => "∏", "coprod" => "∐", "int" => "∫", "iint" => "∬", "iiint" => "∭", "oint" => "∮",
        "bigcup" => "⋃", "bigcap" => "⋂", "bigoplus" => "⨁", "bigotimes" => "⨂",
        "therefore" => "∴", "because" => "∵", "top" => "⊤", "bot" => "⊥",
        _ => return None,
    })
}

const FUNCS: &[&str] = &[
    "sin", "cos", "tan", "cot", "sec", "csc", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh", "coth", "log", "ln", "lg", "exp",
    "lim", "liminf", "limsup", "max", "min", "sup", "inf", "det", "dim", "ker", "deg", "arg", "gcd", "lcm", "mod", "Pr", "hom",
];

struct Conv {
    toks: Vec<Tok>,
    pos: usize,
    errors: Vec<String>,
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

impl Conv {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        self.pos += 1;
        t
    }

    /// Argument entre accolades (ou un seul jeton).
    fn arg(&mut self) -> String {
        match self.peek() {
            Some(Tok::Open) => {
                self.pos += 1;
                self.seq(true)
            }
            Some(_) => self.atom().unwrap_or_default(),
            None => String::new(),
        }
    }

    /// Argument optionnel entre crochets.
    fn opt_arg(&mut self) -> Option<String> {
        if self.peek() != Some(&Tok::Ch('[')) {
            return None;
        }
        self.pos += 1;
        let mut out = String::new();
        while let Some(t) = self.peek() {
            if *t == Tok::Ch(']') {
                self.pos += 1;
                break;
            }
            out.push_str(&self.atom().unwrap_or_default());
            out.push(' ');
        }
        Some(out)
    }

    /// Texte brut d'un groupe (pour \text).
    fn raw_text(&mut self) -> String {
        if let Some(Tok::Raw(r)) = self.peek().cloned() {
            self.pos += 1;
            return r;
        }
        let mut s = String::new();
        if self.peek() != Some(&Tok::Open) {
            if let Some(Tok::Ch(c)) = self.next() {
                s.push(c);
            }
            return s;
        }
        self.pos += 1;
        let mut depth = 1;
        while let Some(t) = self.next() {
            match t {
                Tok::Open => depth += 1,
                Tok::Close => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                Tok::Ch(c) => s.push(c),
                Tok::Cmd(c) if c == " " || c == "," || c == ";" => s.push(' '),
                Tok::Cmd(c) if c.len() == 1 => s.push_str(&c),
                Tok::Cmd(c) => s.push_str(symbol(&c).unwrap_or("")),
                Tok::Sup => s.push('^'),
                Tok::Sub => s.push('_'),
                Tok::Amp => s.push('&'),
                Tok::NewRow => s.push(' '),
                Tok::Raw(r) => s.push_str(&r),
            }
        }
        // Les espaces ont été retirés par l'analyse lexicale : on les recrée entre mots.
        s
    }

    fn delim(&mut self) -> String {
        match self.next() {
            Some(Tok::Ch('.')) => String::new(),
            Some(Tok::Ch(c)) => match c {
                '(' | ')' | '[' | ']' | '|' => c.to_string(),
                c => c.to_string(),
            },
            Some(Tok::Cmd(c)) => match c.as_str() {
                "{" => "\\{".into(),
                "}" => "\\}".into(),
                "|" => "‖".into(),
                c => symbol(c).map(str::to_owned).unwrap_or_default(),
            },
            _ => String::new(),
        }
    }

    fn env(&mut self, name: &str) -> String {
        // Lignes séparées par \\, colonnes par &.
        let mut rows: Vec<Vec<String>> = vec![vec![String::new()]];
        loop {
            match self.peek() {
                None => break,
                Some(Tok::Cmd(c)) if c == "end" => {
                    self.pos += 1;
                    let _ = self.raw_text();
                    break;
                }
                Some(Tok::Amp) => {
                    self.pos += 1;
                    if let Some(r) = rows.last_mut() {
                        r.push(String::new());
                    }
                }
                Some(Tok::NewRow) => {
                    self.pos += 1;
                    rows.push(vec![String::new()]);
                }
                Some(_) => {
                    let a = self.atom_with_scripts().unwrap_or_default();
                    if let Some(c) = rows.last_mut().and_then(|r| r.last_mut()) {
                        c.push_str(&a);
                        c.push(' ');
                    }
                }
            }
        }
        if rows.last().is_some_and(|r| r.len() == 1 && r[0].trim().is_empty()) && rows.len() > 1 {
            rows.pop();
        }
        let delim = match name {
            "pmatrix" => Some("\"(\""),
            "bmatrix" => Some("\"[\""),
            "Bmatrix" => Some("\"{\""),
            "vmatrix" => Some("\"|\""),
            "Vmatrix" => Some("\"‖\""),
            "matrix" | "smallmatrix" | "array" => Some("#none"),
            _ => None,
        };
        let cell = |c: &String| if c.trim().is_empty() { "#none".to_owned() } else { c.trim().to_owned() };
        match (name, delim) {
            (_, Some(d)) => {
                let body: Vec<String> = rows.iter().map(|r| r.iter().map(cell).collect::<Vec<_>>().join(", ")).collect();
                format!("mat(delim: {d}, {})", body.join("; "))
            }
            ("cases", _) => {
                let body: Vec<String> = rows.iter().map(|r| r.iter().map(|c| c.trim().to_owned()).collect::<Vec<_>>().join(" & ")).collect();
                format!("cases({})", body.join(", "))
            }
            _ => {
                // align, aligned, gather, eqnarray, split : lignes avec points d'alignement.
                rows.iter().map(|r| r.iter().map(|c| c.trim().to_owned()).collect::<Vec<_>>().join(" & ")).collect::<Vec<_>>().join(" \\ ")
            }
        }
    }

    fn command(&mut self, c: &str) -> String {
        if let Some(s) = symbol(c) {
            return format!("{s} ");
        }
        if FUNCS.contains(&c) {
            return format!("{c} ");
        }
        match c {
            "frac" | "dfrac" | "tfrac" | "cfrac" => {
                let a = self.arg();
                let b = self.arg();
                format!("frac({a}, {b}) ")
            }
            "binom" | "dbinom" | "tbinom" => {
                let a = self.arg();
                let b = self.arg();
                format!("binom({a}, {b}) ")
            }
            "sqrt" => match self.opt_arg() {
                Some(n) => {
                    let x = self.arg();
                    format!("root({}, {x}) ", n.trim())
                }
                None => format!("sqrt({}) ", self.arg()),
            },
            "overline" => format!("overline({}) ", self.arg()),
            "underline" => format!("underline({}) ", self.arg()),
            "hat" | "widehat" => format!("hat({}) ", self.arg()),
            "bar" => format!("macron({}) ", self.arg()),
            "vec" | "overrightarrow" => format!("arrow({}) ", self.arg()),
            "dot" => format!("dot({}) ", self.arg()),
            "ddot" => format!("dot.double({}) ", self.arg()),
            "tilde" | "widetilde" => format!("tilde({}) ", self.arg()),
            "check" => format!("caron({}) ", self.arg()),
            "acute" => format!("acute({}) ", self.arg()),
            "grave" => format!("grave({}) ", self.arg()),
            "breve" => format!("breve({}) ", self.arg()),
            "overbrace" | "underbrace" => {
                let x = self.arg();
                let script = match self.peek() {
                    Some(Tok::Sup) | Some(Tok::Sub) => {
                        self.pos += 1;
                        Some(self.arg())
                    }
                    _ => None,
                };
                match script {
                    Some(s) => format!("{c}({x}, {s}) "),
                    None => format!("{c}({x}) "),
                }
            }
            "mathbb" => format!("bb({}) ", self.arg()),
            "mathbf" | "boldsymbol" | "bm" => format!("bold({}) ", self.arg()),
            "mathit" => format!("italic({}) ", self.arg()),
            "mathrm" => format!("upright({}) ", self.arg()),
            "mathcal" => format!("cal({}) ", self.arg()),
            "mathfrak" => format!("frak({}) ", self.arg()),
            "mathsf" => format!("sans({}) ", self.arg()),
            "mathtt" => format!("mono({}) ", self.arg()),
            "text" | "textrm" | "mbox" | "textnormal" | "mathrm{}" => format!("{} ", quote(&self.raw_text())),
            "textbf" => format!("bold({}) ", quote(&self.raw_text())),
            "textit" => format!("italic({}) ", quote(&self.raw_text())),
            "operatorname" => format!("op({}) ", quote(&self.raw_text())),
            "left" => {
                let open = self.delim();
                let mut inner = String::new();
                loop {
                    match self.peek() {
                        None => break,
                        Some(Tok::Cmd(x)) if x == "right" => {
                            self.pos += 1;
                            break;
                        }
                        _ => inner.push_str(&self.atom_with_scripts().unwrap_or_default()),
                    }
                }
                let close = self.delim();
                let open = if open.is_empty() { "#none".to_owned() } else { open };
                let close = if close.is_empty() { "#none".to_owned() } else { close };
                if open == "#none" || close == "#none" {
                    // Délimiteur invisible : lr() n'accepte pas #none, on garde le côté visible.
                    let o = if open == "#none" { String::new() } else { open };
                    let c2 = if close == "#none" { String::new() } else { close };
                    format!("{o} {} {c2} ", inner.trim())
                } else {
                    format!("lr({open} {} {close}) ", inner.trim())
                }
            }
            "right" | "big" | "Big" | "bigg" | "Bigg" | "bigl" | "bigr" | "Bigl" | "Bigr" | "displaystyle" | "textstyle" | "limits"
            | "nolimits" | "!" | "middle" => String::new(),
            "begin" => {
                let name = self.raw_text();
                if name == "array" && self.peek() == Some(&Tok::Open) {
                    let _ = self.raw_text();
                }
                format!("{} ", self.env(name.trim_end_matches('*')))
            }
            "," => "thin ".into(),
            ":" | ">" => "med ".into(),
            ";" => "thick ".into(),
            " " => "space ".into(),
            "quad" => "quad ".into(),
            "qquad" => "wide ".into(),
            "{" => "\\{ ".into(),
            "}" => "\\} ".into(),
            "%" => "% ".into(),
            "$" => "\\$ ".into(),
            "#" => "\\# ".into(),
            "_" => "\\_ ".into(),
            "&" => "\\& ".into(),
            "|" => "‖ ".into(),
            other => {
                self.errors.push(format!("commande inconnue \\{other}"));
                format!("{} ", quote(&format!("\\{other}")))
            }
        }
    }

    fn atom(&mut self) -> Option<String> {
        let t = self.next()?;
        Some(match t {
            Tok::Open => format!("({}) ", self.seq(true)),
            Tok::Close => String::new(),
            Tok::Ch(c) => match c {
                'a'..='z' | 'A'..='Z' => format!("{c} "),
                '0'..='9' | '.' => {
                    // Un nombre suivi d'une lettre : espace (« 4ac » → « 4 a c »).
                    let more = matches!(self.peek(), Some(Tok::Ch(d)) if d.is_ascii_digit() || *d == '.');
                    if more {
                        c.to_string()
                    } else {
                        format!("{c} ")
                    }
                }
                '/' => "\\/ ".into(),
                '"' => "\\\" ".into(),
                '#' | '$' | '\\' | '@' | '`' => format!("\\{c} "),
                '~' => "space ".into(),
                '\'' => "' ".into(),
                c => format!("{c} "),
            },
            Tok::Cmd(c) => self.command(&c),
            Tok::Sup | Tok::Sub => String::new(),
            Tok::Amp => "& ".into(),
            Tok::NewRow => "\\ ".into(),
            Tok::Raw(r) => format!("{} ", quote(&r)),
        })
    }

    fn atom_with_scripts(&mut self) -> Option<String> {
        let mut base = self.atom()?;
        loop {
            match self.peek() {
                Some(Tok::Sup) | Some(Tok::Sub) => {
                    let sup = self.next() == Some(Tok::Sup);
                    let a = self.arg();
                    let a = a.trim();
                    let wrapped = if a.chars().count() <= 1 || a.chars().all(|c| c.is_ascii_digit()) { a.to_owned() } else { format!("({a})") };
                    let base_t = base.trim_end().to_owned();
                    base = format!("{base_t}{}{wrapped} ", if sup { "^" } else { "_" });
                }
                _ => return Some(base),
            }
        }
    }

    /// Suite d'atomes jusqu'à `}` (si `in_group`) ou la fin.
    fn seq(&mut self, in_group: bool) -> String {
        let mut out = String::new();
        while let Some(t) = self.peek() {
            if *t == Tok::Close {
                self.pos += 1;
                if in_group {
                    break;
                }
                continue;
            }
            // Un indice ou exposant sans base.
            if matches!(t, Tok::Sup | Tok::Sub) {
                out.push_str("zws");
                let base = std::mem::take(&mut out);
                out = base;
                let sup = self.next() == Some(Tok::Sup);
                let a = self.arg();
                let _ = write!(out, "{}({}) ", if sup { "^" } else { "_" }, a.trim());
                continue;
            }
            if let Some(a) = self.atom_with_scripts() {
                out.push_str(&a);
            }
        }
        out.trim().to_owned()
    }
}

/// Convertit une formule LaTeX (mode mathématique, sans `$`) en syntaxe mathématique Typst.
/// Renvoie aussi les avertissements (commandes inconnues, rendues en texte).
pub fn latex_to_typst(latex: &str) -> (String, Vec<String>) {
    let src = latex.trim().trim_start_matches("$$").trim_end_matches("$$").trim_matches('$');
    let src = src.trim_start_matches("\\[").trim_end_matches("\\]");
    let mut c = Conv { toks: lex(src), pos: 0, errors: Vec::new() };
    let s = c.seq(false);
    (s, c.errors)
}

// ------------------------------------------------------------ rendu Typst

/// Moteur de rendu des formules (cache par source, taille et couleur).
#[derive(Default)]
pub struct MathRenderer {
    cache: std::collections::HashMap<(String, u32, Color), Result<MathLayout, MathError>>,
    #[cfg(feature = "math")]
    imp: Option<imp::Typst>,
    /// Génération des polices du cache.
    generation: u64,
}

impl std::fmt::Debug for MathRenderer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MathRenderer").field("cached", &self.cache.len()).finish()
    }
}

impl MathRenderer {
    /// Moteur vide (la police est chargée au premier rendu).
    pub fn new() -> Self {
        Self::default()
    }

    /// Met en page `latex` à la taille `size` (points), couleur `color`.
    pub fn render(&mut self, latex: &str, size: f32, color: Color) -> Result<MathLayout, MathError> {
        let g = crate::fonts::fonts_generation();
        if g != self.generation {
            // Une police a été enregistrée (Web) : la police mathématique est peut-être là.
            self.cache.clear();
            #[cfg(feature = "math")]
            {
                self.imp = None;
            }
            self.generation = g;
        }
        let key = (latex.to_owned(), size.to_bits(), color);
        if let Some(r) = self.cache.get(&key) {
            return r.clone();
        }
        let r = self.render_uncached(latex, size, color);
        if r == Err(MathError::FontMissing) {
            return r;
        }
        if self.cache.len() > 512 {
            self.cache.clear();
        }
        self.cache.insert(key, r.clone());
        r
    }

    #[cfg(feature = "math")]
    fn render_uncached(&mut self, latex: &str, size: f32, color: Color) -> Result<MathLayout, MathError> {
        let (typ, _warnings) = latex_to_typst(latex);
        if self.imp.is_none() {
            self.imp = imp::Typst::new();
        }
        let t = self.imp.as_ref().ok_or(MathError::FontMissing)?;
        let mut out = t.render(&typ, size, color)?;
        out.typst = typ;
        Ok(out)
    }

    #[cfg(not(feature = "math"))]
    fn render_uncached(&mut self, _latex: &str, _size: f32, _color: Color) -> Result<MathLayout, MathError> {
        Err(MathError::Unavailable)
    }
}

#[cfg(feature = "math")]
mod imp {
    use nb_model::values::{Color, Point};
    use parley::fontique::Blob;
    use parley::FontData;
    use typst::diag::{FileError, FileResult};
    use typst::foundations::{Bytes, Datetime};
    use typst::layout::{Frame, FrameItem, Transform};
    use typst::syntax::{FileId, Source};
    use typst::text::{Font, FontBook};
    use typst::utils::LazyHash;
    use typst::visualize::{CurveItem, Geometry, Paint};
    use typst::{Library, LibraryExt, World};
    use typst_layout::PagedDocument;

    use super::{MathError, MathLayout};
    use crate::display::{DisplayItem, DisplayList, GlyphRunItem, PathCmd, PositionedGlyph};
    use crate::fonts::FontKey;

    pub(super) struct Typst {
        library: LazyHash<Library>,
        book: LazyHash<FontBook>,
        font: Font,
        data: FontData,
    }

    struct MathWorld<'a> {
        t: &'a Typst,
        source: Source,
    }

    impl World for MathWorld<'_> {
        fn library(&self) -> &LazyHash<Library> {
            &self.t.library
        }
        fn book(&self) -> &LazyHash<FontBook> {
            &self.t.book
        }
        fn main(&self) -> FileId {
            self.source.id()
        }
        fn source(&self, id: FileId) -> FileResult<Source> {
            if id == self.source.id() {
                Ok(self.source.clone())
            } else {
                Err(FileError::AccessDenied)
            }
        }
        fn file(&self, _id: FileId) -> FileResult<Bytes> {
            Err(FileError::AccessDenied)
        }
        fn font(&self, index: usize) -> Option<Font> {
            (index == 0).then(|| self.t.font.clone())
        }
        fn today(&self, _offset: Option<typst::foundations::Duration>) -> Option<Datetime> {
            None
        }
    }

    fn color_of(p: &Paint, fallback: Color) -> Color {
        match p {
            Paint::Solid(c) => {
                let [r, g, b, a] = c.to_vec4_u8();
                Color { r, g, b, a }
            }
            _ => fallback,
        }
    }

    impl Typst {
        pub(super) fn new() -> Option<Self> {
            let blob = math_font()?;
            let font = Font::new(Bytes::new(BlobBytes(blob.clone())), 0)?;
            let book = FontBook::from_fonts([&font]);
            Some(Typst {
                library: LazyHash::new(<Library as LibraryExt>::default()),
                book: LazyHash::new(book),
                font,
                data: FontData::new(blob, 0),
            })
        }

        pub(super) fn render(&self, math: &str, size: f32, color: Color) -> Result<MathLayout, MathError> {
            let src = format!(
                "#set page(width: auto, height: auto, margin: 0pt, fill: none)\n\
                 #set text(font: \"Libertinus Math\", size: {size}pt, fill: rgb({}, {}, {}, {}))\n\
                 #show math.equation: set text(font: \"Libertinus Math\")\n\
                 $ {math} $\n",
                color.r, color.g, color.b, color.a
            );
            let world = MathWorld { t: self, source: Source::detached(src) };
            let doc: PagedDocument = typst::compile::<PagedDocument>(&world)
                .output
                .map_err(|errs| MathError::Layout(errs.iter().map(|e| e.message.to_string()).collect::<Vec<_>>().join("; ")))?;
            let page = doc.pages().first().ok_or_else(|| MathError::Layout("aucune page".into()))?;
            let mut list = DisplayList::new();
            self.walk(&page.frame, Transform::identity(), color, &mut list);
            let f = &page.frame;
            Ok(MathLayout {
                display: list,
                width: f.width().to_pt() as f32,
                height: f.height().to_pt() as f32,
                baseline: f.baseline().to_pt() as f32,
                typst: String::new(),
            })
        }

        fn walk(&self, frame: &Frame, ts: Transform, color: Color, out: &mut DisplayList) {
            let ap = |ts: &Transform, x: f64, y: f64| -> Point {
                let px = ts.sx.get() * x + ts.kx.get() * y + ts.tx.to_pt();
                let py = ts.ky.get() * x + ts.sy.get() * y + ts.ty.to_pt();
                Point::new(px as f32, py as f32)
            };
            for (pos, item) in frame.items() {
                let (x, y) = (pos.x.to_pt(), pos.y.to_pt());
                match item {
                    FrameItem::Group(g) => {
                        let t = ts.pre_concat(Transform::translate(pos.x, pos.y)).pre_concat(g.transform);
                        self.walk(&g.frame, t, color, out);
                    }
                    FrameItem::Text(text) => {
                        let size = text.size.to_pt();
                        let mut gx = x;
                        let mut glyphs = Vec::new();
                        for g in &text.glyphs {
                            let ox = g.x_offset.at(text.size).to_pt();
                            let oy = g.y_offset.at(text.size).to_pt();
                            let p = ap(&ts, gx + ox, y - oy);
                            glyphs.push(PositionedGlyph { id: g.id as u32, x: p.x, y: p.y });
                            gx += g.x_advance.at(text.size).to_pt();
                        }
                        let scale = (ts.sx.get() * ts.sy.get()).abs().sqrt();
                        out.push(DisplayItem::Glyphs(GlyphRunItem {
                            font_key: FontKey::of(&self.data),
                            font: self.data.clone(),
                            font_size: (size * scale) as f32,
                            normalized_coords: Vec::new(),
                            embolden: false,
                            skew: None,
                            color: color_of(&text.fill, color),
                            glyphs,
                        }));
                    }
                    FrameItem::Shape(shape, _) => {
                        let fill = shape.fill.as_ref().map(|p| color_of(p, color));
                        let stroke = shape.stroke.as_ref().map(|s| (color_of(&s.paint, color), s.thickness.to_pt() as f32));
                        let cmds: Vec<PathCmd> = match &shape.geometry {
                            Geometry::Line(to) => vec![PathCmd::MoveTo(ap(&ts, x, y)), PathCmd::LineTo(ap(&ts, x + to.x.to_pt(), y + to.y.to_pt()))],
                            Geometry::Rect(s) => {
                                let (w, h) = (s.x.to_pt(), s.y.to_pt());
                                vec![
                                    PathCmd::MoveTo(ap(&ts, x, y)),
                                    PathCmd::LineTo(ap(&ts, x + w, y)),
                                    PathCmd::LineTo(ap(&ts, x + w, y + h)),
                                    PathCmd::LineTo(ap(&ts, x, y + h)),
                                    PathCmd::Close,
                                ]
                            }
                            Geometry::Curve(c) => c
                                .0
                                .iter()
                                .map(|it| match it {
                                    CurveItem::Move(p) => PathCmd::MoveTo(ap(&ts, x + p.x.to_pt(), y + p.y.to_pt())),
                                    CurveItem::Line(p) => PathCmd::LineTo(ap(&ts, x + p.x.to_pt(), y + p.y.to_pt())),
                                    CurveItem::Cubic(a, b, p) => PathCmd::CubicTo(
                                        ap(&ts, x + a.x.to_pt(), y + a.y.to_pt()),
                                        ap(&ts, x + b.x.to_pt(), y + b.y.to_pt()),
                                        ap(&ts, x + p.x.to_pt(), y + p.y.to_pt()),
                                    ),
                                    CurveItem::Close => PathCmd::Close,
                                })
                                .collect(),
                        };
                        if let Some(c) = fill {
                            out.push(DisplayItem::Path { cmds: cmds.clone(), color: c, stroke: None });
                        }
                        if let Some((c, w)) = stroke {
                            out.push(DisplayItem::Path { cmds, color: c, stroke: Some(w) });
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// Octets d'une police partagée pour Typst.
    struct BlobBytes(Blob<u8>);

    impl AsRef<[u8]> for BlobBytes {
        fn as_ref(&self) -> &[u8] {
            self.0.data()
        }
    }

    /// Police mathématique : embarquée, sinon le paquet `math` enregistré à l'exécution.
    fn math_font() -> Option<Blob<u8>> {
        #[cfg(feature = "embedded-fonts")]
        {
            Some(Blob::new(std::sync::Arc::new(crate::fonts::MATH_FONT)))
        }
        #[cfg(not(feature = "embedded-fonts"))]
        {
            crate::fonts::pack_font_data(crate::fonts::FontPack::Math)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversion() {
        let t = |s: &str| latex_to_typst(s).0;
        assert_eq!(t(r"\frac{a}{b}"), "frac(a, b)");
        assert_eq!(t(r"x^2 + y_{i+1}"), "x^2 + y_(i + 1)");
        assert_eq!(t(r"\sqrt[3]{x}"), "root(3, x)");
        assert_eq!(t(r"\alpha \leq \beta"), "α ≤ β");
        assert_eq!(t(r"\sum_{i=1}^{n} i"), "∑_(i = 1)^n i");
        assert_eq!(t(r"\text{si } x"), "\"si \" x");
        assert_eq!(t(r"\begin{pmatrix} 1 & 2 \\ 3 & 4 \end{pmatrix}"), "mat(delim: \"(\", 1, 2; 3, 4)");
        assert_eq!(t(r"\left( \frac{1}{2} \right)"), "lr(( frac(1, 2) ))");
        assert_eq!(t(r"\mathbb{R}"), "bb(R)");
        assert!(!latex_to_typst(r"\foo").1.is_empty());
    }
}
