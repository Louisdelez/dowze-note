# Liste de contrôle de publication, par boutique

> **Brouillon.** À dérouler à chaque version. Aucun secret ici : clés, certificats, mots de passe et
> jetons vivent dans le gestionnaire de mots de passe de l'équipe (coffre `<COFFRE_PUBLICATION>`) ou
> dans le gestionnaire de secrets de l'hébergement (`<GESTIONNAIRE_SECRETS>`). Les commandes citent des
> placeholders `<…>` à remplacer au moment de l'exécution, jamais à écrire dans le dépôt.

## 0. Bloquants connus (constatés en lecture du dépôt, 14 novembre 2026)

| # | Bloquant | Concerne | Où |
|---|---|---|---|
| B1 | Aucun écran de **connexion / création de compte** dans les apps iOS et bureau (seulement adresse de serveur + jeton dans Réglages › Synchronisation) ; le web a la connexion par lien e-mail | toutes | `apps/dowze-note-ios`, `apps/dowze-note-desktop`, `apps/dowze-note-web/src/account.rs` |
| B2 | **Se connecter avec Apple** absent du client iOS ; droit `com.apple.developer.applesignin` absent | App Store (4.8) | `apps/dowze-note-ios/resources/DowzeNote.entitlements` |
| B3 | **Suppression du compte** non exposée dans les apps (serveur prêt : `DELETE /v1/me`) | App Store (5.1.1(v)), Google Play | coquilles |
| B4 | Pas de révocation des jetons Apple à la suppression d'un compte « Se connecter avec Apple » | App Store | `server/src` (aucun appel `auth/revoke`) |
| B5 | Pas d'écran d'information / d'accord avant l'envoi de données à l'IA (Anthropic) | App Store (5.1.2(i)) | `engine/crates/nb-app` |
| B6 | Pas de signalement des réponses de l'IA dans l'app | Google Play (contenu généré par IA) | coquilles |
| B7 | `PrivacyInfo.xcprivacy` absent | App Store | `apps/dowze-note-ios/resources/` |
| B8 | App iOS jamais liée, signée ni lancée (pas de Xcode) ; MSIX et Flatpak jamais construits | App Store, Microsoft Store, Flathub | READMEs iOS et `packaging/` |
| B9 | Pas de coquille Android | Google Play | `apps/` |
| B10 | Interface de la galerie absente des clients (serveur seul) ; pas de blocage d'utilisateur par l'utilisateur | toutes (fiches, classification) | `server/src/misc.rs`, spec 40 |
| B11 | Identifiants divergents : bureau macOS `ch.dowzenote.desktop` vs domaine MDM macOS `ch.dowzenote.DowzeNote` (`docs/mdm/README.md`) ; identifiant Flathub à revoir ([`flathub.md`](flathub.md) §1) | Mac, Flathub, MDM | `packaging/macos/package.sh`, `docs/mdm/` |

## 1. Commun à toutes les boutiques

- [ ] **Version** : `MAJEUR.MINEUR.CORRECTIF` identique partout (`Cargo.toml` des apps,
      `MARKETING_VERSION` de `project.yml`, `<release>` AppStream, MSIX `X.Y.Z.0`, `versionName` Android).
      Numéro de build strictement croissant par boutique (`DOWZE_NOTE_BUILD` / `CURRENT_PROJECT_VERSION`
      pour Apple, `versionCode` pour Play).
- [ ] Notes de version FR/EN rédigées (« Nouveautés » App Store, Play, Partner Center, `<release>`).
- [ ] Fiches et affirmations relues contre le build (liste « à vérifier » de [`README.md`](README.md) §4).
- [ ] Documents de conformité publiés aux URL définitives : [`../conformite/politique-confidentialite.md`](../conformite/politique-confidentialite.md),
      [`../conformite/app-store-confidentialite.md`](../conformite/app-store-confidentialite.md),
      [`../conformite/google-play-securite-donnees.md`](../conformite/google-play-securite-donnees.md).
