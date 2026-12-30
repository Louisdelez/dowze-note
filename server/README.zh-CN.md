# Dowze Note 服务器（阶段 3）

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

本目录包含用 Rust 编写的 Dowze Note 服务器：axum 与 tokio，通过 sqlx 使用 PostgreSQL，本地磁盘或兼容 S3 的对象存储，以及可选的 Redis。它实现了 `docs/specs/api-serveur.md`。

- 架构与扩容计划见 `docs/adr/ADR-010-serveur.md`。
- 线路类型通过 `engine/crates/nb-proto` crate 与客户端 `engine/crates/nb-sync` 共享。
- `engine/crates/nb-model` 模型用于校验、压缩和历史记录。

## 快速开始（macOS，无需 Docker）

```sh
brew install postgresql@17            # 一次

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

cargo run                             # http://0.0.0.0:8080，数据库 postgres://dowze_note@127.0.0.1:55432/dowze_note
```

说明：

- `.pgdata/` 已被 git 忽略。
- 迁移（`migrations/*.sql`）在启动时应用。
- 在 macOS 上，`LC_ALL=C` 可避免 “postmaster became multithreaded during startup” 错误。

停止 PostgreSQL：`pg_ctl -D .pgdata stop`。

## 使用 Docker

```sh
docker compose -f server/docker-compose.yml up --build
```

该命令启动 PostgreSQL 17、MinIO（存储桶 `dowze-note`）、Redis 和服务器。需从仓库根目录
执行，因为构建上下文包含整个仓库。

- API 服务于 `:8080`。
- 健康检查与指标在 `:9090`：`/healthz`、`/readyz`、`/metrics`。

镜像采用多阶段构建，运行在 *distroless* 基础镜像
（`gcr.io/distroless/cc-debian12:nonroot`）上。

## 配置（环境变量）

