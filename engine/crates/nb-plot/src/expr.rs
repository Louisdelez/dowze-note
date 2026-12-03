//! Analyseur d'expressions d'une variable (`x`) écrit pour Dowze Note.
//!
//! Accepte la saisie au clavier et la sortie de la reconnaissance :
//!
//! * formes `expr`, `y = expr`, `f(x) = expr`, `g(x)=…` ;
//! * opérateurs `+ - * / ^`, `**`, unaires `±`, `!` (factorielle), `|x|` (valeur absolue) ;
//! * **multiplication implicite** : `2x`, `2(x+1)`, `(x+1)(x-1)`, `3sin x`, `2pi`, `x y` → `x·y` ;
//! * Unicode : `×`, `·`, `÷`, `−`, `√`, `π`, `²`, `³`, `⁻¹`… ;
//! * constantes `pi`, `π`, `e`, `tau`, `τ`, `phi` ; fonctions usuelles (`sin`, `cos`, `tan`,
//!   `sec`, `csc`, `cot`, `asin`/`arcsin`, `sinh`…, `sqrt`, `cbrt`, `abs`, `ln`, `log` (base 10),
//!   `log2`, `exp`, `floor`, `ceil`, `round`, `sign`, `min`, `max`, `mod`, `root(x, n)`) ;
//! * `sin x` sans parenthèses (l'argument est le facteur suivant), `sin^2 x` = `(sin x)^2`.

use std::fmt;

/// Erreur d'analyse (position en caractères).
#[derive(Clone, Debug, PartialEq)]
pub struct ParseError {
    pub pos: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (caractère {})", self.message, self.pos)
    }
}

impl std::error::Error for ParseError {}

/// Fonction d'une variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Func {
    Sin,
    Cos,
    Tan,
    Sec,
    Csc,
    Cot,
    Asin,
    Acos,
    Atan,
    Sinh,
    Cosh,
    Tanh,
    Sqrt,
    Cbrt,
    Abs,
    Ln,
    Log10,
    Log2,
    Exp,
    Floor,
    Ceil,
    Round,
    Sign,
}

/// Fonction de deux variables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Func2 {
    Min,
    Max,
    Mod,
    Root,
    Log,
    Atan2,
}

/// Arbre d'expression.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Num(f64),
    X,
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Fact(Box<Expr>),
    Call(Func, Box<Expr>),
    Call2(Func2, Box<Expr>, Box<Expr>),
}

fn gamma(x: f64) -> f64 {
    // Lanczos (g = 7, n = 9).
    const G: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        std::f64::consts::PI / ((std::f64::consts::PI * x).sin() * gamma(1.0 - x))
    } else {
        let x = x - 1.0;
        let mut a = G[0];
        let t = x + 7.5;
        for (i, g) in G.iter().enumerate().skip(1) {
            a += g / (x + i as f64);
        }
        (2.0 * std::f64::consts::PI).sqrt() * t.powf(x + 0.5) * (-t).exp() * a
    }
}

