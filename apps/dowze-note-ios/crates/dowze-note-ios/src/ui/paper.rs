//! Papier et format (spec 09 / 19) : motif, format, page courante ou toutes les pages.

use dowze_note_ios_core::l10n::tk;
use std::cell::Cell;
use std::rc::Rc;

use nb_app::types::{PageSize, PaperKind};
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_ui_kit::{UIButton, UIButtonConfiguration};

use super::popovers::PanelController;
use super::util::{action, ns};
use crate::app::state;

/// Papiers : clé du libellé, type, symbole.
const PAPERS: [(&str, PaperKind, &str); 4] = [("ios-common-uni", PaperKind::Blank, "rectangle"), ("ios-common-ligne", PaperKind::Lined, "line.3.horizontal"), ("ios-common-quadrille", PaperKind::Grid, "squareshape.split.3x3"), ("ios-common-pointille", PaperKind::Dotted, "circle.grid.3x3")];
/// Formats : clé du libellé (ou nom international), format.
const SIZES: [(&str, PageSize); 4] = [("ios-common-lettre-us", PageSize::Letter), ("A4", PageSize::A4), ("ios-common-legal-us", PageSize::Legal), ("A5", PageSize::A5)];

/// Popover « Papier et format ».
pub fn paper_controller(handle: u64, mtm: MainThreadMarker) -> Retained<PanelController> {
    let (page, cur) = state::with(|a| a.core.editors.get(&handle).map(|e| {
        let i = e.current_page();
        (i, e.pages.get(i).map(|p| (p.paper, p.size)).unwrap_or_default())
    }))
    .flatten()
    .unwrap_or_default();
    PanelController::new(mtm, tk("ios-common-papier"), move |panel, stack| {
        let all = Rc::new(Cell::new(false));
        let size = Rc::new(Cell::new(cur.1));
        let paper = Rc::new(Cell::new(cur.0));
        let apply = {
            let (all, size, paper) = (all.clone(), size.clone(), paper.clone());
            Rc::new(move || {
                let target = if all.get() { None } else { Some(page as u32) };
                let paper_code = PAPERS.iter().position(|(_, k, _)| *k == paper.get()).unwrap_or(1) as u8;
                let size_code = SIZES.iter().position(|(_, z)| *z == size.get()).unwrap_or(0) as u8;
                // `SetPaper` : 0 vierge, 1 lignes, 2 quadrillage, 3 points ; 0 Letter, 1 A4, 2 Legal, 3 A5.
                state::edit(handle, nb_app::commands::EditCommand::SetPaper { page: target, paper: paper_code, size: size_code });
            })
        };
        let mtm = panel.mtm();
        let a1 = all.clone();
        let a2 = all.clone();
        let seg_items = vec![
            action(tk("ios-paper-cette-page"), None, mtm, move || a1.set(false)),
            action(tk("ios-paper-toutes-pages"), None, mtm, move || a2.set(true)),
        ];
        let seg = objc2_ui_kit::UISegmentedControl::initWithFrame_actions(objc2_ui_kit::UISegmentedControl::alloc(mtm), Default::default(), &objc2_foundation::NSArray::from_retained_slice(&seg_items));
        seg.setSelectedSegmentIndex(0);
        stack.addArrangedSubview(&seg);
        for (key, kind, sym) in PAPERS {
            let label = tk(key);
            let cfg = if kind == cur.0 { UIButtonConfiguration::tintedButtonConfiguration(mtm) } else { UIButtonConfiguration::plainButtonConfiguration(mtm) };
            cfg.setTitle(Some(&ns(label)));
            cfg.setImage(super::util::symbol(sym).as_deref());
            cfg.setImagePadding(10.0);
            let (p, ap) = (paper.clone(), apply.clone());
            let act = action(label, None, mtm, move || {
                p.set(kind);
                ap();
            });
            let b = UIButton::buttonWithConfiguration_primaryAction(&cfg, Some(&act));
            b.setContentHorizontalAlignment(objc2_ui_kit::UIControlContentHorizontalAlignment::Leading);
            stack.addArrangedSubview(&b);
        }
        let size_items: Vec<_> = SIZES
            .iter()
            .map(|(t, s)| {
                let (sz, ap, s) = (size.clone(), apply.clone(), *s);
                action(tk(t), None, mtm, move || {
                    sz.set(s);
                    ap();
                })
            })
            .collect();
        let sizes = objc2_ui_kit::UISegmentedControl::initWithFrame_actions(objc2_ui_kit::UISegmentedControl::alloc(mtm), Default::default(), &objc2_foundation::NSArray::from_retained_slice(&size_items));
        sizes.setSelectedSegmentIndex(SIZES.iter().position(|(_, s)| *s == cur.1).unwrap_or(0) as isize);
        stack.addArrangedSubview(&sizes);
    })
}
