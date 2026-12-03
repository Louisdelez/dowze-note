# Conformité : données personnelles et données d'élèves

> **Statut : brouillons de travail.** Ces documents décrivent ce que le code collecte et fait
> au 14 novembre 2026 (schéma `server/migrations/`, modules `server/src/`). Ils doivent être relus
> par un juriste avant toute publication. Les valeurs inconnues sont notées `<À DÉCIDER>`.

| Document | Contenu |
|---|---|
| [`politique-confidentialite.md`](politique-confidentialite.md) | Politique de confidentialité (FR) |
| [`privacy-policy.en.md`](privacy-policy.en.md) | Privacy policy (EN) |
| [`app-store-confidentialite.md`](app-store-confidentialite.md) | Réponses « App Privacy » d'App Store Connect (étiquette de confidentialité) |
| [`google-play-securite-donnees.md`](google-play-securite-donnees.md) | Réponses « Data safety » de la Play Console |
| [`dpa-etablissements.md`](dpa-etablissements.md) | Modèle d'accord de traitement des données pour les établissements scolaires (FR + clauses EN) |
| [`sous-traitants.md`](sous-traitants.md) | Liste des sous-traitants ultérieurs |
| [`sauvegardes.md`](sauvegardes.md) | Politique de sauvegarde, restauration et rejeu des effacements |

## 1. Inventaire des données (d'après le schéma)

| Catégorie | Tables | Contenu | Finalité | Base légale (RGPD art. 6) |
|---|---|---|---|---|
| Compte | `users` | e-mail, nom affiché, avatar, langue, fuseau, profil d'usage (`persona`, facultatif), empreinte du mot de passe (Argon2, si mot de passe), e-mail de secours, réglages synchronisés, réglage IA, **tranche d'âge** déclarée (`child` / `minor` / `adult`, jamais la date de naissance), type de compte (`personal` / `managed`) | fournir le service | contrat (b) |
| Connexion | `federated_identities`, `sessions`, `devices`, `auth_tokens`, `oauth_*` | fournisseur (Apple, Google, Microsoft, SSO d'organisation) et identifiant chez lui, e-mail du fournisseur ; appareils (nom, plateforme, version de l'app, dernière activité) ; sessions | sécurité, déconnexion à distance | contrat (b), intérêt légitime (f) pour la sécurité |
| Contenu | `notes`, `note_ops`, `note_snapshots`, `assets`, `asset_refs`, `thumbnails`, `search_indexes`, `folders`, `workspaces`, `comments`, `stickers` | notes (encre, texte, images, PDF, **enregistrements audio**), titres, dossiers, commentaires, vignettes, texte indexé pour la recherche | fournir le service | contrat (b) |
| Partage | `note_members`, `note_invites`, `workspace_members`, `link_visits`, `access_requests` | e-mails invités, rôles, visites par lien | collaboration | contrat (b) |
| IA | `chat_threads`, `chat_turns`, `study_sessions`, `jobs`, `syllabus_extractions`, `usage_counters` | questions et réponses, résultats d'étude, entrées des tâches (texte de la note, transcription), compteurs de quota | fonctions IA demandées par l'utilisateur | contrat (b) ; **désactivée par défaut pour les mineurs** |
| Transcription | `live_sessions`, `live_chunks`, `jobs` | segments transcrits, métadonnées des morceaux audio | transcription demandée | contrat (b) |
| Calendrier | `calendar_connections`, `calendar_items`, `manual_events`, `calendar_ics_subscriptions`, `calendar_links` | e-mail du compte d'agenda, jeton d'actualisation **chiffré** (AES-256-GCM), événements (titre, horaires, lieu, lien de réunion), URL ICS **chiffrée** | bloc « À venir », notes de réunion | consentement (a) à la connexion du calendrier ; contrat (b) |
| Abonnement | `subscriptions`, `entitlement_grants`, `grant_transitions`, `billing_customers`, `billing_accounts`, `billing_events`, `code_redemptions`, `license_activations` | offre, état, échéances ; identifiants de transaction des magasins, identifiant client Stripe, jetons opaques `appAccountToken` / `obfuscatedAccountId` ; notifications brutes des magasins et de Stripe | facturation, droits | contrat (b), obligation légale (c) pour les pièces comptables |
| Organisation | `orgs`, `org_members`, `org_domains`, `org_licenses`, `audit_events` | appartenance, rôle, siège, journal d'audit de l'organisation (acteur, cible, action) | comptes d'équipe et d'établissement | contrat avec l'organisation (b) ; intérêt légitime (f) |
| Galerie | `gallery_items` | notes publiées (instantané), signalements | communauté (16 ans et plus) | consentement (a) à la publication |
| Signalements IA | `ai_reports` | motif, commentaire, extrait de la réponse signalée | modération de l'IA générative | intérêt légitime (f), obligation des magasins |
| Assistance | `support_requests` | catégorie, message, pièces jointes, diagnostics | assistance | contrat (b) |
| Télémétrie | `telemetry_events` | événements **anonymes**, uniquement avec consentement ; `user_id`, `email`, `device_id`, `ip` retirés à la réception | amélioration | consentement (a) |
| Confidentialité | `privacy_events` | demandes d'export, d'effacement, âge déclaré, actions d'établissement ; identifiant pseudonyme seulement | responsabilité (art. 5.2), rejeu des effacements | obligation légale (c) |

