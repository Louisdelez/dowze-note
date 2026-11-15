//! Tableaux : lecture du modèle, mise en page des cellules, édition des axes.
//!
//! Le tableau vit dans `nb-model` (`BlockEntity::table` : RGA de lignes et de colonnes,
//! tailles LWW, ligne d'en-tête, cellules créées à la demande et rangées par coordonnées).
//! Une cellule est un champ de texte riche comme un autre : l'éditeur la modifie avec un
//! [`TextEditor`](crate::TextEditor) dont le champ est l'entité de la cellule.

use nb_model::ids::{AxisId, EntityId, OpId, PageId};
use nb_model::note::Note;
use nb_model::op::{DeleteTarget, Payload};
use nb_model::state::{NoteState, TextKey};
use nb_model::entities::{BlockProps, TableCell};
use nb_model::values::{Axis, BlockKind, Point, Rect, Size, TableInit};

use crate::display::{rect, DisplayItem, DisplayList};
use crate::geometry::CaretPos;
use crate::layout::{FieldLayout, Flow, Overlay, TextEngine};
use crate::snapshot::FieldSnapshot;

/// Largeur de colonne par défaut.
pub const DEFAULT_COLUMN_WIDTH: f32 = 120.0;
/// Hauteur de ligne par défaut.
pub const DEFAULT_ROW_HEIGHT: f32 = 32.0;
/// Taille minimale d'un axe.
pub const MIN_AXIS_SIZE: f32 = 16.0;

/// Vue d'un tableau du modèle.
#[derive(Clone, Debug, PartialEq)]
pub struct TableModel {
    /// Bloc tableau.
    pub table: EntityId,
    /// Lignes visibles, dans l'ordre.
    pub rows: Vec<AxisId>,
    /// Colonnes visibles.
    pub columns: Vec<AxisId>,
    /// Hauteurs stockées (minimales).
    pub row_heights: Vec<f32>,
    /// Largeurs.
    pub column_widths: Vec<f32>,
    /// Ligne d'en-tête.
    pub header_row: bool,
    /// Entité de cellule par (ligne, colonne), si créée.
    pub cells: Vec<Vec<Option<EntityId>>>,
}

impl TableModel {
    /// Lit un tableau.
    pub fn read(state: &NoteState, table: EntityId) -> Option<Self> {
        let t = state.block(table)?.table.as_ref()?;
        let rows: Vec<AxisId> = t.rows.ids().collect();
        let columns: Vec<AxisId> = t.columns.ids().collect();
        let size = |axis, id, def: f32| t.size_of(axis, id).filter(|s| *s > 0.0).unwrap_or(def);
        Some(TableModel {
            table,
            row_heights: rows.iter().map(|r| size(Axis::Rows, *r, DEFAULT_ROW_HEIGHT)).collect(),
            column_widths: columns.iter().map(|c| size(Axis::Columns, *c, DEFAULT_COLUMN_WIDTH)).collect(),
            header_row: t.header_row.value,
            cells: rows.iter().map(|r| columns.iter().map(|c| t.cell(*r, *c)).collect()).collect(),
            rows,
            columns,
        })
    }

    /// Clé de texte d'une cellule.
    pub fn key(&self, row: usize, col: usize) -> TextKey {
        TextKey::Cell { table: self.table, row: self.rows[row], column: self.columns[col] }
    }

    /// Cellule suivante (Tab) ou précédente (⇧Tab), en ordre de lecture.
    pub fn next_cell(&self, row: usize, col: usize, backwards: bool) -> Option<(usize, usize)> {
        let n = self.columns.len();
        let i = row * n + col;
        let j = if backwards { i.checked_sub(1)? } else { i + 1 };
        (j < self.rows.len() * n).then(|| (j / n, j % n))
    }
}

/// Crée un bloc tableau de `rows × columns`.
pub fn create_table(note: &mut Note, page: PageId, origin: Point, rows: u32, columns: u32, header_row: bool) -> EntityId {
    let init = TableInit {
        rows,
        columns,
        column_width: DEFAULT_COLUMN_WIDTH,
        row_height: DEFAULT_ROW_HEIGHT,
        header_row,
        ..Default::default()
    };
    let size = Size::new(DEFAULT_COLUMN_WIDTH * columns as f32, DEFAULT_ROW_HEIGHT * rows as f32);
    note.create_block(page, origin, BlockProps { kind: BlockKind::Table, size, ..Default::default() }, Some(init))
}

