# Bilan des phases 4 à 7 — 14 novembre 2026

**Français** | [English](en/BILAN_PHASES_4_7.md) | [简体中文](zh-CN/BILAN_PHASES_4_7.md)

Référence : `docs/PLAN_PRODUCTION.md` §4. Phases 0 à 3 : voir `BILAN_PHASE0.md`, `BILAN_PHASE1.md`, `BILAN_PHASE2_3.md`.
Règle du propriétaire : **100 % Rust** sur toutes les plateformes (ADR-001).

## Livrables à tester

| Plateforme | Fichier | État |
|---|---|---|
| macOS | `dist/DowzeNote.app` | Construit, se lance ; testé sur ce Mac |
| Android | `dist/DowzeNote-Android.apk` (90 Mo), `dist/DowzeNote-Android.aab` | Testé dans l'émulateur (Android 15) ; AAB validé par bundletool |
| Web / PWA | `apps/dowze-note-web` (`build.sh`) | Testé dans Chromium sans tête et le navigateur intégré |
| iPad / iPhone | `apps/dowze-note-ios` | Compile pour les 3 cibles, 55 tests ; **jamais lancé (pas de Xcode)** |
| Windows / Linux | `apps/dowze-note-desktop` | Vérifié à la compilation seulement (pas de machine) |
| Serveur | `server/` | 12 tests unitaires + 42 tests d'intégration, test de bout en bout à deux applications |

## Phase 4 — Intelligence

| Fonction | Où | État |
|---|---|---|
| Transcription après coup et en direct | `nb-transcribe` (whisper.cpp) | Taux d'erreur ≈ 10 % FR / 6 % EN (modèle base, voix de synthèse) ; latence d'entrée 13 ms via la prise PCM |
| Reconnaissance d'écriture | `nb-recognize` | Apple Vision (Mac, iPad), Windows Ink (non lancé), PP-OCRv5 libre ailleurs ; liens mots ↔ traits pour la recherche |
| OCR des PDF et images | `nb-recognize` | Vision ; PP-OCRv5 : 0 % d'erreur sur FR/DE/PL/TR/RU imprimés ; pages tournées redressées |
| Maths → LaTeX | Pix2Text MFR | 6 formules sur 10 exactes (test synthétique) |
| Graphes | `nb-plot` + bloc graphe dans `nb-model` | Racines, extrema, intersections, π ; export PDF vectoriel |
| Learn et Chat | `server/src/ai`, `nb-app` learn | Résumés, quiz, fiches, « Finish my notes », Chat avec approbation des outils, signalement des réponses ; **jamais appelé avec une vraie clé** |
| Connecteur MCP | `server/src/mcp.rs` | OAuth + PKCE, consentement explicite |
| Import YouTube, conversion Office | serveur | Sous-titres officiels ; LibreOffice absent ici (testé avec des substituts) |

## Phase 5 — Réunions et calendrier

- **Calendrier** (`nb-calendar` + serveur) : Google, Microsoft, ICS ; récurrences dans le fuseau de l'événement ; carte de rappel ; un dossier par cours, une note par séance ; import de syllabus par l'IA.
- **Son de l'ordinateur** (`nb-audio`) : prise de processus Core Audio / ScreenCaptureKit (Mac), WASAPI (Windows), PipeWire (Linux) ; mixage avec le micro et correction de dérive. **Non vérifié** : la permission macOS n'est pas accordée sur ce Mac.
- **Services système** (`dowze-note-sys`) : barre des menus, ouverture de session, rester éveillé, notifications, mises à jour Velopack (testées de bout en bout sur un flux local), instance unique, liens `dowze-note://`.
- **Installeurs** : DMG Mac produit ; scripts Windows (Setup + MSIX), Linux (AppImage, .deb, Flatpak) écrits, non lancés.

## Phase 6 — Abonnements, éducation, administration

- **Service de droits unique** côté serveur : Stripe, App Store (StoreKit), Google Play ; un achat débloque toutes les plateformes ; essais, prorata, grâce, remboursements.
- **Organisations** : licences par sièges, console d'administration, SSO OIDC (pas de SAML), configuration gérée (ADMX, .mobileconfig, Android).
- **Noms d'offres** localisés depuis l'identifiant ; suggestion de l'offre minimale à chaque limite.
- **Non vérifié** : aucun vrai compte Stripe, Apple ou Google.

## Phase 7 — Finition

- **Langues** : 23 langues, tous les textes des 4 applications passent par `nb-i18n` (Fluent). FR et EN relus ; **les 21 autres sont des brouillons automatiques**.
- **Accessibilité Web** : axe-core 771 problèmes → 0 sur 30 écrans ; clavier complet ; contraste AA ; texte à 200 %. Android : pont TalkBack en Rust. Pas de test avec un vrai lecteur d'écran.
- **Conformité** : export et suppression des données, garde d'âge, comptes gérés par l'école, politique de confidentialité FR/EN, réponses App Store / Play, modèle de DPA (`docs/conformite/`). **Aucune relecture juridique.**
- **Boutiques** : fiches FR/EN et listes de contrôle (`docs/publication/`) ; Sign in with Apple, suppression de compte, consentement IA, manifeste de confidentialité iOS.

## Synchronisation (complétée pendant ces phases)

Bibliothèque (dossiers, renommages, corbeille, restauration de dossier), pièces jointes (images, PDF, audio, reprise après coupure), duplication côté serveur, notifications temps réel, erreurs effacées à la reprise, identifiants provisoires sans collision. Bug d'annulation majeur corrigé dans `nb-model` (256 séquences aléatoires).

## Ce qui bloque sans vous

1. **Xcode** (lancer iPad / iPhone) et un **iPad + Apple Pencil**.
2. Un **téléphone Android** réel (latence, stylet, micro, sous-titres en direct).
3. Des machines **Windows** et **Linux**.
4. **Clé d'un fournisseur d'IA** (ou mode « votre propre clé », à décider).
5. Comptes **Apple Developer**, **Google Play Console**, **Stripe**.
6. Un **nom de domaine** (serveur, e-mails, Flathub) et un **hébergement des modèles** de reconnaissance (`DOWZE_NOTE_MODELS_BASE`).
7. **Relecteurs natifs** pour 21 langues ; **juriste** pour la confidentialité et le choix du fournisseur d'IA.

## Décisions ouvertes

- Mode « votre propre clé API » pour l'IA (DeepSeek, OpenAI, Anthropic, Mistral, IA locale) — non commencé.
- Modèle du projet : open source seul, ou avec un service payant (change qui est responsable des données).
- Google Play Billing : inclure la bibliothèque de Google (licence non libre) ou se limiter à Stripe.
