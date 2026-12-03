//! Gestionnaire de pages (`23-gestionnaire-pages.md`) et choix du papier (`08-nouvelle-note.md`).

use dioxus::prelude::*;
use nb_app::types::{PageSize, PaperKind};

use nb_app::commands::EditCommand as C;

use super::editor::cmd;
use super::{use_rev, Icon};
use crate::core::{self, with};

pub fn paper_label(p: PaperKind) -> String {
    match p {
        PaperKind::Blank => crate::util::t("web-pages-vierge"),
        PaperKind::Lined => crate::util::t("web-pages-lignes"),
        PaperKind::Grid => crate::util::t("web-pages-carreaux"),
        PaperKind::Dotted => crate::util::t("web-pages-points"),
    }
}

pub fn size_label(s: PageSize) -> String {
    match s {
        PageSize::Letter => crate::util::t("web-pages-lettre-us"),
        PageSize::A4 => "A4".into(),
        PageSize::Legal => crate::util::t("web-pages-legal-us"),
        PageSize::A5 => "A5".into(),
    }
}

fn paper_class(p: PaperKind) -> &'static str {
    match p {
        PaperKind::Blank => "paper blank",
        PaperKind::Lined => "paper lined",
        PaperKind::Grid => "paper grid",
        PaperKind::Dotted => "paper dotted",
    }
}

#[derive(Clone, PartialEq)]
struct PageRow {
    index: usize,
    paper: PaperKind,
    bookmarked: bool,
    pdf: Option<u32>,
    ratio: f32,
    thumb: Option<String>,
}

fn page_label(r: &PageRow, current: usize) -> String {
    let mut s = {crate::util::tf("web-pages-page", &[("v0", format!("{}", r.index + 1))])};
    if let Some(p) = r.pdf {
        s.push_str(&{crate::util::tf("web-pages-page-pdf", &[("p", p.to_string())])});
    }
    if r.bookmarked {
        s.push_str(", signet");
    }
    if r.index == current {
        s.push_str(&{crate::util::t("web-pages-page-affichee")});
    }
    s
}

