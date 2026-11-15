use nb_plot::*;

fn curves(g: &Graph, i: u8) -> Vec<&Polyline> {
    g.polylines.iter().filter(|p| p.role == Role::Curve(i)).collect()
}

#[test]
fn parabola_and_line() {
    let g = plot(&GraphSpec::of(&["f(x) = x^2", "y = 2x + 3"])).unwrap();
    let inter: Vec<_> = g.key_points.iter().filter(|k| k.kind == KeyKind::Intersection).collect();
    assert_eq!(inter.len(), 2, "{:?}", g.key_points);
    assert!((inter[0].x + 1.0).abs() < 1e-6 && (inter[1].x - 3.0).abs() < 1e-6);
    assert!(g.labels.iter().any(|l| l.text == "(3, 9)"), "{:?}", g.labels.iter().map(|l| &l.text).collect::<Vec<_>>());
    // Les deux courbes restent dans la zone de tracé.
    let [ax, ay, aw, ah] = g.plot_area;
    for i in 0..2 {
        for p in curves(&g, i) {
            for q in &p.points {
                assert!(q[0] >= ax - 0.01 && q[0] <= ax + aw + 0.01 && q[1] >= ay - 1.0 && q[1] <= ay + ah + 1.0, "{q:?}");
            }
        }
    }
    // y auto : la parabole sur [-10, 10] monte à 100, l'axe des x reste visible.
    assert!(g.y_range.0 < 0.0 && g.y_range.1 >= 100.0, "{:?}", g.y_range);
}

#[test]
fn single_function_min_max_roots() {
    let g = plot(&GraphSpec::of(&["x^3 - 3x"])).unwrap();
    let kinds: Vec<KeyKind> = g.key_points.iter().map(|k| k.kind).collect();
    assert_eq!(kinds.iter().filter(|k| **k == KeyKind::Root).count(), 3);
    assert!(kinds.contains(&KeyKind::Minimum) && kinds.contains(&KeyKind::Maximum));
}

#[test]
fn asymptote_guard_tan() {
    let mut s = GraphSpec::of(&["tan x"]);
    s.pi_units = true;
    let g = plot(&s).unwrap();
    assert_eq!(g.x_range, (-2.0 * std::f64::consts::PI, 2.0 * std::f64::consts::PI));
    assert_eq!(g.asymptotes.len(), 4, "{:?}", g.asymptotes);
    // Une branche par période : au moins 5 morceaux de courbe, aucun saut vertical géant.
    let parts = curves(&g, 0);
    assert!(parts.len() >= 5, "{}", parts.len());
    for p in parts {
        for w in p.points.windows(2) {
            let dy = (w[1][1] - w[0][1]).abs();
            let dx = (w[1][0] - w[0][0]).abs();
            assert!(!(dy > 0.9 * g.plot_area[3] && dx < 1.0), "segment vertical à travers une asymptote");
        }
    }
    assert!(g.labels.iter().any(|l| l.text == "π"), "{:?}", g.labels.iter().map(|l| &l.text).collect::<Vec<_>>());
    assert!(g.labels.iter().any(|l| l.text == "-2π" || l.text == "-3π/2"));
}

#[test]
fn reciprocal_and_user_ranges() {
    let mut s = GraphSpec::of(&["1/x"]);
    s.x_range = Some((-2.0, 2.0));
    s.y_range = Some((-5.0, 5.0));
    let g = plot(&s).unwrap();
    assert_eq!(g.x_range, (-2.0, 2.0));
    assert_eq!(g.y_range, (-5.0, 5.0));
    assert_eq!(g.asymptotes.len(), 1);
    assert!(curves(&g, 0).len() >= 2);
    assert!(g.key_points.is_empty(), "{:?}", g.key_points);
}

#[test]
fn errors_and_limits() {
    assert_eq!(plot(&GraphSpec::default()), Err(PlotError::Empty));
    let mut s = GraphSpec::of(&["x"]);
    s.functions.push(FunctionSpec { source: "x".into(), color: [0; 4] });
    s.functions.push(FunctionSpec { source: "x".into(), color: [0; 4] });
    assert_eq!(plot(&s), Err(PlotError::TooMany));
    assert!(matches!(plot(&GraphSpec::of(&["2 + "])), Err(PlotError::Parse(0, _))));
    let mut s = GraphSpec::of(&["x"]);
    s.x_range = Some((3.0, 1.0));
    assert_eq!(plot(&s), Err(PlotError::BadRange));
}