| 变量 | 默认值 | 作用 |
|---|---|---|
| `DATABASE_URL` | `postgres://dowze_note@127.0.0.1:55432/dowze_note` | PostgreSQL |
| `DOWZE_NOTE_BIND` / `DOWZE_NOTE_ADMIN_BIND` | `0.0.0.0:8080` / *（同一端口）* | API；健康检查与指标使用内部端口 |
| `DOWZE_NOTE_PUBLIC_URL` | `http://<bind>` | 公共 URL（签名链接、OAuth 重定向） |
| `DOWZE_NOTE_SIGNING_SECRET` | *派生，带警告* | 访问令牌和预签名 URL 的签名 |
| `DOWZE_NOTE_DATA_KEY` | *派生，带警告* | 日历令牌的 AES-256-GCM 密钥（64 个十六进制字符） |
| `DOWZE_NOTE_STORAGE` | `local` | `local`（`DOWZE_NOTE_STORAGE_DIR`）或 `s3`（`DOWZE_NOTE_S3_BUCKET`、`_REGION`、`_ENDPOINT`、`_ACCESS_KEY`、`_SECRET_KEY`、`_ALLOW_HTTP`） |
| `DOWZE_NOTE_REDIS_URL` | *未设置* | 实例间 Redis 总线；未设置时使用内存总线（单节点） |
| `DOWZE_NOTE_OIDC_{APPLE,GOOGLE,MICROSOFT}_CLIENT_ID`, `_CLIENT_SECRET`, `_ISSUER`, `_SCOPES` | — | 联邦身份提供商；对于 Apple，还需要 `DOWZE_NOTE_OIDC_APPLE_TEAM_ID`、`_KEY_ID`、`_PRIVATE_KEY`（客户端密钥为 ES256 JWT） |
| `DOWZE_NOTE_OAUTH_REDIRECT_PREFIXES` | `http://127.0.0.1,http://localhost,dowze-note://` | 接受的本地 OAuth 重定向 |
| `DOWZE_NOTE_MIN_CLIENT_VERSIONS` | — | `mac=1.2.0,ios=1.2.0` → `426 client_outdated` |
| `ANTHROPIC_API_KEY` | *未设置* | 真实 AI；无密钥时使用演示提供商 |
| `DOWZE_NOTE_AI_MODEL` / `DOWZE_NOTE_AI_MODEL_CHEAP` | `claude-sonnet-5-5` / `claude-haiku-5-5` | AI 模型 |
| `DOWZE_NOTE_TRANSCRIBE_URL`, `DOWZE_NOTE_TRANSCRIBE_TOKEN` | *未设置* | 兼容 `audio/transcriptions` 的端点（`verbose_json`）；否则使用演示 |
| `DOWZE_NOTE_STRIPE_SECRET_KEY`, `DOWZE_NOTE_STRIPE_WEBHOOK_SECRET`, `DOWZE_NOTE_STRIPE_PRICES` | — | Web 支付（`study:yearly=price_…,…`） |
| `DOWZE_NOTE_FAKE_BILLING` | `0` | 模拟支付提供商、商店和日历（测试、演示） |
| `DOWZE_NOTE_DEFAULT_PLAN` | `free` | 自托管且不计费的实例使用 `unlimited` |
| `DOWZE_NOTE_MAX_LIVE_EDITORS` / `_VIEWERS` | `50` / `200` | 协作会话上限 |
| `DOWZE_NOTE_SNAPSHOT_EVERY_OPS` / `_BYTES` | `10000` / `16 Mio` | 压缩阈值 |
| `DOWZE_NOTE_HISTORY_RETENTION_DAYS`, `DOWZE_NOTE_TRASH_RETENTION_DAYS` | `90`, `30` | 保留期限 |
| `DOWZE_NOTE_RATE_LIMIT_PER_MINUTE` | `600` | 每分钟、每用户、每路由组的请求数 |
| `DOWZE_NOTE_JOB_WORKERS` | `4` | 每个任务队列的工作线程数（AI、转录、导出） |
| `DOWZE_NOTE_STRIPE_API_BASE`, `DOWZE_NOTE_BILLING_RETURN_URL`, `DOWZE_NOTE_BILLING_GRACE_DAYS` | Stripe API, `<public>/billing`, `7` | 阶段 6：端点（测试）、Checkout 与门户之后的返回、支付失败后的宽限期 |
| `DOWZE_NOTE_APPLE_BUNDLE_ID`, `DOWZE_NOTE_APPLE_ROOT_CERTS`, `DOWZE_NOTE_APPLE_ENVIRONMENTS`, `DOWZE_NOTE_APPLE_PRODUCTS` | — | App Store（StoreKit 2）：应用标识符、PEM 或路径形式的 Apple 根证书（绝不硬编码进代码）、接受的环境（`Production`；如需则添加 `Sandbox`）、`produit=plan:période` |
| `DOWZE_NOTE_APPLE_IAP_KEY_ID` | — | 内购密钥的标识符（10 个字符），App Store Connect → 用户和访问 → 集成 → **App 内购买项目** |
| `DOWZE_NOTE_APPLE_IAP_ISSUER_ID` | — | 同一页面上显示的 “Issuer ID”（UUID） |
| `DOWZE_NOTE_APPLE_IAP_PRIVATE_KEY` | — | 密钥 `SubscriptionKey_<KEY_ID>.p8`：PEM 内容（可接受字面量 `\n`）或文件路径。三者同时提供时启用 App Store Server API：具有权威性的状态、无需 JWS 的 `transaction_id`、按标识符的 StoreKit 1 恢复（`/v1/billing/restore` 的 `apple_transaction_ids`）。先在生产环境查询，遇到 404 时若 `DOWZE_NOTE_APPLE_ENVIRONMENTS` 包含 `Sandbox` 则在 Sandbox（TestFlight）查询。未提供时，仅以应用发送的 JWS 为准 |
| `DOWZE_NOTE_APPLE_API_BASE`, `DOWZE_NOTE_APPLE_SANDBOX_API_BASE` | Apple API | 端点（测试、代理） |
| `DOWZE_NOTE_GOOGLE_PLAY_PACKAGE`, `DOWZE_NOTE_GOOGLE_PLAY_SERVICE_ACCOUNT`, `DOWZE_NOTE_GOOGLE_PRODUCTS` | — | Google Play：包名、服务账号 JSON（或路径）、`produit[:offre]=plan:période` |
| `DOWZE_NOTE_GOOGLE_RTDN_AUDIENCE`, `DOWZE_NOTE_GOOGLE_RTDN_SERVICE_ACCOUNT` (或 `DOWZE_NOTE_GOOGLE_RTDN_TOKEN`) | — | 实时开发者通知的 Pub/Sub 推送认证 |
| `DOWZE_NOTE_ORG_TRIAL_DAYS`, `DOWZE_NOTE_ORG_TRIAL_SEATS` | `30`, `50` | 创建时的组织试用 |
| `DOWZE_NOTE_OPERATOR_TOKEN` | *未设置（API 禁用）* | 运营方 API `/v1/operator/*`（批量许可、手动授予、撤销） |
| `DOWZE_NOTE_CALENDAR_{GOOGLE,MICROSOFT}_CLIENT_ID`, `_CLIENT_SECRET` | *否则使用 `DOWZE_NOTE_OIDC_*` 中的值* | 日历 OAuth 客户端（阶段 5）；未设置时仍使用旧的 OIDC 流程 |
| `DOWZE_NOTE_CALENDAR_MICROSOFT_TENANT` | `common` | Microsoft 租户 |
| `DOWZE_NOTE_CALENDAR_WEBHOOK_BASE` | 若 `DOWZE_NOTE_PUBLIC_URL` 为 https 则取该值 | Google / Graph webhook 的 **https** 基地址；未设置时仅轮询 |
| `DOWZE_NOTE_CALENDAR_SYNC_INTERVAL_SECS`, `DOWZE_NOTE_ICS_POLL_INTERVAL_SECS` | `300`, `1800` | 读取前的最大陈旧时间；ICS 订阅源轮询 |
| `DOWZE_NOTE_CALENDAR_GOOGLE_API_BASE`, `DOWZE_NOTE_CALENDAR_GRAPH_API_BASE` (+ `_GOOGLE_AUTH_URL`, `_TOKEN_URL`, `_REVOKE_URL`) | 公共 API | 端点（测试、代理） |
| `DOWZE_NOTE_OIDC_APPLE_BUNDLE_IDS` | — | 原生 Sign in with Apple（`POST /v1/auth/apple/native`）：接受为身份令牌受众的应用标识符，例如 `ch.dowzenote.DowzeNote`；`DOWZE_NOTE_OIDC_APPLE_CLIENT_ID` 仍为 Web 的 Services ID。刷新令牌加密存储，在删除账户和解除关联时撤销（`/auth/revoke`）；服务器到服务器通知：`POST /v1/auth/apple/notifications` |
| `DOWZE_NOTE_MAIL_TRANSPORT` | `log`（或自动推断） | `log`、`smtp` 或 `http`；未设置时：有 `DOWZE_NOTE_SMTP_URL` 则 `smtp`，有 `DOWZE_NOTE_MAIL_HTTP_URL` 则 `http`，否则输出到日志 |
| `DOWZE_NOTE_SMTP_URL` | — | `smtps://user:pass@hôte:465` 或 `smtp://user:pass@hôte:587?tls=required`（邮件，TLS 使用 rustls） |
| `DOWZE_NOTE_MAIL_HTTP_URL`, `DOWZE_NOTE_MAIL_HTTP_TOKEN`, `DOWZE_NOTE_MAIL_HTTP_FORMAT` | —, —, `resend` | API 邮件提供商：`resend`（`{from,to,subject,text,html}`, `Authorization: Bearer`）或 `postmark`（`X-Postmark-Server-Token`） |
| `DOWZE_NOTE_MAIL_FROM` | `Dowze Note <no-reply@localhost>` | 发件人；若要发送到 Apple 中继地址，需在 Apple 处声明该域名 |
| `DOWZE_NOTE_RETENTION_DELETION_GRACE_DAYS`, `_EXPORT_DAYS`, `_JOBS_DAYS`, `_SUPPORT_DAYS`, `_TELEMETRY_DAYS`, `_SESSIONS_DAYS`, `_ORG_AUDIT_DAYS`, `_PRIVACY_EVENTS_DAYS`, `_AI_CHAT_DAYS` | `30`, `7`, `90`, `730`, `90`, `30`, `730`, `2190`, `0`（无限制） | 阶段 7：由维护任务应用的保留期限（`compliance::sweep`）；由 `GET /v1/privacy/retention` 发布 |
| `DOWZE_NOTE_AGE_CHILD`, `DOWZE_NOTE_AGE_ADULT`, `DOWZE_NOTE_EXPORT_EMBED_BYTES` | `13`, `16`, `64 Mio` | 年龄门槛；导出档案中嵌入的资源字节数（超出部分：签名链接） |
| `RUST_LOG`, `DOWZE_NOTE_LOG_JSON=1`, `OTEL_EXPORTER_OTLP_ENDPOINT` | — | 链路追踪；OTLP 导出需要 `otel` 功能（`cargo build --features otel`） |

