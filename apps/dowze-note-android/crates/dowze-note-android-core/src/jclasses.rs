//! The Java classes declared in Dowze Note's APK, as data.
//!
//! These classes are **not written in Java**: `xtask` turns this table into DEX bytecode with the
//! `dexgen` crate, and the app registers the native methods with `RegisterNatives` (in
//! `JNI_OnLoad`). Every method body is Rust, except the three trivial ones listed in [`Body`].
//! Keeping the table here — one source of truth for both sides — guarantees that the bytecode
//! and the JNI registrations agree on names and signatures (checked by the tests below).

/// Package of the application and of the generated classes.
pub const PACKAGE: &str = "dev.dowzenote.android";
/// Native library name (`libdowze_note_android.so`), loaded by each class's static initializer.
pub const LIB_NAME: &str = "dowze_note_android";
/// Authority of [`FILE_PROVIDER`] (share sheet, `content://` URIs of exported files).
pub const FILE_AUTHORITY: &str = "dev.dowzenote.android.files";

/// Body of a generated method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// `native`: implemented in Rust, registered by `RegisterNatives`.
    Native,
    /// `return true;` (`ContentProvider.onCreate`, which runs at process start, before any
    /// Rust code is guaranteed to be loaded).
    ReturnTrue,
}

/// A method of a generated class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodSpec {
    pub name: &'static str,
    /// Return type descriptor (`V`, `I`, `Z`, `Landroid/os/IBinder;`…).
    pub ret: &'static str,
    pub params: &'static [&'static str],
    pub body: Body,
}

impl MethodSpec {
    /// JNI signature, e.g. `(IILandroid/content/Intent;)V`.
    pub fn jni_signature(&self) -> String {
        let mut s = String::from("(");
        for p in self.params {
            s.push_str(p);
        }
        s.push(')');
        s.push_str(self.ret);
        s
    }
}

/// Constructor of a generated class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ctor {
    /// `public <init>() { super(); }`
    Default,
    /// `public <init>(long v) { super(); this.<field> = v; }` (handle to a boxed Rust closure).
    StoreLong(&'static str),
}

/// A generated class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClassSpec {
    /// Binary name with slashes (`dev/dowzenote/android/DowzeNoteActivity`).
    pub name: &'static str,
    pub superclass: &'static str,
    pub interfaces: &'static [&'static str],
    pub ctor: Ctor,
    pub methods: &'static [MethodSpec],
}

impl ClassSpec {
    /// Descriptor (`Ldev/dowzenote/android/DowzeNoteActivity;`).
    pub fn descriptor(&self) -> String {
        format!("L{};", self.name)
    }

    /// Methods implemented in Rust.
    pub fn natives(&self) -> impl Iterator<Item = &MethodSpec> {
        self.methods.iter().filter(|m| m.body == Body::Native)
    }
}

const INTENT: &str = "Landroid/content/Intent;";
const URI: &str = "Landroid/net/Uri;";
const STRING: &str = "Ljava/lang/String;";
const STRINGS: &str = "[Ljava/lang/String;";

const fn native(name: &'static str, ret: &'static str, params: &'static [&'static str]) -> MethodSpec {
    MethodSpec { name, ret, params, body: Body::Native }
}

/// `NativeActivity` subclass: receives the results that `NativeActivity` drops (document picker,
/// runtime permissions, links and files opened while the app runs).
pub const ACTIVITY: ClassSpec = ClassSpec {
    name: "dev/dowzenote/android/DowzeNoteActivity",
    superclass: "android/app/NativeActivity",
    interfaces: &[],
    ctor: Ctor::Default,
    methods: &[
        native("onActivityResult", "V", &["I", "I", INTENT]),
        native("onRequestPermissionsResult", "V", &["I", STRINGS, "[I"]),
        native("onNewIntent", "V", &[INTENT]),
    ],
};

/// Foreground service (type `microphone`) that keeps a recording alive in the background.
pub const RECORDING_SERVICE: ClassSpec = ClassSpec {
    name: "dev/dowzenote/android/RecordingService",
    superclass: "android/app/Service",
    interfaces: &[],
    ctor: Ctor::Default,
    methods: &[
        native("onStartCommand", "I", &[INTENT, "I", "I"]),
        native("onBind", "Landroid/os/IBinder;", &[INTENT]),
        native("onDestroy", "V", &[]),
    ],
};

/// Read-only provider of exported files (`content://dev.dowzenote.android.files/<name>`), for the
/// share sheet. Replaces AndroidX `FileProvider` (a Java library).
pub const FILE_PROVIDER: ClassSpec = ClassSpec {
    name: "dev/dowzenote/android/FileProvider",
    superclass: "android/content/ContentProvider",
    interfaces: &[],
    ctor: Ctor::Default,
    methods: &[
        MethodSpec { name: "onCreate", ret: "Z", params: &[], body: Body::ReturnTrue },
        native("query", "Landroid/database/Cursor;", &[URI, STRINGS, STRING, STRINGS, STRING]),
        native("getType", STRING, &[URI]),
        native("insert", URI, &[URI, "Landroid/content/ContentValues;"]),
        native("delete", "I", &[URI, STRING, STRINGS]),
        native("update", "I", &[URI, "Landroid/content/ContentValues;", STRING, STRINGS]),
        native("openFile", "Landroid/os/ParcelFileDescriptor;", &[URI, STRING]),
    ],
};

/// `Runnable` whose `run()` calls a boxed Rust closure (`handle`): work posted to the UI thread
/// (`Activity.runOnUiThread`), which some Android APIs require.
pub const NATIVE_RUNNABLE: ClassSpec = ClassSpec {
    name: "dev/dowzenote/android/NativeRunnable",
    superclass: "java/lang/Object",
    interfaces: &["java/lang/Runnable"],
    ctor: Ctor::StoreLong("handle"),
    methods: &[native("run", "V", &[])],
};

/// `OnBackInvokedCallback` (Android 13+, predictive back): registered only while Dowze Note has
/// something to go back to (sheet, popover, text editing, editor → library), so that the system
/// plays its predictive "back to home" animation from the library.
pub const BACK_CALLBACK: ClassSpec = ClassSpec {
    name: "dev/dowzenote/android/BackCallback",
    superclass: "java/lang/Object",
    interfaces: &["android/window/OnBackInvokedCallback"],
    ctor: Ctor::Default,
    methods: &[native("onBackInvoked", "V", &[])],
};

/// All generated classes.
pub const CLASSES: &[ClassSpec] = &[ACTIVITY, RECORDING_SERVICE, FILE_PROVIDER, NATIVE_RUNNABLE, BACK_CALLBACK];

/// Fully qualified Java name (`dev.dowzenote.android.DowzeNoteActivity`).
pub fn java_name(c: &ClassSpec) -> String {
    c.name.replace('/', ".")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures() {
        assert_eq!(ACTIVITY.methods[0].jni_signature(), "(IILandroid/content/Intent;)V");
        assert_eq!(ACTIVITY.methods[1].jni_signature(), "(I[Ljava/lang/String;[I)V");
        assert_eq!(FILE_PROVIDER.natives().count(), 6);
        assert_eq!(java_name(&ACTIVITY), "dev.dowzenote.android.DowzeNoteActivity");
    }

    #[test]
    fn classes_are_in_package() {
        for c in CLASSES {
            assert!(java_name(c).starts_with(PACKAGE), "{}", c.name);
        }
    }
}