#[test]
fn graph_only_and_constant() {
    let mut s = GraphSpec::of(&["3"]);
    s.graph_only = true;
    let g = plot(&s).unwrap();
    assert!(g.labels.is_empty());
    assert!(g.polylines.iter().all(|p| matches!(p.role, Role::Curve(_) | Role::Marker)));
    assert!(g.y_range.0 < 3.0 && g.y_range.1 > 3.0);
}

#[test]
fn domain_and_steps() {
    let g = plot(&GraphSpec::of(&["sqrt(x)", "ln x"])).unwrap();
    assert_eq!(g.key_points.iter().filter(|k| k.kind == KeyKind::Intersection).count(), 0);
    let g = plot(&GraphSpec::of(&["floor(x)"])).unwrap();
    // Escalier : morceaux séparés, pas de contremarches verticales.
    assert!(curves(&g, 0).len() >= 15, "{}", curves(&g, 0).len());
}

#[test]
fn auto_x_widens_for_far_points() {
    let g = plot(&GraphSpec::of(&["(x - 30)^2 - 4"])).unwrap();
    assert!(g.x_range.1 > 32.0, "{:?}", g.x_range);
}

#[test]
fn recognized_latex_to_graph() {
    let e = function_from_recognized(r"y=\frac{1}{2}x^{2}-1").unwrap();
    let g = plot(&GraphSpec::of(&[&e])).unwrap();
    assert_eq!(g.key_points.iter().filter(|k| k.kind == KeyKind::Root).count(), 2);
}

#[test]
fn spec_roundtrip_json() {
    let s = GraphSpec::of(&["x^2", "x"]);
    let j = serde_json::to_string(&s).unwrap();
    let back: GraphSpec = serde_json::from_str(&j).unwrap();
    assert_eq!(s, back);
}

#[test]
fn ticks_and_format() {
    assert_eq!(nice_step(20.0, 8.0), 2.0);
    assert_eq!(nice_step(1.0, 8.0), 0.1);
    assert_eq!(format_number(0.30000000000000004, 0.1), "0.3");
    assert_eq!(format_number(-2.0, 2.0), "-2");
    assert_eq!(format_pi(std::f64::consts::FRAC_PI_2, 2), "π/2");
    assert_eq!(format_pi(-3.0 * std::f64::consts::FRAC_PI_2, 2), "-3π/2");
    assert_eq!(format_pi(2.0 * std::f64::consts::PI, 2), "2π");
    assert_eq!(format_point(-0.0001, 2.5), "(0, 2.5)");
}

#[test]
fn performance_is_interactive() {
    // Aperçu en direct : chaque frappe recalcule le graphe.
    let t = std::time::Instant::now();
    for _ in 0..5 {
        plot(&GraphSpec::of(&["sin(1/x)", "x^3/10 - x"])).unwrap();
    }
    let per = t.elapsed().as_secs_f64() / 5.0;
    eprintln!("plot sin(1/x) + cubique : {:.1} ms", per * 1e3);
    assert!(per < if cfg!(debug_assertions) { 3.0 } else { 0.1 });
}

#[test]
fn key_point_labels_do_not_overlap() {
    // Beaucoup de points remarquables proches : x² − 2 et sin x en unités π (cas du rendu).
    let mut s = GraphSpec::of(&["f(x) = x^2 - 2", "g(x) = sin x"]);
    s.pi_units = true;
    let g = plot(&s).unwrap();
    let boxes: Vec<[f32; 4]> = g.labels.iter().map(label_box).collect();
    for i in 0..boxes.len() {
        for j in i + 1..boxes.len() {
            let (a, b) = (boxes[i], boxes[j]);
            let ov = a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
            // Les graduations entre elles peuvent se toucher ; les points remarquables jamais.
            let kp = |t: &str| t.starts_with('(');
            if kp(&g.labels[i].text) || kp(&g.labels[j].text) {
                assert!(!ov, "« {} » chevauche « {} »", g.labels[i].text, g.labels[j].text);
            }
        }
        let b = boxes[i];
        assert!(b[0] >= -0.01 && b[1] >= -0.01 && b[2] <= g.width + 0.01 && b[3] <= g.height + 0.01 || !g.labels[i].text.starts_with('('));
    }
    assert!(g.labels.iter().filter(|l| l.text.starts_with('(')).count() >= 3);
}