## 代码组织

| 模块 | 内容（规范章节） |
|---|---|
| `auth/` | 第 2 节：Argon2id 密码、魔法链接、通用 OIDC（Apple、Google、Microsoft）、OAuth 2.1 + PKCE、会话、长期令牌轮换 |
| `account.rs` | 第 2.3 节：个人资料、设置、设备、延迟删除、GDPR 导出（zip） |
| `entitlements.rs` | 第 3 节：表驱动的方案、能力、按窗口的原子计数器 |
| `library.rs` | 第 4 节：完整状态、按序列的增量、带按字段 LWW 仲裁的幂等变更 |
| `sync/` | 第 5 节：每条笔记一个 actor（`hub.rs`）、WebSocket（`ws.rs`）、校验（`validate.rs`）、压缩（`compact.rs`） |
| `notes.rs` | 第 5.2 节：带内容创建、副本、日志、离线发送、快照、复制 |
| `assets.rs` | 第 6 节：SHA-512、签名 URL、去重、分片、字节范围 |
| `sharing.rs`, `workspaces.rs` | 第 7 节和第 8 节 |
| `history.rs` | 第 9 节、第 10 节（读取批注）、第 12 节（缩略图、索引、全文搜索） |
| `ai.rs` | 第 13 节：带 SSE 的任务、学习、聊天、只读 MCP；Anthropic 与模拟提供商 |
| `transcription.rs` | 第 14 节和第 15 节 |
| `calendar.rs`, `billing.rs`, `orgs.rs`, `misc.rs` | 第 16 至 20 节 |
| `rights/` | 阶段 6：**统一的权益服务**。来自所有来源的授予（`entitlement_grants`）→ 按用户（`subscriptions`）和按组织（`orgs`）计算生效权益。`stripe.rs`（Checkout、门户、按比例计费、取消、席位、webhook）、`apple.rs` + `x509.rs`（StoreKit 2 JWS 验证至配置提供的根证书、App Store Server API、v2 通知、`appAccountToken`）、`google.rs`（`subscriptionsv2`、确认、通过已认证 Pub/Sub 推送的 RTDN）、`orgadmin.rs`（试用、席位、许可证密钥、OIDC SSO、运营方 API）、`policies.rs`（组织控制）。托管配置：`docs/mdm/` |
| `calsync/` | 第 16 节，阶段 5：日历 OAuth（PKCE、加密令牌、轮换、撤销）、Google（`syncToken`）和 Graph（`calendarView/delta`）增量同步、`events.watch` 通道和 Graph 订阅 + webhook、ICS 订阅源（SSRF）、`GET /v1/calendar/changes` 日志、`POST /v1/calendar/sync`、教学大纲提取 |
| `jobs.rs` | PostgreSQL 任务队列（`for update skip locked`） |
| `bus.rs` | 内存或 Redis 总线 |
| `middleware.rs` | `Dowze-Note-Client`、速率限制、`Idempotency-Key` |

