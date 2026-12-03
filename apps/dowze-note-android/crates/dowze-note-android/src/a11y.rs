//! TalkBack bridge: Slint's element tree → AccessKit → `accesskit_android`.
//!
//! Slint 1.18's Android backend exposes nothing to accessibility services. Every 300 ms (and
//! only when something changed) this module walks the element tree with Slint's public
//! `ElementHandle` API — the same roles, labels, values, states and geometry that Slint feeds
//! AccessKit on desktop — builds an AccessKit tree (`dowze_note_android_core::a11y`), and hands it to
//! `accesskit_android::InjectingAdapter`, which installs an `AccessibilityDelegate` /
//! `AccessibilityNodeProvider` on the window's decor view (Java class prebuilt by the AccessKit
//! project and loaded from memory: no Java source of ours). TalkBack actions (activate,
//! increment, set value) come back on Android's UI thread and are replayed on the Slint thread
//! through the element's accessible actions. Explore-by-touch hover events, which the native
//! input queue receives instead of the view, are re-dispatched to the decor view.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Mutex;

use dowze_note_android_core::a11y::{build_tree, fingerprint, Element, Role};

#[cfg(target_os = "android")]
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementRoot};

/// Latest full tree, served to TalkBack when it activates (UI thread).
#[cfg(target_os = "android")]
static TREE: Mutex<Option<accesskit::TreeUpdate>> = Mutex::new(None);
static STATUS: Mutex<(usize, u64)> = Mutex::new((0, 0));

#[cfg(target_os = "android")]
struct Bridge {
    adapter: accesskit_android::InjectingAdapter,
    host: jni::objects::GlobalRef,
    last: u64,
    handles: HashMap<u64, ElementHandle>,
}

#[cfg(target_os = "android")]
thread_local! {
    static BRIDGE: RefCell<Option<Bridge>> = const { RefCell::new(None) };
}

/// Number of exposed nodes and updates sent (settings screen, report).
pub fn status() -> (usize, u64) {
    *STATUS.lock().unwrap()
}

#[cfg(target_os = "android")]
fn role_of(r: AccessibleRole) -> Option<Role> {
    Some(match r {
        AccessibleRole::Button => Role::Button,
        AccessibleRole::Checkbox => Role::Checkbox,
        AccessibleRole::Combobox => Role::Combobox,
        AccessibleRole::Groupbox => Role::Groupbox,
        AccessibleRole::Image => Role::Image,
        AccessibleRole::List => Role::List,
        AccessibleRole::Slider => Role::Slider,
        AccessibleRole::Spinbox => Role::Spinbox,
        AccessibleRole::Tab => Role::Tab,
        AccessibleRole::TabList => Role::TabList,
        AccessibleRole::TabPanel => Role::TabPanel,
        AccessibleRole::Text => Role::Text,
        AccessibleRole::Table => Role::Table,
        AccessibleRole::Tree => Role::Tree,
        AccessibleRole::ProgressIndicator => Role::ProgressIndicator,
        AccessibleRole::TextInput => Role::TextInput,
        AccessibleRole::Switch => Role::Switch,
        AccessibleRole::ListItem => Role::ListItem,
        AccessibleRole::RadioButton => Role::RadioButton,
        AccessibleRole::RadioGroup => Role::RadioGroup,
        AccessibleRole::WindowTitleBar => Role::WindowTitleBar,
        AccessibleRole::Banner => Role::Banner,
        AccessibleRole::Complementary => Role::Complementary,
        AccessibleRole::ContentInfo => Role::ContentInfo,
        AccessibleRole::Form => Role::Form,
        AccessibleRole::Main => Role::Main,
        AccessibleRole::Navigation => Role::Navigation,
        AccessibleRole::Region => Role::Region,
        AccessibleRole::Search => Role::Search,
        _ => return None,
    })
}

