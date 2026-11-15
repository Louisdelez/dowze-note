//! Boîte à outils (`11-boite-a-outils.md`) et popovers d'outil : stylo, crayon, surligneur,
//! plume, ruban, laser (`12-popover-stylo-surligneur.md`), gomme (`13-popover-gomme.md`),
//! sélection (`14-selection-lasso.md`), formes (`15-formes-connecteurs.md`), menu Insérer.

use dioxus::prelude::*;
use nb_app::toolbox::{EraserMode, SelectMode, ShapeKind, StrokeKind, TapResult, ToolInstance, ToolKind, STABILIZATION};
use nb_app::types::Color;
use nb_app::ui_state::Popover;
use nb_ink::constants::{COMPACT_PALETTE, ERASER_SIZES, PALETTE_HUES, WIDTH_STEPS};

use super::{use_rev, Icon};
use crate::core::{self, with};

pub fn icon_of(k: ToolKind, shape: ShapeKind) -> &'static str {
    match k {
        ToolKind::Pen => "pen-line",
        ToolKind::Pencil => "pencil",
        ToolKind::Highlighter => "highlighter",
        ToolKind::Calligraphy => "type-outline",
        ToolKind::Eraser => "eraser",
        ToolKind::Lasso => "lasso",
        ToolKind::Shapes => match shape {
            ShapeKind::Line => "minus",
            ShapeKind::Rectangle => "square",
            ShapeKind::Ellipse => "ellipse",
            ShapeKind::Triangle => "triangle",
            ShapeKind::Star => "star-shape",
            ShapeKind::Diamond => "diamond",
            ShapeKind::Polygon => "hexagon",
            ShapeKind::Arrow => "arrow-right",
        },
        ToolKind::Text => "type",
        ToolKind::Insert => "image",
        ToolKind::Hand => "hand",
        ToolKind::ZoomView => "zoom-in",
        ToolKind::Tape => "bookmark",
        ToolKind::Ruler => "ruler",
        ToolKind::Laser => "wand-sparkles",
        ToolKind::Comment => "message-square",
        ToolKind::Record => "mic",
    }
}

/// Modifie la boîte à outils de la note ouverte puis l'enregistre dans les préférences.
pub fn tb(f: impl FnOnce(&mut nb_app::toolbox::Toolbox)) {
    with(|c| {
        if let Some(s) = c.session.as_mut() {
            f(&mut s.ed.toolbox);
            s.ed.tool_changed();
        }
        c.save_toolbox();
    });
    crate::canvas::request_redraw();
    core::refresh();
}

fn tap(id: u32) {
    let r = with(|c| c.session.as_mut().map(|s| s.ed.toolbox.tap(id)));
    match r {
        Some(TapResult::Activated) => {
            crate::text::end_editing();
            with(|c| {
                c.ui.on_tool_changed();
                c.selection_bar = false;
                if let Some(s) = c.session.as_mut() {
                    s.ed.tool_changed();
                }
                c.save_toolbox();
            });
        }
        Some(TapResult::ToggleTray) => {
            with(|c| c.ui.toggle_popover(Popover::ToolStyle { tool: id }));
            crate::util::focus_first_in("tool-popover".into());
        }
        Some(TapResult::Toggled(k)) => match k {
            ToolKind::Ruler => with(|c| {
                if let Some(s) = c.session.as_mut() {
                    s.ed.toggle_ruler();
                }
            }),
            ToolKind::ZoomView => with(|c| {
                if let Some(s) = c.session.as_mut() {
                    s.ed.toggle_zoom_view();
                }
            }),
            ToolKind::Insert => {
                with(|c| c.ui.toggle_popover(Popover::ToolStyle { tool: id }));
                crate::util::focus_first_in("tool-popover".into());
            }
            ToolKind::Record => crate::audio::toggle_recording(),
            _ => {}
        },
        _ => {}
    }
    crate::canvas::request_redraw();
    core::refresh();
}

