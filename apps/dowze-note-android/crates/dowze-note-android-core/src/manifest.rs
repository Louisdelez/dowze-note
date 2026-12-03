//! `AndroidManifest.xml`, generated from Rust (no Gradle, no hand-written XML in the tree).

use crate::jclasses::{self, java_name, ACTIVITY, FILE_PROVIDER, RECORDING_SERVICE};

/// Inputs of the manifest.
#[derive(Clone, Debug)]
pub struct ManifestOptions {
    pub version_code: u32,
    pub version_name: String,
    pub min_sdk: u32,
    pub target_sdk: u32,
    /// `android:debuggable` (debug builds: `run-as`, logs).
    pub debuggable: bool,
    /// Application icon resource (`@mipmap/ic_launcher`) when one is compiled.
    pub icon: Option<String>,
}

impl Default for ManifestOptions {
    fn default() -> Self {
        Self { version_code: 1, version_name: "0.1.0".into(), min_sdk: 26, target_sdk: 35, debuggable: false, icon: None }
    }
}

/// Runtime permissions and their purpose (documented in the README and the store listing).
pub const PERMISSIONS: &[(&str, &str)] = &[
    ("android.permission.INTERNET", "synchronisation, Learn, calendrier, téléchargement des modèles whisper"),
    ("android.permission.ACCESS_NETWORK_STATE", "reprise de la synchronisation au retour du réseau"),
    ("android.permission.RECORD_AUDIO", "enregistrement audio synchronisé avec les notes (demandée à l'usage)"),
    ("android.permission.FOREGROUND_SERVICE", "enregistrement qui continue en arrière-plan"),
    ("android.permission.FOREGROUND_SERVICE_MICROPHONE", "type de service exigé par Android 14+ pour le micro"),
    ("android.permission.POST_NOTIFICATIONS", "notification de l'enregistrement en cours (Android 13+, demandée à l'usage)"),
    ("android.permission.WAKE_LOCK", "garder l'appareil éveillé pendant un enregistrement"),
];

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;")
}

