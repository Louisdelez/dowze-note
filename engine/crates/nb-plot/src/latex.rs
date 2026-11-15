//! LaTeX (sortie de la reconnaissance des maths) → syntaxe de l'analyseur ([`crate::expr`]).
//!
//! `\frac{a}{b}` → `(a)/(b)`, `\sqrt[n]{a}` → `root(a, n)`, `x^{2}` → `x^(2)`, `\sin` → `sin`,
//! `\cdot`/`\times` → `*`, `\left( … \right)` → `( … )`, `\pi` → `pi`, `\operatorname{f}` → `f`.
//! Les espaces LaTeX (`\,`, `\;`, `\quad`) et `\displaystyle` sont ignorés.

fn read_group(chars: &[char], i: &mut usize) -> String {
    // Saute les espaces.
    while *i < chars.len() && chars[*i] == ' ' {
        *i += 1;
    }
    if *i >= chars.len() {
        return String::new();
    }
    if chars[*i] == '{' {
        let mut depth = 0;
        let start = *i + 1;
        while *i < chars.len() {
            match chars[*i] {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        let s: String = chars[start..*i].iter().collect();
                        *i += 1;
                        return s;
                    }
                }
                _ => {}
            }
            *i += 1;
        }
        chars[start..].iter().collect()
    } else if chars[*i] == '\\' {
        let start = *i;
        *i += 1;
        while *i < chars.len() && chars[*i].is_alphabetic() {
            *i += 1;
        }
        chars[start..*i].iter().collect()
    } else {
        let c = chars[*i];
        *i += 1;
        c.to_string()
    }
}

