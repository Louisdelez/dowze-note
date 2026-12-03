//! Coloration syntaxique des blocs de code (27 entrées : 26 langages + texte brut).
//!
//! Grammaires Sublime Text de syntect, complétées par celles de `two-face` (TypeScript,
//! Kotlin, Swift…). Le moteur d'expressions rationnelles est `fancy-regex` (pur Rust), ce qui
//! permet la compilation en wasm32 (Oniguruma, en C, ne le permettrait pas simplement).
//! Les couleurs viennent d'un thème clair défini ici (portées TextMate → palette), pas d'un
//! fichier `.tmTheme`.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::sync::Arc;

use nb_model::values::Color;

/// Langage de bloc de code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodeLanguage {
    /// Identifiant stocké dans `ParagraphStyle::code_language`.
    pub id: &'static str,
    /// Libellé du sélecteur.
    pub label: &'static str,
    /// Nom de la grammaire syntect (vide = texte brut).
    pub grammar: &'static str,
    /// Alias acceptés après « ``` ».
    pub aliases: &'static [&'static str],
}

/// Langages proposés, triés par identifiant comme le sélecteur Web.
pub const CODE_LANGUAGES: [CodeLanguage; 27] = [
    CodeLanguage { id: "bash", label: "Bash/Shell", grammar: "Bourne Again Shell (bash)", aliases: &["sh", "shell", "zsh", "console"] },
    CodeLanguage { id: "c", label: "C", grammar: "C", aliases: &["h"] },
    CodeLanguage { id: "cpp", label: "C++", grammar: "C++", aliases: &["c++", "cc", "cxx", "hpp"] },
    CodeLanguage { id: "csharp", label: "C#", grammar: "C#", aliases: &["c#", "cs"] },
    CodeLanguage { id: "css", label: "CSS", grammar: "CSS", aliases: &[] },
    CodeLanguage { id: "go", label: "Go", grammar: "Go", aliases: &["golang"] },
    CodeLanguage { id: "haskell", label: "Haskell", grammar: "Haskell", aliases: &["hs"] },
    CodeLanguage { id: "html", label: "HTML", grammar: "HTML", aliases: &["xml", "htm"] },
    CodeLanguage { id: "java", label: "Java", grammar: "Java", aliases: &[] },
    CodeLanguage { id: "javascript", label: "JavaScript", grammar: "JavaScript", aliases: &["js", "jsx", "mjs"] },
    CodeLanguage { id: "json", label: "JSON", grammar: "JSON", aliases: &[] },
    CodeLanguage { id: "kotlin", label: "Kotlin", grammar: "Kotlin", aliases: &["kt", "kts"] },
    CodeLanguage { id: "lua", label: "Lua", grammar: "Lua", aliases: &[] },
    CodeLanguage { id: "markdown", label: "Markdown", grammar: "Markdown", aliases: &["md"] },
    CodeLanguage { id: "matlab", label: "MATLAB", grammar: "MATLAB", aliases: &[] },
    CodeLanguage { id: "objectivec", label: "Objective-C", grammar: "Objective-C", aliases: &["objc", "objective-c", "obj-c"] },
    CodeLanguage { id: "ocaml", label: "OCaml", grammar: "OCaml", aliases: &["ml"] },
    CodeLanguage { id: "php", label: "PHP", grammar: "PHP", aliases: &[] },
    CodeLanguage { id: "plaintext", label: "Texte brut", grammar: "", aliases: &["text", "txt", "plain"] },
    CodeLanguage { id: "python", label: "Python", grammar: "Python", aliases: &["py", "python3"] },
    CodeLanguage { id: "r", label: "R", grammar: "R", aliases: &[] },
    CodeLanguage { id: "racket", label: "Racket", grammar: "Racket", aliases: &["rkt", "scheme"] },
    CodeLanguage { id: "ruby", label: "Ruby", grammar: "Ruby", aliases: &["rb"] },
    CodeLanguage { id: "rust", label: "Rust", grammar: "Rust", aliases: &["rs"] },
    CodeLanguage { id: "sql", label: "SQL", grammar: "SQL", aliases: &[] },
    CodeLanguage { id: "swift", label: "Swift", grammar: "Swift", aliases: &[] },
    CodeLanguage { id: "typescript", label: "TypeScript", grammar: "TypeScript", aliases: &["ts", "tsx"] },
];

