# Architecture de Dowze Note

**Français** | [English](en/ARCHITECTURE.md) | [简体中文](zh-CN/ARCHITECTURE.md)

Dowze Note suit une règle simple : **toute la logique est dans un moteur Rust commun, chaque application ne fait
que l'affichage et l'accès au système.** Aucune ligne de Swift, Kotlin ou Java n'est écrite à la main.

```
                ┌──────────────────────────────────────────────────────────┐
                │                    engine/ (Rust)                        │
                │                                                          │
   saisie ──▶   │  nb-ink ──▶ nb-model (CRDT) ──▶ nb-render (wgpu) ──▶     │ ──▶ pixels
   stylet       │     │            │   ▲               ▲                   │
   clavier      │  nb-text      nb-store│            nb-pdf                │
   micro        │  nb-audio ─▶ nb-transcribe   nb-recognize ─▶ nb-search   │
                │              nb-sync ◀──▶ nb-proto ◀──────────────────┐  │
                │                                                       │  │
                │         nb-app : commandes, modèles de vue, file HTTP │  │
                └──────────────▲────────────────────────────────────────┼──┘
                               │ AppCore::dispatch(Command) → Reply      │ WebSocket + REST
      ┌──────────────┬─────────┴────┬──────────────┬───────────────┐     │
      │ dowze-note-desktop│ dowze-note-web    │ dowze-note-ios    │ dowze-note-android │     ▼
      │ Slint + Skia │ Dioxus (DOM) │ UIKit (objc2)│ Slint + JNI   │   server/
      └──────────────┴──────────────┴──────────────┴───────────────┘   axum + PostgreSQL
```

## Le moteur (`engine/crates`)

| Crate | Rôle |
|---|---|
| `nb-model` | Journal d'opérations CRDT : identifiants Lamport (site u16, compteur u32, rang `seq`), texte RGA, registres « dernier écrit gagne », annulation par opérations inverses, instantanés, état à un instant donné et à un moment de l'audio. |
| `nb-ink` | Plumes, lissage, gomme exacte (i_overlay), formes et connecteurs, sélection, règle, mesure, laser ; conversion des touchers bruts (`touch`) et rejet de la paume. |
| `nb-render` | Rendu GPU wgpu + tessellation lyon, MSAA ×4, tuiles de 512 px, couche « en direct » séparée, niveaux de détail, fonds PDF progressifs, blocs image et graphe. |
| `nb-text` | Mise en page parley/fontique, éditeur, IME, blocs de code (syntect), tableaux, maths (Typst) ; polices intégrées ou chargées à l'exécution (Web). |
| `nb-pdf` | Rendu pdfium ou hayro derrière un trait commun, tuiles en cache, formulaires, export vectoriel (krilla), conversion Office optionnelle. |
| `nb-store` | Stockage local : SQLite en mode WAL (natif), IndexedDB (Web), un seul écrivain. |
| `nb-ntb` | Format `.ntb` (FlatBuffers écrit à la main), import `.note`, export Markdown / RTF / texte, archive de bibliothèque. |
| `nb-audio` | Enregistrement Opus résistant aux plantages, lecture, vitesse (WSOLA), relecture synchronisée, capture du son système, mixage, prise PCM pour la transcription. |
| `nb-transcribe` | Transcription whisper.cpp après coup et en direct, téléchargement vérifié des modèles. |
| `nb-recognize` | Reconnaissance d'écriture (Vision, Windows Ink, PP-OCRv5), OCR, maths → LaTeX. |
| `nb-plot` | Analyse d'expressions et traceur : racines, extrema, intersections, asymptotes. |
| `nb-search` | Index plein texte (tantivy en natif, index maison en wasm), repli des accents. |
| `nb-sync` / `nb-proto` | Client de synchronisation et types de protocole partagés avec le serveur. |
| `nb-calendar` | Événements, récurrences (RRULE) dans le fuseau de l'événement, ICS, cartes de rappel. |
| `nb-i18n` | Traductions Fluent (23 langues), formats de dates et de nombres, catalogues chargés à l'exécution sur le Web. |
| `nb-app` | **Cœur de l'application** : `AppCore::dispatch(Command) -> Reply`, modèles de vue sérialisables, file de requêtes HTTP commune (`TakeNetRequests` / `NetResponse`), fonctions optionnelles (audio, learn, transcribe, recognize, plot, calendar, billing…). |

## Les applications

| Dossier | Plateformes | Interface | Particularités |
|---|---|---|---|
| `apps/dowze-note-desktop` | macOS, Windows, Linux | Slint (rendu Skia) + canevas wgpu | `crates/dowze-note-sys` : barre des menus, ouverture de session, notifications, mises à jour Velopack, instance unique ; scripts d'empaquetage dans `packaging/`. |
| `apps/dowze-note-web` | Web, PWA | Dioxus web (DOM) + WebGPU/WebGL2 | Modules chargés à la demande (export, services, reconnaissance), Web Workers pour le PDF et l'audio, service worker hors ligne. |
| `apps/dowze-note-ios` | iPadOS, iOS | UIKit piloté par objc2 | Une scène par note sur iPad, Apple Pencil (double tape, pression, survol), StoreKit, Sign in with Apple. |
| `apps/dowze-note-android` | Android | Slint + pont AccessKit pour TalkBack | Classes Java exigées par Android générées en bytecode par Rust (`crates/dexgen`), construction sans Gradle (`cargo xtask`). |

## Le serveur (`server/`)

axum + sqlx + PostgreSQL. Un acteur par note pour la synchronisation, stockage objet derrière un trait,
comptes (lien e-mail, Apple, Google, Microsoft), partage, historique, commentaires, IA (Learn, Chat, MCP),
calendriers, droits et abonnements (Stripe, App Store, Google Play), organisations et SSO, conformité RGPD.
Il est **facultatif** : sans lui, chaque appareil fonctionne seul.

## Données et synchronisation

1. Chaque modification devient une **opération** dans le journal CRDT de la note (`nb-model`).
2. L'opération est écrite localement (`nb-store`) avant d'être affichée : rien n'est perdu en cas de plantage.
3. `nb-sync` envoie les opérations au serveur dans l'ordre de leur rang `seq` ; le serveur les diffuse aux
   autres appareils. Les journaux convergent quel que soit l'ordre d'arrivée.
4. Les pièces jointes (images, PDF, audio) sont identifiées par leur empreinte et envoyées par morceaux,
   avec reprise après coupure.

## Dossiers historiques

- `apps/dowze-note`, `crates/dowze-note-core`, `crates/dowze-note-import` : premier prototype (Dioxus), remplacé par
  l'architecture ci-dessus. Conservé pour mémoire.
- `spikes/` : expériences de la phase 0 (interface, canevas) qui ont servi à choisir les technologies.
