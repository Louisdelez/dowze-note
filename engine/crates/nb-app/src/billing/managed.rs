//! Configuration gérée (MDM) et politiques effectives.
//!
//! Schéma des clés : `docs/mdm/README.md` (mêmes noms sur iOS, macOS, Android, Windows, Linux).
//! Chaque coquille fournit un [`ManagedConfigSource`] qui lit les valeurs brutes de sa plateforme
//! (`com.apple.configuration.managed`, préférences forcées `ch.dowzenote.DowzeNote`, `RestrictionsManager`,
//! registre `HKLM\SOFTWARE\Policies\Dowze Note\Dowze Note`, `/etc/dowze-note/policies.json`). [`Policies::effective`]
//! fusionne la configuration gérée, les contrôles de l'organisation (`policies` de
//! `GET /v1/me/entitlements`) et les capacités du plan en gardant la règle la plus restrictive.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Valeur brute d'une clé gérée.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ManagedValue {
    Bool(bool),
    Int(i64),
    Str(String),
    List(Vec<String>),
}

/// Source de la configuration gérée (fournie par la coquille).
pub trait ManagedConfigSource {
    /// Valeur d'une clé, `None` si non configurée.
    fn get(&self, key: &str) -> Option<ManagedValue>;
}

/// Source vide (appareil non géré, Web).
pub struct Unmanaged;

impl ManagedConfigSource for Unmanaged {
    fn get(&self, _key: &str) -> Option<ManagedValue> {
        None
    }
}

/// Source depuis un objet JSON (Linux `/etc/dowze-note/policies.json`, tests, coquilles qui
/// convertissent leur dictionnaire natif en JSON).
pub struct JsonSource(pub Value);

impl ManagedConfigSource for JsonSource {
    fn get(&self, key: &str) -> Option<ManagedValue> {
        match self.0.get(key)? {
            Value::Bool(b) => Some(ManagedValue::Bool(*b)),
            Value::Number(n) => n.as_i64().map(ManagedValue::Int),
            Value::String(s) => Some(ManagedValue::Str(s.clone())),
            Value::Array(a) => Some(ManagedValue::List(a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())),
            _ => None,
        }
    }
}

/// Clés booléennes du schéma (défaut `true`, sauf `RequireSso`).
pub const BOOL_KEYS: &[&str] = &[
    "AiFeaturesAllowed",
    "LinkSharingAllowed",
    "LiveCollaborationAllowed",
    "NoteGalleryAllowed",
    "GifLibraryAllowed",
    "PhotoLibraryAllowed",
    "CameraAllowed",
    "WebClipAllowed",
    "CalendarAllowed",
    "LockedFoldersAllowed",
    "CloudSyncAllowed",
    "ThirdPartyBackupAllowed",
    "ExportsAllowed",
    "RequireSso",
    "PurchasesAllowed",
    "AutoUpdateEnabled",
    "TelemetryAllowed",
];

/// Destinations d'export connues.
pub const EXPORT_DESTINATIONS: &[&str] = &["google_drive", "dropbox", "onedrive", "box", "webdav", "email", "airdrop", "open_in", "files", "print"];

/// Configuration gérée lue.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ManagedConfig {
    pub license_key: Option<String>,
    pub server_url: Option<String>,
    pub allowed_account_domains: Option<Vec<String>>,
    /// Booléens configurés (clé du schéma → valeur).
    pub bools: BTreeMap<String, bool>,
    pub allowed_export_destinations: Option<Vec<String>>,
    /// Domaines autorisés par service de stockage (`google_drive`, `onedrive`, `box`).
    pub storage_domains: BTreeMap<String, Vec<String>>,
}

fn as_bool(v: &ManagedValue) -> Option<bool> {
    match v {
        ManagedValue::Bool(b) => Some(*b),
        ManagedValue::Int(i) => Some(*i != 0),
        ManagedValue::Str(s) => match s.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" => Some(true),
            "false" | "0" | "no" => Some(false),
            _ => None,
        },
        ManagedValue::List(_) => None,
    }
}

fn as_list(v: &ManagedValue) -> Option<Vec<String>> {
    let raw: Vec<String> = match v {
        ManagedValue::List(l) => l.clone(),
        // Android et registre : liste séparée par des virgules, points-virgules ou retours.
        ManagedValue::Str(s) => s.split([',', ';', '\n']).map(str::to_string).collect(),
        _ => return None,
    };
    Some(raw.into_iter().map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()).collect())
}

