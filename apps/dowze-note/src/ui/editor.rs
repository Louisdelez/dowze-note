//! Éditeur de note : barre d'outils, options contextuelles, pages.

use crate::state::{AppState, Modal, Selection, Tool};
use crate::ui::{audio, page::PageView, shortcuts};
use dioxus::prelude::*;
use dowze_note_core::color::{HIGHLIGHTER_PALETTE, PEN_PALETTE};
use dowze_note_core::eraser::EraserMode;
use dowze_note_core::{lasso, Color, InkKind, Page};

#[component]
pub fn EditorView() -> Element {
    let app = use_context::<AppState>();
    let n_pages = app.note.read().as_ref().map(|n| n.pages.len()).unwrap_or(0);
    let has_audio = app.note.read().as_ref().map(|n| !n.recordings.is_empty()).unwrap_or(false);
    let tool = app.tools.read().tool;
    let cursor = match tool {
        Tool::Eraser => "cur-eraser",
        Tool::Text => "cur-text",
        Tool::Hand => "cur-hand",
        Tool::Lasso => "cur-lasso",
        _ => "cur-pen",
    };
    rsx! {
        div { class: "editor",
            Toolbar {}
            ToolOptions {}
            div { class: "workspace {cursor}", id: "workspace",
                div { class: "pages",
                    for i in 0..n_pages {
                        PageView { key: "{i}", index: i }
                    }
                    div { class: "add-page",
                        button { class: "btn ghost", onclick: move |_| add_page(app, n_pages), "＋ Ajouter une page" }
                    }
                }
            }
            if has_audio || app.recorder.read().active {
                audio::AudioBar {}
            }
        }
    }
}

pub fn add_page(app: AppState, at: usize) {
    app.edit(move |n| {
        let paper = n.pages.last().map(|p| {
            let mut paper = p.paper;
            if p.background.is_some() {
                paper.style = dowze_note_core::PaperStyle::Lined;
            }
            paper
        });
        let page = Page::new(paper.unwrap_or_default());
        let at = at.min(n.pages.len());
        n.pages.insert(at, page);
    });
    let js = format!("setTimeout(() => {{ const e = document.getElementById('page-{at}'); if (e) e.scrollIntoView({{behavior:'smooth', block:'start'}}); }}, 60); return 0;");
    document::eval(&js);
}

#[component]
fn ToolButton(t: Tool) -> Element {
    let app = use_context::<AppState>();
    let cur = app.tools.read().tool;
    rsx! {
        button {
            class: if cur == t { "tool on" } else { "tool" },
            title: "{t.label()}",
            onclick: move |_| shortcuts::set_tool(app, t),
            "{t.icon()}"
        }
    }
}

#[component]
fn Toolbar() -> Element {
    let mut app = use_context::<AppState>();
    let title = app.note.read().as_ref().map(|n| n.title.clone()).unwrap_or_default();
    let can_undo = app.history.read().can_undo();
    let can_redo = app.history.read().can_redo();
    let zoom = (*app.zoom.read() * 100.0).round() as i32;
    rsx! {
        header { class: "toolbar",
            div { class: "tb-left",
                button { class: "icon-btn", title: "Bibliothèque", onclick: move |_| async move { app.close_note().await; }, "‹" }
                input {
                    class: "title-input",
                    value: "{title}",
                    placeholder: "Titre",
                    onkeydown: move |e| e.stop_propagation(),
                    oninput: move |e| { let v = e.value(); app.edit_silent(move |n| n.title = v); },
                }
            }
            div { class: "tb-tools",
                ToolButton { t: Tool::Pen }
                ToolButton { t: Tool::Highlighter }
                ToolButton { t: Tool::Eraser }
                ToolButton { t: Tool::Lasso }
                ToolButton { t: Tool::Text }
                ToolButton { t: Tool::Shape }
                ToolButton { t: Tool::Laser }
                ToolButton { t: Tool::Tape }
                ToolButton { t: Tool::Hand }
                label { class: "tool", title: "Insérer une image ou un PDF",
                    "🖼"
                    input {
                        r#type: "file",
                        multiple: true,
                        accept: "image/*,.pdf",
                        style: "display:none",
                        onchange: move |e| async move {
                            let files = crate::import::read_files(&e).await;
                            crate::import::insert_into_note(app, files).await;
                        },
                    }
                }
            }
            div { class: "tb-right",
                button { class: "icon-btn", disabled: !can_undo, title: "Annuler (⌘Z)", onclick: move |_| app.undo(), "↶" }
                button { class: "icon-btn", disabled: !can_redo, title: "Rétablir (⇧⌘Z)", onclick: move |_| app.redo(), "↷" }
                audio::RecordButton {}
                button { class: "icon-btn", title: "Papier", onclick: move |_| app.modal.set(Some(Modal::Paper)), "▤" }
                button { class: "icon-btn", title: "Pages", onclick: move |_| app.modal.set(Some(Modal::Pages)), "⧉" }
                button { class: "icon-btn", title: "Cartes de révision", onclick: move |_| app.modal.set(Some(Modal::Flashcards)), "🗂" }
                button { class: "icon-btn", title: "Exporter / partager", onclick: move |_| app.modal.set(Some(Modal::Export)), "⇪" }
                div { class: "zoom",
                    button { class: "icon-btn small", onclick: move |_| { let z = (*app.zoom.peek() / 1.15).max(0.3); app.zoom.set(z); }, "−" }
                    span { class: "zoom-val", "{zoom}%" }
                    button { class: "icon-btn small", onclick: move |_| { let z = (*app.zoom.peek() * 1.15).min(4.0); app.zoom.set(z); }, "＋" }
                }
            }
        }
    }
}