/// Convertit une formule LaTeX en expression pour [`crate::expr::parse_function`].
pub fn latex_to_expr(latex: &str) -> String {
    let src = latex.trim().trim_matches('$');
    let chars: Vec<char> = src.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\\' => {
                let mut j = i + 1;
                while j < chars.len() && chars[j].is_alphabetic() {
                    j += 1;
                }
                if j == i + 1 {
                    // \, \; \! \{ \| …
                    let n = chars.get(j).copied().unwrap_or(' ');
                    i = j + 1;
                    match n {
                        '{' => out.push('('),
                        '}' => out.push(')'),
                        '|' => out.push('|'),
                        _ => out.push(' '),
                    }
                    continue;
                }
                let cmd: String = chars[i + 1..j].iter().collect();
                i = j;
                match cmd.as_str() {
                    "frac" | "dfrac" | "tfrac" => {
                        let a = latex_to_expr(&read_group(&chars, &mut i));
                        let b = latex_to_expr(&read_group(&chars, &mut i));
                        out.push_str(&format!("(({a})/({b}))"));
                    }
                    "sqrt" => {
                        let mut n = None;
                        if chars.get(i) == Some(&'[') {
                            let close = chars[i..].iter().position(|&c| c == ']').map(|p| i + p).unwrap_or(chars.len() - 1);
                            n = Some(latex_to_expr(&chars[i + 1..close].iter().collect::<String>()));
                            i = close + 1;
                        }
                        let a = latex_to_expr(&read_group(&chars, &mut i));
                        match n {
                            Some(n) => out.push_str(&format!("root({a}, {n})")),
                            None => out.push_str(&format!("sqrt({a})")),
                        }
                    }
                    "left" | "right" | "big" | "Big" | "bigg" | "Bigg" | "bigl" | "bigr" | "Bigl" | "Bigr" => {
                        // Le délimiteur suivant est gardé tel quel (sauf « . »).
                        if chars.get(i) == Some(&'.') {
                            i += 1;
                        } else if chars.get(i) == Some(&'\\') {
                            let d = read_group(&chars, &mut i);
                            match d.as_str() {
                                "\\{" | "\\lbrace" => out.push('('),
                                "\\}" | "\\rbrace" => out.push(')'),
                                "\\vert" | "\\lvert" | "\\rvert" | "\\|" => out.push('|'),
                                _ => {}
                            }
                        }
                    }
                    "cdot" | "times" | "ast" => out.push('*'),
                    "div" => out.push('/'),
                    "pi" => out.push_str(" pi "),
                    "tau" => out.push_str(" tau "),
                    "phi" | "varphi" => out.push_str(" phi "),
                    "infty" => out.push_str(" 1e308 "),
                    "operatorname" | "mathrm" | "text" | "mathit" | "mathbf" => {
                        let g = read_group(&chars, &mut i);
                        out.push(' ');
                        out.push_str(&latex_to_expr(&g));
                        out.push(' ');
                    }
                    "lvert" | "rvert" | "vert" | "mid" => out.push('|'),
                    "lfloor" => out.push_str(" floor("),
                    "rfloor" | "rceil" => out.push(')'),
                    "lceil" => out.push_str(" ceil("),
                    "displaystyle" | "textstyle" | "quad" | "qquad" | "limits" | "nolimits" => out.push(' '),
                    "exp" | "sin" | "cos" | "tan" | "sec" | "csc" | "cot" | "arcsin" | "arccos" | "arctan" | "sinh" | "cosh" | "tanh" | "ln" | "log" | "lg" | "min" | "max" => {
                        out.push(' ');
                        out.push_str(&cmd);
                        // \log_{2} x → log2 / logb.
                        if cmd == "log" && chars.get(i) == Some(&'_') {
                            i += 1;
                            let b = latex_to_expr(&read_group(&chars, &mut i));
                            if b.trim() == "2" {
                                out.push('2');
                            } else if b.trim() != "10" {
                                // log_b(x) = logb(x, b) : argument lu ensuite.
                                let a = latex_to_expr(&read_group(&chars, &mut i));
                                out.truncate(out.len() - 3);
                                out.push_str(&format!("logb({a}, {b})"));
                                continue;
                            }
                        }
                        out.push(' ');
                    }
                    other => {
                        // Lettre grecque ou commande inconnue : nom brut (l'analyseur signalera).
                        out.push(' ');
                        out.push_str(other);
                        out.push(' ');
                    }
                }
            }
            '^' => {
                i += 1;
                let g = read_group(&chars, &mut i);
                out.push_str(&format!("^({})", latex_to_expr(&g)));
            }
            '_' => {
                // Indice : f_1(x) → f1 ; ignoré sinon.
                i += 1;
                let g = read_group(&chars, &mut i);
                out.push_str(&latex_to_expr(&g).replace(' ', ""));
            }
            '{' => {
                out.push('(');
                i += 1;
            }
            '}' => {
                out.push(')');
                i += 1;
            }
            '~' => {
                out.push(' ');
                i += 1;
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    // Espaces multiples réduits.
    let mut s = String::with_capacity(out.len());
    let mut prev_space = false;
    for c in out.chars() {
        if c == ' ' {
            if !prev_space {
                s.push(' ');
            }
            prev_space = true;
        } else {
            s.push(c);
            prev_space = false;
        }
    }
    s.trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expr::parse_function;

    fn ev(latex: &str, x: f64) -> f64 {
        let s = latex_to_expr(latex);
        parse_function(&s).unwrap_or_else(|e| panic!("{latex} → {s}: {e}")).expr.eval(x)
    }

    #[test]
    fn conversions() {
        assert_eq!(ev(r"\frac{1}{x}", 4.0), 0.25);
        assert_eq!(ev(r"y = x^{2} + 2x + 1", 1.0), 4.0);
        assert_eq!(ev(r"f(x)=\sqrt{x}", 9.0), 3.0);
        assert!((ev(r"\sqrt[3]{x}", 27.0) - 3.0).abs() < 1e-12);
        assert!((ev(r"\sin\left(2\pi x\right)", 0.25) - 1.0).abs() < 1e-12);
        assert_eq!(ev(r"2 \cdot x", 3.0), 6.0);
        assert_eq!(ev(r"\left| x - 1 \right|", -1.0), 2.0);
        assert_eq!(ev(r"\log_{2} x", 8.0), 3.0);
        assert!((ev(r"\log_{3}{x}", 9.0) - 2.0).abs() < 1e-12);
        assert_eq!(ev(r"\dfrac{x^{2}-1}{x-1}", 3.0), 4.0);
        assert!((ev(r"e^{-x^{2}}", 0.0) - 1.0).abs() < 1e-12);
        assert_eq!(ev(r"\operatorname{abs}(x)", -2.0), 2.0);
    }
}