impl Expr {
    /// Valeur en `x` (`NaN` hors du domaine).
    pub fn eval(&self, x: f64) -> f64 {
        use Expr::*;
        match self {
            Num(v) => *v,
            X => x,
            Neg(a) => -a.eval(x),
            Add(a, b) => a.eval(x) + b.eval(x),
            Sub(a, b) => a.eval(x) - b.eval(x),
            Mul(a, b) => a.eval(x) * b.eval(x),
            Div(a, b) => {
                let d = b.eval(x);
                if d == 0.0 {
                    // Division par zéro : infini signé (asymptote), NaN pour 0/0.
                    let n = a.eval(x);
                    if n == 0.0 || n.is_nan() {
                        f64::NAN
                    } else {
                        n.signum() * f64::INFINITY
                    }
                } else {
                    a.eval(x) / d
                }
            }
            Pow(a, b) => {
                let (base, e) = (a.eval(x), b.eval(x));
                if base < 0.0 && e.fract() != 0.0 {
                    // Racine impaire d'un négatif : x^(1/3) défini sur ℝ.
                    let inv = 1.0 / e;
                    if (inv.round() - inv).abs() < 1e-9 && (inv.round() as i64) % 2 != 0 {
                        return -(-base).powf(e);
                    }
                    return f64::NAN;
                }
                base.powf(e)
            }
            Fact(a) => {
                let v = a.eval(x);
                if v < 0.0 && v.fract() == 0.0 {
                    f64::NAN
                } else {
                    gamma(v + 1.0)
                }
            }
            Call(f, a) => {
                let v = a.eval(x);
                match f {
                    Func::Sin => v.sin(),
                    Func::Cos => v.cos(),
                    Func::Tan => v.tan(),
                    Func::Sec => 1.0 / v.cos(),
                    Func::Csc => 1.0 / v.sin(),
                    Func::Cot => 1.0 / v.tan(),
                    Func::Asin => v.asin(),
                    Func::Acos => v.acos(),
                    Func::Atan => v.atan(),
                    Func::Sinh => v.sinh(),
                    Func::Cosh => v.cosh(),
                    Func::Tanh => v.tanh(),
                    Func::Sqrt => {
                        if v < 0.0 {
                            f64::NAN
                        } else {
                            v.sqrt()
                        }
                    }
                    Func::Cbrt => v.cbrt(),
                    Func::Abs => v.abs(),
                    Func::Ln => {
                        if v < 0.0 {
                            f64::NAN
                        } else {
                            v.ln()
                        }
                    }
                    Func::Log10 => {
                        if v < 0.0 {
                            f64::NAN
                        } else {
                            v.log10()
                        }
                    }
                    Func::Log2 => {
                        if v < 0.0 {
                            f64::NAN
                        } else {
                            v.log2()
                        }
                    }
                    Func::Exp => v.exp(),
                    Func::Floor => v.floor(),
                    Func::Ceil => v.ceil(),
                    Func::Round => v.round(),
                    Func::Sign => {
                        if v == 0.0 {
                            0.0
                        } else {
                            v.signum()
                        }
                    }
                }
            }
            Call2(f, a, b) => {
                let (u, v) = (a.eval(x), b.eval(x));
                match f {
                    Func2::Min => u.min(v),
                    Func2::Max => u.max(v),
                    Func2::Mod => u.rem_euclid(v),
                    Func2::Root => Pow(Box::new(Num(u)), Box::new(Num(1.0 / v))).eval(0.0),
                    Func2::Log => u.ln() / v.ln(),
                    Func2::Atan2 => u.atan2(v),
                }
            }
        }
    }

    /// Vrai si l'expression dépend de `x`.
    pub fn uses_x(&self) -> bool {
        use Expr::*;
        match self {
            Num(_) => false,
            X => true,
            Neg(a) | Fact(a) | Call(_, a) => a.uses_x(),
            Add(a, b) | Sub(a, b) | Mul(a, b) | Div(a, b) | Pow(a, b) | Call2(_, a, b) => a.uses_x() || b.uses_x(),
        }
    }

    /// Vrai si l'expression peut produire des discontinuités par saut (`floor`, `ceil`,
    /// `round`, `sign`, `mod`) : l'échantillonnage coupe alors la courbe au lieu de la relier.
    pub fn has_steps(&self) -> bool {
        use Expr::*;
        match self {
            Num(_) | X => false,
            Call(f, a) => matches!(f, Func::Floor | Func::Ceil | Func::Round | Func::Sign) || a.has_steps(),
            Call2(f, a, b) => matches!(f, Func2::Mod) || a.has_steps() || b.has_steps(),
            Neg(a) | Fact(a) => a.has_steps(),
            Add(a, b) | Sub(a, b) | Mul(a, b) | Div(a, b) | Pow(a, b) => a.has_steps() || b.has_steps(),
        }
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use Expr::*;
        match self {
            Num(v) => {
                if (*v - std::f64::consts::PI).abs() < 1e-15 {
                    write!(f, "π")
                } else if (*v - std::f64::consts::E).abs() < 1e-15 {
                    write!(f, "e")
                } else {
                    write!(f, "{v}")
                }
            }
            X => write!(f, "x"),
            Neg(a) => write!(f, "(-{a})"),
            Add(a, b) => write!(f, "({a} + {b})"),
            Sub(a, b) => write!(f, "({a} - {b})"),
            Mul(a, b) => write!(f, "({a} * {b})"),
            Div(a, b) => write!(f, "({a} / {b})"),
            Pow(a, b) => write!(f, "({a} ^ {b})"),
            Fact(a) => write!(f, "({a})!"),
            Call(func, a) => write!(f, "{}({a})", format!("{func:?}").to_lowercase()),
            Call2(func, a, b) => write!(f, "{}({a}, {b})", format!("{func:?}").to_lowercase()),
        }
    }
}