## 测试

测试需要本地 PostgreSQL，默认 `postgres://dowze_note@127.0.0.1:55432/postgres`
（可通过 `DOWZE_NOTE_TEST_DATABASE_URL` 修改）。每个测试创建自己的数据库，随后将其删除。

```sh
cd server
cargo clippy --all-targets -- -D warnings
cargo test                              # 23 个集成测试 + 6 个单元测试

# 使用真实 nb-sync 客户端的端到端测试（独立工作区，见下文）
cargo build --bin dowze-note-server
cd nb-sync-it && cargo test -- --nocapture
# ……其中包括两个 nb-app 应用核心（trait、文本、页面、撤销、网络中断）
./run-app-e2e.sh
DOWZE_NOTE_CONVERGENCE_SECS=60 cargo test -- --nocapture   # 长时间版本

# 负载
cargo build --release --bins
target/release/loadtest --sockets 200 --rate 50 --duration 60 --notes 40
```

| 文件 | 覆盖范围 |
|---|---|
| `tests/sync.rs` | `ops.push` / `ops.result`、投递、重复、带 `expected_seq` 的 `out_of_order`、永久拒绝被中性 op 替换、只读读者、瞬态 op、在线状态、`note.revoked`、离线 REST 发送、`catch_up_via_rest`、8 次投递窗口、10 s 后重发 |
| `nb-sync-it/tests/convergence.rs` | 3 个真实的 `nb-sync` 客户端（3 个账户）随机编辑，注入断线、重复和乱序 op，以及永久拒绝。所有 `nb-model` 副本必须与服务器从其日志重建的状态一致（快照 + 尾部，以及完整重放）。 |
| `tests/permissions.rs` | 所有者 / 编辑者 / 阅读者 / 空间 / 公共链接 / 未知的权限矩阵、阅读者批注、链接轮换、转让、针对链接的组织控制、笔记数量限制 |
| `tests/history.rs` | 版本切分（10 min、30 min、90 % 擦除）、`available` / `locked` / 隐藏状态、以副本方式恢复、压缩、复制 |
| `tests/assets.rs` | 去重、`hash_mismatch`、签名 URL、`Range`、`asset_pending` 之后 `AssetPersisted`、可断点续传的分片上传、4 GiB 上限 |
| `tests/auth.rs` | 针对模拟提供商的 OIDC（RS256、JWKS、nonce、双向 PKCE）、密码、令牌轮换与令牌族撤销、设备、GDPR 导出、延迟删除 |
| `tests/rights.rs` | 模拟 Stripe（复用客户端、签名、幂等、宽限期、乱序事件、取消与恢复、按比例计费、退款、回退到一次性购买）；App Store（生成的测试证书授权机构、拒绝不受信任或缺少 Apple 标记的证书链、模拟 API、v2 通知、`appAccountToken`、恢复）；Google Play（确认、已认证且可重放的 RTDN、`linkedPurchaseToken`、已取消的购买）；组织（试用、运营方许可证、手动席位与并发、部署密钥、策略、强制 SSO、端到端 OIDC SSO） |
| `tests/calendar_sync.rs` | 模拟 Google 和 Microsoft：OAuth + PKCE、账户地址、`syncToken` / `410` / `deltaLink`、重复事件例外、401 → 刷新、长期令牌轮换、`invalid_grant` → `revoked`、通道与 webhook（令牌、`clientState`、`validationToken`）、续期、断开连接（停止通道、撤销）；ICS 订阅源（重定向、ETag/304、HTML 页面、加密 URL、SSRF）；教学大纲（`document` 块、续传、错误、每小时上限） |
| `tests/services.rs` | LWW 变更、REST 与 WebSocket 增量、`resync_required`、配额、带 SSE 和 `Last-Event-ID` 的 AI 任务、聊天、转录、搜索、计费（签名 webhook、收据、推荐）、日历、缩略图、幂等、速率限制 |

