//! Enregistrement et rejeu déterministe des gestes (format texte).
//!
//! ```text
//! # s2-canvas recording v1
//! tool <nom>
//! d|m|u|p <t_ms> <x_pt> <y_pt> <pression|-> <altitude|-> <azimut|->
//! ```
//! `d` = appui, `m` = déplacement (échantillon réel), `p` = prédit, `u` = levée.

use crate::tools::ToolSlot;
use nb_ink::{InputSample, PointerKind, SampleFlags};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Move,
    Up,
}

/// Un événement enregistré (coordonnées de page).
#[derive(Clone, Debug)]
pub enum RecEvent {
    Tool(ToolSlot),
    Pointer { phase: Phase, samples: Vec<InputSample>, predicted: Vec<InputSample> },
}

#[derive(Clone, Debug, Default)]
pub struct Recording {
    pub events: Vec<RecEvent>,
}

fn opt(v: Option<f32>) -> String {
    v.map(|x| format!("{x:.4}")).unwrap_or_else(|| "-".into())
}

fn parse_opt(s: Option<&str>) -> Option<f32> {
    s.and_then(|x| if x == "-" { None } else { x.parse().ok() })
}

impl Recording {
    pub fn to_text(&self) -> String {
        let mut s = String::from("# s2-canvas recording v1\n");
        for e in &self.events {
            match e {
                RecEvent::Tool(t) => s.push_str(&format!("tool {:?}\n", t)),
                RecEvent::Pointer { phase, samples, predicted } => {
                    let c = match phase {
                        Phase::Down => 'd',
                        Phase::Move => 'm',
                        Phase::Up => 'u',
                    };
                    for x in samples {
                        s.push_str(&format!("{c} {:.3} {:.3} {:.3} {} {} {}\n", x.t, x.x, x.y, opt(x.pressure), opt(x.altitude), opt(x.azimuth)));
                    }
                    for x in predicted {
                        s.push_str(&format!("p {:.3} {:.3} {:.3} {} {} {}\n", x.t, x.x, x.y, opt(x.pressure), opt(x.altitude), opt(x.azimuth)));
                    }
                }
            }
        }
        s
    }

    pub fn from_text(text: &str) -> Recording {
        let mut r = Recording::default();
        for line in text.lines() {
            let mut it = line.split_whitespace();
            let Some(tag) = it.next() else { continue };
            if tag.starts_with('#') {
                continue;
            }
            if tag == "tool" {
                let name = it.next().unwrap_or("");
                let all = ToolSlot::DIGITS.iter().chain([ToolSlot::EraserPartial, ToolSlot::EraserWhole].iter());
                if let Some(t) = all.into_iter().find(|t| format!("{t:?}") == name) {
                    r.events.push(RecEvent::Tool(*t));
                }
                continue;
            }
            let nums: Vec<&str> = it.collect();
            if nums.len() < 3 {
                continue;
            }
            let mut s = InputSample {
                t: nums[0].parse().unwrap_or(0.0),
                x: nums[1].parse().unwrap_or(0.0),
                y: nums[2].parse().unwrap_or(0.0),
                pressure: parse_opt(nums.get(3).copied()),
                altitude: parse_opt(nums.get(4).copied()),
                azimuth: parse_opt(nums.get(5).copied()),
                kind: PointerKind::Pen,
                ..Default::default()
            };
            let phase = match tag {
                "d" => Phase::Down,
                "u" => Phase::Up,
                "p" => {
                    s.flags = SampleFlags(SampleFlags::PREDICTED);
                    if let Some(RecEvent::Pointer { predicted, .. }) = r.events.last_mut() {
                        predicted.push(s);
                    }
                    continue;
                }
                _ => Phase::Move,
            };
            r.events.push(RecEvent::Pointer { phase, samples: vec![s], predicted: vec![] });
        }
        r
    }

    /// Enregistrement synthétique : mots cursifs écrits avec chaque plume (stylet simulé à 240 Hz).
    pub fn synthetic(words_per_tool: usize, origin_y: f32) -> Recording {
        use nb_ink::synth::{cursive_word, Rng};
        let mut r = Recording::default();
        let mut rng = Rng::new(77);
        let mut t = 0.0;
        let mut y = origin_y;
        for tool in [ToolSlot::Fountain, ToolSlot::Ballpoint, ToolSlot::Pencil, ToolSlot::Calligraphy, ToolSlot::Highlighter] {
            r.events.push(RecEvent::Tool(tool));
            let mut x = 60.0;
            for _ in 0..words_per_tool {
                let loops = 3 + (rng.next_u32() % 4) as usize;
                let samples = cursive_word(nb_ink::vec2(x, y), 9.0, loops, &mut rng, t);
                let w = samples.iter().map(|p| p.x).fold(f32::MIN, f32::max) - x;
                let n = samples.len();
                for (i, s) in samples.iter().enumerate() {
                    let phase = if i == 0 { Phase::Down } else if i == n - 1 { Phase::Up } else { Phase::Move };
                    // Prédiction « plateforme » : les 2 échantillons suivants (comme iOS).
                    let predicted = if phase == Phase::Move { samples[i + 1..(i + 3).min(n)].iter().map(|p| p.predicted()).collect() } else { vec![] };
                    r.events.push(RecEvent::Pointer { phase, samples: vec![*s], predicted });
                }
                t = samples.last().map(|s| s.t).unwrap_or(t) + 180.0;
                x += w + 14.0;
                if x > 520.0 {
                    x = 60.0;
                    y += 30.0;
                }
            }
            y += 36.0;
        }
        r
    }

    pub fn duration_ms(&self) -> f64 {
        let ts = self.events.iter().filter_map(|e| match e {
            RecEvent::Pointer { samples, .. } => samples.first().map(|s| s.t),
            _ => None,
        });
        let (mut a, mut b) = (f64::MAX, f64::MIN);
        for t in ts {
            a = a.min(t);
            b = b.max(t);
        }
        if a <= b {
            b - a
        } else {
            0.0
        }
    }
}