**Non collecté** : publicité, identifiant publicitaire, traceurs tiers, géolocalisation, contacts
du carnet d'adresses, historique de navigation. Les adresses IP servent à la limitation de débit
**en mémoire** et ne sont pas enregistrées en base (`audit_events.ip` reste vide).

## 2. Droits des personnes (implémentation)

| Droit | Route | Comportement |
|---|---|---|
| Accès, portabilité (art. 15, 20) | `POST /v1/me/export`, `GET /v1/me/export/{job}` | archive ZIP : profil, appareils, abonnements, notes (métadonnées, journal `journal.dowzenote`, commentaires), contenus binaires intégrés jusqu'à 64 Mio puis liens signés, IA, calendrier (sans jetons), organisation, droits d'abonnement, galerie, autocollants, assistance, journal de confidentialité (`server/src/compliance.rs::export_extras`). Lien envoyé par e-mail, valable 7 jours ; archive supprimée du stockage ensuite. |
| Rectification | `PATCH /v1/me`, `PUT /v1/me/settings` | nom, avatar, langue, fuseau, profil, réglage IA |
| Effacement (art. 17) | `DELETE /v1/me` | délai de grâce de 30 jours (se reconnecter annule), puis **effacement en cascade** (`compliance::erase_user`) : toutes les tables ci-dessus, objets du stockage (archives d'export, galerie, instantanés, miniatures, assets devenus orphelins), notes privées vidées immédiatement, espaces partagés transmis au plus ancien membre, ligne `users` conservée comme pierre tombale anonymisée (`deleted+<id>@invalid`). |
| Opposition, limitation | réglage IA (`ai_enabled`), télémétrie sur consentement, déconnexion d'un calendrier, retrait de la galerie | — |
| Journal | `GET /v1/me/privacy/events` | ce qui a été demandé, par qui (`user`, `org:<id>`, `system`, `operator`) |
| Vue d'ensemble | `GET /v1/me/privacy`, `GET /v1/privacy/retention` (public) | tranche d'âge, compte géré, restriction IA, durées de conservation effectives |

Données conservées après effacement, et pourquoi :

* `entitlement_grants`, `billing_events`, `billing_customers` : pièces comptables (10 ans en
  France, art. L123-22 du Code de commerce) ; elles ne contiennent que des identifiants opaques,
  sauf les notifications Stripe brutes qui peuvent porter l'e-mail de facturation (à purger à
  10 ans, `<À DÉCIDER>` : expurger l'e-mail des charges utiles plus tôt).
* `audit_events` d'une organisation : identifiant de l'acteur (pseudonyme), 2 ans.
* `privacy_events` : identifiant pseudonyme, 6 ans (preuve des demandes, rejeu après
  restauration).
* Contenus déposés dans les notes **d'autres personnes** (traits, texte, commentaires) : ils font
  partie de la note commune ; l'auteur des commentaires est pseudonymisé.
* Abonnement chez Apple, Google ou Stripe : à résilier chez le magasin ; le serveur ne peut plus
  rattacher un achat au compte effacé.

## 3. Mineurs et données d'élèves (contrôles de type COPPA / FERPA)

Les spécifications imposent seulement l'âge minimum de 16 ans pour la galerie
(`docs/specs/ecrans/40-galerie.md` §4.7) et l'absence de Learn en déploiement scolaire géré
(`docs/specs/offres-quotas.md`). Le reste est une politique de Dowze Note, choisie pour la protection
dès la conception (art. 25 RGPD) :

| Contrôle | Règle | Code |
|---|---|---|
| Barrière d'âge neutre | `PUT /v1/me/age { age }` : seule la tranche est conservée ; seuils `DOWZE_NOTE_AGE_CHILD` (13) et `DOWZE_NOTE_AGE_ADULT` (16, majorité numérique la plus haute de l'UE) | `compliance::put_age` |
| Moins de 13 ans, compte personnel | refus `403 parental_consent_required` et **effacement immédiat** (aucune donnée gardée) | idem |
| Moins de 13 ans, compte d'établissement | autorisé : l'établissement agit pour les parents (exception scolaire COPPA, consentement de l'établissement) | `Profile::managed` |
| IA des mineurs | désactivée à la déclaration ; mineur sur compte personnel (13-15 ans) : réactivation explicite possible ; moins de 13 ans sur compte personnel : impossible ; compte géré : selon `PUT /v1/orgs/{id}/privacy { minor_ai }` (par défaut non) | `compliance::ai_restriction`, `entitlements::require_ai` |
| Galerie | publication réservée aux 16 ans et plus ayant déclaré leur âge ; publications retirées si l'âge déclaré baisse | `compliance::require_gallery_age` |
| Comptes gérés | connexion par le SSO de l'organisation, licence d'établissement activée, ou membre d'une organisation `education` | `compliance::mark_managed`, `profile` |
| Établissement : export | `POST /v1/orgs/{id}/members/{user}/export` : archive remise à l'administrateur (accès des parents par l'établissement, FERPA) ; refus `not_managed` pour un compte personnel | `compliance::org_export` |
| Établissement : effacement | `POST /v1/orgs/{id}/members/{user}/erase` : sessions révoquées, effacement après le délai de grâce | `compliance::org_erase` |
| Fin de scolarité | `departed_member_retention_days` : compte géré parti de l'établissement effacé après N jours | `compliance::sweep` |
| Journalisation | chaque action d'établissement dans `audit_events` (`privacy.*`) et `privacy_events` | — |
| Pas de profilage, pas de publicité | aucun SDK publicitaire ; données d'élèves jamais utilisées pour entraîner des modèles (voir Anthropic dans `sous-traitants.md`) | — |

