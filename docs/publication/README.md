# Publication de Dowze Note dans les boutiques

> **Statut : brouillons** (14 novembre 2026). Rien n'a été saisi dans une console ni soumis. Textes
> originaux écrits pour Dowze Note ; chaque texte destiné à une boutique est donné en **français** et en
> **anglais**. Les longueurs indiquées ont été mesurées par script (`len()` Python) : chaque texte
> mesuré est un bloc ```` ```text ```` précédé d'un commentaire `<!-- count:<id> max=<limite> -->`, ce
> qui permet de remesurer après modification (aucun texte ne dépasse sa limite au 14 novembre 2026).

## 1. Index

| Fichier | Contenu |
|---|---|
| [`app-store.md`](app-store.md) | App Store Connect (iPad, iPhone) : nom, sous-titre, texte promotionnel, mots-clés, description, catégories, classification par âge (tranches 13+/16+/18+), achats intégrés, notes d'examen, chiffrement, Se connecter avec Apple |
| [`play-store.md`](play-store.md) | Google Play Console : nom, descriptions, catégorie, tags, IARC, public cible (moins de 13 ans), annonces, accès à l'app, abonnements — **préparé avant la coquille Android** (le dépôt n'en a pas) |
| [`microsoft-store.md`](microsoft-store.md) | Partner Center : nom, descriptions, 20 fonctionnalités, 7 termes de recherche, catégorie, IARC, identité MSIX, notes de certification |
| [`flathub.md`](flathub.md) | Flathub : identifiant, metainfo AppStream FR+EN, OARS, permissions, étapes de soumission |
| [`captures.md`](captures.md) | Exigences de captures par boutique, correspondance avec les captures existantes, légendes FR/EN, manques |
| [`checklist-release.md`](checklist-release.md) | Bloquants connus, signature, versions, manifeste de confidentialité, comptes d'examen, essais d'achats, variables du serveur, retour arrière |

Données collectées, étiquettes de confidentialité et sécurité des données : rédigées en parallèle dans
`docs/conformite/` — [`politique-confidentialite.md`](../conformite/politique-confidentialite.md),
[`app-store-confidentialite.md`](../conformite/app-store-confidentialite.md),
[`google-play-securite-donnees.md`](../conformite/google-play-securite-donnees.md). Les fiches y
renvoient au lieu de répéter les réponses.

## 2. Identifiants relevés dans le dépôt

| Plateforme | Identifiant | Source |
|---|---|---|
| iPad / iPhone | `ch.dowzenote.DowzeNote` | `apps/dowze-note-ios/project.yml` |
| Mac (bureau, hors store) | `ch.dowzenote.desktop` | `apps/dowze-note-desktop/packaging/macos/package.sh` |
| Linux / Flathub | `ch.dowzenote.desktop` (proposition : `ch.dowzenote.DowzeNote`) | `packaging/linux/flatpak/ch.dowzenote.desktop.yml` |
| Windows MSIX | `DowzeNote.DowzeNote` par défaut (`DOWZE_NOTE_MSIX_IDENTITY`), éditeur `CN=…` de Partner Center | `packaging/windows/package.ps1` |
| Android | aucun ; prototype Dioxus `ch.dowzenote.app` | `apps/dowze-note/Dioxus.toml` |
| Produits App Store | `ch.dowzenote.{notes,study,study_max}.{monthly,yearly}` | `apps/dowze-note-ios/crates/dowze-note-ios-core/src/store_kit.rs`, `docs/BUILD.md` |
| Plans serveur | `free`, `notes`, `study`, `study_max`, `team`, `team_max`, `school`, `perpetual`, `unlimited` | `server/migrations/0002_plans.sql` |

## 3. Décisions à prendre

| Placeholder / sujet | Où | Remarque |
|---|---|---|
| **Prix** de chaque offre et pays | tous | valeurs de travail du catalogue serveur (`0002_plans.sql`, en EUR) : Notes 3 €/mois ou 24 €/an, Étude 5 €/40 €, Étude Max 12 €/96 €, licence perpétuelle 30 € — **non validées** (les tests iOS utilisent d'autres montants fictifs) |
| Essais gratuits, offres d'introduction, codes | App Store, Play, Stripe | — |
| Licence perpétuelle vendue en boutique ou non (`ch.dowzenote.perpetual`) | App Store, Play | absente de `PRODUCTS` côté iOS |
| **Catégorie finale** (Productivité ou Éducation en principale) | toutes | proposition : Productivité, Éducation en secondaire |
| Classification App Store : 13+ (recommandé) ou 16+ | `app-store.md` §7.3 | — |
| Nom si « Dowze Note » est pris | App Store, Play, Partner Center | replis comptés dans les fiches |
| `<URL_ASSISTANCE>`, `<EMAIL_ASSISTANCE>` | toutes | support |
| `<URL_MARKETING>` | toutes | site |
| `<URL_CONFIDENTIALITE>`, `<URL_CONDITIONS>` | toutes | publication des documents de `docs/conformite/` ; CLUF propre ou CLUF standard d'Apple |
| `<URL_SUPPRESSION_COMPTE>` | Play (obligatoire) | page web de demande de suppression |
| `<URL_SUIVI_BOGUES>`, `<URL_DEPOT_SOURCES>`, `<URL_CONTACT>`, `<URL_CAPTURES>` | Flathub | — |
| `<URL_FLUX_MISES_A_JOUR>` | Mac/Windows/Linux hors store | flux Velopack |
| `<URL_STAGING>`, `<URL_PROD>` | comptes d'examen, serveur | — |
| `<TEAM_ID>` Apple, SKU | App Store | `DOWZE_NOTE_TEAM_ID` hors dépôt |
| `<MSIX_IDENTITY_NAME>`, `<MSIX_PUBLISHER>`, `<NOM_EDITEUR_PARTNER_CENTER>` | Microsoft Store | après réservation du nom |
| Nom du paquet Android (`ch.dowzenote.app` proposé) | Play, `DOWZE_NOTE_GOOGLE_PLAY_PACKAGE` | définitif après publication |
| Identifiant Flathub (`ch.dowzenote.DowzeNote` proposé) et domaine `dowze-note.ch` | Flathub | définitif après publication |
| Raison sociale (copyright, éditeur, `developer` AppStream) | toutes | — |
| Contacts d'examen (`<NOM_CONTACT_REVIEW>`, `<TELEPHONE_REVIEW>`, `<EMAIL_REVIEW>`), `<EMAIL_MODERATION>`, `<DELAI_MODERATION>` | App Store | — |
| `<REVIEWER_EMAIL*>` / `<REVIEWER_PASSWORD>` | toutes | gestionnaire de mots de passe de l'équipe, jamais dans le dépôt |
| Chemins réels dans l'app (`<CHEMIN_SUPPRESSION_COMPTE>`, `<CHEMIN_EXPORT>`) | notes d'examen | écrans à créer (voir bloquants) |
| Exemption de chiffrement avec `rustls` embarqué (et déclaration française éventuelle) | App Store | validation juridique |
| Langues des fiches au lancement | toutes | proposition : fr et en seulement ; 21 langues d'interface encore en brouillon machine |
| Facturation alternative Google Play | Play | — |
| Paiement tiers autorisé dans le Microsoft Store (à reconfirmer dans les règles en vigueur) | Microsoft Store | — |

## 4. Affirmations des fiches à vérifier dans le build soumis

Les fiches décrivent le produit visé. Avant chaque soumission, retirer toute ligne non vraie pour la
plateforme concernée :

| Affirmation | État constaté en lecture |
|---|---|
| Connexion par lien, mot de passe, Apple, Google, Microsoft, SSO | serveur prêt ; **écrans absents** des apps iOS et bureau ; web : lien e-mail seulement |
| Export des données et suppression du compte depuis l'app | serveur prêt (`/v1/me/export`, `DELETE /v1/me`) ; écrans absents |
| Galerie communautaire | serveur seulement (`/v1/gallery*`) |
| Transcription | iOS : whisper.cpp local (compile, jamais exécuté) ; bureau : capture « indisponible dans cette version » |
| Pression du stylet | iOS : Pencil (compile) ; Windows : `WM_POINTER` (compile) ; Linux : souris seulement |
| Calendrier Google / Microsoft / ICS | iOS et serveur ; à vérifier sur bureau |
| Synchronisation multiplateforme | désactivée par défaut dans les clients, activée par la connexion (web) |
| « Aucun SDK d'analyse tiers, télémétrie anonyme » | aucun SDK trouvé ; à confirmer à chaque ajout de dépendance |
| IA désactivée par défaut avant 16 ans | règle serveur (`server/src/compliance.rs`) et réglage du compte |

## 5. Hors champ / non vérifié

- Aucune console n'a été consultée et aucun serveur externe contacté : les limites de champs et les
  exigences de captures viennent de la documentation connue des boutiques et sont à revérifier dans
  chaque console le jour de la saisie.
- Mac App Store : non préparé (app de bureau Slint distribuée par Developer ID avec paiement Stripe).
- Coquille Android : inexistante ; fiche Play préparée à l'avance.