`nb-sync-it` 是独立的 Cargo 工作区，原因是依赖冲突：`nb-store`
链接 `rusqlite` 0.42（`libsqlite3-sys` 0.40），而 `sqlx` 0.8 声明的是 `libsqlite3-sys`
0.30，即使未启用 SQLite 也是如此。两者无法共存于同一依赖图中。因此该测试会在独立进程中
启动服务器二进制。

## 阶段 4：Learn、聊天、MCP、YouTube、Office 转换

| 模块 | 内容 |
|---|---|
| `ai/provider.rs` | `AiProvider` trait。`AnthropicProvider`：SSE 流式的 Messages API、结构化输出 `output_config.format`（JSON 模式、`additionalProperties: false`）、严格工具（`strict: true`）、块（`text`、`tool_use`、`thinking` + 签名）重建后原样回传。密钥**仅**来自 `ANTHROPIC_API_KEY`。模型：`claude-sonnet-5-5`（质量）、`claude-haiku-5-5`（要点、操作、实时笔记、解释）。服务端不做回退（`fallbacks`）。`MockProvider`：确定性或脚本化响应、被中断生成计数器（测试）。 |
| `ai/learn.rs` | 摘要（长度 `short` / `medium` / `long`）、要点、操作、测验（1 至 200 题，难度）、记忆卡片、完形填空、“Finish my notes”（必须有转录，用户文本加粗，`add_to_note`）、教学大纲。限制：测验、卡片和完形填空至少 250 词，最多 20 000 词。生成或导入的卡片通过服务器副本 65535 的 ops 写入**笔记的学习牌组**（`Payload::Study`：`CreateDeck` + `CreateCard`，来源 `Generated` / `Imported`），与其他内容一样同步。 |
| `ai/chat.rs` | 针对某条笔记或整个笔记库的聊天，使用 SSE（`delta`、`tool_call`、`tool_result`、`citation`、`done`、`error`）。`search_notes` 自动执行（标题和摘要片段）。`read_note` 和 `create_note` 在**获得批准后**由服务器执行。`open_note`、`start_recording` 和 `open_learn` 在获得批准后由客户端执行，并将结果返回。生成会在 `tool_result` 回合的流中继续。最多 4 个附件（图片）。通过关闭流或 `POST /v1/chat/threads/{id}/cancel` 取消：模型请求被放弃，已生成的部分文本保留（`cancelled`）。 |
| `mcp.rs` | 使用官方 **rmcp 3.10** SDK 的 MCP 服务器（Streamable HTTP、无状态、JSON 响应），挂载于 `/v1/mcp`。工具：`search_notes`、`read_note`、`read_summary`、`read_transcript`、`create_note`。OAuth 2.1：RFC 8414 / RFC 9728 发现、RFC 7591 动态注册、PKCE S256、在应用内同意（`POST /v1/mcp/oauth/consent`）或通过邮件链接同意、长期令牌轮换、撤销。仅当用户勾选写入时，才授予 `notes.write` 权限范围。 |
| `youtube.rs` | 视频导入：生成带 `[mm:ss]` 时间戳转录的笔记，并为搜索建立索引。优先顺序：(1) 通过 YouTube Data v3 API 获取官方字幕（`DOWZE_NOTE_YOUTUBE_API_KEY`；下载需要对该视频有权限的账户的 `DOWZE_NOTE_YOUTUBE_OAUTH_TOKEN`，因此对于第三方视频，API 通常不提供文本）；(2) **仅在 `DOWZE_NOTE_YOUTUBE_ALLOW_AUDIO_DOWNLOAD=1` 时，用 `yt-dlp` 下载音频再转录：默认禁用**，因为在未经权利人同意的情况下这违反 YouTube 条款。否则导入以 `captions_unavailable` 失败。组织控制项 `web_clip: false` 会阻止导入。 |
| `convert.rs` | Word、PowerPoint、Excel、OpenDocument、RTF、CSV → PDF，通过 `soffice --headless --convert-to pdf` 在隔离进程中转换：每个任务专属的 LibreOffice 目录和配置、清空的环境、`setsid` 和 `setrlimit` 限制（CPU、文件大小、描述符；Linux 下还包括内存）、超时并终止进程组、最大输入和输出大小、校验 `%PDF`。可选隔离前缀 `DOWZE_NOTE_CONVERT_SANDBOX`（`bwrap …`、`firejail …`）。生成的 PDF 成为笔记资源。 |
| `transcribe-worker/` | 独立的 HTTP 服务（独立工作区，因为 `nb-transcribe` 依赖 `rusqlite`，与 `sqlx` 不兼容），使用 **`nb-transcribe`（whisper.cpp）** 进行转录。它以 `verbose_json` 暴露 `audio/transcriptions` API，服务器通过 `DOWZE_NOTE_TRANSCRIBE_URL` 使用它。 |

