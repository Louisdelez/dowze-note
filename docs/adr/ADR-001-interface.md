# ADR-001 — Interface de Dowze Note : Slint + canevas wgpu (option A) ou coquilles natives (option B)

**Français** | [English](../en/adr/ADR-001-interface.md) | [简体中文](../zh-CN/adr/ADR-001-interface.md)

- **Statut** : proposé (spike S1 de la phase 0, réalisé dans `spikes/s1-ui`) ; à signer avant la phase 1
- **Date** : 13 novembre 2026
- **Portée** : tout le « chrome » (bibliothèque, barres, boîte à outils, popovers, menus, feuilles,
  réglages) sur iPadOS/iOS, macOS, Windows, Linux, Android, Web/PWA. Le canevas d'écriture reste
  dans tous les cas un moteur Rust sur wgpu (`nb-render`, spike S2).
- **Documents liés** : `docs/PLAN_PRODUCTION.md` §1, §3.1, §3.2, §3.3, §8 ;
  `docs/INVENTAIRE_FONCTIONS.md` §1, §2, §22, §27 ; `spikes/s1-ui/README.md` (mode d'emploi et
  mesures brutes)

## Contexte

Le plan (§3.2) propose l'option A — tout en Rust, Slint pour l'interface et un canevas wgpu maison —
et prévoit un repli B (noyau Rust + interfaces natives) si A échoue, en particulier sur iPad. Le
spike S1 devait trancher sur des faits : performance du canevas sous l'interface, IME,
accessibilité, popovers, glisser-déposer, multi-fenêtre, hi-DPI, cibles Web/Android/iOS, licence.

Contraintes de l'environnement du spike : Mac Intel (i9-9880H, 16 cœurs, Retina 2560×1640 à
l'échelle 2, 60 Hz), macOS 26, Rust 1.98, **pas de Xcode** (aucune construction iOS possible),
SDK/NDK Android présents, pas d'appareil Android ni d'iPad. La machine était partagée avec d'autres
agents qui compilaient en parallèle (charge moyenne 5 à 50) : les chiffres absolus sont
pessimistes, les **comparaisons** ont été faites en alternance, dans les mêmes conditions.

## Critères (par ordre d'importance)