- [ ] Serveur de production configuré (§8) et `/readyz` vert ; `DOWZE_NOTE_MIN_CLIENT_VERSIONS` revu.
- [ ] Comptes de test d'examen créés (§6) et vérifiés de bout en bout sur le build candidat.
- [ ] Langues : fiches fr et en seulement ; les 21 autres langues d'interface sont des brouillons
      traduits par machine (`nb-i18n`) → ne pas ouvrir de fiche dans ces langues avant relecture.

## 2. Apple — iPad / iPhone (App Store) et Mac (distribution directe)

### 2.1 Comptes, certificats, profils

- [ ] Apple Developer Program actif, au nom de l'organisation ; Team ID noté (`DOWZE_NOTE_TEAM_ID`, hors dépôt).
- [ ] Certificat **Apple Distribution** (clé privée exportée en `.p12` dans le coffre).
- [ ] App ID `ch.dowzenote.DowzeNote` avec les capacités **In-App Purchase** et **Sign in with Apple** (B2).
- [ ] Profil de provisionnement **App Store Connect** pour `ch.dowzenote.DowzeNote`.
- [ ] Clé d'API App Store Connect (rôle App Manager) pour le téléversement : `ASC_KEY_ID`,
      `ASC_ISSUER_ID`, fichier `AuthKey_<KEYID>.p8` dans `~/.appstoreconnect/private_keys/` (jamais versionné).
- [ ] Clé **In-App Purchase** (App Store Connect › Utilisateurs et accès › Intégrations › Achats
      intégrés) → `DOWZE_NOTE_APPLE_IAP_KEY_ID`, `DOWZE_NOTE_APPLE_IAP_ISSUER_ID`, `DOWZE_NOTE_APPLE_IAP_PRIVATE_KEY` (serveur).
- [ ] Sign in with Apple côté serveur : Services ID, clé `.p8` → `DOWZE_NOTE_OIDC_APPLE_CLIENT_ID`,
      `DOWZE_NOTE_OIDC_APPLE_TEAM_ID`, `DOWZE_NOTE_OIDC_APPLE_KEY_ID`, `DOWZE_NOTE_OIDC_APPLE_PRIVATE_KEY` ; URL de retour
      déclarée chez Apple = `<DOWZE_NOTE_PUBLIC_URL>/v1/auth/federated/apple/callback`.

### 2.2 Manifeste de confidentialité (`PrivacyInfo.xcprivacy`)

**Constat : aucun fichier `PrivacyInfo.xcprivacy` dans `apps/dowze-note-ios`** (ni ailleurs dans le
dépôt). Il est exigé pour l'App Store. À créer dans `apps/dowze-note-ios/resources/` et à copier dans le
paquet par `scripts/build-ios.sh` (et `project.yml` pour le projet Xcode).

- [ ] `NSPrivacyTracking` = `false` ; `NSPrivacyTrackingDomains` vide.
- [ ] `NSPrivacyCollectedDataTypes` : reprendre exactement les réponses de
      [`../conformite/app-store-confidentialite.md`](../conformite/app-store-confidentialite.md).
- [ ] `NSPrivacyAccessedAPITypes` (API à « raison requise ») — candidats à confirmer par un audit des
      symboles du binaire lié (`nm -u Dowze Note | grep -E 'stat|mach_absolute_time|statfs|NSUserDefaults'`) :