#[component]
pub fn Toolbox(read_only: bool) -> Element {
    let _ = use_rev();
    let data = with(|c| c.session.as_ref().map(|s| (s.ed.toolbox.slots.clone(), s.ed.toolbox.active, s.ed.ruler.is_some(), s.ed.zoom_view.is_some(), s.ed.toolbox.dock, s.ed.can_undo(), s.ed.can_redo())));
    let Some((slots, active, ruler, zoomv, dock, can_undo, can_redo)) = data else { return rsx! {} };
    let pop = with(|c| c.ui.popover.clone());
    let recording = crate::audio::is_recording();
    let bottom = matches!(dock, nb_app::toolbox::Dock::Bottom);
    let open_tool = match &pop {
        Some(Popover::ToolStyle { tool }) => Some(*tool),
        _ => None,
    };
    rsx! {
        div { class: if bottom { "toolbox-wrap bottom" } else { "toolbox-wrap" },
            div { id: "toolbox", class: "toolbox", role: "toolbar", "aria-label": crate::util::t("web-toolbox-boite-outils"), "aria-orientation": "horizontal",
                onkeydown: move |e: KeyboardEvent| super::roving_keys(&e, "toolbox", false),
                for t in slots.iter().cloned() {
                    ToolButton { key: "{t.id}", t: t.clone(), active: t.id == active, toggled: match t.kind { ToolKind::Ruler => ruler, ToolKind::ZoomView => zoomv, ToolKind::Record => recording, _ => false }, open: open_tool == Some(t.id), disabled: read_only && t.kind != ToolKind::Hand }
                    if t.kind == ToolKind::Record { span { key: "sep-{t.id}", class: "sep", "aria-hidden": "true" } }
                }
                span { class: "sep", "aria-hidden": "true" }
                button { class: "tool", "data-rove": "1", title: crate::util::t("web-toolbox-annuler-z"), "aria-label": crate::util::t("web-calendar-annuler"), disabled: !can_undo || read_only, onclick: move |_| super::editor::undo(), Icon { name: "undo-2" } }
                button { class: "tool", "data-rove": "1", title: crate::util::t("web-toolbox-retablir-z"), "aria-label": crate::util::t("web-toolbox-retablir"), disabled: !can_redo || read_only, onclick: move |_| super::editor::redo(), Icon { name: "redo-2" } }
            }
            if let Some(id) = open_tool {
                ToolPopover { id: id }
            }
        }
    }
}

#[component]
fn ToolButton(t: ToolInstance, active: bool, toggled: bool, open: bool, disabled: bool) -> Element {
    let id = t.id;
    let color = t.style.color.opaque().to_hex();
    let underline = t.kind.is_ink() || t.kind == ToolKind::Shapes;
    let label = if t.kind == ToolKind::Shapes { format!("Formes : {}", t.style.shape.label()) } else { t.label.clone() };
    let pressed = if t.kind.is_selectable() { active } else { toggled };
    let eraser_dot = if t.kind == ToolKind::Eraser { Some((t.style.width * 0.6).clamp(4.0, 20.0)) } else { None };
    rsx! {
        button { class: "tool", "data-rove": "1", "data-active": "{active}", "data-toggled": "{toggled}", title: "{label}", "aria-label": "{label}", "aria-pressed": "{pressed}",
            "aria-haspopup": if t.kind.has_tray() || t.kind == ToolKind::Insert { "dialog" } else { "false" }, "aria-expanded": if t.kind.has_tray() { if open { "true" } else { "false" } } else { "undefined" },
            disabled: disabled,
            onclick: move |_| tap(id),
            Icon { name: icon_of(t.kind, t.style.shape) }
            if underline && active { span { class: "tool-ink", style: "background:{color}" } }
            if let Some(d) = eraser_dot { if active { span { class: "eraser-dot", style: "width:{d}px;height:{d}px" } } }
        }
    }
}

fn close_pop() {
    with(|c| c.ui.close_popovers());
    core::refresh();
    crate::util::focus_later("ink");
}