#[component]
pub fn PageManager() -> Element {
    let _ = use_rev();
    let rows: Vec<PageRow> = with(|c| {
        c.session
            .as_ref()
            .map(|s| {
                let st = s.ed.note.state();
                s.ed.pages
                    .iter()
                    .map(|p| PageRow { index: p.index, paper: p.paper, bookmarked: p.bookmarked, pdf: st.pdf_page_index(p.id).map(|r| r + 1), ratio: p.rect.height() / p.rect.width().max(1.0), thumb: c.page_thumbs.get(&p.index).map(|(_, u)| u.clone()) })
                    .collect()
            })
            .unwrap_or_default()
    });
    let current = with(|c| c.session.as_ref().map(|s| s.ed.current_page()).unwrap_or(0));
    let ro = with(|c| c.read_only());
    let mut drag_from = use_signal(|| None::<usize>);
    let mut over = use_signal(|| None::<usize>);
    let n = rows.len();
    rsx! {
        aside { class: "page-manager", "aria-label": crate::util::t("web-editor-gestionnaire-pages"),
            div { class: "pm-head",
                h2 { {crate::util::t("web-pages-pages")} }
                span { class: "dim small", "{n}" }
                div { class: "grow" }
                button { class: "icon-btn small", "aria-label": crate::util::t("web-pages-fermer-gestionnaire-pages"), onclick: move |_| { with(|c| c.ui.toggle_page_manager()); core::refresh(); crate::canvas::request_redraw(); }, Icon { name: "x" } }
            }
            ol { id: "pm-list", class: "pm-list", "aria-label": crate::util::t("web-pages-pages-note-alt-fleches"),
                for r in rows.iter().cloned() {
                    li { key: "{r.index}", class: "pm-item", "data-current": "{r.index == current}", "data-over": "{over() == Some(r.index)}",
                        draggable: if ro { "false" } else { "true" },
                        ondragstart: move |_| drag_from.set(Some(r.index)),
                        ondragover: move |e: DragEvent| { e.prevent_default(); if over() != Some(r.index) { over.set(Some(r.index)); } },
                        ondragleave: move |_| over.set(None),
                        ondrop: move |e: DragEvent| {
                            e.prevent_default();
                            over.set(None);
                            if let Some(f) = drag_from.take() { if f != r.index { cmd(C::MovePage { from: f as u32, to: r.index as u32 }); } }
                        },
                        button { class: "pm-thumb {paper_class(r.paper)}", style: "aspect-ratio: 1 / {r.ratio}", "data-rove": "1",
                            "aria-label": "{page_label(&r, current)}",
                            "aria-current": if r.index == current { "page" } else { "false" },
                            onclick: move |_| { cmd(C::GoToPage { index: r.index as u32 }); crate::text::view_changed(); },
                            onkeydown: move |e: KeyboardEvent| {
                                if e.modifiers().alt() && !ro {
                                    if e.key() == Key::ArrowUp && r.index > 0 { e.prevent_default(); cmd(C::MovePage { from: r.index as u32, to: r.index as u32 - 1 }); }
                                    if e.key() == Key::ArrowDown && r.index + 1 < n { e.prevent_default(); cmd(C::MovePage { from: r.index as u32, to: r.index as u32 + 1 }); }
                                } else { super::roving_keys(&e, "pm-list", true); }
                            },
                            if let Some(u) = r.thumb.clone() { img { class: "pm-img", src: "{u}", alt: "", draggable: "false" } }
                            if let Some(p) = r.pdf { span { class: "pdf-tag", {crate::util::tf("web-pages-pdf-p", &[("p", p.to_string())])} } }
                            if r.bookmarked { span { class: "bm", Icon { name: "bookmark" } } }
                        }
                        div { class: "pm-row",
                            span { class: "small", "{r.index + 1}" }
                            div { class: "grow" }
                            button { class: "icon-btn tiny", "aria-label": if r.bookmarked { crate::util::tf("web-pages-retirer-signet-page", &[("v0", format!("{}", r.index + 1))]) } else { crate::util::tf("web-pages-ajouter-signet-page", &[("v0", format!("{}", r.index + 1))]) }, "aria-pressed": "{r.bookmarked}", disabled: ro, onclick: move |_| { cmd(C::ToggleBookmark { index: r.index as u32 }); }, Icon { name: "bookmark" } }
                            button { class: "icon-btn tiny", "aria-label": crate::util::tf("web-pages-faire-pivoter-page", &[("v0", format!("{}", r.index + 1))]), title: crate::util::t("web-editor-pivoter-quart-tour"), disabled: ro, onclick: move |_| { cmd(C::RotatePage { index: r.index as u32, clockwise: true }); }, Icon { name: "rotate-cw" } }
                            button { class: "icon-btn tiny", "aria-label": crate::util::tf("web-pages-inserer-page-apres-page", &[("v0", format!("{}", r.index + 1))]), title: crate::util::t("web-pages-inserer-page-apres"), disabled: ro, onclick: move |_| { cmd(C::AddPage { after: Some(r.index as u32) }); }, Icon { name: "plus" } }
                            button { class: "icon-btn tiny", "aria-label": crate::util::tf("web-pages-dupliquer-page", &[("v0", format!("{}", r.index + 1))]), disabled: ro, onclick: move |_| { cmd(C::DuplicatePage { index: r.index as u32 }); }, Icon { name: "copy" } }
                            button { class: "icon-btn tiny", "aria-label": crate::util::tf("web-pages-supprimer-page", &[("v0", format!("{}", r.index + 1))]), disabled: ro || n <= 1, onclick: move |_| { cmd(C::DeletePage { index: r.index as u32 }); core::toast(crate::util::t("web-pages-page-supprimee-z-annuler")); }, Icon { name: "trash-2" } }
                        }
                    }
                }
            }
            div { class: "pm-foot",
                button { class: "btn small", disabled: ro, onclick: move |_| { cmd(C::AddPage { after: None }); }, Icon { name: "plus" } span { {crate::util::t("web-pages-ajouter-page")} } }
                button { class: "btn small", disabled: ro, onclick: move |_| crate::ui::extras::open_templates(false), Icon { name: "layout-template" } span { {crate::util::t("web-pages-modele")} } }
                button { class: "btn small", disabled: ro, onclick: move |_| { with(|c| c.ui.open_modal(nb_app::ui_state::Modal::PaperPicker)); core::refresh(); }, Icon { name: "file-text" } span { {crate::util::t("web-pages-papier")} } }
            }
        }
    }
}

