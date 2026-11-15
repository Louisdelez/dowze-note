//! Contrôle du manifeste de confidentialité (`resources/PrivacyInfo.xcprivacy`) : pas de suivi,
//! types de données identiques à l'étiquette App Store (`docs/conformite/app-store-confidentialite.md`),
//! raisons des API à « raison requise » utilisées par l'app.

/// API à raison requise utilisées, avec leurs raisons.
pub const REQUIRED_REASONS: &[(&str, &[&str])] = &[
    ("NSPrivacyAccessedAPICategoryFileTimestamp", &["C617.1"]),
    ("NSPrivacyAccessedAPICategorySystemBootTime", &["35F9.1"]),
    ("NSPrivacyAccessedAPICategoryUserDefaults", &["CA92.1", "AC6B.1"]),
    ("NSPrivacyAccessedAPICategoryDiskSpace", &["E174.1"]),
];

/// Type de l'étiquette (français, colonne « Type ») → types du manifeste.
pub const LABEL_TYPES: &[(&str, &[&str])] = &[
    ("Adresse e-mail", &["NSPrivacyCollectedDataTypeEmailAddress"]),
    ("Nom", &["NSPrivacyCollectedDataTypeName"]),
    ("Audio", &["NSPrivacyCollectedDataTypeAudioData"]),
    ("Photos ou vidéos", &["NSPrivacyCollectedDataTypePhotosorVideos"]),
    ("Autre contenu de l'utilisateur", &["NSPrivacyCollectedDataTypeOtherUserContent"]),
    ("Assistance client", &["NSPrivacyCollectedDataTypeCustomerSupport"]),
    ("Identifiant de l'utilisateur", &["NSPrivacyCollectedDataTypeUserID"]),
    ("Identifiant de l'appareil", &["NSPrivacyCollectedDataTypeDeviceID"]),
    ("Historique des achats", &["NSPrivacyCollectedDataTypePurchaseHistory"]),
    ("Interaction avec le produit", &["NSPrivacyCollectedDataTypeProductInteraction"]),
    ("Données de plantage / performances / autres", &["NSPrivacyCollectedDataTypeCrashData", "NSPrivacyCollectedDataTypePerformanceData", "NSPrivacyCollectedDataTypeOtherDiagnosticData"]),
    ("Autres types de données", &["NSPrivacyCollectedDataTypeOtherDataTypes"]),
    ("Précise / approximative", &["NSPrivacyCollectedDataTypePreciseLocation", "NSPrivacyCollectedDataTypeCoarseLocation"]),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn read(rel: &str) -> String {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
        std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{} : {e}", p.display()))
    }

    /// Bloc `<dict>` du manifeste qui contient `needle`.
    fn dict_of<'a>(m: &'a str, needle: &str) -> Option<&'a str> {
        let i = m.find(&format!("<string>{needle}</string>"))?;
        let start = m[..i].rfind("<dict>")?;
        let end = i + m[i..].find("</dict>")?;
        Some(&m[start..end])
    }

    #[test]
    fn manifest_matches_label_and_apis() {
        let m = read("../../resources/PrivacyInfo.xcprivacy");
        let tracking = m.split("<key>NSPrivacyTracking</key>").nth(1).unwrap_or("");
        assert!(tracking.trim_start().starts_with("<false/>"), "NSPrivacyTracking doit valoir false");
        assert!(m.contains("<key>NSPrivacyTrackingDomains</key>\n\t<array/>"), "aucun domaine de suivi");
        for (api, reasons) in REQUIRED_REASONS {
            let d = dict_of(&m, api).unwrap_or_else(|| panic!("{api} absent"));
            for r in *reasons {
                assert!(d.contains(&format!("<string>{r}</string>")), "{api} : raison {r} absente");
            }
        }
        // Chaque type collecté : jamais pour le suivi, avec au moins une finalité.
        for d in m.split("<key>NSPrivacyCollectedDataType</key>").skip(1) {
            let d = &d[..d.find("</dict>").unwrap_or(d.len())];
            assert!(d.contains("<key>NSPrivacyCollectedDataTypeTracking</key>\n\t\t\t<false/>"), "suivi déclaré : {d}");
            assert!(d.contains("NSPrivacyCollectedDataTypePurpose"), "finalité absente : {d}");
        }
        let label = read("../../../../docs/conformite/app-store-confidentialite.md");
        for line in label.lines().filter(|l| l.starts_with("| ") && l.matches('|').count() >= 7) {
            let cols: Vec<&str> = line.split('|').map(str::trim).collect();
            let (ty, collected) = (cols[2], cols[3]);
            let Some((_, keys)) = LABEL_TYPES.iter().find(|(t, _)| *t == ty) else { continue };
            for k in *keys {
                let present = m.contains(&format!("<string>{k}</string>"));
                if collected.starts_with("Oui") {
                    assert!(present, "{ty} collecté selon l'étiquette mais {k} absent du manifeste");
                } else if collected.contains("Non") {
                    assert!(!present, "{ty} non collecté selon l'étiquette mais {k} présent");
                }
            }
            if collected.starts_with("Oui") {
                let d = dict_of(&m, keys[0]).expect("type");
                let linked = !cols[5].contains("Non");
                assert!(d.contains(&format!("<key>NSPrivacyCollectedDataTypeLinked</key>\n\t\t\t<{}/>", linked)), "{ty} : « lié » différent de l'étiquette");
            }
        }
    }
}