// ------------------------------------------------------------------ lexique

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Op(char),
    LParen,
    RParen,
    Bar,
    Comma,
    Eq,
    End,
}

fn superscript(c: char) -> Option<char> {
    Some(match c {
        '⁰' => '0',
        '¹' => '1',
        '²' => '2',
        '³' => '3',
        '⁴' => '4',
        '⁵' => '5',
        '⁶' => '6',
        '⁷' => '7',
        '⁸' => '8',
        '⁹' => '9',
        '⁻' => '-',
        '⁺' => '+',
        '⁽' => '(',
        '⁾' => ')',
        'ˣ' => 'x',
        _ => return None,
    })
}

fn lex(src: &str) -> Result<Vec<(Tok, usize)>, ParseError> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let mut s = String::new();
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                s.push(chars[i]);
                i += 1;
            }
            // Exposant scientifique : 1e-3 (mais pas « 2e » = 2·e, ni « 2ex »).
            if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                let mut j = i + 1;
                if j < chars.len() && (chars[j] == '+' || chars[j] == '-') {
                    j += 1;
                }
                if j < chars.len() && chars[j].is_ascii_digit() {
                    s.push('e');
                    s.extend(&chars[i + 1..j]);
                    i = j;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        s.push(chars[i]);
                        i += 1;
                    }
                }
            }
            // Virgule décimale française « 2,5 » : seulement hors d'un appel à 2 arguments, on
            // la laisse donc au niveau de l'analyse (séparateur).
            let v = s.parse::<f64>().map_err(|_| ParseError { pos: start, message: format!("nombre invalide « {s} »") })?;
            out.push((Tok::Num(v), start));
            continue;
        }
        if c.is_alphabetic() && superscript(c).is_none() || c == '_' {
            let mut s = String::new();
            while i < chars.len() && (chars[i].is_alphanumeric() && superscript(chars[i]).is_none() || chars[i] == '_') {
                s.push(chars[i]);
                i += 1;
            }
            out.push((Tok::Ident(s), start));
            continue;
        }
        if let Some(sc) = superscript(c) {
            // Suite d'exposants : « x²³ » = x^(23), « x⁻¹ » = x^(-1).
            let mut s = String::new();
            s.push(sc);
            i += 1;
            while i < chars.len() {
                match superscript(chars[i]) {
                    Some(d) => {
                        s.push(d);
                        i += 1;
                    }
                    None => break,
                }
            }
            out.push((Tok::Op('^'), start));
            out.push((Tok::LParen, start));
            out.extend(lex(&s)?.into_iter().filter(|(t, _)| *t != Tok::End).map(|(t, _)| (t, start)));
            out.push((Tok::RParen, start));
            continue;
        }
        let tok = match c {
            '+' => Tok::Op('+'),
            '-' | '−' | '–' => Tok::Op('-'),
            '*' | '×' | '·' | '⋅' | '∙' => {
                if c == '*' && chars.get(i + 1) == Some(&'*') {
                    i += 1;
                    Tok::Op('^')
                } else {
                    Tok::Op('*')
                }
            }
            '/' | '÷' | '∕' => Tok::Op('/'),
            '^' => Tok::Op('^'),
            '!' => Tok::Op('!'),
            '√' => Tok::Ident("sqrt".into()),
            '∛' => Tok::Ident("cbrt".into()),
            '(' | '[' | '{' => Tok::LParen,
            ')' | ']' | '}' => Tok::RParen,
            '|' => Tok::Bar,
            ',' | ';' => Tok::Comma,
            '=' => Tok::Eq,
            _ => return Err(ParseError { pos: start, message: format!("caractère inattendu « {c} »") }),
        };
        out.push((tok, start));
        i += 1;
    }
    out.push((Tok::End, chars.len()));
    Ok(out)
}

