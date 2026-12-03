# Dowze Note

**Prise de notes manuscrites, audio et PDF — 100 % Rust, sur toutes les plateformes.**

Dowze Note est une application de prise de notes pour le stylet, le clavier et le micro : écrire et dessiner à
main levée, taper du texte riche, annoter des PDF, enregistrer un cours et le réécouter synchronisé avec
les notes, rechercher dans l'écriture et la transcription, réviser avec des fiches. Un seul moteur écrit en
Rust alimente des applications natives pour **macOS, Windows, Linux, Android, iPad/iPhone, le Web et la PWA**,
ainsi qu'un serveur de synchronisation optionnel.

> *English summary — Dowze Note is a handwriting, audio and PDF note-taking app written entirely in Rust
> (no Swift, Kotlin or Java of our own). One engine powers native apps for macOS, Windows, Linux,
> Android, iPadOS/iOS, the Web and a PWA, plus an optional self-hostable sync server. MIT licensed.*

## État du projet

Le code des phases 0 à 7 est écrit et testé automatiquement. Le bilan détaillé est dans
[`docs/BILAN_PHASES_4_7.md`](docs/BILAN_PHASES_4_7.md).

| Plateforme | Dossier | État |
|---|---|---|
| macOS | [`apps/dowze-note-desktop`](apps/dowze-note-desktop) | ✅ fonctionne (testée sur Mac Intel) |
| Windows, Linux | [`apps/dowze-note-desktop`](apps/dowze-note-desktop) | 🟡 compile ; jamais lancée sur ces systèmes |
| Android | [`apps/dowze-note-android`](apps/dowze-note-android) | ✅ fonctionne dans l'émulateur ; pas encore testée sur un appareil réel |
| Web, PWA | [`apps/dowze-note-web`](apps/dowze-note-web) | ✅ fonctionne (WebGPU, repli WebGL2, hors ligne) |
| iPad, iPhone | [`apps/dowze-note-ios`](apps/dowze-note-ios) | 🟡 compile pour les 3 cibles iOS ; jamais lancée (Xcode requis) |
| Serveur de synchronisation | [`server`](server) | ✅ testé de bout en bout avec deux applications |

Ce qui n'a pas encore été vérifié en conditions réelles : vrais stylets et appareils, fournisseurs d'IA,
Stripe, App Store, Google Play, calendriers Google et Microsoft. Les tests utilisent des services simulés.

## Fonctions

- **Encre** : stylo, crayon, surligneur, gomme exacte, formes et connecteurs, lasso, règle, laser, vue zoom ;
  rendu GPU (wgpu) en tuiles, latence pointeur → image ≈ 16 ms (p95) sur le Web.
