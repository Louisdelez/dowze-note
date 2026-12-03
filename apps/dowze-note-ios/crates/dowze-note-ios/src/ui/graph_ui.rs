//! Feuille « Graphique » (insertion et modification d'un bloc graphe : fonctions, bornes,
//! quadrillage, points remarquables, graduations en π) et réglages de la reconnaissance de
//! l'écriture (langue, conversion des maths, indexation pour la recherche).

use dowze_note_ios_core::l10n::tk;
use std::cell::RefCell;
use std::rc::Rc;

use dowze_note_ios_core::graph_form::{accept_function, format_range, parse_range};
use nb_app::graph::GraphCommand;
use nb_model::ids::EntityId;
use nb_plot::{FunctionSpec, GraphSpec};
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_ui_kit::{UIFontTextStyleFootnote, UIViewController};

use super::list_panel::ListPanel;
use super::util;
use crate::app::state;

/// Graphe seul sélectionné dans le panneau `handle`.
pub fn selected_graph(handle: u64) -> Option<EntityId> {
    state::with(|a| {
        let e = a.core.editors.get(&handle)?;
        match e.selection.as_slice() {
            [id] if nb_app::graph::graph_spec(e, *id).is_some() => Some(*id),
            _ => None,
        }
    })
    .flatten()
}

/// La sélection contient de l'écriture convertible (traits) et un moteur est installé.
pub fn can_convert(handle: u64) -> bool {
    let engine = nb_app::recognize::with_service(|s| s.has_backend() || s.has_math_backend()).unwrap_or(false);
    engine && state::with(|a| a.core.editors.get(&handle).is_some_and(|e| !e.selection.is_empty())).unwrap_or(false)
}

fn apply(handle: u64, cmd: GraphCommand) -> Result<(), String> {
    let r = state::with(|a| a.core.editors.get_mut(&handle).map(|e| nb_app::graph::apply(e, cmd).map_err(|e| e.to_string()))).flatten().unwrap_or_else(|| Err(tk("ios-common-note-fermee").into()));
    state::notify_editor(handle);
    r.map(|_| ())
}