/// Langage pour un identifiant, un alias ou un libellé (insensible à la casse).
pub fn resolve_language(input: &str) -> Option<&'static CodeLanguage> {
    let s = input.trim().to_lowercase();
    CODE_LANGUAGES
        .iter()
        .find(|l| l.id == s || l.label.to_lowercase() == s || l.aliases.contains(&s.as_str()))
}

/// Normalise une saisie « ```langage » : identifiant connu, ou la saisie conservée telle quelle
/// (un langage inconnu est gardé et s'ajoute à la liste, sans coloration).
pub fn normalize_language(input: &str) -> Option<String> {
    let t = input.trim();
    if t.is_empty() {
        return None;
    }
    Some(resolve_language(t).map_or_else(|| t.to_lowercase(), |l| l.id.to_owned()))
}

/// Segment coloré d'une ligne (rangs de caractères relatifs à la ligne).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SyntaxSpan {
    /// Plage de caractères.
    pub range: Range<usize>,
    /// Couleur.
    pub color: Color,
}

/// Palette du thème clair.
pub mod palette {
    use nb_model::values::Color;
    /// Commentaires.
    pub const COMMENT: Color = Color::rgb(0x6a, 0x73, 0x7d);
    /// Mots-clés.
    pub const KEYWORD: Color = Color::rgb(0xd7, 0x3a, 0x49);
    /// Chaînes.
    pub const STRING: Color = Color::rgb(0x03, 0x2f, 0x62);
    /// Nombres et constantes.
    pub const CONSTANT: Color = Color::rgb(0x00, 0x5c, 0xc5);
    /// Fonctions.
    pub const FUNCTION: Color = Color::rgb(0x6f, 0x42, 0xc1);
    /// Types.
    pub const TYPE: Color = Color::rgb(0xb3, 0x52, 0x00);
    /// Balises.
    pub const TAG: Color = Color::rgb(0x22, 0x86, 0x3a);
    /// Paramètres et variables spéciales.
    pub const PARAM: Color = Color::rgb(0xe3, 0x62, 0x09);
}

/// Colorateur avec cache par bloc.
#[derive(Default)]
pub struct CodeHighlighter {
    cache: HashMap<u64, Arc<Vec<Vec<SyntaxSpan>>>>,
}

impl std::fmt::Debug for CodeHighlighter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CodeHighlighter").field("cached_blocks", &self.cache.len()).finish()
    }
}

impl CodeHighlighter {
    /// Colore les lignes d'un bloc ; une entrée par ligne.
    pub fn highlight(&mut self, language: Option<&str>, lines: &[&str]) -> Vec<Vec<SyntaxSpan>> {
        let Some(lang) = language.and_then(resolve_language).filter(|l| !l.grammar.is_empty()) else {
            return vec![Vec::new(); lines.len()];
        };
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (lang.id, lines).hash(&mut h);
        let key = h.finish();
        if let Some(v) = self.cache.get(&key) {
            return (**v).clone();
        }
        let out = highlight_impl(lang.grammar, lines);
        if self.cache.len() > 256 {
            self.cache.clear();
        }
        self.cache.insert(key, Arc::new(out.clone()));
        out
    }

    /// Vrai si la grammaire du langage est disponible.
    pub fn supports(language: &str) -> bool {
        resolve_language(language).is_some_and(|l| l.grammar.is_empty() || grammar_available(l.grammar))
    }
}

#[cfg(feature = "highlight")]
mod imp {
    use std::str::FromStr;
    use std::sync::OnceLock;

    use syntect::easy::HighlightLines;
    use syntect::highlighting::{Color as SColor, ScopeSelectors, StyleModifier, Theme, ThemeItem, ThemeSettings};
    use syntect::parsing::SyntaxSet;

    use super::{palette, SyntaxSpan};
    use nb_model::values::Color;

    const DEFAULT_FG: SColor = SColor { r: 1, g: 2, b: 3, a: 255 };