- **Texte riche** : titres, listes, liens, tableaux, blocs de code colorés, formules mathématiques (Typst).
- **PDF** : import, annotation, formulaires, export vectoriel ; PDF de 1 000 pages ouvert en quelques ms.
- **Audio** : enregistrement Opus résistant aux plantages, relecture synchronisée (l'encre réapparaît au
  rythme de l'enregistrement), vitesse variable, capture du son de l'ordinateur pour les réunions.
- **Transcription** sur l'appareil (whisper.cpp), après coup ou en direct, environ 100 langues.
- **Reconnaissance** : écriture manuscrite (Apple Vision, Windows Ink, PP-OCRv5), OCR des PDF et images,
  maths manuscrites → LaTeX, traceur de graphes (racines, intersections, graduations en π).
- **Recherche** dans le texte, l'écriture, les PDF et les transcriptions.
- **Révision** : paquets de fiches, répétition espacée, import TXT / CSV / Anki `.apkg`.
- **Learn et Chat** (IA, optionnel) : résumés, quiz, fiches générées, compléter ses notes à partir d'une
  transcription, questions sur une note ou toute la bibliothèque, avec approbation avant chaque action.
- **Calendrier** : Google, Microsoft, ICS ; cours et examens ; carte de rappel avant une réunion.
- **Synchronisation** temps réel sans conflit (CRDT), partage, historique, commentaires, hors ligne d'abord.
- **Formats** : `.ntb` (lecture/écriture), import des anciens fichiers `.note`, export PDF, Markdown, RTF,
  texte, images.
- **23 langues**, accessibilité (lecteurs d'écran, clavier complet, contraste AA, texte jusqu'à 200 %).

## Architecture en bref

```
engine/            moteur commun (Rust) : modèle CRDT, encre, rendu, texte, PDF, audio,
                   recherche, transcription, reconnaissance, synchro, logique des écrans (nb-app)
apps/dowze-note-desktop macOS · Windows · Linux     — interface Slint (rendu Skia) + canevas wgpu
apps/dowze-note-web     Web · PWA                   — interface DOM en Rust (Dioxus), WebAssembly
apps/dowze-note-ios     iPad · iPhone               — UIKit piloté depuis Rust (objc2)
apps/dowze-note-android Android                     — Slint + pont TalkBack en Rust, classes Java générées par Rust
server/            serveur de synchronisation  — axum + PostgreSQL, auto-hébergeable
```

Toute la logique des écrans vit dans `engine/crates/nb-app` ; chaque application ne fait que l'affichage et
l'accès au système. Détails : [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) et les décisions d'architecture
dans [`docs/adr/`](docs/adr).

## Construire

Prérequis : Rust stable 1.85 ou plus récent. Les instructions complètes par plateforme sont dans
[`docs/BUILD.md`](docs/BUILD.md).

```bash
# Application de bureau (macOS, Windows, Linux)
cd apps/dowze-note-desktop && cargo run --release

# Web / PWA
cd apps/dowze-note-web && ./build.sh && (cd dist && python3 -m http.server 8093)

# Android (APK et AAB, sans Gradle)
cd apps/dowze-note-android && cargo xtask --help

# Tests du moteur
cd engine && cargo test --workspace

# Serveur (PostgreSQL requis, voir server/README.md)
cd server && cargo run
```

Les modèles d'IA locaux (transcription, reconnaissance) ne sont pas dans le dépôt : ils sont téléchargés à
la première utilisation, avec vérification de leur empreinte SHA-256.

## Intelligence artificielle et données

L'IA est **facultative** : sans elle, toutes les fonctions de prise de notes, de transcription, de
reconnaissance et de recherche marchent sur l'appareil. Les fonctions Learn et Chat passent par un
fournisseur d'IA configuré côté serveur. Voir [`docs/conformite/`](docs/conformite) pour la politique de
confidentialité, le traitement des données et la liste des sous-traitants.

## Documentation

| Document | Contenu |
|---|---|
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Vue d'ensemble du code, des crates et des flux de données |
| [`docs/BUILD.md`](docs/BUILD.md) | Construire et empaqueter chaque plateforme |
| [`docs/adr/`](docs/adr) | Décisions d'architecture (interface, modèle, encre, stockage, texte, PDF, audio, recherche, synchro, serveur) |
| [`docs/BILAN_PHASES_4_7.md`](docs/BILAN_PHASES_4_7.md) | Ce qui est fait, mesuré et non vérifié |
| [`docs/conformite/`](docs/conformite) | RGPD, confidentialité, DPA pour les établissements |
| [`docs/publication/`](docs/publication) | Fiches et listes de contrôle pour les boutiques d'applications |
| [`docs/mdm/`](docs/mdm) | Configuration gérée (Windows ADMX, Apple, Android) |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Contribuer au projet |

## Licence

Le code de Dowze Note est publié sous **licence MIT** — voir [`LICENSE`](LICENSE).

Le code tiers inclus garde sa propre licence :

- `apps/dowze-note-android/vendor/i-slint-backend-android-activity` — Slint, utilisé sous la licence
  *Slint Royalty-free 2.0* (l'interface de bureau et Android est **faite avec [Slint](https://slint.dev)**) ;
- `apps/dowze-note-android/vendor/whisper-rs-sys` — whisper.cpp et whisper-rs (MIT / Unlicense) ;
- `apps/dowze-note-web/patches/two-face` — MIT OR Apache-2.0 ;
- polices dans `engine/crates/nb-text/fonts` — SIL Open Font License (Inter, JetBrains Mono, Noto, Libertinus).

## Avertissement

Dowze Note est un projet indépendant, développé en « salle blanche ». Il ne contient ni code, ni image, ni texte,
ni modèle de page de Ginger Labs. *Notability* est une marque de Ginger Labs, Inc. ; Dowze Note n'est ni affilié
à Ginger Labs, ni approuvé par elle. La lecture des fichiers `.note` sert uniquement l'interopérabilité,
pour que chacun puisse récupérer ses propres notes.
