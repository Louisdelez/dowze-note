//! Accessibility tree for TalkBack: Slint elements → AccessKit `TreeUpdate`.
//!
//! Slint 1.18's Android backend builds no accessibility tree (TalkBack sees an empty
//! `NativeActivity`). The app walks Slint's element tree with the public `ElementHandle` API
//! (roles, labels, values, states, geometry — the same data Slint feeds AccessKit on desktop),
//! copies each accessible element into an [`Element`], and this module turns the list into an
//! AccessKit tree, served to TalkBack by `accesskit_android` (its prebuilt `Delegate` class,
//! written by the AccessKit project, implements `AccessibilityNodeProvider`).

use accesskit::{Action, Node, NodeId, Rect, Role as AkRole, Toggled, TreeId, TreeInfo, TreeUpdate};
use std::collections::HashSet;

/// Slint's `AccessibleRole` (mirrored so that this crate does not depend on Slint).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Button,
    Checkbox,
    Combobox,
    Groupbox,
    Image,
    List,
    Slider,
    Spinbox,
    Tab,
    TabList,
    TabPanel,
    Text,
    Table,
    Tree,
    ProgressIndicator,
    TextInput,
    Switch,
    ListItem,
    RadioButton,
    RadioGroup,
    WindowTitleBar,
    Banner,
    Complementary,
    ContentInfo,
    Form,
    Main,
    Navigation,
    Region,
    Search,
}

impl Role {
    pub fn to_accesskit(self) -> AkRole {
        match self {
            Role::Button => AkRole::Button,
            Role::Checkbox => AkRole::CheckBox,
            Role::Combobox => AkRole::ComboBox,
            Role::Groupbox => AkRole::Group,
            Role::Image => AkRole::Image,
            Role::List => AkRole::List,
            Role::Slider => AkRole::Slider,
            Role::Spinbox => AkRole::SpinButton,
            Role::Tab => AkRole::Tab,
            Role::TabList => AkRole::TabList,
            Role::TabPanel => AkRole::TabPanel,
            Role::Text => AkRole::Label,
            Role::Table => AkRole::Table,
            Role::Tree => AkRole::Tree,
            Role::ProgressIndicator => AkRole::ProgressIndicator,
            Role::TextInput => AkRole::TextInput,
            Role::Switch => AkRole::Switch,
            Role::ListItem => AkRole::ListItem,
            Role::RadioButton => AkRole::RadioButton,
            Role::RadioGroup => AkRole::RadioGroup,
            Role::WindowTitleBar => AkRole::TitleBar,
            Role::Banner => AkRole::Banner,
            Role::Complementary => AkRole::Complementary,
            Role::ContentInfo => AkRole::ContentInfo,
            Role::Form => AkRole::Form,
            Role::Main => AkRole::Main,
            Role::Navigation => AkRole::Navigation,
            Role::Region => AkRole::Region,
            Role::Search => AkRole::Search,
        }
    }

    /// Roles that TalkBack activates with a double tap.
    pub fn is_actionable(self) -> bool {
        matches!(self, Role::Button | Role::Checkbox | Role::Combobox | Role::Tab | Role::Switch | Role::ListItem | Role::RadioButton | Role::TextInput)
    }
}

/// One accessible element (physical pixels of the window).
#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    /// Stable identity (hash of the element's position in the tree); must not be 0 or 1.
    pub key: u64,
    pub role: Role,
    pub label: String,
    pub description: String,
    pub value: String,
    pub enabled: bool,
    pub checked: Option<bool>,
    pub expanded: Option<bool>,
    pub selected: Option<bool>,
    /// Slider / spin box: (value, min, max, step).
    pub range: Option<(f64, f64, f64, f64)>,
    pub bounds: (f32, f32, f32, f32),
    pub read_only: bool,
}

impl Default for Element {
    fn default() -> Self {
        Self {
            key: 2,
            role: Role::Text,
            label: String::new(),
            description: String::new(),
            value: String::new(),
            enabled: true,
            checked: None,
            expanded: None,
            selected: None,
            range: None,
            bounds: (0.0, 0.0, 0.0, 0.0),
            read_only: false,
        }
    }
}

/// Node id of the window (root).
pub const ROOT: NodeId = NodeId(1);

