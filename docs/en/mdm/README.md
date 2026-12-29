# Managed configuration (MDM) for Dowze Note

[Français](../../mdm/README.md) | **English** | [简体中文](../../zh-CN/mdm/README.md)

> English translation of the [French original](../../mdm/README.md). If there is any discrepancy, the French version prevails.

This folder describes the schema of Dowze Note's managed configuration keys and how each platform passes them
to the application. It also contains ready-to-use files:

| File | Purpose |
|---|---|
| `DowzeNote.admx`, `en-US/DowzeNote.adml`, `fr-FR/DowzeNote.adml` | Windows Group Policies (Active Directory, Intune "Import ADMX") |
| `dowze-note-sample.mobileconfig` | sample configuration profile (macOS: managed preferences; iOS/iPadOS: to be adapted as "Managed App Configuration") |
| `android/app_restrictions.xml` | Android app restrictions (Android Enterprise, managed configurations) |

The client-side code that reads these values is `engine/crates/nb-app/src/billing/managed.rs` (the `billing`
function of `nb-app`): each shell provides a `ManagedConfigSource` that returns the raw values.

## 1. Key schema

All platforms use **the same key names**. Booleans: `true` = allowed. A missing key keeps
the default behavior ("Default" column).

| Key | Type | Default | Effect |
|---|---|---|---|
| `LicenseKey` | string | — | organization license deployment key; activated after sign-in (`POST /v1/licenses/activate`) |
| `ServerUrl` | string (https URL) | Dowze Note server | self-hosted server |
| `AllowedAccountDomains` | string array | all | sign-in restricted to addresses from these domains |
| `RequireSso` | boolean | `false` | sign-in through the organization's SSO only (`POST /v1/auth/sso/start`) |
| `AiFeaturesAllowed` | boolean | `true` | `false` hides Learn, Chat, summaries, Finish my notes, AI transcription, syllabus import |
| `LinkSharingAllowed` | boolean | `true` | link sharing |
| `LiveCollaborationAllowed` | boolean | `true` | live collaboration |
| `NoteGalleryAllowed` | boolean | `true` | public note gallery |
| `GifLibraryAllowed` | boolean | `true` | GIF library |
| `PhotoLibraryAllowed` | boolean | `true` | insertion from the photo library |
| `CameraAllowed` | boolean | `true` | taking photos, scanning |
| `WebClipAllowed` | boolean | `true` | web clip and YouTube import |
| `CalendarAllowed` | boolean | `true` | calendar connection, syllabus import |
| `LockedFoldersAllowed` | boolean | `true` | locked folders |
| `CloudSyncAllowed` | boolean | `true` | synchronization with the server (otherwise local notes only) |
| `ThirdPartyBackupAllowed` | boolean | `true` | automatic backup to a third-party service |
| `ExportsAllowed` | boolean | `true` | `false`: no export or file sharing |
| `AllowedExportDestinations` | string array | all | among `google_drive`, `dropbox`, `onedrive`, `box`, `webdav`, `email`, `airdrop`, `open_in`, `files`, `print` |
| `GoogleDriveAllowedDomains`, `OneDriveAllowedDomains`, `BoxAllowedDomains` | string array | all | allowed storage accounts (address domain) |
| `PurchasesAllowed` | boolean | `true` | `false`: no in-app purchases or payment links (student devices) |
| `AutoUpdateEnabled` | boolean | `true` | automatic updates (desktop) |
| `TelemetryAllowed` | boolean | `true` | telemetry and crash reports |

### Merge rule

The application combines three sources and keeps **the most restrictive**:

1. the device's managed configuration (this document);
2. the organization's controls returned by the server (`GET /v1/me/entitlements` → `policies`, screen 52);
3. the plan's entitlements (`capabilities`).

Booleans: logical AND. Lists (`AllowedExportDestinations`, domains): intersection; an empty list forbids
everything. Offline, the application keeps the last known policy; with no known policy on a managed device, it
applies the managed configuration alone.

## 2. Transport per platform

| Platform | Mechanism | Shell-side reading |
|---|---|---|
| iOS, iPadOS | Managed App Configuration (`com.apple.configuration.managed`) pushed by the MDM with the app | `UserDefaults.standard.dictionary(forKey: "com.apple.configuration.managed")`, reread on `UserDefaults.didChangeNotification` |
| macOS | configuration profile, managed preferences payload for the domain `ch.dowzenote.DowzeNote` (see `dowze-note-sample.mobileconfig`) | `CFPreferencesCopyAppValue(clé, "ch.dowzenote.DowzeNote")`; only values for which `CFPreferencesAppValueIsForced` is true are retained |
| Android | managed configurations (`RestrictionsManager`), schema `android/app_restrictions.xml` declared by `<meta-data android:name="android.content.APP_RESTRICTIONS">` | `RestrictionsManager.getApplicationRestrictions()`, reread on `ACTION_APPLICATION_RESTRICTIONS_CHANGED` |
| Windows | Group Policies (`DowzeNote.admx`) → registry `HKLM\SOFTWARE\Policies\Dowze Note\Dowze Note` then `HKCU\…` (the machine wins) | `REG_DWORD` 0/1 for booleans, `REG_SZ` for strings, subkey per list (`…\AllowedExportDestinations` with values `1`, `2`… each containing one item) |
| Linux | file `/etc/dowze-note/policies.json` (same keys, JSON) | read at startup |
| Web | no MDM: only organization policies apply | — |

## 3. Institution licenses

1. The operator sets a volume license on the organization (`POST /v1/operator/orgs/{id}/licenses {plan, seats,
   expires_at_ms, reference}`).
2. The administrator creates a deployment key (`POST /v1/orgs/{id}/licenses {seats}`) and puts it in
   `LicenseKey`.
3. On first launch after sign-in, the application activates the key: the student joins the organization with a seat
   (`409 seat_limit_reached` if the key or the organization is full).

## 4. Intune / Jamf example

- **Jamf Pro (macOS)**: "Application & Custom Settings" → domain `ch.dowzenote.DowzeNote`, import the keys above
  (or upload `dowze-note-sample.mobileconfig`).
- **Intune (Windows)**: "Import ADMX" with `DowzeNote.admx` and `en-US/DowzeNote.adml`, then the "Administrative
  Templates" profile.
- **Intune (iOS)**: managed app configuration policy, "Use designer" format with the keys above (string, boolean,
  string array types).
