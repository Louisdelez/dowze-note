# Serveur Dowze Note (phase 3)

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Ce répertoire contient le serveur de Dowze Note, écrit en Rust : axum et tokio, PostgreSQL via sqlx, un
stockage objet sur disque ou compatible S3, et Redis en option. Il implémente
`docs/specs/api-serveur.md`.

- L'architecture et le plan de montée en charge sont décrits dans `docs/adr/ADR-010-serveur.md`.
- Les types de fil sont partagés avec le client `engine/crates/nb-sync` par le crate
  `engine/crates/nb-proto`.
- Le modèle `engine/crates/nb-model` sert à la validation, à la compaction et à l'historique.

## Démarrage rapide (macOS, sans Docker)

```sh
brew install postgresql@17            # une fois

cd server
initdb -D .pgdata -U dowze_note --auth=trust -E UTF8 --locale=C
cat >> .pgdata/postgresql.conf <<'CONF'
port = 55432
listen_addresses = '127.0.0.1'
unix_socket_directories = ''
max_connections = 300
CONF
LC_ALL=C pg_ctl -D .pgdata -l .pgdata/server.log start
createdb -h 127.0.0.1 -p 55432 -U dowze_note encre

cargo run                             # http://0.0.0.0:8080, base postgres://dowze_note@127.0.0.1:55432/dowze_note
```

Remarques :

- `.pgdata/` est ignoré par git.
- Les migrations (`migrations/*.sql`) sont appliquées au démarrage.
- Sur macOS, `LC_ALL=C` évite l'erreur « postmaster became multithreaded during startup ».

Pour arrêter PostgreSQL : `pg_ctl -D .pgdata stop`.

## Avec Docker

```sh
docker compose -f server/docker-compose.yml up --build
```

Cette commande lance PostgreSQL 17, MinIO (seau `dowze-note`), Redis et le serveur. Elle s'exécute
depuis la racine du dépôt, car le contexte de construction l'englobe.

- L'API est servie sur `:8080`.
- La santé et les métriques sont sur `:9090` : `/healthz`, `/readyz`, `/metrics`.

L'image est construite en plusieurs étapes et s'exécute sur une base *distroless*
(`gcr.io/distroless/cc-debian12:nonroot`).

## Configuration (variables d'environnement)