fn as_str(v: &ManagedValue) -> Option<String> {
    match v {
        ManagedValue::Str(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
        _ => None,
    }
}

impl ManagedConfig {
    /// Lit toutes les clés du schéma.
    pub fn read(src: &dyn ManagedConfigSource) -> ManagedConfig {
        let mut c = ManagedConfig {
            license_key: src.get("LicenseKey").as_ref().and_then(as_str),
            server_url: src.get("ServerUrl").as_ref().and_then(as_str).filter(|u| u.starts_with("https://")),
            allowed_account_domains: src.get("AllowedAccountDomains").as_ref().and_then(as_list),
            allowed_export_destinations: src.get("AllowedExportDestinations").as_ref().and_then(as_list).map(|l| l.into_iter().filter(|d| EXPORT_DESTINATIONS.contains(&d.as_str())).collect()),
            ..Default::default()
        };
        for k in BOOL_KEYS {
            if let Some(b) = src.get(k).as_ref().and_then(as_bool) {
                c.bools.insert((*k).to_string(), b);
            }
        }
        for (key, service) in [("GoogleDriveAllowedDomains", "google_drive"), ("OneDriveAllowedDomains", "onedrive"), ("BoxAllowedDomains", "box")] {
            if let Some(l) = src.get(key).as_ref().and_then(as_list) {
                c.storage_domains.insert(service.into(), l);
            }
        }
        c
    }

    /// Valeur d'un booléen (défaut du schéma si absent).
    pub fn flag(&self, key: &str) -> bool {
        self.bools.get(key).copied().unwrap_or(key != "RequireSso")
    }

    /// Vrai si l'appareil est géré (au moins une clé configurée).
    pub fn is_managed(&self) -> bool {
        self.license_key.is_some() || self.server_url.is_some() || self.allowed_account_domains.is_some() || !self.bools.is_empty() || self.allowed_export_destinations.is_some() || !self.storage_domains.is_empty()
    }
}

/// Fonction soumise à une politique.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    Ai,
    LinkSharing,
    LiveCollaboration,
    NoteGallery,
    GifLibrary,
    PhotoLibrary,
    Camera,
    WebClip,
    Calendar,
    LockedFolders,
    CloudSync,
    ThirdPartyBackup,
    Exports,
    Purchases,
    Telemetry,
    AutoUpdate,
}

impl Feature {
    fn managed_key(self) -> &'static str {
        match self {
            Feature::Ai => "AiFeaturesAllowed",
            Feature::LinkSharing => "LinkSharingAllowed",
            Feature::LiveCollaboration => "LiveCollaborationAllowed",
            Feature::NoteGallery => "NoteGalleryAllowed",
            Feature::GifLibrary => "GifLibraryAllowed",
            Feature::PhotoLibrary => "PhotoLibraryAllowed",
            Feature::Camera => "CameraAllowed",
            Feature::WebClip => "WebClipAllowed",
            Feature::Calendar => "CalendarAllowed",
            Feature::LockedFolders => "LockedFoldersAllowed",
            Feature::CloudSync => "CloudSyncAllowed",
            Feature::ThirdPartyBackup => "ThirdPartyBackupAllowed",
            Feature::Exports => "ExportsAllowed",
            Feature::Purchases => "PurchasesAllowed",
            Feature::Telemetry => "TelemetryAllowed",
            Feature::AutoUpdate => "AutoUpdateEnabled",
        }
    }

    /// Contrôle d'organisation correspondant (`policies` du serveur).
    fn org_key(self) -> Option<&'static str> {
        Some(match self {
            Feature::Ai => "ai",
            Feature::LinkSharing => "link_sharing",
            Feature::LiveCollaboration => "live_collaboration",
            Feature::NoteGallery => "gallery",
            Feature::PhotoLibrary => "photo_library",
            Feature::Camera => "camera",
            Feature::WebClip => "web_clip",
            Feature::Calendar => "calendar",
            Feature::ThirdPartyBackup => "third_party_backup",
            _ => return None,
        })
    }

    /// Toutes les fonctions.
    pub const ALL: [Feature; 16] = [
        Feature::Ai,
        Feature::LinkSharing,
        Feature::LiveCollaboration,
        Feature::NoteGallery,
        Feature::GifLibrary,
        Feature::PhotoLibrary,
        Feature::Camera,
        Feature::WebClip,
        Feature::Calendar,
        Feature::LockedFolders,
        Feature::CloudSync,
        Feature::ThirdPartyBackup,
        Feature::Exports,
        Feature::Purchases,
        Feature::Telemetry,
        Feature::AutoUpdate,
    ];
}

/// Politiques effectives (configuration gérée ∧ organisation ∧ réglage IA du compte).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Policies {
    /// Fonctions autorisées.
    pub allowed: BTreeMap<String, bool>,
    /// Destinations d'export autorisées (vide : aucun export).
    pub export_destinations: Vec<String>,
    pub require_sso: bool,
    pub allowed_account_domains: Option<Vec<String>>,
    pub storage_domains: BTreeMap<String, Vec<String>>,
    pub license_key: Option<String>,
    pub server_url: Option<String>,
}

impl Default for Policies {
    fn default() -> Self {
        Policies::effective(&ManagedConfig::default(), None, true)
    }
}

fn key(f: Feature) -> String {
    serde_json::to_value(f).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
}

