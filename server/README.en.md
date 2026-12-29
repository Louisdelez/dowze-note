# Dowze Note server (phase 3)

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

This directory contains the Dowze Note server, written in Rust: axum and tokio, PostgreSQL via sqlx, object storage on disk or S3-compatible, and optional Redis. It implements `docs/specs/api-serveur.md`.

- The architecture and scaling plan are described in `docs/adr/ADR-010-serveur.md`.
- The wire types are shared with the `engine/crates/nb-sync` client through the `engine/crates/nb-proto` crate.
- The `engine/crates/nb-model` model is used for validation, compaction and history.

## Quick start (macOS, without Docker)

```sh
brew install postgresql@17            # once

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

cargo run                             # http://0.0.0.0:8080, database postgres://dowze_note@127.0.0.1:55432/dowze_note
```

Notes:

- `.pgdata/` is ignored by git.
- Migrations (`migrations/*.sql`) are applied at startup.
- On macOS, `LC_ALL=C` avoids the “postmaster became multithreaded during startup” error.

To stop PostgreSQL: `pg_ctl -D .pgdata stop`.

## With Docker

```sh
docker compose -f server/docker-compose.yml up --build
```

This command starts PostgreSQL 17, MinIO (bucket `dowze-note`), Redis and the server. It runs
from the repository root, because the build context includes it.

- The API is served on `:8080`.
- Health and metrics are on `:9090`: `/healthz`, `/readyz`, `/metrics`.

The image is built in multiple stages and runs on a *distroless* base
(`gcr.io/distroless/cc-debian12:nonroot`).

## Configuration (environment variables)