/// Whether an element is worth exposing: visible, on screen, with something to say or do.
pub fn is_exposed(e: &Element, window: (f32, f32)) -> bool {
    let (x, y, w, h) = e.bounds;
    if w <= 0.5 || h <= 0.5 || x + w <= 0.0 || y + h <= 0.0 || x >= window.0 || y >= window.1 {
        return false;
    }
    !(e.label.trim().is_empty() && e.value.trim().is_empty() && !e.role.is_actionable() && e.range.is_none())
}

impl Role {
    /// Roles that group other elements (parents in the tree).
    pub fn is_container(self) -> bool {
        matches!(
            self,
            Role::List | Role::ListItem | Role::Groupbox | Role::TabList | Role::TabPanel | Role::Table | Role::Tree | Role::RadioGroup | Role::Banner | Role::Complementary | Role::ContentInfo | Role::Form | Role::Main | Role::Navigation | Role::Region | Role::Search
        )
    }
}

fn contains(outer: (f32, f32, f32, f32), inner: (f32, f32, f32, f32)) -> bool {
    let (cx, cy) = (inner.0 + inner.2 / 2.0, inner.1 + inner.3 / 2.0);
    cx >= outer.0 && cy >= outer.1 && cx <= outer.0 + outer.2 && cy <= outer.1 + outer.3
}

fn reading_order(a: &(f32, f32, f32, f32), b: &(f32, f32, f32, f32)) -> std::cmp::Ordering {
    let ra = (a.1 / 8.0).floor() as i64;
    let rb = (b.1 / 8.0).floor() as i64;
    ra.cmp(&rb).then(a.0.total_cmp(&b.0))
}

/// Builds a full tree: the window and its exposed elements, nested by geometry — each element
/// goes under the smallest container (list, list item, group, landmark…) that holds its centre
/// — and in reading order within each parent (top to bottom by rows of 8 px, then left to
/// right), the order of TalkBack's swipe navigation.
pub fn build_tree(title: &str, window: (f32, f32), elements: &[Element]) -> TreeUpdate {
    let visible: Vec<&Element> = elements.iter().filter(|e| is_exposed(e, window)).collect();
    // A text inside a button, tab or list item that already carries it (chip, labelled button)
    // would be read twice: dropped.
    let exposed: Vec<&Element> = visible
        .iter()
        .copied()
        .filter(|e| !(e.role == Role::Text && visible.iter().any(|o| o.role.is_actionable() && o.label.trim() == e.label.trim() && contains(o.bounds, e.bounds))))
        // A widget's inner text field (line edit → its text input) is the same control.
        .filter(|e| !(e.role == Role::TextInput && visible.iter().any(|o| !std::ptr::eq(*o, *e) && o.role == Role::TextInput && o.bounds.2 * o.bounds.3 > e.bounds.2 * e.bounds.3 && contains(o.bounds, e.bounds))))
        .collect();
    // Unique ids.
    let mut seen = HashSet::new();
    let ids: Vec<NodeId> = exposed
        .iter()
        .map(|e| {
            let mut key = e.key.max(2);
            while !seen.insert(key) {
                key = key.wrapping_mul(0x9e37_79b9_7f4a_7c15).max(2);
            }
            NodeId(key)
        })
        .collect();
    let area = |e: &Element| e.bounds.2 * e.bounds.3;
    // Parent of each element: smallest container holding its centre (strictly larger, or same
    // size and earlier in the traversal — Slint visits parents before children).
    let parent: Vec<Option<usize>> = (0..exposed.len())
        .map(|i| {
            let e = exposed[i];
            (0..exposed.len())
                .filter(|&j| j != i && exposed[j].role.is_container() && contains(exposed[j].bounds, e.bounds))
                .filter(|&j| area(exposed[j]) > area(e) || (area(exposed[j]) == area(e) && j < i))
                .min_by(|&a, &b| area(exposed[a]).total_cmp(&area(exposed[b])).then(b.cmp(&a)))
        })
        .collect();
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); exposed.len()];
    let mut top = Vec::new();
    for (i, p) in parent.iter().enumerate() {
        match p {
            Some(p) => children[*p].push(i),
            None => top.push(i),
        }
    }
    let sort = |v: &mut Vec<usize>| v.sort_by(|a, b| reading_order(&exposed[*a].bounds, &exposed[*b].bounds));
    sort(&mut top);
    let mut nodes = Vec::with_capacity(exposed.len() + 1);
    for (i, e) in exposed.iter().enumerate() {
        let mut n = node_of(e);
        let mut c = children[i].clone();
        if !c.is_empty() {
            sort(&mut c);
            n.set_children(c.iter().map(|k| ids[*k]).collect::<Vec<_>>());
        }
        nodes.push((ids[i], n));
    }
    let mut root = Node::new(AkRole::Window);
    root.set_label(title.to_string());
    root.set_bounds(Rect { x0: 0.0, y0: 0.0, x1: window.0 as f64, y1: window.1 as f64 });
    root.set_children(top.iter().map(|k| ids[*k]).collect::<Vec<_>>());
    nodes.insert(0, (ROOT, root));
    let mut info = TreeInfo::new(ROOT);
    info.toolkit_name = Some("Slint".into());
    info.toolkit_version = Some("1.18.1".into());
    TreeUpdate { nodes, tree: Some(info), tree_id: TreeId::ROOT, focus: ROOT }
}