impl Policies {
    /// Fusion la plus restrictive. `org` : `policies` de l'organisation (ou `None`) ;
    /// `ai_enabled` : réglage IA du compte et absence de blocage serveur.
    pub fn effective(m: &ManagedConfig, org: Option<&Value>, ai_enabled: bool) -> Policies {
        let mut allowed = BTreeMap::new();
        for f in Feature::ALL {
            let mut on = m.flag(f.managed_key());
            if let (Some(o), Some(k)) = (org, f.org_key()) {
                if o.get(k).and_then(Value::as_bool) == Some(false) {
                    on = false;
                }
            }
            if f == Feature::Ai && !ai_enabled {
                on = false;
            }
            allowed.insert(key(f), on);
        }
        let mut exports: Vec<String> = EXPORT_DESTINATIONS.iter().map(|s| s.to_string()).collect();
        if let Some(l) = &m.allowed_export_destinations {
            exports.retain(|d| l.contains(d));
        }
        if let Some(Value::Array(a)) = org.and_then(|o| o.get("export_targets")) {
            let l: Vec<&str> = a.iter().filter_map(Value::as_str).collect();
            exports.retain(|d| l.contains(&d.as_str()));
        }
        if !allowed[&key(Feature::Exports)] {
            exports.clear();
        }
        let org_sso = org.and_then(|o| o.get("sso_required")).is_some_and(|v| v.as_bool() == Some(true) || v.as_str().is_some_and(|s| s != "none"));
        Policies {
            allowed,
            export_destinations: exports,
            require_sso: m.flag("RequireSso") || org_sso,
            allowed_account_domains: m.allowed_account_domains.clone(),
            storage_domains: m.storage_domains.clone(),
            license_key: m.license_key.clone(),
            server_url: m.server_url.clone(),
        }
    }

    /// Fonction autorisée.
    pub fn allows(&self, f: Feature) -> bool {
        self.allowed.get(&key(f)).copied().unwrap_or(true)
    }

    /// Destination d'export autorisée (les entrées du menu d'export non autorisées sont masquées).
    pub fn allows_export(&self, destination: &str) -> bool {
        self.export_destinations.iter().any(|d| d == destination)
    }

    /// Compte autorisé à se connecter sur cet appareil.
    pub fn allows_account(&self, email: &str) -> bool {
        let domain = email.rsplit('@').next().unwrap_or("").to_lowercase();
        self.allowed_account_domains.as_ref().is_none_or(|l| l.contains(&domain))
    }

    /// Compte de stockage autorisé pour un service (`google_drive`, `onedrive`, `box`).
    pub fn allows_storage_account(&self, service: &str, email: &str) -> bool {
        let domain = email.rsplit('@').next().unwrap_or("").to_lowercase();
        self.storage_domains.get(service).is_none_or(|l| l.contains(&domain))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn read_and_merge_most_restrictive() {
        let src = JsonSource(json!({
            "LicenseKey": "DOWZENOTE-1", "AiFeaturesAllowed": "0", "CameraAllowed": 1, "WebClipAllowed": false,
            "AllowedExportDestinations": "email, google_drive ,ftp", "GoogleDriveAllowedDomains": ["Ecole.example"],
            "AllowedAccountDomains": ["ecole.example"], "ServerUrl": "http://insecure"
        }));
        let m = ManagedConfig::read(&src);
        assert!(m.is_managed());
        assert_eq!(m.license_key.as_deref(), Some("DOWZENOTE-1"));
        assert_eq!(m.server_url, None, "https exigé");
        assert_eq!(m.allowed_export_destinations, Some(vec!["email".to_string(), "google_drive".into()]));
        let org = json!({ "link_sharing": false, "export_targets": ["email", "print"], "ai": true, "sso_required": "google" });
        let p = Policies::effective(&m, Some(&org), true);
        assert!(!p.allows(Feature::Ai), "MDM coupe l'IA même si l'organisation l'autorise");
        assert!(!p.allows(Feature::LinkSharing), "l'organisation coupe le partage");
        assert!(!p.allows(Feature::WebClip));
        assert!(p.allows(Feature::Camera));
        assert_eq!(p.export_destinations, ["email"], "intersection MDM ∩ organisation");
        assert!(p.allows_export("email") && !p.allows_export("print"));
        assert!(p.require_sso);
        assert!(p.allows_account("eleve@ECOLE.example") && !p.allows_account("x@gmail.com"));
        assert!(p.allows_storage_account("google_drive", "a@ecole.example") && !p.allows_storage_account("google_drive", "a@b.c"));
        assert!(p.allows_storage_account("box", "a@b.c"));
        let none = Policies::effective(&ManagedConfig::read(&JsonSource(json!({ "ExportsAllowed": false }))), None, true);
        assert!(none.export_destinations.is_empty());
        assert!(!Policies::effective(&ManagedConfig::default(), None, false).allows(Feature::Ai), "IA coupée par le compte");
        assert!(!ManagedConfig::read(&Unmanaged).is_managed());
    }
}