/// Palette étendue 14 × 5 : nuances interpolées entre la teinte foncée et la claire.
fn extended_palette() -> Vec<Vec<u32>> {
    let lerp = |a: u32, b: u32, t: f32| -> u32 {
        let ch = |v: u32, s: u32| ((v >> s) & 0xff) as f32;
        let mix = |s: u32| ((ch(a, s) * (1.0 - t) + ch(b, s) * t).round() as u32) << s;
        mix(16) | mix(8) | mix(0)
    };
    (0..5).map(|row| PALETTE_HUES.iter().map(|(dark, light)| lerp(*light, *dark, row as f32 / 4.0)).collect()).collect()
}

/// Couleur prise par la pipette (API EyeDropper ou pixel du canevas).
pub fn picked(c: Color) {
    set_color(c);
    core::toast(crate::util::tf("web-toolbox-couleur-prise", &[("to_hex", format!("{}", c.to_hex()))]));
    core::refresh();
}

#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function has_eyedropper() { return "EyeDropper" in window; }
export async function eyedropper_open() { const r = await new EyeDropper().open(); return r.sRGBHex; }
"#)]
extern "C" {
    fn has_eyedropper() -> bool;
    #[wasm_bindgen(catch)]
    async fn eyedropper_open() -> Result<wasm_bindgen::JsValue, wasm_bindgen::JsValue>;
}

/// Pipette : API EyeDropper du navigateur (tout l'écran) quand elle existe, sinon le prochain
/// appui sur le canevas lit le pixel rendu.
pub fn eyedropper() {
    with(|c| c.ui.close_popovers());
    core::refresh();
    if has_eyedropper() {
        wasm_bindgen_futures::spawn_local(async {
            if let Ok(v) = eyedropper_open().await {
                if let Some(c) = v.as_string().and_then(|h| Color::parse_hex(&h.to_lowercase())) {
                    picked(c);
                }
            }
        });
    } else {
        crate::canvas::arm_pick();
        core::toast(crate::util::t("web-toolbox-pipette-touchez-couleur-page"));
    }
}

fn set_color(c: Color) {
    tb(|t| {
        t.set_color(c);
    });
    with(|core| {
        core.lib.prefs.push_recent_color(c);
        core.lib.save_prefs();
    });
}

#[component]
fn ToolPopover(id: u32) -> Element {
    let _ = use_rev();
    let t = with(|c| c.session.as_ref().and_then(|s| s.ed.toolbox.get(id).cloned()));
    let Some(t) = t else { return rsx! {} };
    let body = match t.kind {
        ToolKind::Eraser => rsx! { EraserPanel { t: t.clone() } },
        ToolKind::Lasso => rsx! { LassoPanel { t: t.clone() } },
        ToolKind::Shapes => rsx! { ShapesPanel { t: t.clone() } InkPanel { t: t.clone(), styles: false } },
        ToolKind::Insert => rsx! { InsertPanel {} },
        ToolKind::Text => rsx! { p { class: "dim small pad", {crate::util::t("web-toolbox-touchez-page-creer-zone")} } },
        _ => rsx! { InkPanel { t: t.clone(), styles: matches!(t.kind, ToolKind::Pen | ToolKind::Pencil | ToolKind::Highlighter | ToolKind::Calligraphy) } },
    };
    rsx! {
        div { class: "backdrop", onclick: move |_| close_pop() }
        div { id: "tool-popover", class: "popover tool-popover", role: "dialog", "aria-label": crate::util::tf("web-toolbox-reglages", &[("label", t.label.to_string())]),
            onkeydown: move |e: KeyboardEvent| if e.key() == Key::Escape { close_pop() },
            div { class: "pop-head",
                h2 { "{t.label}" }
                button { class: "icon-btn small", "aria-label": crate::util::t("web-billing-fermer"), onclick: move |_| close_pop(), Icon { name: "x" } }
            }
            {body}
        }
    }
}