    pub(super) fn syntaxes() -> &'static SyntaxSet {
        static SET: OnceLock<SyntaxSet> = OnceLock::new();
        SET.get_or_init(two_face::syntax::extra_newlines)
    }

    fn theme() -> &'static Theme {
        static THEME: OnceLock<Theme> = OnceLock::new();
        THEME.get_or_init(|| {
            let c = |c: Color| SColor { r: c.r, g: c.g, b: c.b, a: 255 };
            let rules: &[(&str, Color)] = &[
                ("comment, punctuation.definition.comment", palette::COMMENT),
                ("string, string.quoted, punctuation.definition.string", palette::STRING),
                ("constant.numeric, constant.language, constant.character, support.constant, constant.other", palette::CONSTANT),
                ("keyword, storage, storage.type, storage.modifier, keyword.operator.word, keyword.control", palette::KEYWORD),
                ("entity.name.function, support.function, meta.function-call variable.function, variable.function", palette::FUNCTION),
                ("entity.name.type, entity.name.class, entity.name.struct, entity.name.enum, support.type, support.class, entity.other.inherited-class", palette::TYPE),
                ("entity.name.tag, markup.heading", palette::TAG),
                ("variable.parameter, variable.language, entity.other.attribute-name", palette::PARAM),
            ];
            let mut t = Theme {
                name: Some("Dowze Note clair".into()),
                author: None,
                settings: ThemeSettings { foreground: Some(DEFAULT_FG), ..Default::default() },
                scopes: Vec::new(),
            };
            for (sel, color) in rules {
                if let Ok(scope) = ScopeSelectors::from_str(sel) {
                    t.scopes.push(ThemeItem {
                        scope,
                        style: StyleModifier { foreground: Some(c(*color)), background: None, font_style: None },
                    });
                }
            }
            t
        })
    }

    pub(super) fn highlight(grammar: &str, lines: &[&str]) -> Vec<Vec<SyntaxSpan>> {
        let set = syntaxes();
        let Some(syntax) = set.find_syntax_by_name(grammar) else {
            return vec![Vec::new(); lines.len()];
        };
        let mut hl = HighlightLines::new(syntax, theme());
        let mut out = Vec::with_capacity(lines.len());
        for line in lines {
            let with_nl = format!("{line}\n");
            let mut spans: Vec<SyntaxSpan> = Vec::new();
            if let Ok(regions) = hl.highlight_line(&with_nl, set) {
                let mut pos = 0usize;
                for (style, text) in regions {
                    let n = text.trim_end_matches('\n').chars().count();
                    let fg = style.foreground;
                    if n > 0 && fg != DEFAULT_FG {
                        let color = Color::rgb(fg.r, fg.g, fg.b);
                        match spans.last_mut() {
                            Some(s) if s.range.end == pos && s.color == color => s.range.end = pos + n,
                            _ => spans.push(SyntaxSpan { range: pos..pos + n, color }),
                        }
                    }
                    pos += n;
                }
            }
            out.push(spans);
        }
        out
    }
}

#[cfg(feature = "highlight")]
fn highlight_impl(grammar: &str, lines: &[&str]) -> Vec<Vec<SyntaxSpan>> {
    imp::highlight(grammar, lines)
}

#[cfg(not(feature = "highlight"))]
fn highlight_impl(_grammar: &str, lines: &[&str]) -> Vec<Vec<SyntaxSpan>> {
    vec![Vec::new(); lines.len()]
}

#[cfg(feature = "highlight")]
fn grammar_available(grammar: &str) -> bool {
    imp::syntaxes().find_syntax_by_name(grammar).is_some()
}

#[cfg(not(feature = "highlight"))]
fn grammar_available(_grammar: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aliases() {
        assert_eq!(resolve_language("py").unwrap().id, "python");
        assert_eq!(resolve_language("C#").unwrap().id, "csharp");
        assert_eq!(normalize_language("Brainfuck").as_deref(), Some("brainfuck"));
        assert_eq!(normalize_language("ts").as_deref(), Some("typescript"));
    }

    #[cfg(feature = "highlight")]
    #[test]
    fn all_grammars_available() {
        let missing: Vec<_> = CODE_LANGUAGES.iter().filter(|l| !CodeHighlighter::supports(l.id)).map(|l| l.grammar).collect();
        assert!(missing.is_empty(), "grammaires absentes : {missing:?}");
    }

    #[cfg(feature = "highlight")]
    #[test]
    fn rust_keywords_colored() {
        let mut h = CodeHighlighter::default();
        let out = h.highlight(Some("rust"), &["fn main() { let x = 42; // ok", "}"]);
        assert_eq!(out.len(), 2);
        let kw = out[0].iter().find(|s| s.range.start == 0).expect("fn coloré");
        assert_eq!(kw.color, palette::KEYWORD);
        assert!(out[0].iter().any(|s| s.color == palette::COMMENT));
        assert!(out[0].iter().any(|s| s.color == palette::CONSTANT));
    }
}