/// Présente l'éditeur de graphe : `graph` à modifier, sinon nouveau graphe.
pub fn present_graph_editor(from: &UIViewController, handle: u64, graph: Option<EntityId>, on_done: impl Fn() + 'static) {
    let mtm = MainThreadMarker::from(from);
    let initial = graph.and_then(|g| state::with(|a| a.core.editors.get(&handle).and_then(|e| nb_app::graph::graph_spec(e, g))).flatten()).unwrap_or_else(|| GraphSpec::of(&["x^2"]));
    let spec = Rc::new(RefCell::new(initial));
    let on_done = Rc::new(on_done);
    let panel = ListPanel::new(mtm, if graph.is_some() { tk("ios-graph-modifier-graphique") } else { tk("ios-graph-graphique") }, move |p, stack| {
        let s = spec.borrow().clone();
        p.header(stack, tk("ios-graph-fonctions"));
        for (i, f) in s.functions.iter().enumerate() {
            let (sp1, sp2, w) = (spec.clone(), spec.clone(), p.weak());
            let src = f.source.clone();
            let mtm = p.mtm();
            let menu = util::menu("", vec![Retained::into_super(util::destructive(util::action(tk("ios-common-retirer"), Some("trash"), mtm, move || {
                sp2.borrow_mut().functions.remove(i);
            })))], mtm);
            p.row(stack, &f.source, if i == 0 { "f(x)" } else { "g(x)" }, "function", Some(Box::new(move || {
                let Some(vc) = w.load() else { return };
                let (sp, w2) = (sp1.clone(), vc.weak());
                util::prompt(&vc, tk("ios-graph-fonction"), &src, tk("ios-common-ok"), move |t| {
                    match accept_function(0, &t) {
                        Ok(t) => sp.borrow_mut().functions[i].source = t,
                        Err(e) => {
                            if let Some(v) = w2.load() {
                                util::alert(&v, tk("ios-graph-fonction"), &e);
                            }
                        }
                    }
                    if let Some(v) = w2.load() {
                        v.reload();
                    }
                });
            })), Some(menu));
        }
        if s.functions.len() < 2 {
            let (sp, w) = (spec.clone(), p.weak());
            p.row(stack, tk("ios-graph-ajouter-fonction"), "", "plus", Some(Box::new(move || {
                let Some(vc) = w.load() else { return };
                let (sp, w2) = (sp.clone(), vc.weak());
                util::prompt(&vc, tk("ios-graph-nouvelle-fonction"), "", tk("ios-common-ajouter"), move |t| {
                    let n = sp.borrow().functions.len();
                    match accept_function(n, &t) {
                        Ok(t) => {
                            let color = GraphSpec::of(&["x", "x"]).functions[n.min(1)].color;
                            sp.borrow_mut().functions.push(FunctionSpec { source: t, color });
                        }
                        Err(e) => {
                            if let Some(v) = w2.load() {
                                util::alert(&v, tk("ios-graph-fonction"), &e);
                            }
                        }
                    }
                    if let Some(v) = w2.load() {
                        v.reload();
                    }
                });
            })), None);
        }
        p.header(stack, tk("ios-graph-axes"));
        for (label, is_x) in [(tk("ios-graph-bornes-x"), true), (tk("ios-graph-bornes-y"), false)] {
            let (sp, w) = (spec.clone(), p.weak());
            let cur = if is_x { s.x_range } else { s.y_range };
            p.row(stack, label, &format_range(cur), if is_x { "arrow.left.and.right" } else { "arrow.up.and.down" }, Some(Box::new(move || {
                let Some(vc) = w.load() else { return };
                let (sp, w2) = (sp.clone(), vc.weak());
                let init = cur.map(|(a, b)| format!("{a}, {b}")).unwrap_or_default();
                util::prompt(&vc, &dowze_note_ios_core::l10n::t_args("ios-graph-range-prompt", &[("label", label.into())]), &init, tk("ios-common-ok"), move |t| {
                    match parse_range(&t) {
                        Ok(r) => {
                            let mut s = sp.borrow_mut();
                            if is_x {
                                s.x_range = r;
                            } else {
                                s.y_range = r;
                            }
                        }
                        Err(e) => {
                            if let Some(v) = w2.load() {
                                util::alert(&v, label, &e);
                            }
                        }
                    }
                    if let Some(v) = w2.load() {
                        v.reload();
                    }
                });
            })), None);
        }
        type Toggle = (&'static str, fn(&GraphSpec) -> bool, fn(&mut GraphSpec, bool));
        let toggles: [Toggle; 4] = [
            (tk("ios-graph-quadrillage"), |s| s.grid, |s, v| s.grid = v),
            (tk("ios-graph-points-remarquables"), |s| s.key_points, |s, v| s.key_points = v),
            (tk("ios-graph-graduations"), |s| s.pi_units, |s, v| s.pi_units = v),
            (tk("ios-graph-courbes-seules"), |s| s.graph_only, |s, v| s.graph_only = v),
        ];
        for (label, get, set) in toggles {
            let on = get(&s);
            let (sp, w) = (spec.clone(), p.weak());
            p.row(stack, label, if on { tk("ios-graph-active") } else { tk("ios-common-desactive") }, if on { "checkmark.square" } else { "square" }, Some(Box::new(move || {
                set(&mut sp.borrow_mut(), !on);
                if let Some(v) = w.load() {
                    v.reload();
                }
            })), None);
        }
        let (sp, w, done) = (spec.clone(), p.weak(), on_done.clone());
        p.row(stack, tk("ios-graph-placer"), "", "checkmark.circle.fill", Some(Box::new(move || {
            let s = sp.borrow().clone();
            let cmd = match graph {
                Some(g) => GraphCommand::Update { graph: g, spec: s },
                None => GraphCommand::Insert { spec: s, at: None },
            };
            match apply(handle, cmd) {
                Ok(()) => {
                    done();
                    if let Some(v) = w.load() {
                        v.dismissViewControllerAnimated_completion(true, None);
                    }
                }
                Err(e) => {
                    if let Some(v) = w.load() {
                        util::alert(&v, tk("ios-graph-graphique"), &e);
                    }
                }
            }
        })), None);
        p.text(stack, tk("ios-graph-exemples-x-2-sin-x"), unsafe { UIFontTextStyleFootnote });
    });
    super::features::present_sheet(from, &panel);
}

/// Réglages « Écriture manuscrite » : langue, conversion des maths, indexation.
pub fn recognition_panel(mtm: MainThreadMarker) -> Retained<ListPanel> {
    ListPanel::new(mtm, tk("ios-graph-ecriture-manuscrite"), |p, stack| {
        let Some((settings, langs, engine)) = nb_app::recognize::with_service(|s| (s.settings.clone(), s.languages(), s.backend_name())) else {
            p.text(stack, tk("ios-graph-reconnaissance-indisponible-cet-appareil"), unsafe { UIFontTextStyleFootnote });
            return;
        };
        p.text(stack, &dowze_note_ios_core::l10n::t_args("ios-graph-engine", &[("engine", engine.unwrap_or_else(|| "—".into()).into())]), unsafe { UIFontTextStyleFootnote });
        let mtm = p.mtm();
        let current = langs.iter().find(|l| l.tag == settings.default_language).map(|l| l.name.clone()).unwrap_or_else(|| settings.default_language.clone());
        let w = p.weak();
        let items = langs
            .iter()
            .filter(|l| l.available)
            .map(|l| {
                let (tag, w) = (l.tag.clone(), w.clone());
                Retained::into_super(util::checked(
                    util::action(&l.name, None, mtm, move || {
                        set(|s| {
                            if let Some(l) = nb_recognize::Language::from_tag(&tag) {
                                s.settings.default_language = l.tag.into();
                                s.index.invalidate_all();
                            }
                        });
                        if let Some(v) = w.load() {
                            v.reload();
                        }
                    }),
                    l.tag == settings.default_language,
                ))
            })
            .collect();
        p.row(stack, tk("ios-graph-langue-ecriture"), &current, "character.book.closed", None, Some(util::menu(tk("ios-common-langue"), items, mtm)));
        for (label, on, which) in [(tk("ios-graph-convertir-aussi-formules"), settings.math_conversion, 0), (tk("ios-graph-indexer-ecriture-recherche"), settings.indexing, 1)] {
            let w = p.weak();
            p.row(stack, label, if on { tk("ios-graph-active") } else { tk("ios-common-desactive") }, if on { "checkmark.square" } else { "square" }, Some(Box::new(move || {
                set(|s| {
                    if which == 0 {
                        s.settings.math_conversion = !on;
                    } else {
                        s.settings.indexing = !on;
                        s.index.paused = on;
                    }
                });
                if let Some(v) = w.load() {
                    v.reload();
                }
            })), None);
        }
        p.text(stack, tk("ios-graph-reconnaissance-utilise-apple-vision-appareil"), unsafe { UIFontTextStyleFootnote });
    })
}

/// Modifie et enregistre les réglages du service.
fn set(f: impl FnOnce(&mut nb_app::recognize::RecognitionService)) {
    nb_app::recognize::with_service(f);
    state::with(|a| nb_app::recognize::with_service(|s| s.persist(&a.core.lib.store)));
}