/// Stable identity of an element across updates: what it is (type, id, role, label) and its
/// rank among identical elements — not its position, so that scrolling a list does not change
/// the ids of its items (TalkBack keeps its focus on the same node).
pub fn stable_key(type_name: &str, id: &str, role: Role, label: &str, rank: u32) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (type_name, id, role, label).hash(&mut h);
    h.finish().wrapping_add((rank as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)).max(2)
}

fn node_of(e: &Element) -> Node {
    let mut n = Node::new(e.role.to_accesskit());
    // AccessKit convention: the text of a static label is its value (accesskit_android maps it
    // to AccessibilityNodeInfo.text); other roles carry a label.
    if e.role == Role::Text && e.value.is_empty() {
        if !e.label.is_empty() {
            n.set_value(e.label.clone());
        }
    } else if !e.label.is_empty() {
        n.set_label(e.label.clone());
    }
    if !e.description.is_empty() {
        n.set_description(e.description.clone());
    }
    if !e.value.is_empty() {
        n.set_value(e.value.clone());
    }
    let (x, y, w, h) = e.bounds;
    n.set_bounds(Rect { x0: x as f64, y0: y as f64, x1: (x + w) as f64, y1: (y + h) as f64 });
    if !e.enabled {
        n.set_disabled();
    }
    if let Some(c) = e.checked {
        n.set_toggled(if c { Toggled::True } else { Toggled::False });
    }
    if let Some(x) = e.expanded {
        n.set_expanded(x);
    }
    if let Some(s) = e.selected {
        n.set_selected(s);
    }
    if let Some((v, min, max, step)) = e.range {
        n.set_numeric_value(v);
        n.set_min_numeric_value(min);
        n.set_max_numeric_value(max);
        if step > 0.0 {
            n.set_numeric_value_step(step);
        }
        n.add_action(Action::Increment);
        n.add_action(Action::Decrement);
    }
    if e.enabled && e.role.is_actionable() {
        n.add_action(Action::Click);
    }
    if e.role == Role::TextInput && !e.read_only {
        n.add_action(Action::SetValue);
        n.add_action(Action::Focus);
    }
    n
}