| Variable | Default | Role |
|---|---|---|
| `DATABASE_URL` | `postgres://dowze_note@127.0.0.1:55432/dowze_note` | PostgreSQL |
| `DOWZE_NOTE_BIND` / `DOWZE_NOTE_ADMIN_BIND` | `0.0.0.0:8080` / *(same port)* | API; health and metrics on an internal port |
| `DOWZE_NOTE_PUBLIC_URL` | `http://<bind>` | public URL (signed links, OAuth redirects) |
| `DOWZE_NOTE_SIGNING_SECRET` | *derived, with a warning* | signing of access tokens and presigned URLs |
| `DOWZE_NOTE_DATA_KEY` | *derived, with a warning* | AES-256-GCM key (64 hexadecimal characters) for calendar tokens |
| `DOWZE_NOTE_STORAGE` | `local` | `local` (`DOWZE_NOTE_STORAGE_DIR`) or `s3` (`DOWZE_NOTE_S3_BUCKET`, `_REGION`, `_ENDPOINT`, `_ACCESS_KEY`, `_SECRET_KEY`, `_ALLOW_HTTP`) |
| `DOWZE_NOTE_REDIS_URL` | *absent* | Redis bus between instances; without a value, in-memory bus (single node) |
| `DOWZE_NOTE_OIDC_{APPLE,GOOGLE,MICROSOFT}_CLIENT_ID`, `_CLIENT_SECRET`, `_ISSUER`, `_SCOPES` | — | federated providers; for Apple, `DOWZE_NOTE_OIDC_APPLE_TEAM_ID`, `_KEY_ID`, `_PRIVATE_KEY` (client secret as an ES256 JWT) |
| `DOWZE_NOTE_OAUTH_REDIRECT_PREFIXES` | `http://127.0.0.1,http://localhost,dowze-note://` | accepted native OAuth redirects |
| `DOWZE_NOTE_MIN_CLIENT_VERSIONS` | — | `mac=1.2.0,ios=1.2.0` → `426 client_outdated` |
| `ANTHROPIC_API_KEY` | *absent* | real AI; without a key, demo provider |
| `DOWZE_NOTE_AI_MODEL` / `DOWZE_NOTE_AI_MODEL_CHEAP` | `claude-sonnet-5-5` / `claude-haiku-5-5` | AI models |
| `DOWZE_NOTE_TRANSCRIBE_URL`, `DOWZE_NOTE_TRANSCRIBE_TOKEN` | *absent* | `audio/transcriptions`-compatible endpoint (`verbose_json`); otherwise demo |
| `DOWZE_NOTE_STRIPE_SECRET_KEY`, `DOWZE_NOTE_STRIPE_WEBHOOK_SECRET`, `DOWZE_NOTE_STRIPE_PRICES` | — | web payment (`study:yearly=price_…,…`) |
| `DOWZE_NOTE_FAKE_BILLING` | `0` | fake payment provider, store and calendar (tests, demo) |
| `DOWZE_NOTE_DEFAULT_PLAN` | `free` | `unlimited` for a self-hosted instance without billing |
| `DOWZE_NOTE_MAX_LIVE_EDITORS` / `_VIEWERS` | `50` / `200` | collaborative session limits |
| `DOWZE_NOTE_SNAPSHOT_EVERY_OPS` / `_BYTES` | `10000` / `16 Mio` | compaction thresholds |
| `DOWZE_NOTE_HISTORY_RETENTION_DAYS`, `DOWZE_NOTE_TRASH_RETENTION_DAYS` | `90`, `30` | retention periods |
| `DOWZE_NOTE_RATE_LIMIT_PER_MINUTE` | `600` | requests per minute, per user and per route group |
| `DOWZE_NOTE_JOB_WORKERS` | `4` | workers per job queue (AI, transcription, export) |
| `DOWZE_NOTE_STRIPE_API_BASE`, `DOWZE_NOTE_BILLING_RETURN_URL`, `DOWZE_NOTE_BILLING_GRACE_DAYS` | Stripe API, `<public>/billing`, `7` | phase 6: endpoint (tests), return after Checkout and portal, grace period after a failed payment |
| `DOWZE_NOTE_APPLE_BUNDLE_ID`, `DOWZE_NOTE_APPLE_ROOT_CERTS`, `DOWZE_NOTE_APPLE_ENVIRONMENTS`, `DOWZE_NOTE_APPLE_PRODUCTS` | — | App Store (StoreKit 2): app identifier, Apple root(s) in PEM or as a path (never embedded in the code), accepted environments (`Production`; add `Sandbox`), `produit=plan:période` |
| `DOWZE_NOTE_APPLE_IAP_KEY_ID` | — | identifier (10 characters) of the in-app purchase key, App Store Connect → Users and Access → Integrations → **In-App Purchases** |
| `DOWZE_NOTE_APPLE_IAP_ISSUER_ID` | — | “Issuer ID” (UUID) shown on the same page |
| `DOWZE_NOTE_APPLE_IAP_PRIVATE_KEY` | — | key `SubscriptionKey_<KEY_ID>.p8`: PEM content (literal `\n` are accepted) or file path. All three together enable the App Store Server API: authoritative status, `transaction_id` without JWS, StoreKit 1 restore by identifiers (`/v1/billing/restore` `apple_transaction_ids`). Lookup in production then, on 404, in Sandbox (TestFlight) if `DOWZE_NOTE_APPLE_ENVIRONMENTS` contains `Sandbox`. Without them, only the JWS sent by the app is authoritative |
| `DOWZE_NOTE_APPLE_API_BASE`, `DOWZE_NOTE_APPLE_SANDBOX_API_BASE` | Apple API | endpoints (tests, proxies) |
| `DOWZE_NOTE_GOOGLE_PLAY_PACKAGE`, `DOWZE_NOTE_GOOGLE_PLAY_SERVICE_ACCOUNT`, `DOWZE_NOTE_GOOGLE_PRODUCTS` | — | Google Play: package, service account JSON (or path), `produit[:offre]=plan:période` |
| `DOWZE_NOTE_GOOGLE_RTDN_AUDIENCE`, `DOWZE_NOTE_GOOGLE_RTDN_SERVICE_ACCOUNT` (or `DOWZE_NOTE_GOOGLE_RTDN_TOKEN`) | — | authentication of Pub/Sub push for real-time developer notifications |
| `DOWZE_NOTE_ORG_TRIAL_DAYS`, `DOWZE_NOTE_ORG_TRIAL_SEATS` | `30`, `50` | organization trial at creation |
| `DOWZE_NOTE_OPERATOR_TOKEN` | *absent (API disabled)* | operator API `/v1/operator/*` (volume licenses, manual grants, revocation) |
| `DOWZE_NOTE_CALENDAR_{GOOGLE,MICROSOFT}_CLIENT_ID`, `_CLIENT_SECRET` | *otherwise those of `DOWZE_NOTE_OIDC_*`* | calendar OAuth clients (phase 5); without a value, the old OIDC flow remains in use |
| `DOWZE_NOTE_CALENDAR_MICROSOFT_TENANT` | `common` | Microsoft tenant |
| `DOWZE_NOTE_CALENDAR_WEBHOOK_BASE` | `DOWZE_NOTE_PUBLIC_URL` if it is https | **https** base for Google / Graph webhooks; without it, polling only |
| `DOWZE_NOTE_CALENDAR_SYNC_INTERVAL_SECS`, `DOWZE_NOTE_ICS_POLL_INTERVAL_SECS` | `300`, `1800` | max staleness before reading; ICS feed polling |
| `DOWZE_NOTE_CALENDAR_GOOGLE_API_BASE`, `DOWZE_NOTE_CALENDAR_GRAPH_API_BASE` (+ `_GOOGLE_AUTH_URL`, `_TOKEN_URL`, `_REVOKE_URL`) | public APIs | endpoints (tests, proxies) |
| `DOWZE_NOTE_OIDC_APPLE_BUNDLE_IDS` | — | native Sign in with Apple (`POST /v1/auth/apple/native`): app identifiers accepted as the identity token audience, e.g. `ch.dowzenote.DowzeNote`; `DOWZE_NOTE_OIDC_APPLE_CLIENT_ID` remains the Web Services ID. Refresh tokens encrypted, revoked (`/auth/revoke`) on account deletion and unlinking; server-to-server notifications: `POST /v1/auth/apple/notifications` |
| `DOWZE_NOTE_MAIL_TRANSPORT` | `log` (or inferred) | `log`, `smtp` or `http`; when unset: `smtp` if `DOWZE_NOTE_SMTP_URL`, `http` if `DOWZE_NOTE_MAIL_HTTP_URL`, otherwise log |
| `DOWZE_NOTE_SMTP_URL` | — | `smtps://user:pass@hôte:465` or `smtp://user:pass@hôte:587?tls=required` (mail, rustls TLS) |
| `DOWZE_NOTE_MAIL_HTTP_URL`, `DOWZE_NOTE_MAIL_HTTP_TOKEN`, `DOWZE_NOTE_MAIL_HTTP_FORMAT` | —, —, `resend` | API provider: `resend` (`{from,to,subject,text,html}`, `Authorization: Bearer`) or `postmark` (`X-Postmark-Server-Token`) |
| `DOWZE_NOTE_MAIL_FROM` | `Dowze Note <no-reply@localhost>` | sender; to write to Apple relay addresses, declare that domain with Apple |
| `DOWZE_NOTE_RETENTION_DELETION_GRACE_DAYS`, `_EXPORT_DAYS`, `_JOBS_DAYS`, `_SUPPORT_DAYS`, `_TELEMETRY_DAYS`, `_SESSIONS_DAYS`, `_ORG_AUDIT_DAYS`, `_PRIVACY_EVENTS_DAYS`, `_AI_CHAT_DAYS` | `30`, `7`, `90`, `730`, `90`, `30`, `730`, `2190`, `0` (unlimited) | phase 7: retention periods applied by maintenance (`compliance::sweep`); published by `GET /v1/privacy/retention` |
| `DOWZE_NOTE_AGE_CHILD`, `DOWZE_NOTE_AGE_ADULT`, `DOWZE_NOTE_EXPORT_EMBED_BYTES` | `13`, `16`, `64 Mio` | age gate thresholds; asset bytes embedded in the export archive (beyond that: signed links) |
| `RUST_LOG`, `DOWZE_NOTE_LOG_JSON=1`, `OTEL_EXPORTER_OTLP_ENDPOINT` | — | traces; OTLP export requires the `otel` feature (`cargo build --features otel`) |