| Catégorie | Raison proposée | Pourquoi |
|---|---|---|
| `NSPrivacyAccessedAPICategoryFileTimestamp` | `C617.1` (fichiers du conteneur de l'app) | SQLite, bibliothèque, imports (`stat`, `fstat`) |
| `NSPrivacyAccessedAPICategorySystemBootTime` | `35F9.1` (mesure du temps écoulé) | `std::time::Instant` de Rust (`mach_absolute_time`), cadence d'affichage |
| `NSPrivacyAccessedAPICategoryUserDefaults` | `CA92.1` (préférences de l'app) et `AC6B.1` (lecture de `com.apple.configuration.managed`) | configuration gérée MDM lue dans `UserDefaults` |
| `NSPrivacyAccessedAPICategoryDiskSpace` | `E174.1` *si* l'espace libre est vérifié avant un enregistrement ou un téléchargement de modèle | à confirmer |

### 2.3 Build, envoi, examen

- [ ] `cd apps/dowze-note-ios && ./scripts/check-ios.sh` vert.
- [ ] `DOWZE_NOTE_TEAM_ID=<TEAM_ID> ASC_KEY_ID=<KEY_ID> ASC_ISSUER_ID=<ISSUER_ID> DOWZE_NOTE_BUILD=<N> ./scripts/build-ios.sh ipa`
      (sinon téléverser `build/ipa/DowzeNote.ipa` avec Transporter).
- [ ] `ITSAppUsesNonExemptEncryption = NO` présent (déjà dans `Info.plist`) → pas de question export au build.
- [ ] TestFlight interne, puis externe (l'examen bêta s'applique) ; testeurs `<LISTE_TESTEURS>`.
- [ ] Métadonnées : [`app-store.md`](app-store.md) ; captures : [`captures.md`](captures.md) ; classification §7 ;
      achats intégrés soumis **avec** la version (première fois).
- [ ] Notes d'examen (EN) et compte de démonstration renseignés.
- [ ] Publication : manuelle après validation (recommandé) ou **déploiement progressif sur 7 jours**.

### 2.4 Mac — distribution directe (Developer ID, hors Mac App Store)

- [ ] Certificats **Developer ID Application** et **Developer ID Installer** →
      `DOWZE_NOTE_MACOS_SIGN_IDENTITY`, `DOWZE_NOTE_MACOS_INSTALLER_IDENTITY`.
- [ ] Profil notarytool (une fois par machine de build, mot de passe d'app ou clé d'API, dans le trousseau) :
      `xcrun notarytool store-credentials <PROFIL> --apple-id <APPLE_ID> --team-id <TEAM_ID>` → `DOWZE_NOTE_NOTARY_PROFILE=<PROFIL>`.
- [ ] `DOWZE_NOTE_UNIVERSAL=1 apps/dowze-note-desktop/packaging/macos/package.sh` : runtime durci,
      `macos/DowzeNote.entitlements` (micro seulement), `vpk pack`, DMG ; le script soumet et agrafe déjà
      (`xcrun notarytool submit … --wait` puis `xcrun stapler staple` sur le DMG).
- [ ] Vérifier : `spctl -a -vvv -t install Dowze Note-<v>.dmg`, `codesign --verify --deep --strict DowzeNote.app`,
      `xcrun stapler validate Dowze Note-<v>.dmg`, premier lancement sur un Mac neuf (Gatekeeper).
- [ ] Publier le flux Velopack (`releases.osx.json`, `*.nupkg`) sur `<URL_FLUX_MISES_A_JOUR>`.

## 3. Google Play (dès que la coquille Android existe)

- [ ] Compte développeur **organisation** (les comptes personnels récents doivent d'abord faire un test
      fermé avec au moins 12 testeurs pendant 14 jours).
- [ ] **Play App Signing** activé ; clé d'**importation** (upload key) générée par l'équipe, keystore et
      mots de passe dans le coffre ; certificat d'importation enregistré dans la console.
- [ ] Build `.aab` signé avec la clé d'importation ; `versionCode` incrémenté ; `targetSdk` au niveau exigé.
- [ ] Pistes : test interne → test fermé → production (déploiement progressif 10 % → 50 % → 100 %).
- [ ] Fiche, classification IARC, public cible, sécurité des données, accès à l'app : [`play-store.md`](play-store.md).
- [ ] URL de suppression du compte publiée (`<URL_SUPPRESSION_COMPTE>`).
- [ ] Abonnements créés (produits + offres de base), **testeurs de licence** ajoutés.
- [ ] Compte de service Google Cloud avec accès à l'API Play Developer (invité dans la Play Console,
      droits « Afficher les données financières, gérer les commandes et abonnements ») → `DOWZE_NOTE_GOOGLE_PLAY_SERVICE_ACCOUNT`.
- [ ] Sujet Pub/Sub + abonnement **push** authentifié vers `<DOWZE_NOTE_PUBLIC_URL>/v1/billing/webhooks/google`
      (notifications en temps réel déclarées dans la console) → `DOWZE_NOTE_GOOGLE_RTDN_AUDIENCE`, `DOWZE_NOTE_GOOGLE_RTDN_SERVICE_ACCOUNT`.

## 4. Microsoft Store (MSIX)

- [ ] Compte Partner Center (entreprise) ; nom « Dowze Note » réservé ; identité récupérée →
      `DOWZE_NOTE_MSIX_IDENTITY`, `DOWZE_NOTE_MSIX_PUBLISHER` ; `PublisherDisplayName` du manifeste aligné.
- [ ] `pwsh apps/dowze-note-desktop/packaging/windows/package.ps1 -Arch x64` puis `-Arch arm64` (jamais exécuté à ce jour).
- [ ] **Signature** : un paquet soumis au Store est **re-signé par Microsoft** ; aucun certificat n'est
      nécessaire pour la soumission. `DOWZE_NOTE_MSIX_CERT` / `DOWZE_NOTE_MSIX_CERT_PASSWORD` servent seulement aux
      essais en chargement latéral.
- [ ] Kit de certification des applications Windows (WACK) passé sur le MSIX.
- [ ] Essais sur Windows 10 (17763+) et 11 : pression du stylet (`WM_POINTER`), micro, rendu wgpu,
      association `.ntb`, protocole `dowze-note:`, pas de mise à jour Velopack dans le paquet Store.
- [ ] Fiche : [`microsoft-store.md`](microsoft-store.md) ; notes de certification avec compte de test.
- [ ] Installeur direct (hors Store) `DowzeNote-win-Setup.exe` signé (`DOWZE_NOTE_WIN_SIGN_PARAMS` ou Azure
      Trusted Signing `DOWZE_NOTE_WIN_TRUSTED_SIGN`) et flux Velopack publiés.

## 5. Flathub

- [ ] Identifiant définitif choisi ([`flathub.md`](flathub.md) §1) ; domaine vérifiable.
- [ ] Source git taguée, `cargo-sources.json` régénéré, `sha256` de pdfium remplis.
- [ ] `flatpak-builder-lint` (manifeste et dépôt), `appstreamcli validate`, `desktop-file-validate` verts.
- [ ] Permissions réduites (retirer `org.freedesktop.login1`, préférer le portail Inhibit).
- [ ] PR sur `flathub/flathub` (branche `new-pr`), `bot, build` vert, revue traitée.
- [ ] Versions suivantes : PR sur `flathub/<APP_ID>` avec nouvelle `<release>`.
- [ ] Hors Flathub : AppImage signée (`DOWZE_NOTE_GPG_KEY`), `.deb`, flux Velopack Linux.

## 6. Comptes de test pour les examinateurs

Principe : l'examen utilise le build soumis, qui parle au **serveur de production** (adresse par
défaut). Le compte d'examen doit donc exister en production ; le même scénario est d'abord rejoué en
**préproduction** (`<URL_STAGING>`) pour TestFlight et les tests internes. Une adresse e-mail dédiée
par boutique (`<REVIEWER_EMAIL_APPLE>`, `<REVIEWER_EMAIL_GOOGLE>`, `<REVIEWER_EMAIL_MICROSOFT>`), boîte
gérée par l'équipe ; mots de passe générés par le gestionnaire de mots de passe (16 caractères ou plus),
**jamais** écrits dans le dépôt, un ticket ou un message.