#[component]
fn Swatch(color: Color, active: bool, onpick: EventHandler<Color>) -> Element {
    let hex = color.to_hex();
    rsx! {
        button {
            class: if active { "swatch on" } else { "swatch" },
            style: "background:{hex}",
            title: "{hex}",
            onclick: move |_| onpick.call(color),
        }
    }
}

#[component]
fn ToolOptions() -> Element {
    let mut app = use_context::<AppState>();
    let ts = app.tools.read().clone();
    let sel = app.selection.read().clone();
    let content = match ts.tool {
        Tool::Pen | Tool::Shape => rsx! {
            select {
                class: "mini-select",
                onchange: move |e| {
                    let k = match e.value().as_str() { "ballpoint" => InkKind::Ballpoint, "pencil" => InkKind::Pencil, "calligraphy" => InkKind::Calligraphy, _ => InkKind::Pen };
                    let mut t = app.tools.write();
                    t.ink = k;
                    t.pen_width = k.default_width();
                },
                for (v, k) in [("pen", InkKind::Pen), ("ballpoint", InkKind::Ballpoint), ("pencil", InkKind::Pencil), ("calligraphy", InkKind::Calligraphy)] {
                    option { value: v, selected: ts.ink == k, "{k.label()}" }
                }
            }
            div { class: "swatches",
                for c in PEN_PALETTE.iter().copied() {
                    Swatch { color: c, active: c == ts.pen_color, onpick: move |c| app.tools.write().pen_color = c }
                }
                input { r#type: "color", class: "color-input", value: "{ts.pen_color.to_hex()}",
                    oninput: move |e| if let Some(c) = Color::from_hex(&e.value()) { app.tools.write().pen_color = c } }
            }
            WidthSlider { value: ts.pen_width, min: 0.5, max: 14.0, onchange: move |v| app.tools.write().pen_width = v }
            label { class: "check", input { r#type: "checkbox", checked: ts.dashed, onchange: move |e| app.tools.write().dashed = e.checked() } "Tirets" }
            if ts.tool == Tool::Shape { span { class: "hint", "Chaque trait est régularisé (ligne, rectangle, ellipse, triangle…)" } }
            else { span { class: "hint", "Astuce : maintenez la fin du trait pour obtenir une forme parfaite" } }
        },
        Tool::Highlighter => rsx! {
            div { class: "swatches",
                for c in HIGHLIGHTER_PALETTE.iter().copied() {
                    Swatch { color: c, active: c == ts.hl_color, onpick: move |c| app.tools.write().hl_color = c }
                }
                input { r#type: "color", class: "color-input", value: "{ts.hl_color.to_hex()}",
                    oninput: move |e| if let Some(c) = Color::from_hex(&e.value()) { app.tools.write().hl_color = c } }
            }
            WidthSlider { value: ts.hl_width, min: 4.0, max: 40.0, onchange: move |v| app.tools.write().hl_width = v }
        },
        Tool::Eraser => rsx! {
            div { class: "seg",
                button { class: if ts.eraser_mode == EraserMode::Partial { "on" } else { "" }, onclick: move |_| app.tools.write().eraser_mode = EraserMode::Partial, "Partielle" }
                button { class: if ts.eraser_mode == EraserMode::WholeStroke { "on" } else { "" }, onclick: move |_| app.tools.write().eraser_mode = EraserMode::WholeStroke, "Trait entier" }
            }
            WidthSlider { value: ts.eraser_size, min: 3.0, max: 60.0, onchange: move |v| app.tools.write().eraser_size = v }
            button { class: "btn ghost small", onclick: move |_| {
                let page = *app.current_page.peek();
                app.edit(move |n| if let Some(p) = n.pages.get_mut(page) { p.elements.retain(|e| !matches!(e, dowze_note_core::Element::Stroke(_))); });
            }, "Effacer l'encre de la page" }
        },
        Tool::Lasso => {
            if sel.ids.is_empty() {
                rsx! { span { class: "hint", "Entourez des éléments pour les sélectionner, puis faites-les glisser." } }
            } else {
                let n = sel.ids.len();
                rsx! {
                    span { class: "hint", "{n} élément(s)" }
                    div { class: "swatches",
                        for c in PEN_PALETTE.iter().copied() {
                            Swatch { color: c, active: false, onpick: move |c| { let s = app.selection.peek().clone(); app.edit(move |n| if let Some(p) = n.pages.get_mut(s.page) { lasso::recolor(p, &s.ids, c) }); } }
                        }
                    }
                    button { class: "btn ghost small", onclick: move |_| { let s = app.selection.peek().clone(); app.edit(move |n| if let Some(p) = n.pages.get_mut(s.page) { lasso::scale(p, &s.ids, 1.2) }); }, "Agrandir" }
                    button { class: "btn ghost small", onclick: move |_| { let s = app.selection.peek().clone(); app.edit(move |n| if let Some(p) = n.pages.get_mut(s.page) { lasso::scale(p, &s.ids, 1.0 / 1.2) }); }, "Réduire" }
                    button { class: "btn ghost small", onclick: move |_| { let s = app.selection.peek().clone(); app.edit(move |n| if let Some(p) = n.pages.get_mut(s.page) { lasso::bring_to_front(p, &s.ids, true) }); }, "Premier plan" }
                    button { class: "btn ghost small", onclick: move |_| { let s = app.selection.peek().clone(); app.edit(move |n| if let Some(p) = n.pages.get_mut(s.page) { lasso::bring_to_front(p, &s.ids, false) }); }, "Arrière-plan" }
                    button { class: "btn ghost small", onclick: move |_| shortcuts::copy_selection(app), "Copier" }
                    button { class: "btn ghost small", onclick: move |_| { shortcuts::copy_selection(app); shortcuts::paste(app); }, "Dupliquer" }
                    button { class: "btn ghost small danger", onclick: move |_| shortcuts::delete_selection(app), "Supprimer" }
                    button { class: "btn ghost small", onclick: move |_| app.selection.set(Selection::default()), "Désélectionner" }
                }
            }
        }
        Tool::Text => rsx! { span { class: "hint", "Touchez la page pour ajouter une zone de texte." } },
        Tool::Tape => rsx! {
            div { class: "swatches",
                for c in PEN_PALETTE.iter().copied() {
                    Swatch { color: c, active: c == ts.pen_color, onpick: move |c| app.tools.write().pen_color = c }
                }
            }
            span { class: "hint", "Masquez une réponse avec le ruban, puis touchez-le pour la révéler." }
            button { class: "btn ghost small", onclick: move |_| set_all_tapes(app, true), "Tout révéler" }
            button { class: "btn ghost small", onclick: move |_| set_all_tapes(app, false), "Tout masquer" }
        },
        Tool::Laser => rsx! { span { class: "hint", "Pointeur laser : les traits disparaissent seuls (présentations)." } },
        Tool::Hand => rsx! { span { class: "hint", "Mode lecture : touchez un trait écrit pendant un enregistrement pour réécouter ce moment." } },
    };
    let has_clip = !app.clipboard.read().is_empty();
    rsx! {
        div { class: "tool-options",
            {content}
            if has_clip && ts.tool != Tool::Lasso {
                button { class: "btn ghost small", onclick: move |_| shortcuts::paste(app), "Coller" }
            }
        }
    }
}

#[component]
fn WidthSlider(value: f32, min: f32, max: f32, onchange: EventHandler<f32>) -> Element {
    let shown = format!("{value:.1}");
    rsx! {
        div { class: "width",
            span { class: "width-dot", style: "width:{(value.min(22.0)).max(3.0)}px;height:{(value.min(22.0)).max(3.0)}px" }
            input {
                r#type: "range",
                min: "{min}",
                max: "{max}",
                step: "0.1",
                value: "{value}",
                oninput: move |e| if let Ok(v) = e.value().parse::<f32>() { onchange.call(v) },
            }
            span { class: "width-val", "{shown}" }
        }
    }
}

fn set_all_tapes(app: AppState, revealed: bool) {
    app.edit_silent(move |n| {
        for p in &mut n.pages {
            for e in &mut p.elements {
                if let dowze_note_core::Element::Stroke(s) = e {
                    if s.kind == InkKind::Tape {
                        s.revealed = revealed;
                    }
                }
            }
        }
    });
}
