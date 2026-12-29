# Bilan de la phase 1 — 13 novembre 2026

**Français** | [English](en/BILAN_PHASE1.md) | [简体中文](zh-CN/BILAN_PHASE1.md)

Référence : `docs/PLAN_PRODUCTION.md` §4, phase 1 (« le carnet »). Décision d'interface : 100 % Rust (ADR-001).

## Ce qui existe

| Composant | Dossier | État | Vérification |
|---|---|---|---|
| Modèle CRDT | `engine/crates/nb-model` | ✔ | 77 tests, convergence sur 1 M d'ops, wasm |
| Stockage local | `engine/crates/nb-store` | ✔ SQLite (natif), IndexedDB (web) | suite commune aux 3 backends, test de coupure brutale |
| Format `.ntb` + import `.note` | `engine/crates/nb-ntb` | ✔ | aller-retour des 34 types d'ops durables, réécriture octet pour octet |
| Encre | `engine/crates/nb-ink` | ✔ plumes, gomme exacte, formes, connecteurs, sélection, règle, mesure, ruban, laser, vue zoom, entrées iOS | 57 tests |
| Rendu GPU | `engine/crates/nb-render` | ✔ tuiles, couche en direct, LOD, tableau blanc, images, fonds PDF progressifs | 28 images de référence, test de régression des tuiles |
| Texte riche | `engine/crates/nb-text` | ✔ mise en page, édition, IME, code coloré, tableaux, maths (Typst) | 45 tests, 1 ms par frappe sur 53 pages |
| PDF | `engine/crates/nb-pdf` | ✔ pdfium + hayro, tuiles, formulaires, export vectoriel | 37 tests sur les deux moteurs |
| Cœur d'application | `engine/crates/nb-app` | ✔ modèles de vue et commandes communs aux 3 coquilles | 35 tests, wasm |
| **Mac / Windows / Linux** | `apps/dowze-note-desktop` | ✔ Mac ; Windows et Linux par la CI | 20 captures, `dist/DowzeNote.app` |
| **Web / PWA** | `apps/dowze-note-web` | ✔ | navigateur intégré + Chromium sans tête (hors ligne, mise à jour) |
| **iPad / iPhone** | `apps/dowze-note-ios` | ✔ écrit, compile pour les 3 cibles iOS | 28 tests hôte ; **jamais lancé (pas de Xcode)** |
| Android | — | APK Slint du spike seulement | non lancé (pas d'appareil) |

## Mesures

| Mesure | Résultat |
|---|---|
| Latence pointeur → image, Web (WebGPU) | p50 8,7 ms, p95 16,5 ms |
| Page de 10 000 traits, écriture | p50 1,5 ms, p95 2,4 ms par image |
| Web : démarrage | 0,18 s (0,15 s depuis le cache) |
| Web : taille | 6,7 Mo gzip (+ 3,1 Mo pour le module d'export PDF, chargé à la demande) |
| PDF de 1 000 pages | ouverture 4 ms, première tuile 6 ms, export 0,12 s |

## Écarts connus avec les spécifications d'écran

- Sélection : pas de poignées de rognage pour les images ; certaines commandes d'édition ne passent pas encore par `nb-app`.
- Texte : mise en forme visible seulement hors édition sur le bureau ; maths absentes du Web (module trop lourd).
- Entrée stylet Windows (`WM_POINTER`) non branchée ; pression réelle non testée (pas de tablette).
- Toutes les valeurs « sensation iPad » restent provisoires (banc d'observation bloqué).

## Bloqué sans vous

Xcode ; iPad + Apple Pencil + compte Notability ; appareil Android ; dépôt GitHub (pour la CI Windows/Linux).

## Phase 2 et 3 — démarrées en parallèle

Audio et relecture synchronisée, recherche et révision, présentation, modèles, autocollants, image → encre ;
serveur de synchronisation (`server/`) selon `docs/specs/api-serveur.md`.
