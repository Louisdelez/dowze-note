# Dowze Note pour Android

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Coquille Android de Dowze Note, **100 % Rust** : aucune ligne de Java ni de Kotlin écrite par nous, pas de
Gradle. Décision d'interface : `docs/adr/ADR-001-interface.md`, section « Addendum Android ».

| Couche | Choix |
|---|---|
| Interface | Slint 1.18.1 (Skia sur wgpu 30) sur `android-activity` 0.6 (`NativeActivity`), **mêmes écrans que l'ordinateur** (`apps/dowze-note-desktop/ui/*.slint`) dans une fenêtre mobile (`ui/mobile.slint` : bibliothèque compacte sur téléphone, feuilles d'actions, réglages, « À propos » avec `AboutSlint`) |
| Logique | `nb-app` (bibliothèque, éditeur, boîte à outils, pages, PDF, recherche tantivy, audio, **transcription whisper.cpp**, **reconnaissance PP-OCRv5**, graphes, synchronisation, calendrier, abonnements, Learn, i18n) |
| Page | `nb-render` via `nb_app::canvas::CanvasView` dans une texture wgpu partagée avec Slint (Vulkan ; GLES par wgpu si pas de pilote Vulkan) |
| Stylet | `MotionEvent` bruts (pression, inclinaison, orientation, type d'outil, échantillons historiques, survol, bouton/gomme) par un crochet ajouté au backend Android de Slint (`vendor/`) ; rejet de la paume par `nb_ink::touch::PalmRejection` ; pincement pour zoomer |
| TalkBack | arbre d'éléments de Slint (`ElementHandle`) → AccessKit → `accesskit_android` (classe Java précompilée du projet AccessKit, chargée en mémoire) ; exploration tactile relayée |
| Android (JNI, crate `jni`) | sélecteur et création de documents (Storage Access Framework), lecture/écriture par descripteurs, feuille de partage, permissions à l'usage, service d'enregistrement au premier plan, langue du système, liens `dowze-note://` et fichiers ouverts avec Dowze Note |
| Classes Java exigées par Android | **générées en bytecode DEX par du Rust** (`crates/dexgen`, table dans `crates/dowze-note-android-core/src/jclasses.rs`) ; tous les corps de méthode sont des `native` Rust enregistrés dans `JNI_OnLoad` |
| Construction | `cargo xtask` (Rust) : bibliothèques par ABI, `classes.dex`, manifeste généré, icône dessinée en Rust, `aapt2`, `zipalign`, `apksigner` ; AAB au format protobuf |

## Arborescence

```
apps/dowze-note-android/
  Cargo.toml                 espace de travail autonome (+ [patch] du backend Slint)
  ui/mobile.slint            fenêtre mobile ; importe ../../dowze-note-desktop/ui/*.slint
  crates/dexgen/             écrivain DEX 035 (en-tête, pools triés, code, map, Adler-32, SHA-1)
  crates/dowze-note-android-core/ logique testée sur l'hôte : classes Java (données), manifeste,
                             MotionEvent → RawTouch, arbre AccessKit, langue, MIME
  crates/dowze-note-android/      la bibliothèque `libdowze_note_android.so`
    src/lib.rs               android_main, cales de plate-forme
    src/app.rs               état, vues Slint, rendu du canevas, entrées, latence
    src/wire.rs              rappels des globals Slint (Lib, Ui, Ed, Au, Droid)
    src/input.rs             crochet MotionEvent, rejet de la paume, pincement, survol
    src/a11y.rs              pont TalkBack
    src/audio.rs             nb-audio (AAudio par cpal), permission, service au premier plan
    src/files.rs             import / export / partage
    src/droid/               JNI : globals, méthodes natives, SAF, service
    src/graph.rs             éditeur de graphe (Convertir / Insérer / Modifier / Pivoter)
  crates/live-check/         essai sur l'hôte : prise PCM → transcription en direct (nb-app)
  vendor/                    backend Android de Slint 1.18.1 corrigé (voir vendor/README.md)
  xtask/                     construction (APK, AAB, installation, captures)
  captures/                  captures de l'émulateur
```

## Construire et lancer

Prérequis : Rust ≥ 1.92 avec `aarch64-linux-android` et `x86_64-linux-android` ; SDK Android
(`ANDROID_HOME`, défaut `~/Library/Android/sdk`) avec `platforms;android-35`, `build-tools;35.0.0`,
`ndk;27.2.12479018` ; JDK 17 (`JAVA_HOME`, défaut `/usr/local/opt/openjdk@17`) — exigé par le
backend Android de Slint, qui compile son propre fichier Java, et par `apksigner` ; pdfium :
`engine/crates/nb-pdf/scripts/fetch-pdfium.sh android-arm64` et `android-x64`.

```sh
cd apps/dowze-note-android
cargo test -p dexgen -p dowze-note-android-core -p xtask   # tests sur l'hôte
cargo xtask apk --abi x86_64                          # APK de débogage pour l'émulateur
cargo xtask apk --release                             # arm64-v8a + x86_64 (clé : voir ci-dessous)
cargo xtask aab --release                             # Android App Bundle
cargo xtask install && cargo xtask run                # émulateur ou appareil (adb)
cargo xtask shot 01-bibliotheque                      # capture → captures/
```

Signature de production : `DOWZE_NOTE_ANDROID_KEYSTORE`, `DOWZE_NOTE_ANDROID_KEY_ALIAS`, et le mot de passe
dans `DOWZE_NOTE_ANDROID_KEYSTORE_PASS` (lu par `apksigner` depuis l'environnement). Sans eux, la clé de
débogage du SDK est utilisée (avertissement affiché).

Émulateur (Mac Intel, Hypervisor.framework) :

```sh
sdkmanager "emulator" "system-images;android-35;google_apis;x86_64"
# AVD « encre35 » (tablette 1600×2560, 320 ppp) : ~/.android/avd/encre35.avd/config.ini
emulator -avd encre35 -no-window -gpu host -no-snapshot
```

## Permissions (manifeste généré)

`INTERNET`, `ACCESS_NETWORK_STATE`, `RECORD_AUDIO` (demandée au premier enregistrement),
`FOREGROUND_SERVICE` + `FOREGROUND_SERVICE_MICROPHONE` (service `RecordingService`, type
`microphone`), `POST_NOTIFICATIONS` (Android 13+, demandée avec le micro), `WAKE_LOCK`.
Filtres d'intention : lanceur, `dowze-note://`, PDF (`content:`/`file:`), `.ntb`
(`application/octet-stream`, motif de chemin `.ntb`), partage vers Dowze Note (PDF, images).
Fournisseur `dev.dowzenote.android.files` (non exporté, `grantUriPermissions`) pour la feuille de partage.

## Vérifié sur l'émulateur (14 novembre 2026)

Émulateur Android 15 (API 35, `google_apis`, x86_64, tablette 1600×2560 à 320 ppp) sur Mac Intel
(Hypervisor.framework), GPU `-gpu host` (gfxstream → Metal). Captures dans `captures/`.

| Fonction | Résultat | Preuve |
|---|---|---|
| Classes générées par `dexgen` | ✔ ART charge `DowzeNoteActivity` ; son initialiseur statique charge `libdowze_note_android.so` (`nativeloader … caller=base.apk : ok`), `JNI_OnLoad` enregistre les méthodes natives | logcat |
| Démarrage | ✔ `am start -W` : 2,2 s jusqu'à l'activité ; première image ≈ 1,9 s après `android_main` (APK release) | logcat |
| Rendu | ✔ Slint (Skia sur wgpu/Vulkan) + page `nb-render` dans une texture partagée, MSAA 4× | `02-editeur*.png` |
| Bibliothèque | ✔ création, ouverture, persistance SQLite entre lancements, vignettes, collections, recherche (champ), mise en page téléphone sous 900 px logiques | `01-*.png` |
| Stylet | ✔ stylet virtuel `uinput` à 120 Hz (`crates/stylus-inject`) : `MotionEvent` outil `Stylus`, pression 0,25 → 0,85, 1–2 échantillons historiques par événement, tous transmis à nb-ink | `03-encre-stylet.png`, logcat |
| Langue | ✔ langue du système (`LocaleList`) au démarrage ; changement dans les réglages (français : « Toutes les notes », « aujourd'hui, 08:27 », « Non classée ») | `05-langue-francais.png` |
| Marges système | ✔ bord à bord imposé par la cible 35 : barres d'état et de navigation lues par JNI (`WindowInsets`) | captures |
| TalkBack | ✔ arbre exposé (`uiautomator dump` : 21 à 30 nœuds, boutons, champs, listes, libellés) ; **TalkBack actif** : toucher d'exploration sur « Réglages » puis double toucher ailleurs → la feuille Réglages s'ouvre (action AccessKit → action accessible de Slint) ; synthèse vocale déclenchée | `06`–`08-*.png` |
| Audio | ✔ `RECORD_AUDIO` ; capture AAudio (cpal) 48 kHz ; **service au premier plan** `RecordingService` (classe générée) actif, `types=0x80` (micro), notification « Enregistrement en cours » ; l'enregistrement **continue en arrière-plan** (0:13 → 0:55 après 12 s sur l'écran d'accueil, `silenced:false`) ; arrêt → service arrêté, enregistrement (asset 293 Ko) dans la note, bouton lecture | `10`, `11-*.png`, `dumpsys` |

Mesure de latence (entrée → image soumise, horloge `CLOCK_MONOTONIC` de l'événement à la fin de
l'image) : affichée dans Réglages › Mesures et dans logcat. Sur l'émulateur, avec l'outil `input`
(un échantillon par lancement de processus), p50 ≈ 314 ms / p95 ≈ 411 ms : **non significatif**
(émulateur logiciel, machine chargée par d'autres compilations). À mesurer sur un appareil.

### Problèmes trouvés et corrigés pendant l'essai

* `ANDROID_PLATFORM=26` fait échouer le `build.rs` de Slint (il cherche `android-26/android.jar`) :
  `xtask` passe `ANDROID_JAR`.
* Informations de débogage des shaders (wgpu en débogage) : naga écrit `OpSource WGSL` (langage 10),
  que le validateur SPIR-V de gfxstream rejette — `vkCreateGraphicsPipelines` ne rend jamais la main
  (ANR). Coupées (`InstanceFlags::DEBUG`) par `request_wgpu_30`.
* Slint 1.18 sur Android ne donne pas les déplacements d'un toucher à `pointer-event` : le crochet
  envoie lui-même au canevas les déplacements d'un geste commencé sur la page.
* Skia sur wgpu ne prend pas GLES (« Unsupported WGPU backend for use with Skia: gl ») : pas de repli
  GL possible avec Slint 1.18 ; `<files>/gpu` = `gl` est gardé pour une version future.
* Activité recréée dans le même processus (Retour puis relance) : la référence JNI de l'activité
  est désormais remplacée (elle restait sur l'ancienne, ce qui cassait le pont d'accessibilité) ;
  vérifié avec l'APK release final : Retour, relance, arbre TalkBack présent.

### Deuxième passe (14 novembre 2026, soir)

| Point | Résultat | Preuve |
|---|---|---|
| **Retour du système** | ✔ ferme d'abord feuille / dialogue, popover, gestionnaire de pages, recherche, édition de texte, puis éditeur → bibliothèque ; depuis la bibliothèque, Android ferme l'app. Retour **prédictif** : `android:enableOnBackInvokedCallback="true"` + classe générée `BackCallback implements OnBackInvokedCallback`, enregistrée **seulement** quand Dowze Note a quelque chose à fermer (sinon l'animation « retour à l'accueil » du système joue) ; avant Android 13 : crochet sur la touche Retour dans le backend Slint. Course vérifiée : Retour 1 s après l'ouverture d'une note → bibliothèque, pas de sortie | `12-retour-*.png`, logcat |
| **Saisie** | ✔ clavier logiciel (Gboard) à l'ouverture d'une zone de texte ; majuscule automatique, composition (soulignée dans le canevas), espace, effacement (par le texte environnant et par `KEYCODE_DEL`), clavier AZERTY français, **accents** (« école » corrigé par le clavier : remplacement `e` → `é` rejoué dans le canevas) | `13-saisie-*.png` |
| Importer (sélecteur) | ✔ `ACTION_OPEN_DOCUMENT` à sélection multiple : un PDF et un `.ntb` choisis ensemble → deux notes ; PDF rendu par **pdfium** (bibliothèque chargée dans le processus) | `16`, `17`, `18-*.png` |
| Exporter (création) | ✔ `ACTION_CREATE_DOCUMENT` → `Untitled note.ntb` (6 361 octets) écrit dans Téléchargements | `14`, `15-*.png`, `ls` |
| Feuille de partage | ✔ chooser avec le nom et la taille lus dans notre `FileProvider` ; partage vers **Impression** : le spouleur lit et affiche les 3 pages | `19`, `20-*.png` |
| « Ouvrir avec Dowze Note » | ✔ depuis l'app Fichiers : Dowze Note proposée pour le PDF et pour le `.ntb` ; à froid (`getIntent`) et à chaud (`onNewIntent`), import réussi | `21`, `22-*.png` |
| Lien `dowze-note://` | ✔ `am start -a VIEW -d dowze_note://calendar-connected?status=ok` → Dowze Note directement (sans choix), intention reçue | logcat |
| Langue du système | ✔ système en `fr-FR` → Dowze Note en français au lancement | `24-langue-systeme-fr.png` |
| AAB | ✔ `bundletool validate` (1.18.3) : module `base`, `dex/classes.dex`, `lib/arm64-v8a`, `lib/x86_64`, icône ; `build-apks --connected-device` + `install-apks` : l'app installée depuis le bundle démarre (984 ms jusqu'à l'activité), arbre d'accessibilité présent | `target/bundletool-validate.log` |
| TalkBack | ✔ arbre **hiérarchique** : chaque élément sous le plus petit conteneur (liste, élément de liste, groupe, repère) qui contient son centre ; un texte qui répète l'étiquette de son bouton / onglet est retiré, ainsi que le champ interne d'un champ de saisie ; libellé = texte indicatif à défaut ; **identités indépendantes de la position** (type, id, rôle, libellé, rang) : le défilement ne change plus les nœuds | `uiautomator dump`, tests hôte |

Corrigé pendant cette passe :
* le doigt ne faisait que défiler une fois un stylet vu, **même avec l'outil Texte** : il ne fait
  défiler qu'avec un outil qui écrit ou gomme ;
* le champ caché de l'éditeur partagé se vide après chaque saisie, ce que Gboard ne suit pas
  (texte renvoyé en double) : la fenêtre mobile a son **propre champ** (`ui/mobile.slint`), qui garde
  son texte ; Rust rejoue la différence (`dowze_note_android_core::ime::diff`, testé) ;
* artefact `nb_app` corrompu après l'arrêt d'une construction (symbole caché manquant à l'édition de
  liens) : suppression ciblée de ses fichiers, reconstruction.

### Troisième passe (14 novembre 2026, nuit)

| Point | Résultat | Preuve |
|---|---|---|
| **Crochets d'essai** | compilés seulement en débogage (`cfg(any(debug_assertions, feature = "test-hooks"))`, fonction `test-hooks` coupée par défaut) : clic accessible, sonde, actions (`dowze-note-action`), micro WAV, dossier local de modèles, journaux détaillés. Vérifié par `llvm-strings` : 0 occurrence de `dowze-note-click`, `dowze-note-probe`, `dowze-note-action`, `dowze-note-mic.wav`, `dowze-note-debug`, `dowze-note-models` dans les `.so` arm64 et x86_64 de l'APK release (7 dans le débogage) ; reste seulement le dossier de secours si `getFilesDir()` échoue. Au lancement de l'APK release : aucun crochet actif | `strings`, logcat |
| **Transcription** | ✔ whisper.cpp **sur le processeur**, compilé pour `aarch64` et `x86_64-linux-android` (CMake + NDK, `libc++_shared.so` ajouté par `xtask`) ; modèle **téléchargé à l'exécution** depuis Hugging Face dans `<cache>/whisper` (`ggml-tiny-q5_1.bin`, 32 Mo, SHA-256 vérifié) ; phrase `say` de 4,3 s injectée comme micro (crochet de débogage) → enregistrement → transcription après coup : « L'autise, short, test off, et sa concrète transcription, running Android. » (petit modèle, langue détectée automatiquement — à comparer à « Hello. This is a short test of the Dowze Note transcription, running on Android. ») ; onglet Transcription et sous-titres en direct branchés sur les écrans partagés (bandeau affiché pendant la capture, direct démarré / arrêté avec elle) | `26-transcription-terminee.png`, `25-sous-titres-direct-bandeau.png`, logcat |
| **Reconnaissance** | ✔ PP-OCRv5 par rten (Rust pur), fonctions `recognize-onnx`, `recognize-download`, `plot` ; paquet `ppocr` installé à l'exécution dans `<cache>/models` (ici copié depuis `DOWZE_NOTE_MODELS_SRC` = `/data/local/tmp/dowze-note-models`, débogage ; en version, `DOWZE_NOTE_MODELS_BASE` fixé à la construction) ; « HELLO » en capitales tracé au stylet virtuel, tout sélectionner, **Convertir en texte** → bloc de texte « ELLO » (le H, deux traits verticaux espacés, n'est pas reconnu) | `27`, `28`, `29-*.png`, logcat |
| **Boîte à outils et `adb shell input tap`** | **vrai défaut, corrigé** : `push_editor` remplaçait le modèle des outils (`set_tools(ModelRc::new(…))`) à chaque appel, y compris au fil des images quand la vue change ; les cellules répétées étaient recréées et un appui en cours perdu — seuls les touchers très brefs (8 ms) passaient. Un vrai doigt (≈ 100 ms) aurait été touché aussi. Les modèles de l'éditeur (outils, styles favoris, pages, couleurs, personnalisation) ne sont plus remplacés que si leur contenu change. Vérifié : `input tap` active Gomme puis Stylo | logcat |

Corrigé aussi : `whisper-rs-sys` liait `ggml-blas` d'après `cfg!(target_os = "macos")` — l'**hôte** —
en compilation croisée (dépendance vendue avec correctif, `vendor/whisper-rs-sys`) ; en-têtes de la
cible passés à bindgen (`BINDGEN_EXTRA_CLANG_ARGS_<cible>`).

### Quatrième passe (14 novembre 2026, fin de soirée)

| Point | Résultat | Preuve |
|---|---|---|
| **Éditeur de graphe** | ✔ porté sur la fenêtre mobile (`GraphSheet` dans `ui/mobile.slint`, `src/graph.rs`) avec les commandes de nb-app : **Convertir → Graphique** (`GraphFromSelection`), **Insérer → Graphique** (`InsertGraph`), **Modifier** (`GraphOf` puis `UpdateGraph`), aperçu à chaque frappe (`PreviewGraph`), **Pivoter** (`RotateGraph`). Le global `Rg` et ses types viennent de `apps/dowze-note-desktop/ui/recognize.slint` (import relatif, rien de recopié). Tablette (≥ 760 px) : carte centrée, formulaire à gauche et aperçu à droite ; téléphone : plein écran, aperçu au-dessus du formulaire, champs de bornes au clavier décimal. Retour du système ferme la feuille. Un double emprunt `RefCell` (réponse de `edit` gardée dans le `if let`) faisait paniquer « Modifier » : corrigé | `31-graphe-tablette.png`, `32-graphe-place.png`, `33-graphe-pivote.png`, `34-graphe-modifier-telephone.png` |
| **Dossiers de secours** | supprimés : si `getFilesDir()` / `getCacheDir()` échoue, plus de repli sur `/data/local/tmp/dowze-note*` ; l'application affiche une feuille d'erreur « Stockage indisponible » (message de l'exception) et se ferme quand on la quitte. Vérifié par `llvm-strings` : aucune chaîne `/data/local/tmp` dans les `.so` de l'APK release | `strings` |
| **Traductions de l'interface partagée** | les écrans de bureau traduisent désormais par le global `Tr` (`Tr.t(clé)`) : la coquille Android installe `lookup` / `lookup-args` sur `nb_app::i18n` et incrémente `Tr.rev` au changement de langue (`install_tr` dans `src/lib.rs`) | captures en français |
| **Sous-titres en direct** | micro de l'hôte **non utilisé** : `-allow-host-audio` ferait écouter la pièce par le micro du Mac (vie privée), et macOS demande l'autorisation micro à `qemu-system` par une fenêtre que l'on ne peut pas accepter sans quelqu'un devant l'écran. À la place, essai sur l'hôte `crates/live-check/tests/live_tap.rs` : contrôleur audio synthétique (la fabrique qu'utilise aussi le micro WAV de débogage), enregistrement, `subscribe_pcm()` → `set_live_tap()` → `StartLive`, exactement l'ordre de `audio::attach_tap` / `transcribe::command` ; un reconnaisseur factice compte les échantillons reçus et rend un mot par seconde. Résultat : le reconnaisseur reçoit les blocs PCM et le sous-titre en direct contient le texte — **1 passed** (`CARGO_TARGET_DIR=target/host cargo test -p live-check`) | sortie de l'essai |

### Non vérifié ou non fait

* **Appareil réel** : latence, vrai stylet (S Pen, USI), bouton du stylet, inclinaison affichée,
  vraie paume, 120 Hz.
* Saisie synthétique : quelques touches de Gboard frappées à 120 Hz par `uinput` sont perdues par le
  clavier (rythme du banc) ; l'appui long pour choisir un accent n'a pas été rejoué (les accents ont
  été obtenus par la correction du clavier).
* Défilement d'une longue liste sous TalkBack : identités stables testées sur l'hôte, pas rejouées
  avec TalkBack (la bibliothèque d'essai ne déborde pas de l'écran).
* Sous-titres en direct avec un vrai micro (AAudio) et le vrai modèle : le câblage est prouvé sur
  l'hôte (prise PCM → direct → sous-titre), mais sur l'émulateur la phrase WAV de 4,3 s n'a produit
  aucun texte en direct (fenêtres trop courtes pour le petit modèle, à confirmer sur un appareil).
* Hébergement des modèles de reconnaissance : `DEFAULT_MODELS_BASE` est encore une URL provisoire
  non résolue (nb-app) ; fixer `DOWZE_NOTE_MODELS_BASE` à la construction de la version.
* Learn, synchronisation, calendrier, abonnement : compilés, non branchés au-delà des écrans
  partagés.

## Ce qui demanderait du Java ou un compte de boutique

* **Service au premier plan, retour du sélecteur de documents, permissions, partage** : **aucun Java**
  — classes générées en bytecode par `dexgen` (voir l'addendum de l'ADR-001). Si le propriétaire
  juge qu'émettre du bytecode revient à écrire du Java, le minimum équivalent serait cinq classes
  d'une à trois lignes chacune, toutes `native` : `DowzeNoteActivity extends NativeActivity`
  (`onActivityResult`, `onRequestPermissionsResult`, `onNewIntent`), `RecordingService extends Service`
  (`onStartCommand`, `onBind`, `onDestroy`), `FileProvider extends ContentProvider` (six méthodes +
  `onCreate` qui rend `true`), `NativeRunnable implements Runnable` (`run`), `BackCallback implements OnBackInvokedCallback`
  (`onBackInvoked`) — c'est exactement la
  table `crates/dowze-note-android-core/src/jclasses.rs`.
* **Google Play Billing** : pas d'API NDK ni d'interface publique hors de la bibliothèque Java
  `com.android.billingclient:billing` (l'ancienne interface AIDL n'est plus acceptée par le Play
  Store). Il faut : (1) **un compte Google Play Console** (frais d'inscription) avec les produits
  d'abonnement déclarés et l'app publiée au moins en test interne ; (2) **embarquer la bibliothèque
  Play Billing** (bytecode Google, licence « Android SDK License », pas une licence permissive : décision
  du propriétaire) dans `classes.dex` ; (3) ses écouteurs (`PurchasesUpdatedListener`,
  `BillingClientStateListener`) peuvent être implémentés **sans Java** par `java.lang.reflect.Proxy` et
  une classe `NativeInvocationHandler implements InvocationHandler` générée par `dexgen` (une ligne de
  plus dans la table). `nb_app::billing` prévoit déjà `StoreKind` Play et les retours du magasin.
  Sans cela, le parcours Stripe (Checkout dans le navigateur, retour `dowze-note://`) fonctionne.
* **Reconnaissance d'écriture système** : Android n'a pas d'API d'écriture manuscrite du système ;
  ML Kit Digital Ink est une bibliothèque Java/Kotlin propriétaire (Google APIs Terms) — **non retenue**.
  La voie 100 % Rust est `nb-recognize` (PP-OCRv5 par rten, Apache-2.0 ; fonction `recognize` de la
  coquille), avec les modèles à télécharger au premier usage.
* **Transcription** : whisper.cpp par `whisper-rs` (fonction `transcribe`) ; demande cmake et la
  chaîne C++ du NDK (`whisper-rs-sys` lie `c++_shared`, que `xtask` ajoute alors à l'APK) ; pas de Java.
* **Publication** : compte Play Console, clé de téléversement (`DOWZE_NOTE_ANDROID_KEYSTORE`), fiche et
  déclarations (service au premier plan de type micro : justification exigée par Google Play).