## Code organization

| Module | Contents (spec sections) |
|---|---|
| `auth/` | §2: Argon2id passwords, magic link, generic OIDC (Apple, Google, Microsoft), OAuth 2.1 + PKCE, sessions, long-lived token rotation |
| `account.rs` | §2.3: profile, settings, devices, deferred deletion, GDPR export (zip) |
| `entitlements.rs` | §3: table-driven plans, capabilities, atomic per-window counters |
| `library.rs` | §4: full state, per-sequence deltas, idempotent mutations with per-field LWW arbitration |
| `sync/` | §5: per-note actor (`hub.rs`), WebSocket (`ws.rs`), validation (`validate.rs`), compaction (`compact.rs`) |
| `notes.rs` | §5.2: creation with content, replica, log, offline send, snapshot, duplication |
| `assets.rs` | §6: SHA-512, signed URLs, deduplication, multipart, byte ranges |
| `sharing.rs`, `workspaces.rs` | §7 and §8 |
| `history.rs` | §9, §10 (reading comments), §12 (thumbnails, index, full-text search) |
| `ai.rs` | §13: jobs with SSE, study, chat, read-only MCP; Anthropic and fake provider |
| `transcription.rs` | §14 and §15 |
| `calendar.rs`, `billing.rs`, `orgs.rs`, `misc.rs` | §16 to §20 |
| `rights/` | phase 6: **single rights service**. Grants (`entitlement_grants`) from all sources → effective rights per user (`subscriptions`) and per organization (`orgs`). `stripe.rs` (Checkout, portal, proration, cancellation, seats, webhooks), `apple.rs` + `x509.rs` (StoreKit 2 JWS verified up to a root supplied by configuration, App Store Server API, v2 notifications, `appAccountToken`), `google.rs` (`subscriptionsv2`, acknowledgment, RTDN via authenticated Pub/Sub push), `orgadmin.rs` (trial, seats, license keys, OIDC SSO, operator API), `policies.rs` (organization controls). Managed configuration: `docs/mdm/` |
| `calsync/` | §16, phase 5: calendar OAuth (PKCE, encrypted tokens, rotation, revocation), Google (`syncToken`) and Graph (`calendarView/delta`) incremental sync, `events.watch` channels and Graph subscriptions + webhooks, ICS feeds (SSRF), `GET /v1/calendar/changes` log, `POST /v1/calendar/sync`, syllabus extraction |
| `jobs.rs` | PostgreSQL job queue (`for update skip locked`) |
| `bus.rs` | in-memory or Redis bus |
| `middleware.rs` | `Dowze-Note-Client`, rate limiting, `Idempotency-Key` |