| Variable | Défaut | Rôle |
|---|---|---|
| `DATABASE_URL` | `postgres://dowze_note@127.0.0.1:55432/dowze_note` | PostgreSQL |
| `DOWZE_NOTE_BIND` / `DOWZE_NOTE_ADMIN_BIND` | `0.0.0.0:8080` / *(même port)* | API ; santé et métriques sur un port interne |
| `DOWZE_NOTE_PUBLIC_URL` | `http://<bind>` | URL publique (liens signés, redirections OAuth) |
| `DOWZE_NOTE_SIGNING_SECRET` | *dérivé, avec avertissement* | signature des jetons d'accès et des URL présignées |
| `DOWZE_NOTE_DATA_KEY` | *dérivée, avec avertissement* | clé AES-256-GCM (64 caractères hexadécimaux) des jetons de calendrier |
| `DOWZE_NOTE_STORAGE` | `local` | `local` (`DOWZE_NOTE_STORAGE_DIR`) ou `s3` (`DOWZE_NOTE_S3_BUCKET`, `_REGION`, `_ENDPOINT`, `_ACCESS_KEY`, `_SECRET_KEY`, `_ALLOW_HTTP`) |
| `DOWZE_NOTE_REDIS_URL` | *absent* | bus Redis entre instances ; sans valeur, bus en mémoire (un seul nœud) |
| `DOWZE_NOTE_OIDC_{APPLE,GOOGLE,MICROSOFT}_CLIENT_ID`, `_CLIENT_SECRET`, `_ISSUER`, `_SCOPES` | — | fournisseurs fédérés ; pour Apple, `DOWZE_NOTE_OIDC_APPLE_TEAM_ID`, `_KEY_ID`, `_PRIVATE_KEY` (secret client en JWT ES256) |
| `DOWZE_NOTE_OAUTH_REDIRECT_PREFIXES` | `http://127.0.0.1,http://localhost,dowze-note://` | redirections OAuth natives acceptées |
| `DOWZE_NOTE_MIN_CLIENT_VERSIONS` | — | `mac=1.2.0,ios=1.2.0` → `426 client_outdated` |
| `ANTHROPIC_API_KEY` | *absent* | IA réelle ; sans clé, fournisseur de démonstration |
| `DOWZE_NOTE_AI_MODEL` / `DOWZE_NOTE_AI_MODEL_CHEAP` | `claude-sonnet-5-5` / `claude-haiku-5-5` | modèles de l'IA |
| `DOWZE_NOTE_TRANSCRIBE_URL`, `DOWZE_NOTE_TRANSCRIBE_TOKEN` | *absent* | point de terminaison compatible `audio/transcriptions` (`verbose_json`) ; sinon démonstration |
| `DOWZE_NOTE_STRIPE_SECRET_KEY`, `DOWZE_NOTE_STRIPE_WEBHOOK_SECRET`, `DOWZE_NOTE_STRIPE_PRICES` | — | paiement web (`study:yearly=price_…,…`) |
| `DOWZE_NOTE_FAKE_BILLING` | `0` | prestataire de paiement, magasin et calendrier factices (tests, démonstration) |
| `DOWZE_NOTE_DEFAULT_PLAN` | `free` | `unlimited` pour une instance auto-hébergée sans facturation |
| `DOWZE_NOTE_MAX_LIVE_EDITORS` / `_VIEWERS` | `50` / `200` | limites de session collaborative |
| `DOWZE_NOTE_SNAPSHOT_EVERY_OPS` / `_BYTES` | `10000` / `16 Mio` | seuils de compaction |
| `DOWZE_NOTE_HISTORY_RETENTION_DAYS`, `DOWZE_NOTE_TRASH_RETENTION_DAYS` | `90`, `30` | rétentions |
| `DOWZE_NOTE_RATE_LIMIT_PER_MINUTE` | `600` | requêtes par minute, par utilisateur et par groupe de routes |
| `DOWZE_NOTE_JOB_WORKERS` | `4` | travailleurs par file de tâches (IA, transcription, export) |
| `DOWZE_NOTE_STRIPE_API_BASE`, `DOWZE_NOTE_BILLING_RETURN_URL`, `DOWZE_NOTE_BILLING_GRACE_DAYS` | API Stripe, `<public>/billing`, `7` | phase 6 : point d'accès (essais), retour après Checkout et portail, délai de grâce après un paiement en échec |
| `DOWZE_NOTE_APPLE_BUNDLE_ID`, `DOWZE_NOTE_APPLE_ROOT_CERTS`, `DOWZE_NOTE_APPLE_ENVIRONMENTS`, `DOWZE_NOTE_APPLE_PRODUCTS` | — | App Store (StoreKit 2) : identifiant de l'app, racine(s) Apple en PEM ou chemin (jamais intégrées au code), environnements acceptés (`Production` ; ajouter `Sandbox`), `produit=plan:période` |
| `DOWZE_NOTE_APPLE_IAP_KEY_ID` | — | identifiant (10 caractères) de la clé d'achat intégré, App Store Connect → Utilisateurs et accès → Intégrations → **Achats intégrés** |
| `DOWZE_NOTE_APPLE_IAP_ISSUER_ID` | — | « Issuer ID » (UUID) affiché sur la même page |
| `DOWZE_NOTE_APPLE_IAP_PRIVATE_KEY` | — | clé `SubscriptionKey_<KEY_ID>.p8` : contenu PEM (les `\n` littéraux sont acceptés) ou chemin du fichier. Les trois ensemble activent l'App Store Server API : statut faisant foi, `transaction_id` sans JWS, restauration StoreKit 1 par identifiants (`/v1/billing/restore` `apple_transaction_ids`). Recherche en production puis, sur 404, en Sandbox (TestFlight) si `DOWZE_NOTE_APPLE_ENVIRONMENTS` contient `Sandbox`. Sans elles, seul le JWS envoyé par l'app fait foi |
| `DOWZE_NOTE_APPLE_API_BASE`, `DOWZE_NOTE_APPLE_SANDBOX_API_BASE` | API Apple | points d'accès (essais, mandataires) |
| `DOWZE_NOTE_GOOGLE_PLAY_PACKAGE`, `DOWZE_NOTE_GOOGLE_PLAY_SERVICE_ACCOUNT`, `DOWZE_NOTE_GOOGLE_PRODUCTS` | — | Google Play : paquet, JSON du compte de service (ou chemin), `produit[:offre]=plan:période` |
| `DOWZE_NOTE_GOOGLE_RTDN_AUDIENCE`, `DOWZE_NOTE_GOOGLE_RTDN_SERVICE_ACCOUNT` (ou `DOWZE_NOTE_GOOGLE_RTDN_TOKEN`) | — | authentification du push Pub/Sub des notifications en temps réel |
| `DOWZE_NOTE_ORG_TRIAL_DAYS`, `DOWZE_NOTE_ORG_TRIAL_SEATS` | `30`, `50` | essai d'organisation à la création |
| `DOWZE_NOTE_OPERATOR_TOKEN` | *absent (API désactivée)* | API d'opérateur `/v1/operator/*` (licences en volume, octrois manuels, révocation) |
| `DOWZE_NOTE_CALENDAR_{GOOGLE,MICROSOFT}_CLIENT_ID`, `_CLIENT_SECRET` | *à défaut ceux de `DOWZE_NOTE_OIDC_*`* | clients OAuth des calendriers (phase 5) ; sans valeur, l'ancien parcours OIDC reste utilisé |
| `DOWZE_NOTE_CALENDAR_MICROSOFT_TENANT` | `common` | locataire Microsoft |
| `DOWZE_NOTE_CALENDAR_WEBHOOK_BASE` | `DOWZE_NOTE_PUBLIC_URL` s'il est en https | base **https** des webhooks Google / Graph ; sans elle, scrutation seule |
| `DOWZE_NOTE_CALENDAR_SYNC_INTERVAL_SECS`, `DOWZE_NOTE_ICS_POLL_INTERVAL_SECS` | `300`, `1800` | ancienneté max. avant lecture ; scrutation des flux ICS |
| `DOWZE_NOTE_CALENDAR_GOOGLE_API_BASE`, `DOWZE_NOTE_CALENDAR_GRAPH_API_BASE` (+ `_GOOGLE_AUTH_URL`, `_TOKEN_URL`, `_REVOKE_URL`) | API publiques | points d'accès (essais, mandataires) |
| `DOWZE_NOTE_OIDC_APPLE_BUNDLE_IDS` | — | Sign in with Apple natif (`POST /v1/auth/apple/native`) : identifiants d'app acceptés comme audience du jeton d'identité, ex. `ch.dowzenote.DowzeNote` ; `DOWZE_NOTE_OIDC_APPLE_CLIENT_ID` reste le Services ID du Web. Jetons de rafraîchissement chiffrés, révoqués (`/auth/revoke`) à la suppression du compte et à la dissociation ; notifications serveur à serveur : `POST /v1/auth/apple/notifications` |
| `DOWZE_NOTE_MAIL_TRANSPORT` | `log` (ou déduit) | `log`, `smtp` ou `http` ; sans valeur : `smtp` si `DOWZE_NOTE_SMTP_URL`, `http` si `DOWZE_NOTE_MAIL_HTTP_URL`, sinon journal |
| `DOWZE_NOTE_SMTP_URL` | — | `smtps://user:pass@hôte:465` ou `smtp://user:pass@hôte:587?tls=required` (lettre, TLS rustls) |
| `DOWZE_NOTE_MAIL_HTTP_URL`, `DOWZE_NOTE_MAIL_HTTP_TOKEN`, `DOWZE_NOTE_MAIL_HTTP_FORMAT` | —, —, `resend` | prestataire par API : `resend` (`{from,to,subject,text,html}`, `Authorization: Bearer`) ou `postmark` (`X-Postmark-Server-Token`) |
| `DOWZE_NOTE_MAIL_FROM` | `Dowze Note <no-reply@localhost>` | expéditeur ; pour écrire aux adresses de relais Apple, déclarer ce domaine chez Apple |
| `DOWZE_NOTE_RETENTION_DELETION_GRACE_DAYS`, `_EXPORT_DAYS`, `_JOBS_DAYS`, `_SUPPORT_DAYS`, `_TELEMETRY_DAYS`, `_SESSIONS_DAYS`, `_ORG_AUDIT_DAYS`, `_PRIVACY_EVENTS_DAYS`, `_AI_CHAT_DAYS` | `30`, `7`, `90`, `730`, `90`, `30`, `730`, `2190`, `0` (sans limite) | phase 7 : durées de conservation appliquées par la maintenance (`compliance::sweep`) ; publiées par `GET /v1/privacy/retention` |
| `DOWZE_NOTE_AGE_CHILD`, `DOWZE_NOTE_AGE_ADULT`, `DOWZE_NOTE_EXPORT_EMBED_BYTES` | `13`, `16`, `64 Mio` | seuils de la barrière d'âge ; octets d'assets intégrés à l'archive d'export (au-delà : liens signés) |
| `RUST_LOG`, `DOWZE_NOTE_LOG_JSON=1`, `OTEL_EXPORTER_OTLP_ENDPOINT` | — | traces ; l'export OTLP demande la fonction `otel` (`cargo build --features otel`) |