/// Choix du papier et du format : nouvelle note (bibliothèque) ou pages de la note ouverte.
#[component]
pub fn PaperPicker() -> Element {
    let has_note = with(|c| c.session.is_some() && c.screen == core::Screen::Editor);
    let (dp, ds) = with(|c| (c.lib.prefs.default_paper, c.lib.prefs.default_page_size));
    let cur = with(|c| c.session.as_ref().and_then(|s| s.ed.pages.get(s.ed.current_page()).map(|p| (p.paper, p.size))));
    let (p0, s0) = if has_note { cur.unwrap_or((dp, ds)) } else { (dp, ds) };
    let mut paper = use_signal(|| p0);
    let mut size = use_signal(|| s0);
    let mut all = use_signal(|| false);
    let mut make_default = use_signal(|| false);
    rsx! {
        h2 { id: "modal-title", if has_note { {crate::util::t("web-pages-papier-page")} } else { {crate::util::t("web-library-nouvelle-note")} } }
        div { class: "paper-grid", role: "radiogroup", "aria-label": crate::util::t("web-pages-papier-2"),
            for p in PaperKind::ALL {
                button { key: "{paper_label(p)}", class: "paper-choice", role: "radio", "aria-checked": "{paper() == p}", onclick: move |_| paper.set(p),
                    span { class: "{paper_class(p)} swatch-page", "aria-hidden": "true" }
                    span { "{paper_label(p)}" }
                }
            }
        }
        label { class: "field",
            span { {crate::util::t("web-pages-format")} }
            select { value: "{size_label(size())}", onchange: move |e: FormEvent| { if let Some(s) = PageSize::ALL.into_iter().find(|s| size_label(*s) == e.value()) { size.set(s); } },
                for s in PageSize::ALL { option { key: "{size_label(s)}", value: "{size_label(s)}", selected: size() == s, "{size_label(s)}" } }
            }
        }
        if has_note {
            label { class: "check-row", input { r#type: "checkbox", checked: all(), onchange: move |e: FormEvent| all.set(e.checked()) } span { {crate::util::t("web-pages-appliquer-toutes-pages")} } }
        }
        label { class: "check-row", input { r#type: "checkbox", checked: make_default(), onchange: move |e: FormEvent| make_default.set(e.checked()) } span { {crate::util::t("web-pages-utiliser-nouvelles-notes")} } }
        div { class: "modal-actions",
            button { class: "btn", onclick: move |_| { with(|c| c.ui.close_modal()); core::refresh(); }, {crate::util::t("web-calendar-annuler")} }
            button { class: "btn primary", "data-autofocus": "1", onclick: move |_| {
                let (p, s) = (paper(), size());
                with(|c| {
                    c.ui.close_modal();
                    if make_default() { c.lib.prefs.default_paper = p; c.lib.prefs.default_page_size = s; c.lib.save_prefs(); }
                });
                let (pi, si) = (PaperKind::ALL.iter().position(|x| *x == p).unwrap_or(0) as u8, PageSize::ALL.iter().position(|x| *x == s).unwrap_or(0) as u8);
                if has_note {
                    let pg = if all() { None } else { with(|c| c.session.as_ref().map(|x| x.ed.current_page() as u32)) };
                    cmd(C::SetPaper { page: pg, paper: pi, size: si });
                } else {
                    core::new_note(false);
                    cmd(C::SetPaper { page: None, paper: pi, size: si });
                }
            }, if has_note { {crate::util::t("web-find-appliquer")} } else { {crate::util::t("web-pages-creer-note")} } }
        }
    }
}