/// Insère `count` lignes ou colonnes avant l'indice `index` (`index` = nombre d'axes : à la
/// fin).
pub fn insert_axis(note: &mut Note, table: EntityId, axis: Axis, index: usize, count: u32) -> Option<OpId> {
    let t = note.state().block(table)?.table.as_ref()?;
    let rga = t.axis(axis);
    let after = if index == 0 { None } else { Some(rga.nth_slot(index - 1)?) };
    let def = if axis == Axis::Rows { DEFAULT_ROW_HEIGHT } else { DEFAULT_COLUMN_WIDTH };
    Some(note.commit(Payload::InsertTableAxis { table, axis, after, count, sizes: vec![def; count as usize] }))
}

/// Supprime la ligne ou colonne d'indice `index`.
pub fn delete_axis(note: &mut Note, table: EntityId, axis: Axis, index: usize) -> Option<OpId> {
    let t = note.state().block(table)?.table.as_ref()?;
    let id = t.axis(axis).nth(index)?;
    Some(note.set_deleted(vec![DeleteTarget::TableAxis { table, axis, id }], true))
}

/// Change la taille (largeur de colonne, hauteur de ligne) d'un axe.
pub fn resize_axis(note: &mut Note, table: EntityId, axis: Axis, index: usize, size: f32) -> Option<OpId> {
    let t = note.state().block(table)?.table.as_ref()?;
    let id = t.axis(axis).nth(index)?;
    let s = size.max(MIN_AXIS_SIZE);
    let (column_widths, row_heights) = match axis {
        Axis::Columns => (vec![(id, s)], Vec::new()),
        Axis::Rows => (Vec::new(), vec![(id, s)]),
    };
    Some(note.commit(Payload::ModifyTable { table, column_widths, row_heights, header_row: None }))
}

/// Active ou retire la ligne d'en-tête.
pub fn set_header_row(note: &mut Note, table: EntityId, on: bool) -> OpId {
    note.commit(Payload::ModifyTable { table, column_widths: Vec::new(), row_heights: Vec::new(), header_row: Some(on) })
}

/// Champ éditable d'une cellule (la crée si besoin).
pub fn cell_field(note: &mut Note, table: EntityId, row: usize, col: usize) -> Option<EntityId> {
    let m = TableModel::read(note.state(), table)?;
    if let Some(Some(e)) = m.cells.get(row).and_then(|r| r.get(col)) {
        return Some(*e);
    }
    let (r, c) = (*m.rows.get(row)?, *m.columns.get(col)?);
    Some(note.commit(Payload::CreateTableCell(TableCell { table, row: r, column: c })))
}

/// Cellule mise en page.
#[derive(Clone, Debug)]
pub struct CellLayout {
    /// Ligne.
    pub row: usize,
    /// Colonne.
    pub col: usize,
    /// Rectangle de la cellule (coordonnées du tableau).
    pub rect: Rect,
    /// Origine du texte.
    pub text_origin: Point,
    /// Texte mis en page (coordonnées de la cellule, origine = `text_origin`).
    pub layout: FieldLayout,
}

/// Tableau mis en page.
#[derive(Clone, Debug)]
pub struct TableLayout {
    /// Modèle lu.
    pub model: TableModel,
    /// Cellules, ligne par ligne.
    pub cells: Vec<CellLayout>,
    /// Abscisses des bords de colonnes (n + 1).
    pub column_x: Vec<f32>,
    /// Ordonnées des bords de lignes (n + 1).
    pub row_y: Vec<f32>,
    /// Taille totale.
    pub size: Size,
    /// Liste d'affichage (coordonnées du tableau).
    pub display: DisplayList,
}