fn func1(name: &str) -> Option<Func> {
    Some(match name {
        "sin" => Func::Sin,
        "cos" => Func::Cos,
        "tan" | "tg" => Func::Tan,
        "sec" => Func::Sec,
        "csc" | "cosec" => Func::Csc,
        "cot" | "cotan" | "cotg" => Func::Cot,
        "asin" | "arcsin" => Func::Asin,
        "acos" | "arccos" => Func::Acos,
        "atan" | "arctan" => Func::Atan,
        "sinh" | "sh" => Func::Sinh,
        "cosh" | "ch" => Func::Cosh,
        "tanh" | "th" => Func::Tanh,
        "sqrt" => Func::Sqrt,
        "cbrt" => Func::Cbrt,
        "abs" => Func::Abs,
        "ln" => Func::Ln,
        "log" | "lg" | "log10" => Func::Log10,
        "log2" | "lb" => Func::Log2,
        "exp" => Func::Exp,
        "floor" => Func::Floor,
        "ceil" => Func::Ceil,
        "round" => Func::Round,
        "sign" | "sgn" => Func::Sign,
        _ => return None,
    })
}

fn func2(name: &str) -> Option<Func2> {
    Some(match name {
        "min" => Func2::Min,
        "max" => Func2::Max,
        "mod" => Func2::Mod,
        "root" | "nroot" => Func2::Root,
        "logb" => Func2::Log,
        "atan2" => Func2::Atan2,
        _ => return None,
    })
}

fn constant(name: &str) -> Option<f64> {
    Some(match name {
        "pi" | "π" | "Pi" | "PI" => std::f64::consts::PI,
        "e" => std::f64::consts::E,
        "tau" | "τ" => std::f64::consts::TAU,
        "phi" | "φ" => 1.618_033_988_749_895,
        _ => return None,
    })
}

/// Découpe un identifiant collé (« xsinx », « pix », « 2xy ») en unités connues, du plus long
/// au plus court. `None` si un morceau n'est ni `x`, ni une constante, ni une fonction.
fn split_ident(s: &str) -> Option<Vec<String>> {
    if s.is_empty() {
        return Some(Vec::new());
    }
    if s == "x" || s == "X" || constant(s).is_some() || func1(s).is_some() || func2(s).is_some() {
        return Some(vec![s.to_owned()]);
    }
    let chars: Vec<char> = s.chars().collect();
    for len in (1..chars.len()).rev() {
        let head: String = chars[..len].iter().collect();
        if head == "x" || head == "X" || constant(&head).is_some() || func1(&head).is_some() || func2(&head).is_some() {
            let tail: String = chars[len..].iter().collect();
            if let Some(mut rest) = split_ident(&tail) {
                let mut v = vec![head];
                v.append(&mut rest);
                return Some(v);
            }
        }
    }
    None
}

struct Parser {
    toks: Vec<(Tok, usize)>,
    pos: usize,
    /// Profondeur de `|…|` ouverts : un `|` ferme alors au lieu d'ouvrir.
    bars: usize,
}

impl Parser {
    fn peek(&self) -> &Tok {
        &self.toks[self.pos].0
    }
    fn at(&self) -> usize {
        self.toks[self.pos].1
    }
    fn next(&mut self) -> Tok {
        let t = self.toks[self.pos].0.clone();
        if self.pos + 1 < self.toks.len() {
            self.pos += 1;
        }
        t
    }
    fn err<T>(&self, msg: impl Into<String>) -> Result<T, ParseError> {
        Err(ParseError { pos: self.at(), message: msg.into() })
    }

    fn expr(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.term()?;
        loop {
            match self.peek() {
                Tok::Op('+') => {
                    self.next();
                    lhs = Expr::Add(Box::new(lhs), Box::new(self.term()?));
                }
                Tok::Op('-') => {
                    self.next();
                    lhs = Expr::Sub(Box::new(lhs), Box::new(self.term()?));
                }
                _ => return Ok(lhs),
            }
        }
    }

    /// Vrai si le jeton courant commence un facteur (multiplication implicite).
    fn starts_factor(&self) -> bool {
        match self.peek() {
            Tok::Num(_) | Tok::Ident(_) | Tok::LParen => true,
            Tok::Bar => self.bars == 0,
            _ => false,
        }
    }