/// A cheap fingerprint of the element list, to skip unchanged updates.
pub fn fingerprint(window: (f32, f32), elements: &[Element]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (window.0.to_bits(), window.1.to_bits()).hash(&mut h);
    for e in elements {
        e.key.hash(&mut h);
        e.role.hash(&mut h);
        e.label.hash(&mut h);
        e.value.hash(&mut h);
        e.enabled.hash(&mut h);
        e.checked.hash(&mut h);
        e.expanded.hash(&mut h);
        e.selected.hash(&mut h);
        for b in [e.bounds.0, e.bounds.1, e.bounds.2, e.bounds.3] {
            (b.round() as i32).hash(&mut h);
        }
    }
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn el(key: u64, role: Role, label: &str, x: f32, y: f32) -> Element {
        Element { key, role, label: label.into(), bounds: (x, y, 80.0, 40.0), ..Default::default() }
    }

    #[test]
    fn flat_tree_in_reading_order() {
        let els = vec![el(10, Role::Button, "Nouvelle note", 300.0, 20.0), el(11, Role::Text, "Toutes les notes", 10.0, 22.0), el(12, Role::Button, "", 10.0, 100.0), el(13, Role::Text, "", 10.0, 200.0), el(14, Role::Text, "Hors écran", 10.0, 5000.0)];
        let t = build_tree("Dowze Note", (800.0, 1200.0), &els);
        let root = &t.nodes[0].1;
        assert_eq!(root.role(), AkRole::Window);
        assert_eq!(root.children(), &[NodeId(11), NodeId(10), NodeId(12)], "row order, unlabeled text and off-screen dropped");
        let b = t.nodes.iter().find(|(id, _)| *id == NodeId(10)).unwrap();
        assert!(b.1.supports_action(Action::Click));
        assert_eq!(b.1.label(), Some("Nouvelle note"));
        assert!(t.tree.is_some());
        let txt = t.nodes.iter().find(|(id, _)| *id == NodeId(11)).unwrap();
        assert_eq!(txt.1.value(), Some("Toutes les notes"), "static text is the label's value");
    }

    #[test]
    fn list_items_nest_under_their_list() {
        let mut list = el(30, Role::List, "Notes", 0.0, 100.0);
        list.bounds = (0.0, 100.0, 800.0, 400.0);
        let mut item = el(31, Role::ListItem, "Cours de maths", 0.0, 110.0);
        item.bounds = (0.0, 110.0, 800.0, 80.0);
        let more = el(32, Role::Button, "Actions de Cours de maths", 700.0, 120.0);
        let outside = el(33, Role::Button, "Réglages", 700.0, 10.0);
        let t = build_tree("w", (800.0, 1200.0), &[list, item, more, outside]);
        let node = |id: u64| &t.nodes.iter().find(|(n, _)| *n == NodeId(id)).unwrap().1;
        assert_eq!(node(1).children(), &[NodeId(33), NodeId(30)]);
        assert_eq!(node(30).children(), &[NodeId(31)]);
        assert_eq!(node(31).children(), &[NodeId(32)]);
    }

    #[test]
    fn text_repeating_its_button_is_dropped() {
        let mut tab = el(40, Role::Tab, "Récentes", 100.0, 100.0);
        tab.bounds = (100.0, 100.0, 120.0, 40.0);
        let txt = el(41, Role::Text, "Récentes", 110.0, 105.0);
        let t = build_tree("w", (800.0, 600.0), &[tab, txt]);
        assert_eq!(t.nodes.len(), 2);
    }

    #[test]
    fn keys_do_not_depend_on_position() {
        assert_eq!(stable_key("ListItem", "", Role::ListItem, "Cours", 1), stable_key("ListItem", "", Role::ListItem, "Cours", 1));
        assert_ne!(stable_key("ListItem", "", Role::ListItem, "Cours", 1), stable_key("ListItem", "", Role::ListItem, "Histoire", 1));
    }

    #[test]
    fn duplicate_keys_are_made_unique() {
        let els = vec![el(5, Role::Button, "A", 0.0, 0.0), el(5, Role::Button, "B", 100.0, 0.0)];
        let t = build_tree("w", (800.0, 600.0), &els);
        assert_eq!(t.nodes.len(), 3);
        assert_ne!(t.nodes[1].0, t.nodes[2].0);
    }

    #[test]
    fn states_and_ranges() {
        let mut s = el(20, Role::Slider, "Épaisseur", 0.0, 0.0);
        s.range = Some((3.0, 0.0, 13.0, 1.0));
        let mut c = el(21, Role::Checkbox, "Détection des formes", 0.0, 50.0);
        c.checked = Some(true);
        c.enabled = false;
        let t = build_tree("w", (800.0, 600.0), &[s, c]);
        let s = &t.nodes.iter().find(|(id, _)| *id == NodeId(20)).unwrap().1;
        assert_eq!(s.numeric_value(), Some(3.0));
        assert!(s.supports_action(Action::Increment));
        let c = &t.nodes.iter().find(|(id, _)| *id == NodeId(21)).unwrap().1;
        assert_eq!(c.toggled(), Some(Toggled::True));
        assert!(c.is_disabled());
        assert!(!c.supports_action(Action::Click));
    }

    #[test]
    fn fingerprint_changes_with_content() {
        let a = vec![el(1, Role::Button, "A", 0.0, 0.0)];
        let mut b = a.clone();
        assert_eq!(fingerprint((1.0, 1.0), &a), fingerprint((1.0, 1.0), &b));
        b[0].label = "B".into();
        assert_ne!(fingerprint((1.0, 1.0), &a), fingerprint((1.0, 1.0), &b));
    }
}