/// The manifest text.
pub fn manifest(o: &ManifestOptions) -> String {
    let mut m = String::new();
    let pkg = jclasses::PACKAGE;
    m.push_str(&format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\"\n    package=\"{pkg}\"\n    android:versionCode=\"{}\"\n    android:versionName=\"{}\">\n",
        o.version_code,
        esc(&o.version_name)
    ));
    m.push_str(&format!("    <uses-sdk android:minSdkVersion=\"{}\" android:targetSdkVersion=\"{}\" />\n", o.min_sdk, o.target_sdk));
    for (p, _) in PERMISSIONS {
        m.push_str(&format!("    <uses-permission android:name=\"{p}\" />\n"));
    }
    m.push_str("    <uses-feature android:glEsVersion=\"0x00030000\" android:required=\"true\" />\n");
    for f in ["android.hardware.touchscreen", "android.hardware.microphone", "android.hardware.vulkan.level", "android.hardware.type.pc"] {
        m.push_str(&format!("    <uses-feature android:name=\"{f}\" android:required=\"false\" />\n"));
    }
    let icon = o.icon.as_ref().map(|i| format!("\n        android:icon=\"{i}\"\n        android:roundIcon=\"{i}\"")).unwrap_or_default();
    m.push_str(&format!(
        "    <application\n        android:label=\"Dowze Note\"{icon}\n        android:hasCode=\"true\"\n        android:extractNativeLibs=\"true\"\n        android:allowBackup=\"false\"\n        android:supportsRtl=\"true\"\n        android:resizeableActivity=\"true\"\n        android:enableOnBackInvokedCallback=\"true\"\n        android:debuggable=\"{}\"\n        android:theme=\"@android:style/Theme.Material.Light.NoActionBar\">\n",
        o.debuggable
    ));
    // Activity: singleTask so that links and files opened while running reach onNewIntent.
    m.push_str(&format!(
        "        <activity\n            android:name=\"{}\"\n            android:exported=\"true\"\n            android:launchMode=\"singleTask\"\n            android:configChanges=\"orientation|screenSize|screenLayout|smallestScreenSize|keyboard|keyboardHidden|navigation|density|uiMode|locale|layoutDirection|fontScale\"\n            android:windowSoftInputMode=\"adjustResize\">\n",
        java_name(&ACTIVITY)
    ));
    m.push_str(&format!("            <meta-data android:name=\"android.app.lib_name\" android:value=\"{}\" />\n", jclasses::LIB_NAME));
    m.push_str("            <intent-filter>\n                <action android:name=\"android.intent.action.MAIN\" />\n                <category android:name=\"android.intent.category.LAUNCHER\" />\n            </intent-filter>\n");
    // dowze-note:// links (calendar OAuth return, billing return, shared notes).
    m.push_str("            <intent-filter>\n                <action android:name=\"android.intent.action.VIEW\" />\n                <category android:name=\"android.intent.category.DEFAULT\" />\n                <category android:name=\"android.intent.category.BROWSABLE\" />\n                <data android:scheme=\"dowze-note\" />\n            </intent-filter>\n");
    // PDF opened from a file manager or a browser download.
    m.push_str("            <intent-filter>\n                <action android:name=\"android.intent.action.VIEW\" />\n                <category android:name=\"android.intent.category.DEFAULT\" />\n                <data android:scheme=\"content\" />\n                <data android:scheme=\"file\" />\n                <data android:mimeType=\"application/pdf\" />\n            </intent-filter>\n");
    // .ntb: document providers report it as application/octet-stream (or our own type); the
    // extension is checked at runtime. file:// paths can also match the extension.
    m.push_str("            <intent-filter>\n                <action android:name=\"android.intent.action.VIEW\" />\n                <category android:name=\"android.intent.category.DEFAULT\" />\n                <data android:scheme=\"content\" />\n                <data android:mimeType=\"application/octet-stream\" />\n                <data android:mimeType=\"application/vnd.dowze-note.ntb\" />\n                <data android:mimeType=\"application/x-ntb\" />\n            </intent-filter>\n");
    m.push_str("            <intent-filter>\n                <action android:name=\"android.intent.action.VIEW\" />\n                <category android:name=\"android.intent.category.DEFAULT\" />\n                <data android:scheme=\"file\" />\n                <data android:host=\"*\" />\n                <data android:mimeType=\"*/*\" />\n                <data android:pathPattern=\".*\\\\.ntb\" />\n                <data android:pathPattern=\".*\\\\..*\\\\.ntb\" />\n            </intent-filter>\n");
    // Share sheet into Dowze Note (PDF, images, .ntb).
    m.push_str("            <intent-filter>\n                <action android:name=\"android.intent.action.SEND\" />\n                <action android:name=\"android.intent.action.SEND_MULTIPLE\" />\n                <category android:name=\"android.intent.category.DEFAULT\" />\n                <data android:mimeType=\"application/pdf\" />\n                <data android:mimeType=\"image/*\" />\n                <data android:mimeType=\"application/octet-stream\" />\n            </intent-filter>\n");
    m.push_str("        </activity>\n");
    m.push_str(&format!(
        "        <service\n            android:name=\"{}\"\n            android:exported=\"false\"\n            android:foregroundServiceType=\"microphone\" />\n",
        java_name(&RECORDING_SERVICE)
    ));
    m.push_str(&format!(
        "        <provider\n            android:name=\"{}\"\n            android:authorities=\"{}\"\n            android:exported=\"false\"\n            android:grantUriPermissions=\"true\" />\n",
        java_name(&FILE_PROVIDER),
        jclasses::FILE_AUTHORITY
    ));
    m.push_str("    </application>\n</manifest>\n");
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declares_components_and_filters() {
        let m = manifest(&ManifestOptions::default());
        assert!(m.contains("dev.dowzenote.android.DowzeNoteActivity"));
        assert!(m.contains("android:foregroundServiceType=\"microphone\""));
        assert!(m.contains("android:scheme=\"dowze-note\""));
        assert!(m.contains("application/pdf"));
        assert!(m.contains(".*\\\\.ntb"));
        assert!(m.contains("android.app.lib_name\" android:value=\"dowze_note_android\""));
        assert!(m.contains("FOREGROUND_SERVICE_MICROPHONE"));
        assert!(m.contains("enableOnBackInvokedCallback=\"true\""));
        assert_eq!(m.matches("<intent-filter>").count(), m.matches("</intent-filter>").count());
    }
}