新增变量：`DOWZE_NOTE_YOUTUBE_API_KEY`、`DOWZE_NOTE_YOUTUBE_OAUTH_TOKEN`、
`DOWZE_NOTE_YOUTUBE_ALLOW_AUDIO_DOWNLOAD`（默认 `0`）、`DOWZE_NOTE_YTDLP_PATH`、`DOWZE_NOTE_SOFFICE_PATH`
（默认 `soffice`）、`DOWZE_NOTE_CONVERT_TIMEOUT_SECS`（120）、`DOWZE_NOTE_CONVERT_MAX_INPUT_BYTES`（100 Mio）、
`DOWZE_NOTE_CONVERT_MAX_OUTPUT_BYTES`（200 Mio）、`DOWZE_NOTE_CONVERT_SANDBOX`。

开发机器上未安装 **LibreOffice**（找不到 `soffice`）。测试使用模拟转换器（shell 脚本）覆盖：

- 成功（PDF 作为资源存储）；
- 超时（进程被终止，通过 `kill(pid, 0)` 验证）；
- 输出不是 PDF；
- 二进制缺失（`converter_unavailable`）；
- 大小上限和被拒绝的格式。

`GET /v1/conversions/capabilities` 指示 `soffice` 是否存在。安装方式：
`brew install --cask libreoffice`（macOS）或 `apt-get install libreoffice-core-nogui`（Debian）。
distroless Docker 镜像不包含 LibreOffice：需要使用专门的工作镜像。