| # | Critère | Pourquoi |
|---|---|---|
| 1 | Sensation d'écriture : surcoût de l'interface autour du canevas (latence entrée → image, temps par image) | Cœur du produit (§3.3, objectif ≤ 20 ms pointe → pixel) |
| 2 | Accès aux entrées stylet natives (pression, inclinaison, échantillons fusionnés/prédits) | Impossible d'égaler Notability sans elles |
| 3 | Accessibilité (VoiceOver, TalkBack, Narrateur, Orca, lecteurs d'écran Web) | Marché éducation ; Acte européen d'accessibilité ; inventaire §22 |
| 4 | Clavier, IME (accents, CJK, dictée), raccourcis | Texte riche, titres, recherche |
| 5 | Qualité « native » des popovers, menus, glisser-déposer, multi-fenêtre, Stage Manager | Inventaire §2, §27 |
| 6 | Couverture des 7 cibles avec une seule base de code | Coût d'équipe (§6) |
| 7 | Licence compatible avec une application commerciale propriétaire | Distribution App Store / Play / Web |
| 8 | Démarrage, taille du binaire / du wasm | PWA, mobile |

## Options

**A. Tout en Rust : Slint (chrome) + canevas wgpu.** Une seule interface déclarative (`.slint`),
rendue par Slint sur GPU ; le canevas est une texture wgpu produite par notre code et affichée
comme une image Slint (même `Device`/`Queue`). Accessibilité via AccessKit.

**B. Noyau Rust + coquilles natives.** SwiftUI/UIKit (iOS, iPadOS, macOS si voulu), Jetpack
Compose (Android), WinUI ou Rust (Windows), DOM (Web) ; noyau `nb-*` exposé par UniFFI (et
`wasm-bindgen` sur le Web) ; le canevas reste Rust/wgpu, posé dans une vue native
(`CAMetalLayer`, `SurfaceView`, `<canvas>`).

Alternatives Rust examinées sur dossier (non prototypées dans ce spike) :

| Alternative | Constat | Verdict |
|---|---|---|
| Xilem / Masonry (Linebender) | Rendu Vello, AccessKit natif, architecture saine ; encore en alpha, peu de widgets, pas de chaîne mobile éprouvée | À surveiller, pas pour 2027 |
| egui | Mode immédiat, AccessKit, intégration wgpu triviale, IME correct ; aspect « outil », animations et mises en page riches coûteuses | Bon pour des outils internes (banc d'observation), pas pour le produit |
| Makepad | Très rapide (shaders), iOS/Android/Web ; pas d'accessibilité, écosystème et documentation réduits | Rejeté (accessibilité) |
| Dioxus native (Blitz) | HTML/CSS rendu en Rust (Stylo + Vello), AccessKit partiel ; jeune | À surveiller ; Dioxus **web** (DOM) reste pertinent pour la coquille Web |

## Ce que le spike a construit

`spikes/s1-ui` (workspace cargo autonome, sans dépendance à `engine/`) : bibliothèque (barre
latérale avec séparateurs, sujets colorés avec emoji et compteur, collections, grille/liste de
notes avec vignettes, menu de tri, recherche, « Nouvelle note », enregistrement, glisser une note
sur un sujet, menus contextuels de note et de sujet) ; éditeur (barre supérieure retour/titre
éditable/annuler/rétablir/vue partagée/thème/partage/enregistrement animé ; boîte à outils
flottante déplaçable avec ancrage gauche/droite/bas ; personnalisation : réordonner par glisser,
dupliquer, masquer/réafficher ; plateau de styles favoris par outil ; popover du stylo avec grille
14 × 5 et curseur 14 crans ; outil texte créant de vraies zones de texte éditables) ; page = texture
wgpu rendue par notre code à chaque image (fond animé + traits anti-crénelés qui suivent le
pointeur) ; vue partagée de deux notes avec séparateur ; feuilles modales ; seconde fenêtre ;
thème clair/sombre ; barre de menus. Design original (identité « Dowze Note », icônes Lucide sous
licence ISC). Un binaire `baseline` dessine **le même canevas** directement dans une surface
winit + wgpu, sans interface, pour isoler le surcoût de Slint.

## Résultats

### Performance (macOS, Retina 2×, 60 Hz, `--bench 6`, entrée synthétique 250 Hz, en alternance)

| Configuration | Images/s (médiane) | CPU par image p50 / p95 | dont canevas | Entrée → image soumise p50 / p95 |
|---|---|---|---|---|
| **Référence** winit + wgpu, sans UI | 60,0 | 0,62 / 0,84 ms | 0,62 ms | 16,5 / 17,0 ms |
| **Slint 1.18 + Skia (wgpu)** | 60,0 | 0,90 / 1,2 ms | 0,31 ms | 15,6 / 17,0 ms |
| Slint + Skia, UI animée (enregistrement) | 60,0 | 0,92 / 1,3 ms | 0,32 ms | 15,6 / 16,9 ms |
| Slint 1.18 + FemtoVG (wgpu), charge faible | 60,0 | 13,6 / 14,2 ms | 0,21 ms | 16,5 / 17,2 ms |
| Slint + FemtoVG (wgpu), machine chargée | 41–47 | 18–21 / 20–22 ms | 0,4 ms | 21–24 / 24–30 ms |

- Avec le moteur de rendu **Skia**, le surcoût de Slint autour du canevas est de **≈ 0,3 ms de CPU
  par image** et **nul en latence** (l'image suivante part à la synchronisation verticale, comme la
  référence). La transmission de l'événement de winit au rappel Slint coûte 0,03 ms.
- Le moteur **FemtoVG-wgpu** recrée ses pipelines de rendu (et recompile les shaders via naga) à
  chaque image : profil `sample` à l'appui, c'est ≈ 60 % du temps d'image. À éviter tant que ce
  défaut n'est pas corrigé en amont ; c'est pourtant le seul moteur GPU de Slint disponible sur le
  Web.
- Ces latences s'arrêtent à la soumission de l'image ; la composition (WindowServer) et
  l'affichage ajoutent typiquement 1 à 2 trames, identiques avec ou sans Slint.

### Démarrage et taille

| Mesure | Valeur |
|---|---|
| Première image (`main` → première image, à chaud) | Slint + Skia 0,90–0,94 s ; référence winit + wgpu seule 0,52–0,69 s (initialisation Metal/wgpu) ; premier lancement d'un binaire neuf 2–5 s |
| Binaire macOS release x86_64 (Skia) | 27,9 Mo, 22,0 Mo strippé (FemtoVG : 23,6 Mo) |
| APK Android arm64 (Skia) | 11,3 Mo |
| Web : `dowze_note_s1_ui_bg.wasm` (`opt-level=z`, LTO, sans `wasm-opt`) | 6,7 Mo, **2,3 Mo gzip** + 163 Ko de JS |

### Fonctions (✔ vérifié, ◐ partiel, ✘ absent)

| Sujet | macOS (natif) | Web (wasm) | Android | iOS/iPadOS |
|---|---|---|---|---|
| Canevas wgpu dans l'UI (`Image::try_from(wgpu::Texture)`) | ✔ Metal (Radeon Pro 5500M) | ✔ WebGPU, ✔ repli WebGL2 (ANGLE) | ✔ APK construit, non exécuté | non construit (pas de Xcode) |
| Entrées stylet riches dans Slint (pression, inclinaison, fusionnés/prédits) | ✘ (`PointerEvent` n'a ni pression ni inclinaison) ; contournement : filtre d'événements winit | ✘ (idem ; écouter `pointer*` sur le `<canvas>` de Slint) | ✘ | ✘ (winit n'expose ni `coalescedTouches` ni `predictedTouches`, ni l'azimut) |
| Accessibilité | ✔ AccessKit : audit automatique de l'arbre (111 nœuds en bibliothèque, 29 dans l'éditeur, 0 élément interactif sans libellé, action par défaut fonctionnelle) ; non vérifié avec VoiceOver (autorisation d'accessibilité absente) | ✘ **aucun** nœud ARIA : tout est dans un `<canvas>` | ✘ **pas d'AccessKit dans le backend Android 1.18.1** (TalkBack muet) | ◐ `accesskit_ios` 0.1 branché via `accesskit_winit` (très jeune) |
| Navigation clavier (Tab, Espace/Entrée, flèches sur le curseur, Échap sur les feuilles) | ✔ | ✔ | n/a | n/a |
| IME / composition | ✔ préédition winit dans `TextInput` | ◐ émulée (la composition est rejouée en touches + retours arrière, de l'aveu du code de Slint) ; l'injection `insertText` n'a pas abouti dans le test | ◐ `InputConnection` maison | ◐ clavier virtuel ; pas de Scribble (écriture Pencil dans les champs) |
| Popovers (`PopupWindow`) | ✔ rendus par Slint, fermeture au clic extérieur ; pas de flèche/ancrage système | ✔ | — | ✘ pas de `UIPopoverPresentationController` |
| Menus contextuels / barre de menus | ✔ `ContextMenuArea`, `MenuBar` natif (muda) | ◐ rendus dans le canevas | appui long | ✘ pas de `UIMenu`/`UIContextMenuInteraction` |
| Glisser-déposer interne (`DragArea`/`DropArea`) | ✔ (note → sujet) | ◐ non confirmé avec l'outil de test | — | — |
| Multi-fenêtre | ✔ seconde fenêtre (`NoteWindow`) avec son propre canevas | ✘ (une page) | ✘ | ✘ gabarit Slint mono-scène (`UIApplicationSupportsMultipleScenes = false`) |
| Hi-DPI | ✔ texture à l'échelle 2, traits nets | ✔ `devicePixelRatio` 2 → canevas 2560×1640 | — | — |
| Clair / sombre | ✔ | ✔ | — | — |

### Android

`cargo apk build --lib --release` (NDK 27.2, JDK 17, API 35, `aarch64-linux-android`, backend
`android-activity` 0.6, Skia sur wgpu 30) **réussit** : APK signé de 11,3 Mo (bibliothèque de
31 Mo non compressée), clippy propre pour la cible. Seule friction : une clé de signature est
exigée en release. **Exécution non vérifiée** : aucun appareil, pas d'émulateur installé. Le code
du backend Android de Slint 1.18.1 montre une IME par `InputConnection` (préédition gérée), le
menu contextuel à l'appui long, une synchronisation sur `Choreographer`, mais **aucune
intégration AccessKit** (TalkBack ne verra rien).

### iOS / iPadOS (recherche, aucune construction possible ici)

- La documentation officielle Slint décrit le portage iOS (Rust uniquement, backend winit + Skia,
  Xcode + XcodeGen, cibles `aarch64-apple-ios` et `-sim`) ; il est apparu en « tech preview » dans
  Slint 1.12 (juin 2025), s'est enrichi en 1.15 (zones sûres, clavier virtuel) ; la 1.17 publie
  sa visionneuse sur l'App Store. La 1.18.1 contient bien le code iOS (`ios/` : scène, clavier
  virtuel, presse-papiers, taille de police dynamique, apparence).
- Le gabarit officiel est **mono-scène** ; aucune mention du Pencil, de Scribble, des popovers ou
  des menus système ; VoiceOver repose sur `accesskit_ios` 0.1.
- Sources : <https://docs.slint.dev/latest/docs/slint/guide/platforms/mobile/ios/>,
  <https://slint.dev/blog/slint-1.12-released>, <https://slint.dev/blog/slint-1.15-released>,
  <https://slint.dev/blog/slint-1.17-released>, code de `i-slint-backend-winit` 1.18.1
  (`ios/`, dépendance `accesskit_winit` 0.33 → `accesskit_ios` 0.1.2).
- Conclusion : faisable pour une application simple, **pas au niveau d'exigence d'un clone de
  Notability sur iPad** (Pencil Pro, survol, Stage Manager, glisser-déposer entre apps, menus
  système, Scribble).

### Licence (Slint Royalty-free Desktop, Mobile and Web Applications License 2.0)

Texte lu dans `LICENSES/LicenseRef-Slint-Royalty-free-2.0.md` de la caisse `slint` 1.18.1 :

- §1 accorde un droit mondial, gratuit et non exclusif d'utiliser, modifier et distribuer le
  logiciel « as part of a Desktop, Mobile, or Web Application », la tablette étant explicitement
  un « general-purpose mobile computer (mobile phone or tablet) » ;
- §2 (condition) : afficher le widget `AboutSlint` dans l'écran « À propos » accessible depuis le
  menu principal **ou** afficher le badge « Made with Slint » sur une page web publique (le spike
  le fait dans son dialogue « À propos ») ;
- §3 (limites) : pas de systèmes embarqués, pas de distribution de Slint seul, pas d'application
  qui expose les API de Slint, ne pas retirer les mentions de licence.

**Conclusion : une application commerciale propriétaire sur ordinateur, mobile et Web est permise
sans redevance**, sous réserve de l'attribution. Points d'attention : une future API de greffons
de Dowze Note ne doit pas exposer les types Slint ; la licence est attachée à chaque version (une
évolution défavorable n'affecterait que les versions futures) ; la licence commerciale payante
(« Slint Software 3.0 ») reste une issue si besoin de support.

## Décision proposée, par plateforme

| Plateforme | Choix | Justification |
|---|---|---|
| **macOS, Windows, Linux** | **A : Slint + Skia (wgpu) + canevas wgpu** | Surcoût mesuré négligeable, AccessKit présent, IME winit, menus natifs (macOS), multi-fenêtre. Entrées stylet riches lues directement dans les événements de la plateforme (filtre winit, `WM_POINTER` sous Windows) et données au canevas, pas à Slint. |
| **iPadOS / iOS** | **B : SwiftUI/UIKit + noyau Rust (UniFFI) + canevas Rust/wgpu dans un `UIView` Metal** | Plateforme principale de Notability ; exige `coalescedTouches`/`predictedTouches`, altitude/azimut, survol et pression du Pencil Pro, Scribble, popovers et menus système, Stage Manager, glisser-déposer entre apps, VoiceOver mûr — rien de cela n'est fourni par Slint 1.18. Le repli prévu au plan devient le choix par défaut. |
| **Android** | **A sous condition**, B en repli | Slint construit pour Android et gère l'IME, mais **TalkBack n'est pas pris en charge** par le backend Android 1.18.1. Point de contrôle à la fin de la phase 1 : support TalkBack livré (ou contribué par nous à Slint/AccessKit, `accesskit_android` existe déjà côté winit) ; sinon coquille Jetpack Compose + noyau Rust + canevas dans un `SurfaceView`. |
| **Web / PWA** | **B-Web : coquille DOM en Rust (Dioxus web ou Leptos) + canevas wasm/wgpu** | Slint Web dessine tout dans un `<canvas>` : aucune accessibilité (0 nœud ARIA), IME émulé, 2,3 Mo gzip, et le seul moteur GPU disponible (FemtoVG-wgpu) est le plus lent. Le DOM donne lecteurs d'écran, IME, sélection, autoremplissage et liens « gratuitement » ; le canevas reste notre wasm (WebGPU, repli WebGL2 vérifié). Le reproche fait au prototype Dioxus concernait l'encre en SVG, pas la coquille DOM. |

Conséquences pour l'architecture (§3.1) : le chrome n'est plus « une seule UI » mais deux
(Slint pour ordinateurs et Android, SwiftUI pour Apple mobile) plus une coquille DOM. Pour
limiter le coût :

1. tout l'état et la logique d'écran vivent dans le noyau (`nb-app` : modèles de vue, commandes,
   préférences de boîte à outils, presets — exactement ce que le spike garde côté Rust dans
   `EditorState`) ; les coquilles ne font que de la présentation ;
2. le canevas, ses popovers « dans la page » (sélection lasso, poignées) et la boîte à outils
   flottante peuvent être dessinés par le canevas lui-même partout, pour garder la même ergonomie ;
3. une spécification d'écran unique (`docs/specs/ecrans/*.md`) alimente les trois coquilles.

## Risques

| Risque | Probabilité | Parade |
|---|---|---|
| API `unstable-wgpu-30` de Slint modifiée à chaque version majeure de wgpu | Haute | Épingler Slint (`=1.18.x`) et wgpu ; un seul module d'interopérabilité (`canvas`) |
| Régression de performance du moteur de rendu (cf. FemtoVG) | Moyenne | Banc `--bench` + `baseline` en CI ; Skia par défaut |
| TalkBack absent sur Android | Haute | Point de contrôle phase 1 ; contribution amont ; repli Compose |
| Double coût d'interface (Slint + SwiftUI + DOM) | Certaine | Noyau `nb-app` partagé, spécifications d'écran uniques, composants simples |
| Entrées stylet hors Slint : conflits de focus/gestes entre Slint et le canevas | Moyenne | Le canevas reçoit les événements bruts de la plateforme ; Slint ne reçoit que ce qui sort de la page |
| Taille du wasm (2,3 Mo gzip pour le seul chrome Slint) | Moyenne | Évité par B-Web ; le canevas seul est bien plus petit |
| Licence : obligation d'attribution oubliée | Faible | `AboutSlint` dans « À propos » (déjà dans le spike) + badge sur le site |

## Repli

- Si Skia-wgpu pose problème sur une plateforme de bureau : Skia OpenGL/Metal natif de Slint (même
  API, sans partage de `wgpu::Texture` : copier la page via une texture partagée ou rendre la page
  en sous-couche avec `set_rendering_notifier`).
- Si Slint déçoit sur ordinateur (accessibilité réelle sous Narrateur/Orca, IME CJK) : coquilles
  natives Windows (WinUI via `windows-rs`) et macOS (SwiftUI, déjà écrite pour iPad via Mac
  Catalyst/« Designed for iPad »), Linux en Slint.
- Le canevas Rust/wgpu ne dépend d'aucune de ces décisions.

## Actions

1. Valider sur un vrai iPad (dès que Xcode est installé) un squelette B : vue SwiftUI + `UIView`
   Metal hébergeant le canevas Rust, Pencil (fusionnés/prédits), latence mesurée (spike S2).
2. Tester l'accessibilité réelle sur macOS (VoiceOver), Windows (Narrateur) et Linux (Orca) avec
   l'autorisation d'accessibilité accordée (`spikes/s1-ui/README.md`, § Accessibilité).
3. Lancer l'APK sur un appareil Android (latence, IME, appui long → menu) et suivre le support
   TalkBack de Slint.
4. Signaler en amont (femtovg) la recréation des pipelines wgpu à chaque image.
5. Prototyper la coquille Web DOM (bibliothèque + boîte à outils) autour du canevas wasm.

## Décision finale du propriétaire (13 novembre 2026) : 100 % Rust

Le propriétaire du projet a choisi **100 % Rust sur toutes les plateformes**. SwiftUI et Jetpack Compose sont donc
exclus. Ce qui change :

| Plateforme | Interface | Comment on garde le natif |
|---|---|---|
| macOS, Windows, Linux | Slint + Skia (inchangé) | — |
| Web, PWA | Coquille DOM en Rust (inchangé) | — |
| **iPad, iPhone** | **UIKit piloté depuis Rust** via les crates `objc2` / `objc2-ui-kit` (aucune ligne de Swift ni d'Objective-C) ; canevas wgpu dans une `UIView` Metal écrite en Rust | Contrôles UIKit réels (navigation, popovers, menus, `UIPencilInteraction`, survol, Scribble, glisser-déposer) → VoiceOver, Stage Manager et sensation native sans SwiftUI |
| **Android** | Slint ; si TalkBack n'est pas pris en charge à la fin de la phase 1, vues Android natives pilotées depuis Rust via `jni` | Accessibilité native |

Conséquences : plus de code d'interopérabilité (FFI) à écrire et à tester, mais une seule langue. La coquille iOS
peut être écrite et vérifiée à la compilation (`cargo check --target aarch64-apple-ios`) dès maintenant ; l'édition
de liens, la signature et l'exécution attendent l'installation de Xcode.

## Retour d'expérience de la phase 1 (coquille ordinateur `apps/dowze-note-desktop`, cœur `nb-app`)

La phase 1 confirme l'option retenue pour l'ordinateur (Slint 1.18 + Skia sur wgpu, canevas
`nb-render` dans une texture partagée). Points appris, utiles aux autres coquilles :

* **Séparation cœur / coquille** : toute la logique d'écran (bibliothèque, éditeur, boîte à outils,
  exclusivités modale / popover / panneau, zoom relatif, récents bornés, annulation groupée) vit
  dans `engine/crates/nb-app`, testée sans fenêtre (27 tests). La coquille Slint ne fait que
  présenter des structures simples et relayer des rappels ; la future coquille UIKit (`objc2`)
  et la coquille DOM réutiliseront `nb-app` tel quel. Avec la décision « 100 % Rust », la surface
  `api::AppCore` sert d'API Rust directe (UniFFI devient inutile).
* **Texture wgpu partagée** : `slint::Image::try_from(wgpu::Texture)` + notificateur de rendu
  (`GraphicsAPI::WGPU30` donne le `Device` / `Queue` de Slint) fonctionne avec Skia et FemtoVG.
  Limite : avec Skia, `Window::take_snapshot` **n'inclut pas** les textures importées (page vide
  sur la capture) ; les captures scriptées utilisent donc FemtoVG (`DOWZE_NOTE_RENDERER`). Écran
  verrouillé : aucune image n'est produite, la coquille rend les panneaux elle-même avant une
  capture.
* **Stylet** : le `PointerEvent` de Slint ne transporte ni pression, ni inclinaison, ni type de
  pointeur. Sous macOS un moniteur local `NSEvent` (`objc2-app-kit`) installé avant winit les
  fournit ; sous Windows il faudra sous-classer la fenêtre pour `WM_POINTER` (non fait). Les
  positions restent celles de la `TouchArea` (mêmes coordonnées que la page).
* **Texte** : saisie dans un `TextInput` Slint (IME natif, accents vérifiés) superposé au bloc,
  diff → ops `nb-model` ; hors édition le champ devient transparent et le canevas dessine le texte
  riche mis en page par `nb-text` (contours de glyphes via `TextLayerProvider`). Pendant l'édition
  le champ montre donc du texte brut : un rendu riche du texte en cours d'édition demandera un
  champ dessiné par `nb-text` lui-même (caret, sélection, pré-édition IME via `winit`).
* **Pièges Slint** : un `for` dupliqué dans deux panneaux (vue partagée) doit filtrer son panneau,
  sinon l'élément invisible prend le focus clavier ; le focus d'un `TextInput` se perd si son
  modèle est recréé (mettre à jour le `VecModel` en place) ; les touches de menu chiffres et
  symboles s'écrivent en chaînes (`@keys(Control + "0")`) ; `Control` désigne ⌘ sous macOS et Ctrl
  ailleurs, donc les raccourcis propres à Windows (Ctrl+Y) ne se distinguent pas encore.
* **Fenêtres multiples** : chaque fenêtre est un `StoreClient` du même `StoreServer` (un seul
  écrivain SQLite) ; les diffusions (`OpsAppended`, bibliothèque changée) synchronisent les
  fenêtres par sondage toutes les 150 ms.
* **Dépendances** : `nb-text` (parley 0.13) et Slint (parley 0.11) tirent deux versions
  d'`icu_segmenter` ; `cargo update` dans l'espace de travail de la coquille a suffi à trouver un
  ensemble compatible. À surveiller à chaque montée de version de Slint.
* **Même cœur pour les trois coquilles** : `nb-app` compile pour `wasm32` (stockage mono-fil
  `store::local`, vignettes par relecture asynchrone, fonds PDF par tuiles non bloquantes pompées
  hors de l'image) ; la coquille Web n'a plus besoin de façades. Les traits de stockage restent
  synchrones (lecture en mémoire) ; la persistance lente passe par une file de changements
  qu'un worker peut écrire. L'API d'`AppCore` couvre aussi les besoins de la coquille UIKit
  (commandes de bibliothèque, roulis, corrections des propriétés estimées, marges de contenu,
  géométrie du texte en édition pour `UITextInput`).
* **Non vérifié ici** : affichage à l'écran par Skia (session verrouillée pendant la phase ; le
  banc du spike montrait 60 images/s), pression réelle (pas de tablette), composition IME
  asiatique, compilation Windows/Linux (déléguée au job CI `dowze-note-desktop`).

## Addendum Android (14 novembre 2026) : Slint + pont d'accessibilité en Rust (hybride)

**Décision** : Android reste en **Slint 1.18** (mêmes écrans `.slint` que l'ordinateur, dans une fenêtre
mobile), avec un **pont TalkBack écrit en Rust** : arbre d'éléments de Slint → AccessKit →
`accesskit_android`. Pas de vues Android natives. Coquille : `apps/dowze-note-android`.

### Faits établis

| Question | Constat | Source |
|---|---|---|
| Slint gère-t-il TalkBack ? | **Non.** `i-slint-backend-android-activity` 1.18.1 (dernière version publiée, 21 sept. 2026) n'a aucune dépendance ni code AccessKit ; la branche `master` non plus (`internal/backends/android-activity/Cargo.toml` : jni, ndk, android-activity seulement) ; aucun ticket ouvert sur le sujet | registre crates.io, code source, GitHub |
| Existe-t-il un adaptateur AccessKit Android ? | **Oui** : `accesskit_android` 0.9.1 (25 oct. 2026, MIT/Apache-2.0). `InjectingAdapter` pose un `AccessibilityDelegate` + `AccessibilityNodeProvider` sur une `View` existante ; la classe Java nécessaire (`dev.accesskit.android.Delegate`, 70 lignes écrites par le projet AccessKit) est fournie **précompilée** (`classes.dex`, fonction `embedded-dex`) et chargée en mémoire | code de la caisse |
| Peut-on lire l'arbre d'accessibilité de Slint sans le backend winit ? | **Oui** : l'API publique `ElementHandle` (`i-slint-backend-testing` 1.18.1) parcourt les éléments de n'importe quelle fenêtre (rôle, libellé, valeur, description, états coché / déplié / sélectionné / activé, bornes, géométrie absolue) et déclenche leurs actions accessibles (défaut, incrément, décrément, valeur) ; exige les informations de débogage du compilateur Slint (`with_debug_info(true)`) | code de la caisse |

### Mise en œuvre et vérification (émulateur API 35, tablette 1600×2560)

* `apps/dowze-note-android/crates/dowze-note-android/src/a11y.rs` : toutes les 300 ms, et seulement si
  l'empreinte change, parcours de l'arbre Slint → `dowze_note_android_core::a11y::build_tree` (arbre
  AccessKit plat dans l'ordre de lecture, testé sur l'hôte) → `InjectingAdapter::update_if_active`
  sur la *decor view* de `NativeActivity`. Les actions de TalkBack (activer, incrémenter, valeur)
  reviennent sur le fil de Slint (`invoke_from_event_loop`) ; les événements de survol de
  l'exploration tactile, qui arrivent dans la file d'entrée native et non dans la vue, sont
  réexpédiés à la vue (`dispatchGenericMotionEvent`).
* **Vérifié** : `uiautomator dump` (qui lit les mêmes `AccessibilityNodeInfo` que TalkBack) liste
  l'arbre de Dowze Note : 30 nœuds sur la bibliothèque (boutons « Réglages », « Nouveau »,
  « Trier par », champ « Rechercher des notes et des dossiers », éléments de liste des
  collections, etc.) avec classes Android (`Button`, `EditText`, `ListView`…) et bornes justes.
  Les textes statiques passent par la valeur AccessKit (convention d'AccessKit, corrigée après la
  première mesure). TalkBack (`com.google.android.marvin.talkback`) est présent dans l'image
  `google_apis` ; voir `apps/dowze-note-android/README.md` pour l'état de l'essai TalkBack lui-même.
* Arbre hiérarchique par géométrie (chaque élément sous le plus petit conteneur — liste, élément
  de liste, groupe, repère — qui contient son centre), doublons retirés (texte qui répète
  l'étiquette de son bouton, champ interne d'un champ de saisie), identités indépendantes de la
  position (le défilement ne change pas les nœuds). Vérifié avec TalkBack actif : toucher
  d'exploration puis double toucher active l'élément visé. Limite restante : pas d'annonces de
  régions vivantes. À
  remplacer par l'intégration AccessKit du backend Android de Slint quand elle existera (à
  proposer en amont : le pont est petit et suit l'adaptateur winit de Slint).

### Ce qu'Android impose et comment c'est tenu en 100 % Rust

Cinq classes Java sont exigées par la plate-forme : une activité qui reçoit
`onActivityResult` / `onRequestPermissionsResult` / `onNewIntent` (perdus par `NativeActivity`),
le **service au premier plan** de l'enregistrement (`foregroundServiceType="microphone"`), un
`ContentProvider` pour la feuille de partage (remplace AndroidX `FileProvider`) un `Runnable`
pour poster sur le fil UI et le rappel du retour prédictif. **Aucune n'est écrite en Java** : le crate `dexgen` (Rust, ≈ 600 lignes)
émet directement le bytecode DEX à partir de la table `dowze_note_android_core::jclasses` ; tous les
corps sont des méthodes `native` Rust enregistrées dans `JNI_OnLoad`, sauf trois corps triviaux
émis en bytecode (`super.<init>()`, `System.loadLibrary`, `return true`). Vérifié : `dexdump`
accepte le fichier, ART charge les classes et la bibliothèque depuis l'initialiseur statique de
l'activité. Seul code Java présent dans l'APK : le fichier de Slint (`SlintAndroidJavaHelper`,
compilé par son `build.rs`, d'où le JDK 17 à la construction) et le `Delegate` d'AccessKit — tous
deux tiers, sous licences compatibles.

### Entrées stylet

Le `PointerEvent` de Slint ne porte ni pression ni inclinaison, et sur Android 1.18 un
`TouchArea` ne reçoit pas les déplacements d'un toucher en `pointer-event`. Le backend Android de
Slint est donc vendu avec trois petits correctifs (`apps/dowze-note-android/vendor/`) : crochet sur
chaque `MotionEvent` brut (pression, `AXIS_TILT`, orientation, type d'outil, échantillons
historiques, survol, bouton du stylet), molette (`todo!()` en amont, plantage), choix des backends
wgpu. Les déplacements d'un geste commencé sur le canevas sont envoyés à l'éditeur par le crochet.

### Retour du système et clavier logiciel

* Retour prédictif (Android 13+) : `enableOnBackInvokedCallback` et une cinquième classe générée,
  `BackCallback implements OnBackInvokedCallback`, enregistrée seulement quand Dowze Note a une surface à
  fermer ou un écran à quitter ; avant Android 13, crochet sur la touche Retour (backend Slint
  corrigé). Ordre : feuille, popover, gestionnaire de pages, recherche, édition de texte, éditeur →
  bibliothèque ; la bibliothèque laisse le système fermer l'app.
* Saisie dans le canevas : le champ caché de l'éditeur partagé se vide à chaque caractère, ce que les
  claviers Android (Gboard) ne suivent pas. La fenêtre mobile a son propre champ caché, qui garde son
  texte ; Rust rejoue la différence (effacements puis insertion) — composition, correction et
  accents compris. À terme, la même logique pourrait servir à l'ordinateur et à l'iPad.

### Transcription, reconnaissance, et un piège des modèles Slint

* Transcription : whisper.cpp sur le processeur (CMake + NDK), modèles téléchargés au premier
  usage ; reconnaissance : PP-OCRv5 par rten (Rust pur), modèles téléchargés à l'exécution — ni
  ML Kit (Java propriétaire) ni API système (Android n'en a pas pour l'écriture). Vérifiés sur
  l'émulateur (phrase transcrite, écriture convertie en texte).
* Piège trouvé : remplacer un modèle Slint (`set_*(ModelRc::new(…))`) recrée les éléments répétés ;
  un appui en cours sur l'un d'eux est perdu. La coquille Android ne remplace plus un modèle que si
  son contenu change. **La coquille de bureau a le même motif** (`push_editor` dans
  `apps/dowze-note-desktop/src/window.rs`) : à la souris le clic est bref et passe, mais un écran tactile
  sous Windows ou Linux y serait exposé.

* Éditeur de graphe : la feuille mobile réutilise le global `Rg` de
  `apps/dowze-note-desktop/ui/recognize.slint` et les commandes de nb-app (`PreviewGraph`, `InsertGraph`,
  `UpdateGraph`, `GraphFromSelection`, `RotateGraph`) ; seule la mise en page change (carte à deux
  colonnes sur tablette, plein écran empilé sur téléphone).
* Plus aucun chemin sous `/data/local/tmp` dans la version : sans `getFilesDir()`, l'application
  affiche une erreur au lieu d'écrire dans un dossier partagé.

### Conséquences

* Android partage l'interface de l'ordinateur (bibliothèque, éditeur, boîte à outils, popovers,
  pages, étude, audio) ; seuls la bibliothèque compacte du téléphone, les feuilles d'actions et les
  réglages sont propres à Android (`apps/dowze-note-android/ui/mobile.slint`).
* Risque principal : dépendance à une API interne de test de Slint (`ElementHandle`) et à un
  backend corrigé ; parade : version de Slint épinglée (`=1.18.1`), correctifs à proposer en amont.