## Tests

The tests require a local PostgreSQL, by default `postgres://dowze_note@127.0.0.1:55432/postgres`
(overridable with `DOWZE_NOTE_TEST_DATABASE_URL`). Each test creates its own database, then deletes it.

```sh
cd server
cargo clippy --all-targets -- -D warnings
cargo test                              # 23 integration tests + 6 unit tests

# End to end with the real nb-sync client (separate workspace, see below)
cargo build --bin dowze-note-server
cd nb-sync-it && cargo test -- --nocapture
# … including two nb-app application cores (traits, text, pages, undo, network outage)
./run-app-e2e.sh
DOWZE_NOTE_CONVERGENCE_SECS=60 cargo test -- --nocapture   # long variant

# Load
cargo build --release --bins
target/release/loadtest --sockets 200 --rate 50 --duration 60 --notes 40
```

| File | Coverage |
|---|---|
| `tests/sync.rs` | `ops.push` / `ops.result`, deliveries, duplicates, `out_of_order` with `expected_seq`, permanent rejection replaced by a neutral op, read-only reader, transient ops, presence, `note.revoked`, offline REST send, `catch_up_via_rest`, 8-delivery window, resend after 10 s |
| `nb-sync-it/tests/convergence.rs` | 3 real `nb-sync` clients (3 accounts) editing randomly, with injected disconnects, duplicates and out-of-order ops, and permanent rejections. All `nb-model` replicas must be identical to the state the server reconstructs from its log (snapshot + tail, and full replay). |
| `tests/permissions.rs` | owner / editor / reader / space / public link / unknown matrix, reader comments, link rotation, transfer, organization control over links, note limit |
| `tests/history.rs` | version splitting (10 min, 30 min, 90 % erasure), `available` / `locked` / hidden states, restore as copy, compaction, duplication |
| `tests/assets.rs` | deduplication, `hash_mismatch`, signed URLs, `Range`, `asset_pending` then `AssetPersisted`, resumable multipart upload, 4 GiB cap |
| `tests/auth.rs` | OIDC against a simulated provider (RS256, JWKS, nonce, PKCE on both sides), password, token rotation and family revocation, devices, GDPR export, deferred deletion |
| `tests/rights.rs` | simulated Stripe (reused client, signature, idempotency, grace, out-of-order events, cancellation and resumption, proration, refund, fallback to one-time purchase); App Store (generated test authority, untrusted chain or chain without Apple markers rejected, simulated API, v2 notifications, `appAccountToken`, restore); Google Play (acknowledgment, authenticated and replayed RTDN, `linkedPurchaseToken`, canceled purchase); organizations (trial, operator license, manual seats and concurrency, deployment key, policies, enforced SSO, end-to-end OIDC SSO) |
| `tests/calendar_sync.rs` | simulated Google and Microsoft: OAuth + PKCE, account address, `syncToken` / `410` / `deltaLink`, series exceptions, 401 → refresh, long token rotation, `invalid_grant` → `revoked`, channels and webhooks (token, `clientState`, `validationToken`), renewal, disconnection (channel stop, revocation); ICS feeds (redirect, ETag/304, HTML page, encrypted URL, SSRF); syllabus (`document` block, resume, errors, hourly cap) |
| `tests/services.rs` | LWW mutations, REST and WebSocket deltas, `resync_required`, quotas, AI jobs with SSE and `Last-Event-ID`, chat, transcription, search, billing (signed webhooks, receipts, referrals), calendar, thumbnails, idempotency, rate limiting |