## 阶段 7：合规（`compliance.rs`，迁移 `0070`）

完整的 GDPR 导出（AI、不含令牌的日历、组织、权益、日志、嵌入或通过签名链接提供的
二进制内容）、30 天后级联擦除（包括对象存储、共享空间移交最年长成员、匿名化墓碑记录）、
`privacy_events` 日志、年龄门槛 `PUT /v1/me/age`（个人账户未满 13 岁：拒绝并立即
擦除；未成年人：默认关闭 AI；图库 16+）、托管账户（SSO、许可证、`education` 组织）及由机构执行的
导出与擦除（`/v1/orgs/{id}/members/{user}/export|erase`、`PUT /v1/orgs/{id}/privacy`）、保留策略、恢复后
重放擦除（`POST /v1/operator/privacy/replay-deletions`）。文档：
`docs/conformite/`。测试：`tests/compliance.rs`。

应用商店要求（迁移 `0080`，`tests/store.rs`）：原生与 Web 的 Sign in with Apple
（`auth/apple.rs`：哈希 nonce、私人中继、仅在首次授权时提供姓名、加密
并撤销刷新令牌）、真实邮件（`mailer.rs`：SMTP、HTTP API、`locales/mail/*.ftl` 中的 FR / EN 模板）、
AI 响应举报（`ai/reports.rs`：
`POST /v1/ai/reports`、`GET /v1/ai/reports`、审核 `GET|PATCH /v1/operator/ai/reports`）。

## 负载（2026 年 11 月 13 日的测量）

测量条件：

- 机器：Intel i9-9880H，8 核 16 线程，macOS。
- 数据库：本地 PostgreSQL 17，启用 `fsync` 和 `synchronous_commit`。
- 运行方式：服务器使用 `--release`，与生成器处于不同进程。
- 命令：`loadtest --sockets 200 --rate 50 --duration 60 --notes 40`，即每条笔记 5 个
  设备，每个 op 各自一个 `ops.push`，且所有对等投递均已确认。

| 指标 | 数值 |
|---|---|
| 接受的 ops | 60,1 s 内 602 599 个，即 **10 022 ops/s**；0 次拒绝 |
| 投递给对等端的 ops | 2 409 911，即 40 080 ops/s |
| `ops.push` → `ops.result` 延迟 | **p50 8,1 ms**，p90 15,8 ms，**p99 66,2 ms**，最大 255 ms |
| 服务器 CPU | 平均单核的 **342 %**，5 s 内峰值 374 %，约相当于整机的 21 % |
| 服务器内存 | 测试结束时 RSS 为 136 MiB |
| 生成器 CPU | 单核的 251 % |

PostgreSQL 的 CPU 时间未计入这些数字。延迟包括 `nb-model` 校验和批次的持久化写入，
每条笔记一个合并事务。

## 已知偏差与限制

- **复制与版本恢复**：副本沿用 ops 的原始标识符，从而保留因果历史。它不会像第 5.2 节建议的那样
  把 ops 重写到一个副本上。设备在副本中获得新的副本 ID。
- **副本 0**：分配给它创建笔记及其初始内容的设备
  （`POST /v1/notes`，来自本地创建站点 0 的 ops）。服务器只使用副本
  65535。
- **批注**：限制为 256 个字符（`offres-quotas.md`），而第 10 节
  写的是 2 000。
- **保留期后的 `GET /log`**：当请求的 ops 已被删除时，该数据块携带替代它们的
  快照（`LogChunk::snapshot`，协议 2；为工具保留
  `Dowze-Note-Snapshot-Seq` 响应头）。GDPR 导出（`journal.dowzenote`）也是如此。
- **计数器月度窗口**：按 UTC 计算，而不是按账户时区。
- **未针对真实服务测试**：S3/MinIO、Redis、Stripe、Google Calendar、
  Microsoft Graph、Anthropic API，以及一个 HTTP 转录端点。
- **桩**：商店的旧 `billing` 路径返回“未配置”；App Store 和 Google Play 购买的真实
  校验走 `rights`（阶段 6），仅针对模拟器测试过。
  域名的 DNS 验证没有真实解析器。服务端手写识别由一个空引擎应答。