Configuration MDM côté appareil : `docs/mdm/` (`AiFeaturesAllowed`, `PurchasesAllowed`,
`LicenseKey`…).

## 4. Durées de conservation (`DOWZE_NOTE_RETENTION_*`)

| Donnée | Défaut | Variable |
|---|---|---|
| Délai de grâce avant effacement du compte | 30 jours | `DOWZE_NOTE_RETENTION_DELETION_GRACE_DAYS` |
| Corbeille | 30 jours | `DOWZE_NOTE_TRASH_RETENTION_DAYS` |
| Historique complet des notes | 90 jours (puis instantané) | `DOWZE_NOTE_HISTORY_RETENTION_DAYS` |
| Archives d'export | 7 jours | `DOWZE_NOTE_RETENTION_EXPORT_DAYS` |
| Tâches terminées (IA, transcription, export) | 90 jours | `DOWZE_NOTE_RETENTION_JOBS_DAYS` |
| Demandes d'assistance | 2 ans | `DOWZE_NOTE_RETENTION_SUPPORT_DAYS` |
| Télémétrie anonyme | 90 jours | `DOWZE_NOTE_RETENTION_TELEMETRY_DAYS` |
| Sessions expirées ou révoquées | 30 jours | `DOWZE_NOTE_RETENTION_SESSIONS_DAYS` |
| Journal d'audit des organisations | 2 ans | `DOWZE_NOTE_RETENTION_ORG_AUDIT_DAYS` (0 = sans limite) |
| Journal de confidentialité | 6 ans | `DOWZE_NOTE_RETENTION_PRIVACY_EVENTS_DAYS` |
| Discussions IA inactives | conservées jusqu'à suppression | `DOWZE_NOTE_RETENTION_AI_CHAT_DAYS` (0 = sans limite) |
| Sauvegardes | 35 jours | voir `sauvegardes.md` |
| Assets non référencés | 30 jours (immédiat lors d'un effacement de compte) | — |

La passe de rétention tourne avec la maintenance (toutes les 10 minutes, `misc::spawn_janitor`
→ `account::purge_deleted_accounts` puis `compliance::sweep`).

## 5. Ce qui n'est pas vérifié

* Aucune relecture juridique ; les durées sont des propositions.
* Le stockage objet n'a pas de liste : un objet écrit hors des clés connues (`exports/`,
  `gallery/`, `thumbnails/`, instantanés, assets) ne serait pas trouvé par l'effacement.
* Sign in with Apple : la révocation (`/auth/revoke`) à l'effacement et à la dissociation est
  testée contre un Apple simulé seulement ; une révocation en échec est journalisée
  (`apple_revocation_failures` dans `privacy_events`) sans bloquer l'effacement.
* Les fournisseurs tiers (Stripe, Apple, Google, calendriers) gardent leurs propres copies ; la
  suppression du client Stripe n'est pas appelée.
* Les journaux applicatifs (`tracing`) ne contiennent ni corps de requête ni IP par défaut ; une
  configuration `RUST_LOG=debug` en production pourrait en ajouter.