```sh
# Variables locales à la session (lues depuis le gestionnaire de mots de passe, pas d'historique) :
#   BASE=<URL_STAGING ou URL_PROD>   EMAIL=<REVIEWER_EMAIL>   PASS=<REVIEWER_PASSWORD>
#   OP=<DOWZE_NOTE_OPERATOR_TOKEN>

# 1. Créer le compte (mot de passe : 8 caractères au moins côté serveur)
curl -sS -X POST "$BASE/v1/auth/register" \
  -H 'content-type: application/json' -H 'Dowze-Note-Client: ops/1 (review-setup)' \
  -d "{\"email\":\"$EMAIL\",\"password\":\"$PASS\",\"display_name\":\"App Review\"}"
#    → noter user_id et le jeton d'accès renvoyés (ne pas les journaliser)

# 2. Confirmer l'adresse : ouvrir le lien « Vérifiez votre adresse » reçu dans la boîte dédiée

# 3. Déclarer un âge adulte (IA et galerie disponibles)
curl -sS -X PUT "$BASE/v1/me/age" -H "authorization: Bearer <ACCESS_TOKEN>" \
  -H 'content-type: application/json' -H 'Dowze-Note-Client: ops/1 (review-setup)' -d '{"age":30}'

# 4. Offrir le plan complet pour la durée de l'examen (API d'opérateur, DOWZE_NOTE_OPERATOR_TOKEN requis)
curl -sS -X POST "$BASE/v1/operator/users/<USER_ID>/grants" -H "authorization: Bearer $OP" \
  -H 'content-type: application/json' -H 'Dowze-Note-Client: ops/1 (review-setup)' \
  -d '{"plan":"study_max","days":90,"reference":"app-review-<BOUTIQUE>-<VERSION>"}'
#    → conserver grant_id pour révoquer ensuite : POST /v1/operator/grants/<GRANT_ID>/revoke
```

