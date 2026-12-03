//! Modèles de page (spec 09), autocollants (spec 17) et recherche dans la note (⌘F) pour
//! l'éditeur. Modèles : `nb_app::templates` (12 modèles dessinés par Dowze Note, aperçus rendus,
//! nouvelle page ou fond de la page courante) ; autocollants : `nb_app::stickers::StickerBook`
//! (enregistrer la sélection, insérer au centre) ; recherche : `EditCommand::Find*`.

use dowze_note_ios_core::l10n::tk;
use nb_app::commands::EditCommand;
use nb_app::types::Color;
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_ui_kit::{UIImage, UIImageView, UIViewController};

use super::list_panel::ListPanel;
use super::util::{self, action, menu};
use crate::app::state;

/// Accent des modèles (sarcelle de Dowze Note).
const ACCENT: Color = Color::rgb(0x1d, 0x85, 0x82);

fn rgba_image(w: u32, h: u32, rgba: &[u8]) -> Option<Retained<UIImage>> {
    let png = nb_render::offscreen::encode_png(w, h, rgba).ok()?;
    util::image_png(&png)
}

fn apply_template(handle: u64, id: &str, current_page: bool) -> Result<usize, String> {
    let r = state::with(|a| {
        let size = a.core.lib.prefs.default_page_size;
        let choice = nb_app::templates::TemplateChoice { id: id.to_owned(), size, landscape: false, accent: ACCENT };
        let e = a.core.editors.get_mut(&handle).ok_or(tk("ios-common-note-fermee"))?;
        let page = current_page.then(|| e.current_page());
        nb_app::templates::apply_template(&a.pdf, e, &a.core.lib.store, &choice, page)
    })
    .unwrap_or_else(|| Err(tk("ios-common-application-non-prete").into()));
    state::notify_editor(handle);
    r
}

/// Sélecteur de modèles : aperçu, « Nouvelle page » ou « Fond de cette page ».
pub fn templates_controller(handle: u64, mtm: MainThreadMarker) -> Retained<ListPanel> {
    ListPanel::new(mtm, tk("ios-common-modeles"), move |panel, stack| {
        let mut category = String::new();
        for t in nb_app::templates::catalog() {
            let name = t.name_text();
            if t.category_text() != category {
                category = t.category_text();
                panel.header(stack, &category);
            }
            let preview = state::with(|a| {
                let choice = nb_app::templates::TemplateChoice { id: t.id.into(), size: a.core.lib.prefs.default_page_size, landscape: false, accent: ACCENT };
                nb_app::templates::template_preview(&a.pdf, &choice, 180)
            })
            .flatten()
            .and_then(|(w, h, px)| rgba_image(w, h, &px));
            if let Some(img) = preview {
                let iv = UIImageView::initWithImage(UIImageView::alloc(panel.mtm()), Some(&img));
                iv.setContentMode(objc2_ui_kit::UIViewContentMode::ScaleAspectFit);
                util::activate(&[iv.heightAnchor().constraintEqualToConstant(140.0)]);
                util::ax_label(&iv, &dowze_note_ios_core::l10n::t_args("ios-features-preview", &[("name", name.as_str().into())]));
                stack.addArrangedSubview(&iv);
            }
            let (id1, id2) = (t.id, t.id);
            let (w1, w2) = (panel.weak(), panel.weak());
            let items = vec![
                Retained::into_super(action(tk("ios-features-nouvelle-page"), Some("doc.badge.plus"), panel.mtm(), move || {
                    let r = apply_template(handle, id1, false);
                    if let (Err(e), Some(p)) = (r, w1.load()) {
                        util::alert(&p, tk("ios-features-modele"), &e);
                    } else if let Some(p) = w1.load() {
                        p.dismissViewControllerAnimated_completion(true, None);
                    }
                })),
                Retained::into_super(action("Fond de cette page", Some("doc.on.doc"), panel.mtm(), move || {
                    let r = apply_template(handle, id2, true);
                    if let (Err(e), Some(p)) = (r, w2.load()) {
                        util::alert(&p, tk("ios-features-modele"), &e);
                    } else if let Some(p) = w2.load() {
                        p.dismissViewControllerAnimated_completion(true, None);
                    }
                })),
            ];
            panel.row(stack, &name, "", "doc.text.image", None, Some(menu(&name, items, panel.mtm())));
        }
    })
}

/// Enregistre la sélection comme autocollant (nom demandé).
pub fn save_sticker(vc: &UIViewController, handle: u64) {
    util::prompt(vc, tk("ios-features-nouvel-autocollant"), tk("ios-features-autocollant"), tk("ios-common-enregistrer"), move |name| {
        state::with(|a| {
            let store = &a.core.lib.store;
            if let Some(e) = a.core.editors.get(&handle) {
                if a.stickers.save_selection(e, &name).is_some() {
                    let _ = a.stickers.save(store);
                }
            }
        });
    });
}

