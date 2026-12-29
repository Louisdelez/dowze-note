# Configuration gérée (MDM) de Dowze Note

**Français** | [English](../en/mdm/README.md) | [简体中文](../zh-CN/mdm/README.md)

Ce dossier décrit le schéma des clés de configuration gérée de Dowze Note et la façon dont chaque plateforme les
transmet à l'application. Il contient aussi les fichiers prêts à l'emploi :

| Fichier | Usage |
|---|---|
| `DowzeNote.admx`, `en-US/DowzeNote.adml`, `fr-FR/DowzeNote.adml` | stratégies de groupe Windows (Active Directory, Intune « Importer des ADMX ») |
| `dowze-note-sample.mobileconfig` | profil de configuration d'exemple (macOS : préférences gérées ; iOS/iPadOS : à adapter en « Managed App Configuration ») |
| `android/app_restrictions.xml` | restrictions d'application Android (Android Enterprise, configurations gérées) |

Le code qui lit ces valeurs côté client est `engine/crates/nb-app/src/billing/managed.rs` (fonction `billing`
de `nb-app`) : chaque coquille fournit un `ManagedConfigSource` qui renvoie les valeurs brutes.

## 1. Schéma des clés

Toutes les plateformes utilisent **les mêmes noms de clés**. Booléens : `true` = autorisé. Une clé absente garde
le comportement par défaut (colonne « Défaut »).

| Clé | Type | Défaut | Effet |
|---|---|---|---|
| `LicenseKey` | chaîne | — | clé de déploiement d'une licence d'organisation ; activée après la connexion (`POST /v1/licenses/activate`) |
| `ServerUrl` | chaîne (URL https) | serveur Dowze Note | serveur auto-hébergé |
| `AllowedAccountDomains` | tableau de chaînes | tous | connexion limitée aux adresses de ces domaines |
| `RequireSso` | booléen | `false` | connexion par le SSO de l'organisation seulement (`POST /v1/auth/sso/start`) |
| `AiFeaturesAllowed` | booléen | `true` | `false` masque Learn, Chat, résumés, Finish my notes, transcription par IA, import de syllabus |
| `LinkSharingAllowed` | booléen | `true` | partage par lien |
| `LiveCollaborationAllowed` | booléen | `true` | collaboration en direct |
| `NoteGalleryAllowed` | booléen | `true` | galerie de notes publique |
| `GifLibraryAllowed` | booléen | `true` | bibliothèque de GIF |
| `PhotoLibraryAllowed` | booléen | `true` | insertion depuis la photothèque |
| `CameraAllowed` | booléen | `true` | prise de photo, numérisation |
| `WebClipAllowed` | booléen | `true` | extrait web et import YouTube |
| `CalendarAllowed` | booléen | `true` | connexion d'un calendrier, import de syllabus |
| `LockedFoldersAllowed` | booléen | `true` | dossiers verrouillés |
| `CloudSyncAllowed` | booléen | `true` | synchronisation avec le serveur (sinon notes locales seulement) |
| `ThirdPartyBackupAllowed` | booléen | `true` | sauvegarde automatique vers un service tiers |
| `ExportsAllowed` | booléen | `true` | `false` : aucun export ni partage de fichier |
| `AllowedExportDestinations` | tableau de chaînes | toutes | parmi `google_drive`, `dropbox`, `onedrive`, `box`, `webdav`, `email`, `airdrop`, `open_in`, `files`, `print` |
| `GoogleDriveAllowedDomains`, `OneDriveAllowedDomains`, `BoxAllowedDomains` | tableau de chaînes | tous | comptes de stockage autorisés (domaine de l'adresse) |
| `PurchasesAllowed` | booléen | `true` | `false` : aucun achat intégré ni lien de paiement (appareils d'élèves) |
| `AutoUpdateEnabled` | booléen | `true` | mises à jour automatiques (ordinateur) |
| `TelemetryAllowed` | booléen | `true` | télémétrie et rapports de plantage |

### Règle de fusion

L'application combine trois sources et garde **la plus restrictive** :

1. la configuration gérée de l'appareil (ce document) ;
2. les contrôles de l'organisation renvoyés par le serveur (`GET /v1/me/entitlements` → `policies`, écran 52) ;
3. les droits du plan (`capabilities`).

Booléens : ET logique. Listes (`AllowedExportDestinations`, domaines) : intersection ; une liste vide interdit
tout. Hors ligne, l'application garde la dernière politique connue ; sans politique connue sur un appareil géré, elle
applique la configuration gérée seule.

## 2. Transport par plateforme

| Plateforme | Mécanisme | Lecture côté coquille |
|---|---|---|
| iOS, iPadOS | Managed App Configuration (`com.apple.configuration.managed`) poussée par le MDM avec l'app | `UserDefaults.standard.dictionary(forKey: "com.apple.configuration.managed")`, relue sur `UserDefaults.didChangeNotification` |
| macOS | profil de configuration, charge utile de préférences gérées pour le domaine `ch.dowzenote.DowzeNote` (voir `dowze-note-sample.mobileconfig`) | `CFPreferencesCopyAppValue(clé, "ch.dowzenote.DowzeNote")` ; seules les valeurs pour lesquelles `CFPreferencesAppValueIsForced` est vrai sont retenues |
| Android | configurations gérées (`RestrictionsManager`), schéma `android/app_restrictions.xml` déclaré par `<meta-data android:name="android.content.APP_RESTRICTIONS">` | `RestrictionsManager.getApplicationRestrictions()`, relu sur `ACTION_APPLICATION_RESTRICTIONS_CHANGED` |
| Windows | stratégies de groupe (`DowzeNote.admx`) → registre `HKLM\SOFTWARE\Policies\Dowze Note\Dowze Note` puis `HKCU\…` (la machine l'emporte) | `REG_DWORD` 0/1 pour les booléens, `REG_SZ` pour les chaînes, sous-clé par liste (`…\AllowedExportDestinations` avec des valeurs `1`, `2`… contenant chacune un élément) |
| Linux | fichier `/etc/dowze-note/policies.json` (mêmes clés, JSON) | lecture au démarrage |
| Web | aucun MDM : seules les politiques d'organisation s'appliquent | — |

## 3. Licences d'établissement

1. L'opérateur pose une licence en volume sur l'organisation (`POST /v1/operator/orgs/{id}/licenses {plan, seats,
   expires_at_ms, reference}`).
2. L'administrateur crée une clé de déploiement (`POST /v1/orgs/{id}/licenses {seats}`) et la place dans
   `LicenseKey`.
3. Au premier lancement après connexion, l'application active la clé : l'élève rejoint l'organisation avec un siège
   (`409 seat_limit_reached` si la clé ou l'organisation est pleine).

## 4. Exemple Intune / Jamf

- **Jamf Pro (macOS)** : « Application & Custom Settings » → domaine `ch.dowzenote.DowzeNote`, importer les clés ci-dessus
  (ou téléverser `dowze-note-sample.mobileconfig`).
- **Intune (Windows)** : « Importer des ADMX » avec `DowzeNote.admx` et `en-US/DowzeNote.adml`, puis profil « Modèles
  d'administration ».
- **Intune (iOS)** : stratégie de configuration d'application gérée, format « Utiliser le concepteur » avec les clés
  ci-dessus (types chaîne, booléen, tableau de chaînes).
