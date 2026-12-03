# Dépendances modifiées

`i-slint-backend-android-activity/` : backend Android de Slint **1.18.1** (licence
GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 ; Dowze Note utilise
la licence Royalty-free 2.0, qui permet la modification), branché par `[patch.crates-io]`.
Correctifs, tous marqués `Dowze Note patch` dans le code :

1. `set_motion_event_hook` (`lib.rs`) : chaque `MotionEvent` brut est d'abord passé à la
   coquille (pression, inclinaison, orientation, type d'outil, échantillons historiques, survol)
   — le `PointerEvent` de Slint n'en porte aucun. Retourner `true` consomme l'événement.
4. `set_key_event_hook` (`lib.rs`) : touches brutes avant Slint (touche Retour du système sur
   les versions d'Android sans retour prédictif).
3. `request_wgpu_30` (`lib.rs`) : choix des backends wgpu depuis l'API publique
   `slint::wgpu_30::WGPUConfiguration` (repli GLES quand le pilote Vulkan est défaillant).
2. `MotionAction::Scroll` : `todo!()` en amont (l'app s'arrêtait à la première molette) ;
   transmis en `WindowEvent::PointerScrolled`.

Le fichier Java de Slint (`java/SlintAndroidJavaHelper.java`, écrit par SixtyFPS, compilé par
`build.rs` avec `javac` + `d8` et chargé par `InMemoryDexClassLoader`) est inchangé : c'est du
code tiers, pas une source Java de Dowze Note. Il exige un JDK 17 à la construction.

À reporter en amont (slint-ui/slint) puis supprimer ce dossier.

`whisper-rs-sys/` : `whisper-rs-sys` **0.15.0** (Unlicense / MIT, whisper.cpp MIT), branché par
`[patch.crates-io]`. Correctif (`build.rs`, marqué `Dowze Note patch`) : le script de construction
liait `ggml-blas` selon `cfg!(target_os = "macos")`, c'est-à-dire **l'hôte** ; en compilation
croisée depuis macOS vers Android, CMake ne construit pas cette bibliothèque et l'édition de liens
échouait. La condition porte maintenant sur la cible (`TARGET` contient `apple`). À reporter en
amont.
