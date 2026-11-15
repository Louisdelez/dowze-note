//! Paramètres d'un graphe du modèle (`EntityBody::Graph`) ↔ [`GraphSpec`] (fonction `model`).
//! Partagé par `nb-app` (édition, canevas) et `nb-pdf` (export).

use nb_model::entities::{GraphProps, GraphState};
use nb_model::values::{Color, GraphFunction, GraphRange, Size};

use crate::{FunctionSpec, GraphSpec};

/// Paramètres du modèle → `GraphSpec` ; taille = cadre × `scale` (échelle du placement).
pub fn spec_of(g: &GraphState, scale: (f32, f32)) -> GraphSpec {
    GraphSpec {
        functions: g.functions.value.iter().map(|f| FunctionSpec { source: f.source.clone(), color: [f.color.r, f.color.g, f.color.b, f.color.a] }).collect(),
        x_range: g.x_range.value.map(|r| (r.min, r.max)),
        y_range: g.y_range.value.map(|r| (r.min, r.max)),
        x_label: g.x_label.value.clone(),
        y_label: g.y_label.value.clone(),
        pi_units: g.pi_units.value,
        graph_only: g.graph_only.value,
        grid: g.grid.value,
        key_points: g.key_points.value,
        width: g.size.value.width * scale.0.abs().max(0.01),
        height: g.size.value.height * scale.1.abs().max(0.01),
    }
}

/// `GraphSpec` → propriétés du modèle.
pub fn props_of(spec: &GraphSpec) -> GraphProps {
    GraphProps {
        size: Size::new(spec.width, spec.height),
        functions: spec.functions.iter().map(|f| GraphFunction { source: f.source.clone(), color: Color { r: f.color[0], g: f.color[1], b: f.color[2], a: f.color[3] } }).collect(),
        x_range: spec.x_range.map(|(min, max)| GraphRange { min, max }),
        y_range: spec.y_range.map(|(min, max)| GraphRange { min, max }),
        x_label: spec.x_label.clone(),
        y_label: spec.y_label.clone(),
        pi_units: spec.pi_units,
        graph_only: spec.graph_only,
        grid: spec.grid,
        key_points: spec.key_points,
        ..GraphProps::default()
    }
}