#[component]
fn InkPanel(t: ToolInstance, styles: bool) -> Element {
    let id = t.id;
    let cur = t.style.color.opaque();
    let recent = with(|c| c.lib.prefs.recent_colors());
    let mut hex = use_signal(String::new);
    let mut extended = use_signal(|| false);
    let step = nb_ink::constants::nearest_width_step(t.style.width);
    let step_label = WIDTH_STEPS[step].0;
    let stab_idx = STABILIZATION.iter().position(|v| (*v - t.style.stabilization).abs() < 0.05).unwrap_or(1);
    let stab_label = [{crate::util::t("web-settings-aucune")}, {crate::util::t("web-settings-faible")}, {crate::util::t("web-settings-moyenne")}, {crate::util::t("web-settings-forte")}][stab_idx].clone();
    let presets = t.presets.clone();
    let swatch = move |c: u32| {
        let col = Color::from_u24(c);
        let on = col == cur;
        rsx! {
            button { key: "{c}", class: "swatch", "data-on": "{on}", style: "background:#{c:06x}", "aria-label": "Couleur #{c:06x}", "aria-pressed": "{on}", onclick: move |_| set_color(col) }
        }
    };
    rsx! {
        section { class: "pop-sec", "aria-label": crate::util::t("web-toolbox-couleurs"),
            div { class: "row between",
                span { class: "label", {crate::util::t("web-toolbox-couleurs-recentes")} }
                button { class: "btn tiny ghost", "aria-pressed": "{extended()}", onclick: move |_| extended.set(!extended()), if extended() { {crate::util::t("web-toolbox-palette-compacte")} } else { {crate::util::t("web-toolbox-plus-couleurs")} } }
            }
            div { class: "swatches", role: "group", "aria-label": crate::util::t("web-toolbox-couleurs-recentes"),
                for i in 0..7usize {
                    if let Some(c) = recent.get(i).copied() {
                        {swatch(c.0 >> 8)}
                    } else {
                        span { key: "e{i}", class: "swatch empty", "aria-hidden": "true" }
                    }
                }
            }
            if extended() {
                div { class: "palette ext", role: "group", "aria-label": crate::util::t("web-toolbox-palette-etendue"),
                    for row in extended_palette() {
                        for c in row { {swatch(c)} }
                    }
                }
            } else {
                div { class: "palette", role: "group", "aria-label": crate::util::t("web-toolbox-palette"),
                    for c in COMPACT_PALETTE { {swatch(c)} }
                }
            }
            div { class: "row gap",
                label { class: "label", r#for: "hex-in", {crate::util::t("web-toolbox-hex")} }
                input { id: "hex-in", class: "hex", maxlength: "7", placeholder: "{cur.to_hex()}", value: "{hex}",
                    oninput: move |e: FormEvent| hex.set(e.value()),
                    onkeydown: move |e: KeyboardEvent| if e.key() == Key::Enter {
                        let v = hex();
                        let v = if v.starts_with('#') { v } else { format!("#{v}") };
                        match Color::parse_hex(&v.to_lowercase()) { Some(c) => { set_color(c); hex.set(String::new()); } None => core::toast(crate::util::t("web-toolbox-code-hexadecimal-invalide-6")) }
                    },
                }
                span { class: "swatch", style: "background:{cur.to_hex()}", "aria-hidden": "true" }
                button { class: "icon-btn small", title: crate::util::t("web-toolbox-pipette"), "aria-label": crate::util::t("web-toolbox-pipette-prendre-couleur"), onclick: move |_| eyedropper(), Icon { name: "pipette" } }
            }
        }
        section { class: "pop-sec", "aria-label": crate::util::t("web-toolbox-epaisseur"),
            div { class: "row between", label { class: "label", r#for: "width-range-{id}", {crate::util::t("web-toolbox-epaisseur")} } span { class: "value", "{step_label}" } }
            input { id: "width-range-{id}", r#type: "range", min: "0", max: "13", step: "1", value: "{step}", "aria-valuetext": crate::util::tf("web-toolbox-cran", &[("step_label", step_label.to_string())]),
                onchange: move |e: FormEvent| { if let Ok(i) = e.value().parse::<usize>() { let w = WIDTH_STEPS[i.min(13)].1; tb(|t| { t.set_width(w); }); } },
            }
        }
        if styles {
            section { class: "pop-sec", "aria-label": crate::util::t("web-toolbox-style"),
                span { class: "label", {crate::util::t("web-toolbox-style")} }
                div { class: "segmented", role: "radiogroup", "aria-label": crate::util::t("web-toolbox-style-trait"),
                    for (label, s) in [({crate::util::t("web-toolbox-pression")}, StrokeKind::Variable), ({crate::util::t("web-toolbox-fixe")}, StrokeKind::Fixed), ({crate::util::t("web-toolbox-tirets")}, StrokeKind::Dash), ({crate::util::t("web-pages-points")}, StrokeKind::Dots)] {
                        button { key: "{label}", role: "radio", "aria-checked": "{t.style.stroke == s}", onclick: move |_| tb(|t| { t.set_stroke(s); }), "{label}" }
                    }
                }
            }
            section { class: "pop-sec", "aria-label": crate::util::t("web-toolbox-stabilisation"),
                div { class: "row between", label { class: "label", r#for: "stab-{id}", {crate::util::t("web-toolbox-stabilisation")} } span { class: "value", "{stab_label}" } }
                input { id: "stab-{id}", r#type: "range", min: "0", max: "3", step: "1", value: "{stab_idx}", "aria-valuetext": "{stab_label}",
                    onchange: move |e: FormEvent| { if let Ok(i) = e.value().parse::<usize>() { let v = STABILIZATION[i.min(3)]; tb(|t| t.set_stabilization(id, v)); } },
                }
            }
            section { class: "pop-sec", "aria-label": crate::util::t("web-toolbox-plateau-styles"),
                div { class: "row between",
                    span { class: "label", {crate::util::t("web-toolbox-plateau")} }
                    button { class: "btn tiny", onclick: move |_| tb(|t| { if !t.add_preset(id) { core::toast(crate::util::t("web-toolbox-style-deja-present-ou")); } }), Icon { name: "plus" } span { {crate::util::t("web-calendar-ajouter")} } }
                }
                div { class: "presets",
                    for (i, p) in presets.iter().enumerate() {
                        div { key: "{i}", class: "preset",
                            button { class: "preset-btn", "aria-label": "Style {i + 1} : {p.color.to_hex()}, {p.width} pt", onclick: move |_| tb(|t| { t.apply_preset(id, i); }),
                                span { class: "preset-line", style: "background:{p.color.opaque().to_hex()};height:{(p.width * 1.2).clamp(1.5, 12.0)}px" }
                            }
                            button { class: "icon-btn tiny", "aria-label": crate::util::tf("web-toolbox-retirer-style", &[("v0", format!("{}", i + 1))]), onclick: move |_| tb(|t| t.remove_preset(id, i)), Icon { name: "x" } }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn EraserPanel(t: ToolInstance) -> Element {
    let mode = t.style.eraser;
    let size = t.style.width;
    let idx = ERASER_SIZES.iter().position(|s| *s >= size - 0.01).unwrap_or(ERASER_SIZES.len() - 1);
    rsx! {
        section { class: "pop-sec",
            div { class: "segmented", role: "radiogroup", "aria-label": crate::util::t("web-toolbox-type-gomme"),
                button { role: "radio", "aria-checked": "{mode == EraserMode::Whole}", onclick: move |_| tb(|t| t.set_eraser(EraserMode::Whole, size)), {crate::util::t("web-toolbox-trait-entier")} }
                button { role: "radio", "aria-checked": "{mode == EraserMode::Partial}", onclick: move |_| tb(|t| t.set_eraser(EraserMode::Partial, size)), {crate::util::t("web-toolbox-partielle")} }
            }
        }
        section { class: "pop-sec",
            div { class: "row between", label { class: "label", r#for: "eraser-size", {crate::util::t("web-toolbox-taille")} } span { class: "value", "{idx + 1}" } }
            div { class: "row gap",
                span { class: "dot-preview", style: "width:{(ERASER_SIZES[0] * 0.6).clamp(4.0, 20.0)}px;height:{(ERASER_SIZES[0] * 0.6).clamp(4.0, 20.0)}px" }
                input { id: "eraser-size", r#type: "range", min: "0", max: "11", step: "1", value: "{idx}", "aria-valuetext": crate::util::tf("web-toolbox-cran-12", &[("v0", format!("{}", idx + 1))]),
                    onchange: move |e: FormEvent| { if let Ok(i) = e.value().parse::<usize>() { let s = ERASER_SIZES[i.min(11)]; tb(|t| t.set_eraser(mode, s)); } },
                }
                span { class: "dot-preview", style: "width:20px;height:20px" }
            }
        }
    }
}

#[component]
fn LassoPanel(t: ToolInstance) -> Element {
    let m = t.style.select;
    rsx! {
        section { class: "pop-sec",
            div { class: "segmented", role: "radiogroup", "aria-label": crate::util::t("web-toolbox-mode-selection"),
                button { role: "radio", "aria-checked": "{m == SelectMode::Freehand}", onclick: move |_| tb(|t| t.set_select_mode(SelectMode::Freehand)), Icon { name: "lasso" } span { {crate::util::t("web-toolbox-main-levee")} } }
                button { role: "radio", "aria-checked": "{m == SelectMode::Rectangle}", onclick: move |_| tb(|t| t.set_select_mode(SelectMode::Rectangle)), Icon { name: "square" } span { {crate::util::t("web-toolbox-rectangle")} } }
            }
            p { class: "dim small", {crate::util::t("web-toolbox-entourez-objets-puis-glissez")} }
        }
    }
}

#[component]
fn ShapesPanel(t: ToolInstance) -> Element {
    let cur = t.style.shape;
    let id = t.id;
    let fill = t.style.fill.is_some();
    rsx! {
        section { class: "pop-sec",
            span { class: "label", {crate::util::t("web-toolbox-forme")} }
            div { class: "shape-grid", role: "radiogroup", "aria-label": crate::util::t("web-toolbox-forme"),
                for k in ShapeKind::TRAY {
                    button { key: "{k.label()}", class: "tool", role: "radio", "aria-checked": "{k == cur}", "aria-label": "{k.label()}", title: "{k.label()}", onclick: move |_| tb(|t| t.set_shape(k)), Icon { name: icon_of(ToolKind::Shapes, k) } }
                }
            }
            label { class: "check-row",
                input { r#type: "checkbox", checked: fill, onchange: move |e: FormEvent| {
                    let on = e.checked();
                    tb(|t| { if let Some(mut s) = t.get(id).map(|x| x.style) { s.fill = if on { Some(s.color.with_alpha(0x55)) } else { None }; t.set_style(id, s); } });
                } }
                span { {crate::util::t("web-toolbox-remplissage")} }
            }
            p { class: "dim small", {crate::util::t("web-toolbox-astuce-avec-stylo-tracez")} }
        }
    }
}

#[component]
fn InsertPanel() -> Element {
    rsx! {
        div { class: "menu-list",
            button { class: "menu-item", onclick: move |_| { close_pop(); crate::io::pick_files(crate::io::Target::Note); }, Icon { name: "image" } span { {crate::util::t("web-toolbox-image-ou-pdf")} } }
            button { class: "menu-item", onclick: move |_| { close_pop(); super::editor::edit(|e| { let n = e.current_page(); e.add_page(Some(n), crate::util::perf_now()); }); core::toast("Page ajoutée."); }, Icon { name: "plus" } span { "Page vierge après celle-ci" } }
        }
    }
}