    fn term(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.unary()?;
        loop {
            match self.peek() {
                Tok::Op('*') => {
                    self.next();
                    lhs = Expr::Mul(Box::new(lhs), Box::new(self.unary()?));
                }
                Tok::Op('/') => {
                    self.next();
                    lhs = Expr::Div(Box::new(lhs), Box::new(self.unary()?));
                }
                _ if self.starts_factor() => {
                    lhs = Expr::Mul(Box::new(lhs), Box::new(self.power()?));
                }
                _ => return Ok(lhs),
            }
        }
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        match self.peek() {
            Tok::Op('-') => {
                self.next();
                Ok(Expr::Neg(Box::new(self.unary()?)))
            }
            Tok::Op('+') => {
                self.next();
                self.unary()
            }
            _ => self.power(),
        }
    }

    fn power(&mut self) -> Result<Expr, ParseError> {
        let base = self.postfix()?;
        if *self.peek() == Tok::Op('^') {
            self.next();
            // Associativité à droite ; `-` autorisé dans l'exposant : 2^-x.
            let e = self.unary_power()?;
            return Ok(Expr::Pow(Box::new(base), Box::new(e)));
        }
        Ok(base)
    }

    fn unary_power(&mut self) -> Result<Expr, ParseError> {
        match self.peek() {
            Tok::Op('-') => {
                self.next();
                Ok(Expr::Neg(Box::new(self.unary_power()?)))
            }
            Tok::Op('+') => {
                self.next();
                self.unary_power()
            }
            _ => self.power(),
        }
    }

    fn postfix(&mut self) -> Result<Expr, ParseError> {
        let mut e = self.atom()?;
        while *self.peek() == Tok::Op('!') {
            self.next();
            e = Expr::Fact(Box::new(e));
        }
        Ok(e)
    }

    /// Argument d'une fonction appelée sans parenthèses : `sin 2x` = sin(2x), `sin x + 1` =
    /// sin(x) + 1 (l'argument s'arrête au premier `+`/`-`).
    fn bare_arg(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.power()?;
        while self.starts_factor() && !matches!(self.peek(), Tok::Ident(s) if func1(s).is_some()) {
            lhs = Expr::Mul(Box::new(lhs), Box::new(self.power()?));
        }
        Ok(lhs)
    }

    fn atom(&mut self) -> Result<Expr, ParseError> {
        match self.next() {
            Tok::Num(v) => Ok(Expr::Num(v)),
            Tok::LParen => {
                let save = self.bars;
                self.bars = 0;
                let e = self.expr()?;
                self.bars = save;
                if self.next() != Tok::RParen {
                    return self.err("parenthèse fermante attendue");
                }
                Ok(e)
            }
            Tok::Bar => {
                self.bars += 1;
                let e = self.expr()?;
                self.bars -= 1;
                if self.next() != Tok::Bar {
                    return self.err("« | » fermant attendu");
                }
                Ok(Expr::Call(Func::Abs, Box::new(e)))
            }
            Tok::Ident(name) => {
                let Some(parts) = split_ident(&name) else {
                    self.pos -= 1;
                    return self.err(format!("nom inconnu « {name} »"));
                };
                // Les morceaux sauf le dernier sont des facteurs simples (x, constantes) ; le
                // dernier peut être une fonction qui prend la suite.
                let mut acc: Option<Expr> = None;
                let n = parts.len();
                let mut k = 0;
                while k < n {
                    let p = parts[k].as_str();
                    let last = k + 1 == n;
                    let e = if p == "x" || p == "X" {
                        Expr::X
                    } else if let Some(c) = constant(p) {
                        Expr::Num(c)
                    } else if let Some(f) = func1(p) {
                        if !last {
                            // Fonction collée à son argument : « sinx » → sin(x) ; « sinxcosx » →
                            // sin(x)·cos(x) (l'argument collé est un seul morceau).
                            k += 1;
                            let a = parts[k].as_str();
                            let arg = if a == "x" || a == "X" {
                                Expr::X
                            } else if let Some(c) = constant(a) {
                                Expr::Num(c)
                            } else {
                                return self.err(format!("argument de « {p} » illisible dans « {name} »"));
                            };
                            Expr::Call(f, Box::new(arg))
                        } else {
                            // sin^2 x = (sin x)^2 ; sin^-1 x = asin x.
                            let mut pow = None;
                            if *self.peek() == Tok::Op('^') {
                                self.next();
                                pow = Some(self.unary_power_atom()?);
                            }
                            let arg = if *self.peek() == Tok::LParen { self.atom()? } else { self.bare_arg()? };
                            match pow {
                                Some(Expr::Neg(b)) if *b == Expr::Num(1.0) => Expr::Call(inverse(f), Box::new(arg)),
                                Some(pw) => Expr::Pow(Box::new(Expr::Call(f, Box::new(arg))), Box::new(pw)),
                                None => Expr::Call(f, Box::new(arg)),
                            }
                        }
                    } else if let Some(f) = func2(p) {
                        if !last || self.next() != Tok::LParen {
                            return self.err(format!("« {p} » attend ses arguments entre parenthèses"));
                        }
                        let a = self.expr()?;
                        let b = if *self.peek() == Tok::Comma {
                            self.next();
                            self.expr()?
                        } else if f == Func2::Root {
                            Expr::Num(2.0)
                        } else {
                            return self.err(format!("« {p} » attend deux arguments"));
                        };
                        if self.next() != Tok::RParen {
                            return self.err("parenthèse fermante attendue");
                        }
                        Expr::Call2(f, Box::new(a), Box::new(b))
                    } else {
                        return self.err(format!("nom inconnu « {p} »"));
                    };
                    acc = Some(match acc {
                        None => e,
                        Some(a) => Expr::Mul(Box::new(a), Box::new(e)),
                    });
                    k += 1;
                }
                Ok(acc.unwrap_or(Expr::Num(1.0)))
            }
            Tok::End => self.err("expression incomplète"),
            t => {
                self.pos = self.pos.saturating_sub(1);
                self.err(format!("jeton inattendu {t:?}"))
            }
        }
    }

