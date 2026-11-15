//! Politiques d'organisation (contrôles de fonctions, écran 52 §4.2) : valeurs par défaut,
//! validation et forme envoyée aux clients dans `GET /v1/me/entitlements` (`policies`). Les
//! clients les fusionnent avec la configuration gérée (MDM, `docs/mdm/`) en gardant la règle la
//! plus restrictive.

use serde_json::{json, Map, Value};

/// Destinations d'export connues.
pub const EXPORT_TARGETS: &[&str] = &["google_drive", "dropbox", "onedrive", "box", "webdav", "email", "airdrop", "open_in", "files", "print"];

/// Interrupteurs booléens (défaut : autorisé, sauf `admin_note_access`).
pub const BOOL_CONTROLS: &[&str] = &["link_sharing", "gallery", "photo_library", "camera", "web_clip", "ai", "calendar", "external_sharing", "admin_note_access", "live_collaboration", "third_party_backup"];

/// Valeurs par défaut.
pub fn defaults() -> Value {
    let mut m = Map::new();
    for k in BOOL_CONTROLS {
        m.insert((*k).into(), Value::Bool(*k != "admin_note_access"));
    }
    m.insert("export_targets".into(), json!(EXPORT_TARGETS));
    m.insert("sso_required".into(), json!("none"));
    Value::Object(m)
}

/// Politiques effectives (défauts + contrôles de l'organisation).
pub fn effective(controls: Option<&Value>) -> Value {
    let mut out = defaults();
    if let (Some(Value::Object(c)), Value::Object(o)) = (controls, &mut out) {
        for (k, v) in c {
            if o.contains_key(k) {
                o.insert(k.clone(), v.clone());
            }
        }
    }
    out
}

/// Valide un changement de contrôles. Erreur : message pour `invalid_request`.
pub fn validate(patch: &Value) -> Result<(), String> {
    let Some(o) = patch.as_object() else { return Err("objet attendu".into()) };
    for (k, v) in o {
        match k.as_str() {
            "export_targets" => {
                let Some(a) = v.as_array() else { return Err("export_targets : tableau attendu".into()) };
                if let Some(bad) = a.iter().find(|x| !x.as_str().is_some_and(|s| EXPORT_TARGETS.contains(&s))) {
                    return Err(format!("destination d'export inconnue : {bad}"));
                }
                // « Au moins une destination doit rester cochée » ; `[]` = exports interdits,
                // à demander explicitement avec `exports_allowed: false`.
            }
            "sso_required" => {
                let ok = v.as_bool().is_some() || v.as_str().is_some_and(|s| matches!(s, "none" | "google" | "microsoft" | "oidc"));
                if !ok {
                    return Err("sso_required ∈ none|google|microsoft|oidc".into());
                }
            }
            "exports_allowed" => {
                if !v.is_boolean() {
                    return Err("exports_allowed : booléen attendu".into());
                }
            }
            k if BOOL_CONTROLS.contains(&k) => {
                if !v.is_boolean() {
                    return Err(format!("{k} : booléen attendu"));
                }
            }
            k => return Err(format!("contrôle inconnu : {k}")),
        }
    }
    if let (Some(Value::Array(a)), allowed) = (o.get("export_targets"), o.get("exports_allowed").and_then(Value::as_bool)) {
        if a.is_empty() && allowed != Some(false) {
            return Err("au moins une destination d'export (ou exports_allowed: false)".into());
        }
    }
    Ok(())
}

/// Normalise un changement validé (`exports_allowed: false` → `export_targets: []`,
/// `sso_required: true` → `google` n'est pas deviné : `true` devient `oidc`).
pub fn normalize(mut patch: Value) -> Value {
    if let Some(o) = patch.as_object_mut() {
        if o.remove("exports_allowed").and_then(|v| v.as_bool()) == Some(false) {
            o.insert("export_targets".into(), json!([]));
        }
        if let Some(b) = o.get("sso_required").and_then(Value::as_bool) {
            o.insert("sso_required".into(), json!(if b { "oidc" } else { "none" }));
        }
    }
    patch
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules() {
        assert!(validate(&json!({ "export_targets": [] })).is_err());
        assert!(validate(&json!({ "export_targets": [], "exports_allowed": false })).is_ok());
        assert!(validate(&json!({ "export_targets": ["email", "ftp"] })).is_err());
        assert!(validate(&json!({ "ai": "non" })).is_err());
        assert!(validate(&json!({ "teleport": true })).is_err());
        let e = effective(Some(&json!({ "ai": false, "export_targets": ["email"] })));
        assert_eq!(e["ai"], false);
        assert_eq!(e["link_sharing"], true);
        assert_eq!(e["export_targets"], json!(["email"]));
        assert_eq!(e["admin_note_access"], false);
        assert_eq!(normalize(json!({ "exports_allowed": false, "export_targets": [] }))["export_targets"], json!([]));
    }
}