/// Walks the Slint tree (physical px of the window: logical × scale + view offset).
#[cfg(target_os = "android")]
fn collect(root: &impl ElementRoot, scale: f32, offset: (i32, i32)) -> (Vec<Element>, HashMap<u64, ElementHandle>) {
    use std::hash::{Hash, Hasher};
    let mut out = Vec::new();
    let mut handles = HashMap::new();
    let mut ordinal: HashMap<u64, u32> = HashMap::new();
    root.root_element().visit_descendants(|e: ElementHandle| {
        let Some(role) = e.accessible_role().and_then(role_of) else { return std::ops::ControlFlow::<()>::Continue(()) };
        if e.computed_opacity() <= 0.01 {
            return std::ops::ControlFlow::Continue(());
        }
        let label = e.accessible_label().map(|s| s.to_string()).filter(|s| !s.trim().is_empty()).or_else(|| e.accessible_placeholder_text().map(|s| s.to_string())).unwrap_or_default();
        let ty = e.type_name().map(|s| s.to_string()).unwrap_or_default();
        let id = e.accessible_id().or_else(|| e.id()).map(|s| s.to_string()).unwrap_or_default();
        // Identity without position (scrolling keeps TalkBack's focus on the same item).
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (&ty, &id, role as u8, &label).hash(&mut h);
        let n = ordinal.entry(h.finish()).or_insert(0);
        *n += 1;
        let key = dowze_note_android_core::a11y::stable_key(&ty, &id, role, &label, *n);
        let pos = e.absolute_position();
        let size = e.size();
        let range = match role {
            Role::Slider | Role::Spinbox | Role::ProgressIndicator => {
                let v = e.accessible_value().and_then(|v| v.parse::<f64>().ok());
                v.map(|v| (v, e.accessible_value_minimum().unwrap_or(0.0) as f64, e.accessible_value_maximum().unwrap_or(100.0) as f64, e.accessible_value_step().unwrap_or(0.0) as f64))
            }
            _ => None,
        };
        out.push(Element {
            key,
            role,
            label,
            description: e.accessible_description().map(|s| s.to_string()).unwrap_or_default(),
            value: if range.is_some() { String::new() } else { e.accessible_value().map(|s| s.to_string()).unwrap_or_default() },
            enabled: e.accessible_enabled().unwrap_or(true),
            checked: if e.accessible_checkable().unwrap_or(false) || matches!(role, Role::Checkbox | Role::Switch | Role::RadioButton) { e.accessible_checked() } else { None },
            expanded: if e.accessible_expandable().unwrap_or(false) { e.accessible_expanded() } else { None },
            selected: if e.accessible_item_selectable().unwrap_or(false) || e.accessible_item_selected().unwrap_or(false) { e.accessible_item_selected() } else { None },
            range,
            bounds: (pos.x * scale + offset.0 as f32, pos.y * scale + offset.1 as f32, size.width * scale, size.height * scale),
            read_only: e.accessible_read_only().unwrap_or(false),
        });
        handles.insert(key, e);
        std::ops::ControlFlow::Continue(())
    });
    (out, handles)
}

#[cfg(target_os = "android")]
struct Activation;
#[cfg(target_os = "android")]
impl accesskit::ActivationHandler for Activation {
    fn request_initial_tree(&mut self) -> Option<accesskit::TreeUpdate> {
        TREE.lock().unwrap().clone()
    }
}

#[cfg(target_os = "android")]
struct Actions;
#[cfg(target_os = "android")]
impl accesskit::ActionHandler for Actions {
    fn do_action(&mut self, req: accesskit::ActionRequest) {
        let id = req.target_node.0;
        let action = req.action;
        let value = match req.data {
            Some(accesskit::ActionData::Value(v)) => Some(v.to_string()),
            _ => None,
        };
        let _ = slint::invoke_from_event_loop(move || perform(id, action, value));
    }
}

#[cfg(target_os = "android")]
fn perform(id: u64, action: accesskit::Action, value: Option<String>) {
    BRIDGE.with(|b| {
        let b = b.borrow();
        let Some(e) = b.as_ref().and_then(|b| b.handles.get(&id)) else { return };
        match action {
            accesskit::Action::Click => e.invoke_accessible_default_action(),
            accesskit::Action::Increment => e.invoke_accessible_increment_action(),
            accesskit::Action::Decrement => e.invoke_accessible_decrement_action(),
            accesskit::Action::Expand | accesskit::Action::Collapse => e.invoke_accessible_expand_action(),
            accesskit::Action::SetValue => {
                if let Some(v) = value {
                    e.set_accessible_value(v);
                }
            }
            _ => {}
        }
    });
}