- [ ] Remplir la bibliothèque du compte avec 3 ou 4 notes de démonstration (une avec audio, un PDF
      annoté, un paquet de fiches) pour que l'examinateur voie l'app « vivante ».
- [ ] Se connecter une fois avec le build candidat sur un appareil propre.
- [ ] Ne pas activer de SSO imposé ni de politique d'organisation sur ce compte.
- [ ] Après publication : changer le mot de passe ; révoquer l'octroi quand il n'est plus utile.
- [ ] Apple : créer en plus des **testeurs Sandbox** (App Store Connect › Utilisateurs et accès ›
      Sandbox) pour les essais d'achat internes ; Google : **testeurs de licence**.

## 7. Essais des achats intégrés

- [ ] **Apple Sandbox** : préproduction avec `DOWZE_NOTE_APPLE_ENVIRONMENTS=Production,Sandbox` ; acheter
      chaque produit avec un testeur Sandbox (renouvellements accélérés) ; vérifier `POST
      /v1/billing/apple/transactions` → droits, restauration (`/v1/billing/restore` avec
      `apple_transaction_ids`), changement de niveau dans le groupe, résiliation, remboursement
      (notification v2 sur `/v1/billing/webhooks/apple`), achat avec `PurchasesAllowed=false` refusé.
- [ ] **Production** : garder `Sandbox` dans `DOWZE_NOTE_APPLE_ENVIRONMENTS` (achats de l'équipe d'examen et
      de TestFlight) — le serveur interroge la production puis la Sandbox sur 404.
- [ ] **Google Play** : testeurs de licence, carte de test ; accusé de réception sous 3 jours, RTDN reçue,
      `linkedPurchaseToken` lors d'un changement de niveau, annulation.
- [ ] **Stripe** (bureau, web) : mode test (`sk_test_…` dans le coffre), webhooks signés vers
      `/v1/billing/webhooks/stripe`, portail client, retour `dowze-note://billing/…`.
- [ ] Codes d'offre / parrainage si utilisés (`/v1/billing/codes/redeem`, `/v1/billing/referral`).

## 8. Variables d'environnement du serveur (production)

Valeurs sensibles : uniquement dans le gestionnaire de secrets de l'hébergement.