`nb-sync-it` is a separate Cargo workspace, for a dependency reason: `nb-store`
links `rusqlite` 0.42 (`libsqlite3-sys` 0.40), while `sqlx` 0.8 declares `libsqlite3-sys`
0.30, even with SQLite disabled. The two cannot coexist in the same graph. This test
therefore launches the server binary in a separate process.

## Phase 4: Learn, chat, MCP, YouTube, Office conversions

| Module | Contents |
|---|---|
| `ai/provider.rs` | `AiProvider` trait. `AnthropicProvider`: Messages API over SSE, structured outputs `output_config.format` (JSON schema, `additionalProperties: false`), strict tools (`strict: true`), blocks (`text`, `tool_use`, `thinking` + signature) reconstructed then sent back as-is. The key comes **only** from `ANTHROPIC_API_KEY`. Models: `claude-sonnet-5-5` (quality), `claude-haiku-5-5` (key points, actions, live notes, explanations). No server-side fallback (`fallbacks`). `MockProvider`: deterministic or scripted responses, interrupted-generation counter (tests). |
| `ai/learn.rs` | summaries (length `short` / `medium` / `long`), key points, actions, quiz (1 to 200 questions, difficulty), flashcards, cloze texts, “Finish my notes” (transcript required, user text in bold, `add_to_note`), syllabus. Limits: at least 250 words for quiz, flashcards and cloze texts, at most 20 000 words. Generated or imported flashcards are written into **the note's study decks** (`Payload::Study`: `CreateDeck` + `CreateCard`, origin `Generated` / `Imported`) by ops from server replica 65535, synchronized like the others. |
| `ai/chat.rs` | chat about a note or the library, over SSE (`delta`, `tool_call`, `tool_result`, `citation`, `done`, `error`). `search_notes` is automatic (titles and snippets). `read_note` and `create_note` are executed by the server **after approval**. `open_note`, `start_recording` and `open_learn` are executed by the client after approval, which returns the result. Generation resumes in the stream of the `tool_result` turn. At most 4 attachments (images). Cancellation by closing the stream or `POST /v1/chat/threads/{id}/cancel`: the model request is abandoned and the partial text kept (`cancelled`). |
| `mcp.rs` | MCP server using the official **rmcp 3.10** SDK (Streamable HTTP, stateless, JSON responses) on `/v1/mcp`. Tools: `search_notes`, `read_note`, `read_summary`, `read_transcript`, `create_note`. OAuth 2.1: RFC 8414 / RFC 9728 discovery, RFC 7591 dynamic registration, PKCE S256, consent in the app (`POST /v1/mcp/oauth/consent`) or via email link, long-lived token rotation, revocation. The `notes.write` scope is granted only if the user ticks write access. |
| `youtube.rs` | video import: a note with timestamped `[mm:ss]` transcript, indexed for search. Order of preference: (1) official captions via the YouTube Data v3 API (`DOWZE_NOTE_YOUTUBE_API_KEY`; downloading requires `DOWZE_NOTE_YOUTUBE_OAUTH_TOKEN` from an account authorized for the video, so for a third-party video the API generally does not provide the text); (2) **audio downloaded with `yt-dlp` then transcribed, only if `DOWZE_NOTE_YOUTUBE_ALLOW_AUDIO_DOWNLOAD=1`: disabled by default**, as it violates YouTube's terms without the rights holder's consent. Otherwise the import fails with `captions_unavailable`. The organization control `web_clip: false` blocks the import. |
| `convert.rs` | Word, PowerPoint, Excel, OpenDocument, RTF, CSV → PDF via `soffice --headless --convert-to pdf`, in an isolated process: per-job LibreOffice directory and profile, cleared environment, `setsid` and `setrlimit` limits (CPU, file size, descriptors; memory on Linux), timeout with process-group kill, maximum input and output sizes, `%PDF` check. Optional isolation prefix `DOWZE_NOTE_CONVERT_SANDBOX` (`bwrap …`, `firejail …`). The PDF becomes a note asset. |
| `transcribe-worker/` | separate HTTP service (its own workspace, because `nb-transcribe` depends on `rusqlite`, which is incompatible with `sqlx`) that transcribes with **`nb-transcribe` (whisper.cpp)**. It exposes the `audio/transcriptions` API in `verbose_json`, used by the server via `DOWZE_NOTE_TRANSCRIBE_URL`. |