/// Installs the bridge on the window's decor view and starts the refresh timer.
#[cfg(target_os = "android")]
pub fn install(app: &crate::MobileWindow) {
    use slint::ComponentHandle;
    let r = crate::droid::with_activity(|env, act| {
        let view = crate::droid::decor_view(env, act)?;
        let host = env.new_global_ref(&view).map_err(|e| e.to_string())?;
        let adapter = accesskit_android::InjectingAdapter::new(env, &view, Activation, Actions);
        Ok((adapter, host))
    });
    match r {
        Ok((adapter, host)) => {
            BRIDGE.with(|b| *b.borrow_mut() = Some(Bridge { adapter, host, last: 0, handles: HashMap::new() }));
            log::info!("pont d'accessibilité installé (AccessKit)");
        }
        Err(e) => {
            log::error!("pont d'accessibilité : {e}");
            return;
        }
    }
    let weak = app.as_weak();
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(300), move || {
        if let Some(app) = weak.upgrade() {
            refresh(&app);
        }
    });
    std::mem::forget(timer);
    refresh(app);
}

/// Test hooks (debug builds or `test-hooks` feature only; debug flag file present): `/data/local/tmp/dowze-note-click` holds an accessible label
/// whose default action is invoked; `/data/local/tmp/dowze-note-probe` holds "x y" (logical px) and
/// every element whose box contains it is logged, in tree order.
#[cfg(all(target_os = "android", any(debug_assertions, feature = "test-hooks")))]
fn test_hooks(app: &crate::MobileWindow) {
    #[allow(unused_imports)]
    use slint::ComponentHandle;
    if !std::path::Path::new("/data/local/tmp/dowze-note-debug").exists() {
        return;
    }
    // The app cannot delete files in /data/local/tmp: each file is handled once per mtime.
    static SEEN: std::sync::Mutex<Vec<(String, std::time::SystemTime)>> = std::sync::Mutex::new(Vec::new());
    let fresh = |path: &str| -> bool {
        let Ok(m) = std::fs::metadata(path).and_then(|m| m.modified()) else { return false };
        let mut seen = SEEN.lock().unwrap();
        if seen.iter().any(|(p, t)| p == path && *t == m) {
            return false;
        }
        seen.retain(|(p, _)| p != path);
        seen.push((path.to_string(), m));
        true
    };
    if let Some(label) = fresh("/data/local/tmp/dowze-note-click").then(|| std::fs::read_to_string("/data/local/tmp/dowze-note-click").ok()).flatten() {
        let label = label.trim().to_string();
        let mut done = false;
        app.root_element().visit_descendants(|e: ElementHandle| {
            if e.accessible_label().is_some_and(|l| l.trim() == label) {
                log::info!("essai : action par défaut de « {label} »");
                e.invoke_accessible_default_action();
                done = true;
                return std::ops::ControlFlow::Break(());
            }
            std::ops::ControlFlow::Continue(())
        });
        if !done {
            log::warn!("essai : « {label} » introuvable");
        }
    }
    // `dowze-note-action` : `transcribe <modèle>`, `transcript`, `convert-text`, `select-all`.
    if let Some(a) = fresh("/data/local/tmp/dowze-note-action").then(|| std::fs::read_to_string("/data/local/tmp/dowze-note-action").ok()).flatten() {
        let mut it = a.split_whitespace();
        match (it.next(), it.next()) {
            #[cfg(feature = "transcribe")]
            (Some("transcribe"), m) => crate::transcribe::start_last(m.unwrap_or("tiny-q5_1")),
            #[cfg(feature = "transcribe")]
            (Some("transcript"), _) => crate::transcribe::dump(),
            #[cfg(feature = "recognize")]
            (Some("convert-text"), _) => crate::recognize::convert(nb_app::commands::ConvertTarget::Text),
            #[cfg(feature = "recognize")]
            (Some(g @ ("graph-new" | "graph-edit" | "graph-rotate" | "convert-graph")), _) => {
                crate::graph::action(g);
            }
            #[cfg(feature = "recognize")]
            (Some("graph-f1"), Some(_)) => {
                let expr = a.trim_start().trim_start_matches("graph-f1").trim().to_string();
                let g = app.global::<crate::Rg>();
                g.set_f1(expr.into());
                g.invoke_graph_changed();
            }
            #[cfg(feature = "recognize")]
            (Some("graph-place"), _) => app.global::<crate::Rg>().invoke_graph_place(),
            (Some("select-all"), _) => {
                if let Some(w) = crate::app::app() {
                    w.borrow_mut().edit(nb_app::commands::EditCommand::SelectAll);
                }
            }
            (Some("text"), _) => {
                if let Some(w) = crate::app::app() {
                    let r = w.borrow().pane.as_ref().map(|p| nb_app::formats::export_text(p.ed.note.state(), nb_app::formats::TextFormat::Markdown));
                    if let Some(f) = r {
                        log::info!("essai : texte de la note = {:?}", String::from_utf8_lossy(&f.bytes));
                    }
                }
            }
            other => log::warn!("essai : action inconnue {other:?}"),
        }
    }
    if let Some(p) = fresh("/data/local/tmp/dowze-note-probe").then(|| std::fs::read_to_string("/data/local/tmp/dowze-note-probe").ok()).flatten() {
        let v: Vec<f32> = p.split_whitespace().filter_map(|s| s.parse().ok()).collect();
        if v.len() == 2 {
            app.root_element().visit_descendants(|e: ElementHandle| {
                let pos = e.absolute_position();
                let sz = e.size();
                if v[0] >= pos.x && v[1] >= pos.y && v[0] <= pos.x + sz.width && v[1] <= pos.y + sz.height {
                    log::info!("sonde : {} {:?} {:?} ({:.0},{:.0} {:.0}×{:.0})", e.type_name().unwrap_or_default(), e.id().unwrap_or_default(), e.accessible_label().unwrap_or_default(), pos.x, pos.y, sz.width, sz.height);
                }
                std::ops::ControlFlow::<()>::Continue(())
            });
        }
    }
}