| Variable | Valeur attendue | Sensible |
|---|---|---|
| `DOWZE_NOTE_PUBLIC_URL` | `<URL_PROD>` (https) | non |
| `DOWZE_NOTE_SIGNING_SECRET`, `DOWZE_NOTE_DATA_KEY` | générés, **jamais dérivés** (le serveur avertit sinon) | **oui** |
| `DOWZE_NOTE_APPLE_BUNDLE_ID` | `ch.dowzenote.DowzeNote` | non |
| `DOWZE_NOTE_APPLE_ROOT_CERTS` | chemin du PEM « Apple Root CA - G3 » téléchargé chez Apple | non |
| `DOWZE_NOTE_APPLE_ENVIRONMENTS` | `Production,Sandbox` | non |
| `DOWZE_NOTE_APPLE_PRODUCTS` | voir [`app-store.md`](app-store.md) §8 | non |
| `DOWZE_NOTE_APPLE_IAP_KEY_ID`, `DOWZE_NOTE_APPLE_IAP_ISSUER_ID` | depuis App Store Connect | non |
| `DOWZE_NOTE_APPLE_IAP_PRIVATE_KEY` | contenu ou chemin de `SubscriptionKey_<KEY_ID>.p8` | **oui** |
| `DOWZE_NOTE_OIDC_APPLE_CLIENT_ID`, `_TEAM_ID`, `_KEY_ID` | Services ID, équipe, clé | non |
| `DOWZE_NOTE_OIDC_APPLE_PRIVATE_KEY` | clé `.p8` Sign in with Apple | **oui** |
| `DOWZE_NOTE_OIDC_GOOGLE_*`, `DOWZE_NOTE_OIDC_MICROSOFT_*` | identifiants OAuth | `_CLIENT_SECRET` **oui** |
| `DOWZE_NOTE_GOOGLE_PLAY_PACKAGE` | nom du paquet Android (`<À DÉCIDER>`) | non |
| `DOWZE_NOTE_GOOGLE_PLAY_SERVICE_ACCOUNT` | JSON du compte de service | **oui** |
| `DOWZE_NOTE_GOOGLE_PRODUCTS` | voir [`play-store.md`](play-store.md) §9 | non |
| `DOWZE_NOTE_GOOGLE_RTDN_AUDIENCE`, `DOWZE_NOTE_GOOGLE_RTDN_SERVICE_ACCOUNT` (ou `DOWZE_NOTE_GOOGLE_RTDN_TOKEN`) | push Pub/Sub | jeton **oui** |
| `DOWZE_NOTE_STRIPE_SECRET_KEY`, `DOWZE_NOTE_STRIPE_WEBHOOK_SECRET` | clés live | **oui** |
| `DOWZE_NOTE_STRIPE_PRICES` | `notes:monthly=price_…,notes:yearly=price_…,study:monthly=price_…,…` | non |
| `DOWZE_NOTE_BILLING_RETURN_URL`, `DOWZE_NOTE_BILLING_GRACE_DAYS` | `<URL_PROD>/billing`, `7` | non |
| `ANTHROPIC_API_KEY` | clé de production (sans elle : fournisseur de démonstration, à proscrire pour l'examen) | **oui** |
| `DOWZE_NOTE_TRANSCRIBE_URL`, `DOWZE_NOTE_TRANSCRIBE_TOKEN` | service de transcription | jeton **oui** |
| `DOWZE_NOTE_OPERATOR_TOKEN` | API d'opérateur (comptes d'examen, licences) | **oui** |
| `DOWZE_NOTE_FAKE_BILLING` | `0` | non |
| `DOWZE_NOTE_DEFAULT_PLAN` | `free` | non |
| `DOWZE_NOTE_MIN_CLIENT_VERSIONS` | à relever seulement après diffusion complète d'une version | non |

## 9. Retour arrière

| Boutique | Possibilités |
|---|---|
| App Store | impossible de revenir à un ancien binaire : **suspendre le déploiement progressif**, retirer la version de la vente si nécessaire, publier une version corrective (examen accéléré possible). Les métadonnées et le texte promotionnel se corrigent sans nouvelle version |
| Google Play | **arrêter le déploiement** progressif ; republier l'ancien AAB **avec un `versionCode` supérieur** ; corriger la fiche sans build |
| Microsoft Store | soumettre de nouveau l'ancien paquet avec un numéro de version supérieur ; déploiement progressif (« package rollout ») à arrêter dans Partner Center |
| Flathub | PR qui revient au commit précédent (nouvelle `<release>` et version supérieure) ; en urgence, contacter les administrateurs Flathub |
| Mac / Windows / Linux hors store | republier l'ancienne version dans le flux Velopack avec un numéro supérieur ; retirer le DMG/installeur fautif |
| Serveur | les clients anciens restent servis ; ne relever `DOWZE_NOTE_MIN_CLIENT_VERSIONS` qu'après stabilisation ; migrations PostgreSQL toujours compatibles avec la version précédente du client |