## Organisation du code

| Module | Contenu (sections de la spec) |
|---|---|
| `auth/` | §2 : mot de passe Argon2id, lien magique, OIDC générique (Apple, Google, Microsoft), OAuth 2.1 + PKCE, sessions, rotation des jetons longs |
| `account.rs` | §2.3 : profil, réglages, appareils, suppression différée, export RGPD (zip) |
| `entitlements.rs` | §3 : plans en table, capacités, compteurs atomiques par fenêtre |
| `library.rs` | §4 : état complet, deltas par séquence, mutations idempotentes avec arbitrage LWW par champ |
| `sync/` | §5 : acteur par note (`hub.rs`), WebSocket (`ws.rs`), validation (`validate.rs`), compaction (`compact.rs`) |
| `notes.rs` | §5.2 : création avec contenu, réplica, journal, envoi hors ligne, instantané, duplication |
| `assets.rs` | §6 : SHA-512, URL signées, déduplication, parties, plages d'octets |
| `sharing.rs`, `workspaces.rs` | §7 et §8 |
| `history.rs` | §9, §10 (lecture des commentaires), §12 (miniatures, index, recherche plein texte) |
| `ai.rs` | §13 : tâches avec SSE, étude, chat, MCP en lecture seule ; Anthropic et fournisseur factice |
| `transcription.rs` | §14 et §15 |
| `calendar.rs`, `billing.rs`, `orgs.rs`, `misc.rs` | §16 à §20 |
| `rights/` | phase 6 : **service unique de droits**. Octrois (`entitlement_grants`) de toutes les sources → droits effectifs par utilisateur (`subscriptions`) et par organisation (`orgs`). `stripe.rs` (Checkout, portail, prorata, résiliation, sièges, webhooks), `apple.rs` + `x509.rs` (JWS StoreKit 2 vérifiés jusqu'à une racine fournie par la configuration, App Store Server API, notifications v2, `appAccountToken`), `google.rs` (`subscriptionsv2`, accusé de réception, RTDN par Pub/Sub push authentifié), `orgadmin.rs` (essai, sièges, clés de licence, SSO OIDC, API d'opérateur), `policies.rs` (contrôles d'organisation). Configuration gérée : `docs/mdm/` |
| `calsync/` | §16, phase 5 : OAuth calendrier (PKCE, jetons chiffrés, rotation, révocation), synchronisation incrémentale Google (`syncToken`) et Graph (`calendarView/delta`), canaux `events.watch` et abonnements Graph + webhooks, flux ICS (SSRF), journal `GET /v1/calendar/changes`, `POST /v1/calendar/sync`, extraction de syllabus |
| `jobs.rs` | file de tâches PostgreSQL (`for update skip locked`) |
| `bus.rs` | bus en mémoire ou Redis |
| `middleware.rs` | `Dowze-Note-Client`, limitation de débit, `Idempotency-Key` |

## Tests

Les tests ont besoin d'un PostgreSQL local, par défaut `postgres://dowze_note@127.0.0.1:55432/postgres`
(modifiable avec `DOWZE_NOTE_TEST_DATABASE_URL`). Chaque test crée sa propre base, puis la supprime.

```sh
cd server
cargo clippy --all-targets -- -D warnings
cargo test                              # 23 tests d'intégration + 6 tests unitaires

# Bout en bout avec le vrai client nb-sync (espace de travail séparé, voir ci-dessous)
cargo build --bin dowze-note-server
cd nb-sync-it && cargo test -- --nocapture
# … dont deux cœurs applicatifs nb-app (traits, texte, pages, annulation, coupure réseau)
./run-app-e2e.sh
DOWZE_NOTE_CONVERGENCE_SECS=60 cargo test -- --nocapture   # variante longue

# Charge
cargo build --release --bins
target/release/loadtest --sockets 200 --rate 50 --duration 60 --notes 40
```

| Fichier | Couverture |
|---|---|
| `tests/sync.rs` | `ops.push` / `ops.result`, livraisons, doublons, `out_of_order` avec `expected_seq`, refus définitif remplacé par une op neutre, lecteur en lecture seule, ops transitoires, présence, `note.revoked`, envoi REST hors ligne, `catch_up_via_rest`, fenêtre de 8 livraisons, renvoi après 10 s |
| `nb-sync-it/tests/convergence.rs` | 3 clients `nb-sync` réels (3 comptes) en édition aléatoire, avec déconnexions, doublons et ops hors ordre injectés, et refus définitifs. Toutes les répliques `nb-model` doivent être identiques à l'état que le serveur reconstruit depuis son journal (instantané + queue, et rejeu complet). |
| `tests/permissions.rs` | matrice propriétaire / éditeur / lecteur / espace / lien public / inconnu, commentaires des lecteurs, rotation du lien, transfert, contrôle d'organisation sur les liens, limite de notes |
| `tests/history.rs` | découpage des versions (10 min, 30 min, effacement de 90 %), états `available` / `locked` / masqué, restauration en copie, compaction, duplication |
| `tests/assets.rs` | déduplication, `hash_mismatch`, URL signées, `Range`, `asset_pending` puis `AssetPersisted`, téléversement par parties avec reprise, plafond de 4 Gio |
| `tests/auth.rs` | OIDC contre un fournisseur simulé (RS256, JWKS, nonce, PKCE des deux côtés), mot de passe, rotation des jetons et révocation de la famille, appareils, export RGPD, suppression différée |
| `tests/rights.rs` | Stripe simulé (client réutilisé, signature, idempotence, grâce, événements hors d'ordre, résiliation et reprise, prorata, remboursement, repli sur l'achat unique) ; App Store (autorité de test générée, chaîne non fiable ou sans marqueurs Apple refusée, API simulée, notifications v2, `appAccountToken`, restauration) ; Google Play (accusé de réception, RTDN authentifié et rejoué, `linkedPurchaseToken`, achat annulé) ; organisations (essai, licence d'opérateur, sièges manuels et concurrence, clé de déploiement, politiques, SSO imposé, SSO OIDC de bout en bout) |
| `tests/calendar_sync.rs` | Google et Microsoft simulés : OAuth + PKCE, adresse du compte, `syncToken` / `410` / `deltaLink`, exceptions de série, 401 → rafraîchissement, rotation du jeton long, `invalid_grant` → `revoked`, canaux et webhooks (jeton, `clientState`, `validationToken`), renouvellement, déconnexion (arrêt du canal, révocation) ; flux ICS (redirection, ETag/304, page HTML, URL chiffrée, SSRF) ; syllabus (bloc `document`, reprise, erreurs, plafond horaire) |
| `tests/services.rs` | mutations LWW, deltas REST et WebSocket, `resync_required`, quotas, tâches IA avec SSE et `Last-Event-ID`, chat, transcription, recherche, facturation (webhooks signés, reçus, parrainage), calendrier, miniatures, idempotence, limitation de débit |

`nb-sync-it` est un espace de travail cargo séparé, pour une raison de dépendances : `nb-store`
lie `rusqlite` 0.42 (`libsqlite3-sys` 0.40), tandis que `sqlx` 0.8 déclare `libsqlite3-sys`
0.30, même sans SQLite activé. Les deux ne peuvent pas cohabiter dans un même graphe. Ce test
lance donc le binaire du serveur dans un processus séparé.

## Phase 4 : Learn, chat, MCP, YouTube, conversions Office

| Module | Contenu |
|---|---|
| `ai/provider.rs` | trait `AiProvider`. `AnthropicProvider` : API Messages en flux SSE, sorties structurées `output_config.format` (schéma JSON, `additionalProperties: false`), outils stricts (`strict: true`), blocs (`text`, `tool_use`, `thinking` + signature) reconstitués puis renvoyés tels quels. La clé vient **uniquement** de `ANTHROPIC_API_KEY`. Modèles : `claude-sonnet-5-5` (qualité), `claude-haiku-5-5` (points clés, actions, notes en direct, explications). Aucun repli côté serveur (`fallbacks`). `MockProvider` : réponses déterministes ou scénarisées, compteur de générations interrompues (tests). |
| `ai/learn.rs` | résumés (longueur `short` / `medium` / `long`), points clés, actions, quiz (1 à 200 questions, difficulté), cartes, textes à trous, « Finish my notes » (transcription obligatoire, texte de l'utilisateur en gras, `add_to_note`), syllabus. Limites : 250 mots au moins pour quiz, cartes et textes à trous, 20 000 mots au plus. Les cartes générées ou importées sont écrites dans **les paquets d'étude de la note** (`Payload::Study` : `CreateDeck` + `CreateCard`, provenance `Generated` / `Imported`) par des ops du réplica serveur 65535, synchronisées comme les autres. |
| `ai/chat.rs` | chat sur une note ou sur la bibliothèque, en SSE (`delta`, `tool_call`, `tool_result`, `citation`, `done`, `error`). `search_notes` est automatique (titres et extraits). `read_note` et `create_note` sont exécutés par le serveur **après approbation**. `open_note`, `start_recording` et `open_learn` sont exécutés par le client après approbation, qui renvoie le résultat. La génération reprend dans le flux du tour `tool_result`. 4 pièces jointes (images) au plus. Annulation par fermeture du flux ou `POST /v1/chat/threads/{id}/cancel` : la requête au modèle est abandonnée et le texte partiel conservé (`cancelled`). |
| `mcp.rs` | serveur MCP avec le SDK officiel **rmcp 3.10** (Streamable HTTP, sans état, réponses JSON) sur `/v1/mcp`. Outils : `search_notes`, `read_note`, `read_summary`, `read_transcript`, `create_note`. OAuth 2.1 : découverte RFC 8414 / RFC 9728, enregistrement dynamique RFC 7591, PKCE S256, consentement dans l'application (`POST /v1/mcp/oauth/consent`) ou par lien e-mail, rotation des jetons longs, révocation. La portée `notes.write` n'est accordée que si l'utilisateur coche l'écriture. |
| `youtube.rs` | import d'une vidéo : note avec la transcription horodatée `[mm:ss]`, indexée pour la recherche. Ordre de préférence : (1) sous-titres officiels par l'API YouTube Data v3 (`DOWZE_NOTE_YOUTUBE_API_KEY` ; le téléchargement exige `DOWZE_NOTE_YOUTUBE_OAUTH_TOKEN` d'un compte autorisé sur la vidéo, si bien que pour une vidéo tierce l'API ne fournit en général pas le texte) ; (2) **audio téléchargé par `yt-dlp` puis transcrit, seulement si `DOWZE_NOTE_YOUTUBE_ALLOW_AUDIO_DOWNLOAD=1` : désactivé par défaut**, car contraire aux conditions de YouTube sans l'accord du titulaire des droits. Sinon, l'import échoue avec `captions_unavailable`. Le contrôle d'organisation `web_clip: false` bloque l'import. |
| `convert.rs` | Word, PowerPoint, Excel, OpenDocument, RTF, CSV → PDF par `soffice --headless --convert-to pdf`, dans un processus isolé : répertoire et profil LibreOffice propres à la tâche, environnement vidé, `setsid` et limites `setrlimit` (CPU, taille de fichier, descripteurs ; mémoire sous Linux), délai avec arrêt du groupe de processus, tailles d'entrée et de sortie maximales, vérification `%PDF`. Préfixe d'isolation facultatif `DOWZE_NOTE_CONVERT_SANDBOX` (`bwrap …`, `firejail …`). Le PDF devient un asset de la note. |
| `transcribe-worker/` | service HTTP séparé (espace de travail à part, car `nb-transcribe` dépend de `rusqlite`, incompatible avec `sqlx`) qui transcrit avec **`nb-transcribe` (whisper.cpp)**. Il expose l'API `audio/transcriptions` en `verbose_json`, utilisée par le serveur via `DOWZE_NOTE_TRANSCRIBE_URL`. |

Nouvelles variables : `DOWZE_NOTE_YOUTUBE_API_KEY`, `DOWZE_NOTE_YOUTUBE_OAUTH_TOKEN`,
`DOWZE_NOTE_YOUTUBE_ALLOW_AUDIO_DOWNLOAD` (défaut `0`), `DOWZE_NOTE_YTDLP_PATH`, `DOWZE_NOTE_SOFFICE_PATH`
(défaut `soffice`), `DOWZE_NOTE_CONVERT_TIMEOUT_SECS` (120), `DOWZE_NOTE_CONVERT_MAX_INPUT_BYTES` (100 Mio),
`DOWZE_NOTE_CONVERT_MAX_OUTPUT_BYTES` (200 Mio), `DOWZE_NOTE_CONVERT_SANDBOX`.

**LibreOffice** n'est pas installé sur la machine de développement (`soffice` introuvable). Les
tests utilisent des convertisseurs factices (scripts shell) pour couvrir :

- le succès (PDF stocké comme asset) ;
- le délai dépassé (processus tué, vérifié par `kill(pid, 0)`) ;
- une sortie qui n'est pas un PDF ;
- le binaire absent (`converter_unavailable`) ;
- les tailles maximales et les formats refusés.

`GET /v1/conversions/capabilities` indique si `soffice` est présent. Pour l'installer :
`brew install --cask libreoffice` (macOS) ou `apt-get install libreoffice-core-nogui` (Debian).
L'image Docker distroless n'inclut pas LibreOffice : il faut une image de travail dédiée.

## Phase 7 : conformité (`compliance.rs`, migration `0070`)

Export RGPD complet (IA, calendrier sans jetons, organisation, droits, journal, contenus binaires
intégrés ou par liens signés), effacement en cascade après 30 jours (stockage objet compris,
espaces partagés transmis au plus ancien membre, pierre tombale anonymisée), journal
`privacy_events`, barrière d'âge `PUT /v1/me/age` (moins de 13 ans sur compte personnel : refus et
effacement immédiat ; mineurs : IA coupée par défaut ; galerie 16+), comptes gérés (SSO,
licence, organisation `education`) avec export et effacement par l'établissement
(`/v1/orgs/{id}/members/{user}/export|erase`, `PUT /v1/orgs/{id}/privacy`), rétention, rejeu des
effacements après restauration (`POST /v1/operator/privacy/replay-deletions`). Documents :
`docs/conformite/`. Tests : `tests/compliance.rs`.

Exigences des magasins (migration `0080`, `tests/store.rs`) : Sign in with Apple natif et Web
(`auth/apple.rs` : nonce haché, relais privé, nom à la première autorisation seulement, jeton de
rafraîchissement chiffré et révoqué), e-mails réels (`mailer.rs` : SMTP, API HTTP, modèles FR / EN
dans `locales/mail/*.ftl`), signalement des réponses de l'IA (`ai/reports.rs` :
`POST /v1/ai/reports`, `GET /v1/ai/reports`, modération `GET|PATCH /v1/operator/ai/reports`).

## Charge (mesures du 13 novembre 2026)

Conditions de mesure :

- Machine : Intel i9-9880H, 8 cœurs et 16 fils, macOS.
- Base : PostgreSQL 17 local, `fsync` et `synchronous_commit` actifs.
- Exécution : serveur en `--release`, dans un processus séparé du générateur.
- Commande : `loadtest --sockets 200 --rate 50 --duration 60 --notes 40`, soit 5 appareils par
  note, chaque op dans son propre `ops.push`, et toutes les livraisons aux pairs accusées.

| Mesure | Valeur |
|---|---|
| Ops acceptées | 602 599 en 60,1 s, soit **10 022 ops/s** ; 0 refus |
| Ops livrées aux pairs | 2 409 911, soit 40 080 ops/s |
| Latence `ops.push` → `ops.result` | **p50 8,1 ms**, p90 15,8 ms, **p99 66,2 ms**, max 255 ms |
| CPU du serveur | **342 %** d'un cœur en moyenne, pic de 374 % sur 5 s, soit environ 21 % de la machine |
| Mémoire du serveur | RSS de 136 Mio en fin de test |
| CPU du générateur | 251 % d'un cœur |

Le temps CPU de PostgreSQL n'est pas compté dans ces chiffres. La latence comprend la validation
`nb-model` et l'écriture durable du lot, une transaction regroupée par note.

## Écarts et limites connus

- **Duplication et restauration de version** : la copie reprend les ops avec leurs identifiants
  d'origine, ce qui préserve l'historique causal. Elle ne réécrit pas les ops sur un réplica
  unique, comme le suggère §5.2. Les appareils reçoivent un nouveau réplica dans la copie.
- **Réplica 0** : il est attribué à l'appareil qui crée la note avec son contenu initial
  (`POST /v1/notes`, ops du site créateur local 0). Le serveur, lui, n'utilise que le réplica
  65535.
- **Commentaires** : ils sont limités à 256 caractères (`offres-quotas.md`), alors que §10
  indique 2 000.
- **`GET /log` après la rétention** : quand les ops demandées ont été supprimées, le morceau
  porte l'instantané qui les remplace (`LogChunk::snapshot`, protocole 2 ; l'en-tête
  `Dowze-Note-Snapshot-Seq` est conservé pour les outils). L'export RGPD (`journal.dowzenote`) aussi.
- **Fenêtres mensuelles des compteurs** : elles sont calculées en UTC, pas dans le fuseau du
  compte.
- **Non testés contre les services réels** : S3/MinIO, Redis, Stripe, Google Calendar,
  Microsoft Graph, l'API Anthropic, et un point de transcription HTTP.
- **Bouchons** : l'ancien chemin `billing` des magasins renvoie « non configuré » ; la
  vérification réelle des achats App Store et Google Play passe par `rights` (phase 6), testée
  contre des simulateurs seulement.
  La vérification DNS des domaines n'a pas de résolveur réel. La reconnaissance d'écriture côté
  serveur répond par un moteur nul.