New variables: `DOWZE_NOTE_YOUTUBE_API_KEY`, `DOWZE_NOTE_YOUTUBE_OAUTH_TOKEN`,
`DOWZE_NOTE_YOUTUBE_ALLOW_AUDIO_DOWNLOAD` (default `0`), `DOWZE_NOTE_YTDLP_PATH`, `DOWZE_NOTE_SOFFICE_PATH`
(default `soffice`), `DOWZE_NOTE_CONVERT_TIMEOUT_SECS` (120), `DOWZE_NOTE_CONVERT_MAX_INPUT_BYTES` (100 Mio),
`DOWZE_NOTE_CONVERT_MAX_OUTPUT_BYTES` (200 Mio), `DOWZE_NOTE_CONVERT_SANDBOX`.

**LibreOffice** is not installed on the development machine (`soffice` not found). The
tests use fake converters (shell scripts) to cover:

- success (PDF stored as an asset);
- timeout (process killed, verified with `kill(pid, 0)`);
- output that is not a PDF;
- missing binary (`converter_unavailable`);
- maximum sizes and rejected formats.

`GET /v1/conversions/capabilities` indicates whether `soffice` is present. To install it:
`brew install --cask libreoffice` (macOS) or `apt-get install libreoffice-core-nogui` (Debian).
The distroless Docker image does not include LibreOffice: a dedicated working image is needed.