impl TableLayout {
    /// Cellule et position du texte sous un point (coordonnées du tableau).
    pub fn hit(&self, pt: Point) -> Option<(usize, usize, CaretPos)> {
        let col = self.column_x.windows(2).position(|w| pt.x >= w[0] && pt.x < w[1])?;
        let row = self.row_y.windows(2).position(|w| pt.y >= w[0] && pt.y < w[1])?;
        let c = self.cells.iter().find(|c| c.row == row && c.col == col)?;
        let local = Point::new(pt.x - c.text_origin.x, pt.y - c.text_origin.y);
        Some((row, col, c.layout.hit(local)))
    }

    /// Bord de colonne ou de ligne sous le point (poignée de redimensionnement, tolérance 4).
    pub fn border_at(&self, pt: Point) -> Option<(Axis, usize)> {
        let tol = 4.0;
        if let Some(i) = self.column_x.iter().skip(1).position(|x| (pt.x - x).abs() <= tol) {
            return Some((Axis::Columns, i));
        }
        self.row_y.iter().skip(1).position(|y| (pt.y - y).abs() <= tol).map(|i| (Axis::Rows, i))
    }
}

/// Met en page un tableau. `editing` : (ligne, colonne, couche) de la cellule en cours
/// d'édition (composition IME, style de saisie).
pub fn layout_table(engine: &mut TextEngine, state: &NoteState, table: EntityId, editing: Option<(usize, usize, &Overlay)>) -> Option<TableLayout> {
    let model = TableModel::read(state, table)?;
    let th = engine.theme.clone();
    let (py, px) = th.table_cell_padding;
    let mut column_x = vec![0.0f32];
    for w in &model.column_widths {
        column_x.push(column_x.last().copied().unwrap_or(0.0) + w);
    }
    // Première passe : contenu de chaque cellule.
    let mut contents: Vec<Vec<FieldLayout>> = Vec::with_capacity(model.rows.len());
    let empty_overlay = Overlay::default();
    for r in 0..model.rows.len() {
        let mut row = Vec::with_capacity(model.columns.len());
        for c in 0..model.columns.len() {
            let mut snap = match state.texts.get(&model.key(r, c)) {
                Some(t) => FieldSnapshot::from_rich_text(t),
                None => FieldSnapshot::from_plain(""),
            };
            if model.header_row && r == 0 {
                for p in &mut snap.paragraphs {
                    for run in &mut p.runs {
                        run.style.bold = true;
                    }
                }
            }
            let overlay = match editing {
                Some((er, ec, o)) if er == r && ec == c => o,
                _ => &empty_overlay,
            };
            let w = (model.column_widths[c] - 2.0 * px).max(4.0);
            row.push(engine.layout(&snap, &Flow::new(w), overlay));
        }
        contents.push(row);
    }
    let mut row_y = vec![0.0f32];
    for (r, h) in model.row_heights.iter().enumerate() {
        let content = contents[r].iter().map(|l| l.bottom).fold(0.0f32, f32::max) + 2.0 * py;
        row_y.push(row_y.last().copied().unwrap_or(0.0) + h.max(content));
    }
    let width = *column_x.last().unwrap_or(&0.0);
    let height = *row_y.last().unwrap_or(&0.0);
    let mut display = DisplayList::new();
    if model.header_row && !model.rows.is_empty() {
        display.push(DisplayItem::FillRect { rect: rect(0.0, 0.0, width, row_y[1]), color: th.table_header_bg, radius: 0.0 });
    }
    let mut cells = Vec::new();
    for (r, row) in contents.into_iter().enumerate() {
        for (c, layout) in row.into_iter().enumerate() {
            let cell_rect = rect(column_x[c], row_y[r], column_x[c + 1] - column_x[c], row_y[r + 1] - row_y[r]);
            let origin = Point::new(column_x[c] + px, row_y[r] + py);
            display.extend_translated(&layout.display, origin.x, origin.y);
            cells.push(CellLayout { row: r, col: c, rect: cell_rect, text_origin: origin, layout });
        }
    }
    let grid = th.table_grid;
    for x in &column_x {
        display.push(DisplayItem::Line { from: Point::new(*x, 0.0), to: Point::new(*x, height), color: grid, width: 1.0 });
    }
    for y in &row_y {
        display.push(DisplayItem::Line { from: Point::new(0.0, *y), to: Point::new(width, *y), color: grid, width: 1.0 });
    }
    Some(TableLayout { model, cells, column_x, row_y, size: Size::new(width, height), display })
}