    fn unary_power_atom(&mut self) -> Result<Expr, ParseError> {
        match self.peek() {
            Tok::Op('-') => {
                self.next();
                Ok(Expr::Neg(Box::new(self.unary_power_atom()?)))
            }
            _ => self.postfix(),
        }
    }

}

fn inverse(f: Func) -> Func {
    match f {
        Func::Sin => Func::Asin,
        Func::Cos => Func::Acos,
        Func::Tan => Func::Atan,
        other => other,
    }
}

/// Fonction analysée : nom (`f`, `g`, `y`…) et expression.
#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    pub name: Option<String>,
    pub expr: Expr,
    /// Source telle que saisie.
    pub source: String,
}

/// Analyse `expr`, `y = expr` ou `f(x) = expr`.
pub fn parse_function(src: &str) -> Result<Function, ParseError> {
    let s = src.trim();
    if s.is_empty() {
        return Err(ParseError { pos: 0, message: "expression vide".into() });
    }
    let (name, body, offset) = match s.find('=') {
        Some(i) => {
            let lhs = s[..i].trim();
            let name = lhs.split('(').next().unwrap_or("").trim().to_owned();
            let ok = lhs == "y" || lhs == "Y" || (lhs.ends_with("(x)") && !name.is_empty() && name.chars().all(|c| c.is_alphabetic() || c == '\''));
            if !ok {
                return Err(ParseError { pos: 0, message: format!("membre de gauche « {lhs} » : attendu « y » ou « f(x) »") });
            }
            (Some(name), &s[i + 1..], s[..i + 1].chars().count())
        }
        None => (None, s, 0),
    };
    let expr = parse_expr(body).map_err(|e| ParseError { pos: e.pos + offset, message: e.message })?;
    Ok(Function { name, expr, source: src.to_owned() })
}