#[cfg(target_os = "android")]
pub fn refresh(app: &crate::MobileWindow) {
    use slint::ComponentHandle;
    #[cfg(any(debug_assertions, feature = "test-hooks"))]
    test_hooks(app);
    let scale = app.window().scale_factor();
    let size = app.window().size();
    let offset = crate::input::PEN.with(|p| p.borrow().offset);
    let (elements, handles) = collect(app, scale, offset);
    let win = (size.width as f32 + offset.0 as f32, size.height as f32 + offset.1 as f32);
    let fp = fingerprint(win, &elements);
    BRIDGE.with(|b| {
        let mut b = b.borrow_mut();
        let Some(b) = b.as_mut() else { return };
        b.handles = handles;
        if fp == b.last {
            return;
        }
        b.last = fp;
        let tree = build_tree("Dowze Note", win, &elements);
        let exposed = tree.nodes.len().saturating_sub(1);
        *TREE.lock().unwrap() = Some(tree.clone());
        b.adapter.update_if_active(|| tree);
        let mut st = STATUS.lock().unwrap();
        st.0 = exposed;
        st.1 += 1;
    });
}

/// Explore by touch: hover events reach the native input queue, not the view; re-dispatch them
/// to the decor view, where AccessKit's hover listener hit-tests the tree. Returns `true` when
/// forwarded (touch exploration on).
#[cfg(target_os = "android")]
pub fn forward_hover(action: i32, x: f32, y: f32) -> bool {
    if !TOUCH_EXPLORATION.load(std::sync::atomic::Ordering::Relaxed) {
        return false;
    }
    let host = BRIDGE.with(|b| b.borrow().as_ref().map(|b| b.host.clone()));
    let Some(host) = host else { return false };
    let _ = crate::droid::run_on_ui(move |env| {
        use jni::objects::JValue;
        let now = env.call_static_method("android/os/SystemClock", "uptimeMillis", "()J", &[]).and_then(|v| v.j()).unwrap_or(0);
        let Ok(ev) = env.call_static_method("android/view/MotionEvent", "obtain", "(JJIFFI)Landroid/view/MotionEvent;", &[JValue::Long(now), JValue::Long(now), JValue::Int(action), JValue::Float(x), JValue::Float(y), JValue::Int(0)]).and_then(|v| v.l()) else { return };
        // SOURCE_TOUCHSCREEN: routed to dispatchHoverEvent (pointer class).
        let _ = env.call_method(&ev, "setSource", "(I)V", &[JValue::Int(0x1002)]);
        let _ = env.call_method(host.as_obj(), "dispatchGenericMotionEvent", "(Landroid/view/MotionEvent;)Z", &[JValue::Object(&ev)]);
        let _ = env.call_method(&ev, "recycle", "()V", &[]);
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
    });
    true
}

/// Touch exploration (TalkBack) state, refreshed by the app.
pub static TOUCH_EXPLORATION: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(not(target_os = "android"))]
pub fn forward_hover(_action: i32, _x: f32, _y: f32) -> bool {
    false
}

#[allow(dead_code)]
fn _host_check() {
    let _ = (build_tree, fingerprint, RefCell::new(()), HashMap::<u8, u8>::new(), Element::default(), Role::Button);
}