/// Carnet d'autocollants : insérer au centre, renommer, supprimer.
pub fn stickers_controller(handle: u64, mtm: MainThreadMarker) -> Retained<ListPanel> {
    ListPanel::new(mtm, tk("ios-features-autocollants"), move |panel, stack| {
        let list: Vec<(String, String, Option<Vec<u8>>)> = state::with(|a| a.stickers.list().iter().map(|s| (s.id.clone(), s.name.clone(), s.thumb_png.clone())).collect()).unwrap_or_default();
        if list.is_empty() {
            panel.text(stack, tk("ios-features-aucun-autocollant-selectionnez-encre-puis"), unsafe { objc2_ui_kit::UIFontTextStyleFootnote });
        }
        for (id, name, thumb) in list {
            if let Some(img) = thumb.as_deref().and_then(util::image_png) {
                let iv = UIImageView::initWithImage(UIImageView::alloc(panel.mtm()), Some(&img));
                iv.setContentMode(objc2_ui_kit::UIViewContentMode::ScaleAspectFit);
                util::activate(&[iv.heightAnchor().constraintEqualToConstant(80.0)]);
                stack.addArrangedSubview(&iv);
            }
            let (i1, i2, i3) = (id.clone(), id.clone(), id.clone());
            let (w1, w2, w3) = (panel.weak(), panel.weak(), panel.weak());
            let items = vec![
                Retained::into_super(action(tk("ios-common-inserer"), Some("plus"), panel.mtm(), move || {
                    state::with(|a| {
                        if let Some(e) = a.core.editors.get_mut(&handle) {
                            a.stickers.insert(e, &i1, None);
                        }
                    });
                    state::notify_editor(handle);
                    if let Some(p) = w1.load() {
                        p.dismissViewControllerAnimated_completion(true, None);
                    }
                })),
                Retained::into_super(action(tk("ios-common-renommer-2"), Some("pencil"), panel.mtm(), move || {
                    let Some(p) = w2.load() else { return };
                    let (id, w) = (i2.clone(), p.weak());
                    util::prompt(&p, tk("ios-common-renommer"), "", tk("ios-common-renommer"), move |n| {
                        state::with(|a| {
                            a.stickers.rename(&id, &n);
                            let _ = a.stickers.save(&a.core.lib.store);
                        });
                        if let Some(p) = w.load() {
                            p.reload();
                        }
                    });
                })),
                Retained::into_super(util::destructive(action(tk("ios-common-supprimer"), Some("trash"), panel.mtm(), move || {
                    state::with(|a| {
                        a.stickers.remove(&i3);
                        let _ = a.stickers.save(&a.core.lib.store);
                    });
                    if let Some(p) = w3.load() {
                        p.reload();
                    }
                }))),
            ];
            panel.row(stack, &name, "", "seal", None, Some(menu(&name, items, panel.mtm())));
        }
    })
}

/// Recherche dans la note : saisie, occurrence suivante / précédente, remplacer, fermer.
pub fn find(vc: &UIViewController, handle: u64) {
    let w = objc2::rc::Weak::from_retained(&objc2::Message::retain(vc));
    util::prompt(vc, tk("ios-features-rechercher-note"), "", tk("ios-features-rechercher"), move |q| {
        let r = state::edit(handle, EditCommand::Find { query: q.clone(), case_sensitive: false, whole_word: false });
        let n = match r {
            nb_app::api::Reply::Text(t) => t.find_count,
            _ => 0,
        };
        if let Some(vc) = w.load() {
            let msg = if n == 0 { dowze_note_ios_core::l10n::t_args("ios-features-find-none", &[("query", q.as_str().into())]) } else { dowze_note_ios_core::l10n::t_args("ios-features-find-count", &[("query", q.as_str().into()), ("count", n.into())]) };
            util::alert(&vc, tk("ios-features-recherche"), &msg);
        }
    });
}

/// Présente un panneau en feuille (avec barre de navigation).
pub fn present_sheet(from: &UIViewController, vc: &UIViewController) {
    let mtm = MainThreadMarker::from(from);
    let nav = objc2_ui_kit::UINavigationController::initWithRootViewController(objc2_ui_kit::UINavigationController::alloc(mtm), vc);
    nav.setModalPresentationStyle(objc2_ui_kit::UIModalPresentationStyle::FormSheet);
    from.presentViewController_animated_completion(&nav, true, None);
}