/// Analyse une expression en `x`.
pub fn parse_expr(src: &str) -> Result<Expr, ParseError> {
    let toks = lex(src)?;
    if toks.iter().any(|(t, _)| *t == Tok::Eq) {
        return Err(ParseError { pos: 0, message: "« = » inattendu".into() });
    }
    let mut p = Parser { toks, pos: 0, bars: 0 };
    let e = p.expr()?;
    if *p.peek() != Tok::End {
        return p.err(format!("suite inattendue {:?}", p.peek()));
    }
    Ok(e)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(s: &str, x: f64) -> f64 {
        parse_function(s).unwrap_or_else(|e| panic!("{s}: {e}")).expr.eval(x)
    }

    #[test]
    fn basics() {
        assert_eq!(ev("1 + 2 * 3", 0.0), 7.0);
        assert_eq!(ev("2^3^2", 0.0), 512.0);
        assert_eq!(ev("-x^2", 3.0), -9.0);
        assert_eq!(ev("2^-1", 0.0), 0.5);
        assert_eq!(ev("(1+2)(3+4)", 0.0), 21.0);
        assert_eq!(ev("2x + 1", 2.0), 5.0);
        assert_eq!(ev("y = 2x + 1", 3.0), 7.0);
        assert_eq!(ev("f(x) = x²", 4.0), 16.0);
        assert_eq!(ev("x - 2", 5.0), 3.0);
        assert_eq!(ev("x⁻¹", 4.0), 0.25);
        assert_eq!(ev("3!", 0.0).round(), 6.0);
        assert_eq!(ev("|x - 3|", 1.0), 2.0);
        assert_eq!(ev("2|x|+|x-1|", -1.0), 4.0);
        assert!((ev("2pi", 0.0) - std::f64::consts::TAU).abs() < 1e-12);
        assert!((ev("2π x", 1.0) - std::f64::consts::TAU).abs() < 1e-12);
        assert_eq!(ev("1.5e2", 0.0), 150.0);
        assert!((ev("2e", 0.0) - 2.0 * std::f64::consts::E).abs() < 1e-12);
        assert_eq!(ev("x**2", 3.0), 9.0);
        assert_eq!(ev("6 ÷ 3 × 2", 0.0), 4.0);
        assert_eq!(ev("x · x", 3.0), 9.0);
        assert_eq!(ev("√x", 9.0), 3.0);
        assert_eq!(ev("√(x+7)", 9.0), 4.0);
        assert_eq!(ev("x^(1/3)", -8.0).round(), -2.0);
    }

    #[test]
    fn functions() {
        assert!((ev("sin(pi/2)", 0.0) - 1.0).abs() < 1e-12);
        assert!((ev("sin x", 1.0) - 1f64.sin()).abs() < 1e-12);
        assert!((ev("sinx", 1.0) - 1f64.sin()).abs() < 1e-12);
        assert!((ev("2sin x + 1", 1.0) - (2.0 * 1f64.sin() + 1.0)).abs() < 1e-12);
        assert!((ev("sin 2x", 1.0) - 2f64.sin()).abs() < 1e-12);
        assert!((ev("sin^2 x + cos^2 x", 0.7) - 1.0).abs() < 1e-12);
        assert!((ev("sin^-1 x", 0.5) - 0.5f64.asin()).abs() < 1e-12);
        assert!((ev("xsinx", 2.0) - 2.0 * 2f64.sin()).abs() < 1e-12);
        assert!((ev("sinxcosx", 2.0) - 2f64.sin() * 2f64.cos()).abs() < 1e-12);
        assert!((ev("ln(e^2)", 0.0) - 2.0).abs() < 1e-12);
        assert!((ev("log(100)", 0.0) - 2.0).abs() < 1e-12);
        assert!((ev("root(27, 3)", 0.0) - 3.0).abs() < 1e-12);
        assert_eq!(ev("max(x, 2)", 1.0), 2.0);
        assert!(ev("sqrt(x)", -1.0).is_nan());
        assert!(ev("1/x", 0.0).is_infinite());
        assert!(ev("ln x", -1.0).is_nan());
    }

    #[test]
    fn errors() {
        assert!(parse_function("2 +").is_err());
        assert!(parse_function("foo(x)").is_err());
        assert!(parse_function("(x").is_err());
        assert!(parse_function("z = x").is_err());
        assert!(parse_function("").is_err());
        let e = parse_function("x + $").unwrap_err();
        assert_eq!(e.pos, 4);
    }

    #[test]
    fn names() {
        assert_eq!(parse_function("g(x) = x").unwrap().name.as_deref(), Some("g"));
        assert_eq!(parse_function("y=x").unwrap().name.as_deref(), Some("y"));
        assert_eq!(parse_function("x").unwrap().name, None);
    }
}