## Phase 7: compliance (`compliance.rs`, migration `0070`)

Full GDPR export (AI, calendar without tokens, organization, rights, log, binary contents
embedded or via signed links), cascading erasure after 30 days (including object storage,
shared spaces transferred to the oldest member, anonymized tombstone), `privacy_events`
log, age gate `PUT /v1/me/age` (under 13 on a personal account: refusal and immediate
erasure; minors: AI off by default; gallery 16+), managed accounts (SSO, license,
`education` organization) with export and erasure by the institution
(`/v1/orgs/{id}/members/{user}/export|erase`, `PUT /v1/orgs/{id}/privacy`), retention, replay of
erasures after restore (`POST /v1/operator/privacy/replay-deletions`). Documents:
`docs/conformite/`. Tests: `tests/compliance.rs`.

Store requirements (migration `0080`, `tests/store.rs`): native and Web Sign in with Apple
(`auth/apple.rs`: hashed nonce, private relay, name only on first authorization, encrypted
and revoked refresh token), real emails (`mailer.rs`: SMTP, HTTP API, FR / EN templates
in `locales/mail/*.ftl`), reporting of AI responses (`ai/reports.rs`:
`POST /v1/ai/reports`, `GET /v1/ai/reports`, moderation `GET|PATCH /v1/operator/ai/reports`).

## Load (measurements of 13 November 2026)

Measurement conditions:

- Machine: Intel i9-9880H, 8 cores and 16 threads, macOS.
- Database: local PostgreSQL 17, `fsync` and `synchronous_commit` enabled.
- Run: server in `--release`, in a process separate from the generator.
- Command: `loadtest --sockets 200 --rate 50 --duration 60 --notes 40`, i.e. 5 devices per
  note, each op in its own `ops.push`, and all peer deliveries acknowledged.

| Measurement | Value |
|---|---|
| Accepted ops | 602 599 in 60,1 s, i.e. **10 022 ops/s**; 0 rejections |
| Ops delivered to peers | 2 409 911, i.e. 40 080 ops/s |
| Latency `ops.push` → `ops.result` | **p50 8,1 ms**, p90 15,8 ms, **p99 66,2 ms**, max 255 ms |
| Server CPU | **342 %** of one core on average, peak of 374 % over 5 s, i.e. about 21 % of the machine |
| Server memory | 136 MiB RSS at the end of the test |
| Generator CPU | 251 % of one core |

PostgreSQL CPU time is not counted in these figures. Latency includes `nb-model` validation
and the durable batch write, one grouped transaction per note.

## Known deviations and limits

- **Duplication and version restore**: the copy reuses the ops with their original identifiers,
  which preserves causal history. It does not rewrite the ops onto a single replica,
  as §5.2 suggests. Devices receive a new replica in the copy.
- **Replica 0**: it is assigned to the device that creates the note with its initial content
  (`POST /v1/notes`, ops from local creator site 0). The server uses only replica
  65535.
- **Comments**: limited to 256 characters (`offres-quotas.md`), whereas §10
  states 2 000.
- **`GET /log` after retention**: when the requested ops have been deleted, the chunk
  carries the snapshot that replaces them (`LogChunk::snapshot`, protocol 2; the
  `Dowze-Note-Snapshot-Seq` header is kept for tools). The GDPR export (`journal.dowzenote`) too.
- **Monthly counter windows**: calculated in UTC, not in the account's time zone.
- **Not tested against real services**: S3/MinIO, Redis, Stripe, Google Calendar,
  Microsoft Graph, the Anthropic API, and an HTTP transcription endpoint.
- **Stubs**: the legacy `billing` path for stores returns “not configured”; real
  verification of App Store and Google Play purchases goes through `rights` (phase 6), tested
  only against simulators.
  Domain DNS verification has no real resolver. Server-side handwriting recognition answers with a null engine.
