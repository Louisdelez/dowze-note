# Bilan de la phase 0 — 13 novembre 2026

**Français** | [English](en/BILAN_PHASE0.md) | [简体中文](zh-CN/BILAN_PHASE0.md)

Référence : `docs/PLAN_PRODUCTION.md` §4, phase 0.

## Livrables

| Tâche du plan | Livrable | État |
|---|---|---|
| Inventaire des fonctions | `docs/INVENTAIRE_FONCTIONS.md` — 433 fonctions, 42 écrans, 40 contradictions | ✔ |
| REA R1 (Windows) | `docs/specs/rea-windows.md` — shell identique au Mac sauf `out/native/`, installeur NSIS par utilisateur | ✔ |
| REA R2 (textes par écran) | `docs/specs/chaines-par-ecran.md` — 4 608 clés en 36 écrans, 2 018 utilisées | ✔ |
| REA R3 (états de l'interface) | `docs/specs/etats-ui.md` — 53 slices Redux | ✔ |
| REA R4 (format `.ntb`) | `docs/specs/format-ntb.md` + `format-ntb.fbs` — 22 gabarits et une note iPad décodés sans champ inconnu | ✔ |
| REA R5 (constantes de rendu) | `docs/specs/constantes-rendu.md` | ✔ (valeurs iPad à mesurer) |
| REA R6 (services) | `docs/specs/rea-services.md` + **notre API** `docs/specs/api-serveur.md` | ✔ |
| REA R7 (pipeline, persistance) | `docs/specs/pipeline-traits.md`, `docs/specs/persistance.md` | ✔ |
| REA R8 (offres) | `docs/specs/offres-quotas.md` | ✔ |
| Spécification écran par écran | `docs/specs/ecrans/` — 54 écrans (18 P0, 19 P1, 17 P2) et carte de navigation | ✔ |
| Spike S1 (interface) | `spikes/s1-ui/`, `docs/adr/ADR-001-interface.md` | ✔ Mac, Web ; APK Android construit, non lancé ; iOS impossible ici |
| Spike S2 (encre) | `engine/crates/nb-ink`, `nb-render`, `spikes/s2-canvas`, `docs/adr/ADR-003-moteur-encre.md` | ✔ Mac (hors écran), Web ; iOS vérifié à la compilation seulement |
| Spike S3 (modèle CRDT) | `engine/crates/nb-model`, `docs/adr/ADR-002-modele-donnees.md` | ✔ 77 tests, wasm |
| Banc d'observation | — | ✘ **bloqué** : iPad + Pencil + compte Notability nécessaires |

## Mesures clés

| Mesure | Résultat | Objectif |
|---|---|---|
| Latence pointeur → image, Web (WebGPU / WebGL2) | p50 9,3 / 9,2 ms ; p95 17 / 16,7 ms (hors composition du navigateur) | ≤ 20 ms |
| Latence pointeur → image prête, natif hors écran | p50 9,7 ms, p95 13,9 ms | ≤ 20 ms |
| Page de 10 000 traits, écriture à 120 Hz | p95 8,4 ms par image | < 8,3 ms (presque) |
| Surcoût de l'interface Slint autour du canevas | ≈ +0,3 ms CPU, aucune latence ajoutée | négligeable |
| Modèle : application d'ops | ≈ 920 000 ops/s ; 80 o/op ; rechargement de 1 M d'ops ≈ 0,6 s | — |
| Convergence CRDT | 1 000 662 ops sur 992 scénarios, aucune divergence | 0 divergence |

Les mesures ont été prises sur une machine très chargée (six agents en parallèle) : ce sont des ordres de grandeur.

## Décisions (ADR)

1. **Modèle de données (ADR-002)** : journal d'ops CRDT écrit par nous, aligné champ par champ sur `.ntb`
   (site u16, compteur u32, rang `seq` dense par site) ; sérialisation interne postcard ; codec `.ntb` séparé.
2. **Moteur d'encre (ADR-003)** : tessellation lyon + wgpu (ni vello ni Skia), MSAA ×4, tuiles de 512 px,
   couche en direct séparée, union des morceaux d'un trait par test de profondeur, constantes dans une seule table.
3. **Interface (ADR-001)**, par plateforme :

| Plateforme | Interface | Canevas et noyau |
|---|---|---|
| macOS, Windows, Linux | Slint (rendu Skia) — 100 % Rust | Rust / wgpu |
| Web, PWA | Coquille DOM en Rust (Dioxus web ou Leptos) | Rust / wasm / wgpu |
| Android | Slint si TalkBack est pris en charge à la fin de la phase 1, sinon Jetpack Compose | Rust / wgpu |
| iPad, iPhone | **UIKit piloté depuis Rust (objc2)** — choix du propriétaire : 100 % Rust | Rust / wgpu dans une vue Metal |

   La logique des écrans vit dans le crate Rust `nb-app` ; les coquilles ne font que l'affichage.
   **Choix validé le 13 novembre 2026 : 100 % Rust partout** (ADR-001, dernière section).

## Corrections apportées aux spécifications

- Identifiants d'op : site u16 + compteur u32 + rang `seq` ; rejet définitif = op neutre diffusée (`api-serveur.md` §5).
- Exemple d'octets f16 corrigé dans `format-ntb.md` §5.6 ; limite de 4 images par message de Chat.

## Ce qui bloque la suite sans vous

1. **Xcode** (App Store) : sans lui, rien ne tourne sur iPad/iPhone.
2. **iPad + Apple Pencil + compte Notability payant** : courbes de pression, stabilisation, seuils des formes,
   espacements de papier, 24 types d'ops sans exemple réel, mises en page iPhone et Android.
3. **Appareil Android** (ou émulateur à installer) pour lancer l'APK.
4. **Autorisation d'accessibilité** pour le Terminal (tests VoiceOver).

## Phase 1 — démarrée

Nouveaux crates dans `engine/` : `nb-store` (SQLite), `nb-ntb` (lecture/écriture `.ntb`), `nb-text` (texte riche),
`nb-pdf` (import, rendu, export PDF), `nb-app` (logique des écrans).
