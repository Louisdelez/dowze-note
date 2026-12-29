# Phases 4 to 7 report — November 14, 2026

[Français](../BILAN_PHASES_4_7.md) | **English** | [简体中文](../zh-CN/BILAN_PHASES_4_7.md)

> English translation of the [French original](../BILAN_PHASES_4_7.md). If there is any discrepancy, the French version prevails.

Reference: `docs/PLAN_PRODUCTION.md` §4. Phases 0 to 3: see `BILAN_PHASE0.md`, `BILAN_PHASE1.md`, `BILAN_PHASE2_3.md`.
Owner's rule: **100% Rust** on all platforms (ADR-001).

## Deliverables to test

| Platform | File | Status |
|---|---|---|
| macOS | `dist/DowzeNote.app` | Built, launches; tested on this Mac |
| Android | `dist/DowzeNote-Android.apk` (90 MB), `dist/DowzeNote-Android.aab` | Tested in the emulator (Android 15); AAB validated by bundletool |
| Web / PWA | `apps/dowze-note-web` (`build.sh`) | Tested in headless Chromium and the built-in browser |
| iPad / iPhone | `apps/dowze-note-ios` | Compiles for the 3 targets, 55 tests; **never launched (no Xcode)** |
| Windows / Linux | `apps/dowze-note-desktop` | Compile-checked only (no machine) |
| Server | `server/` | 12 unit tests + 42 integration tests, end-to-end test with two applications |

## Phase 4 — Intelligence

| Feature | Where | Status |
|---|---|---|
| Transcription after the fact and live | `nb-transcribe` (whisper.cpp) | Error rate ≈ 10% FR / 6% EN (base model, synthetic voice); input latency 13 ms via PCM capture |
| Handwriting recognition | `nb-recognize` | Apple Vision (Mac, iPad), Windows Ink (not launched), PP-OCRv5 open source elsewhere; word ↔ stroke links for search |
| OCR of PDFs and images | `nb-recognize` | Vision; PP-OCRv5: 0% error on printed FR/DE/PL/TR/RU; rotated pages straightened |
| Math → LaTeX | Pix2Text MFR | 6 of 10 formulas exact (synthetic test) |
| Graphs | `nb-plot` + graph block in `nb-model` | Roots, extrema, intersections, π; vector PDF export |
| Learn and Chat | `server/src/ai`, `nb-app` learn | Summaries, quizzes, flashcards, "Finish my notes", Chat with tool approval, response reporting; **never called with a real key** |
| MCP connector | `server/src/mcp.rs` | OAuth + PKCE, explicit consent |
| YouTube import, Office conversion | server | Official subtitles; LibreOffice absent here (tested with substitutes) |

## Phase 5 — Meetings and calendar

- **Calendar** (`nb-calendar` + server): Google, Microsoft, ICS; recurrences in the event's time zone; reminder card; one folder per course, one note per class session; AI syllabus import.
- **System audio** (`nb-audio`): Core Audio / ScreenCaptureKit process capture (Mac), WASAPI (Windows), PipeWire (Linux); mixing with the microphone and drift correction. **Not verified**: the macOS permission is not granted on this Mac.
- **System services** (`dowze-note-sys`): menu bar, launch at login, stay awake, notifications, Velopack updates (tested end to end on a local feed), single instance, `dowze-note://` links.
- **Installers**: Mac DMG produced; Windows (Setup + MSIX), Linux (AppImage, .deb, Flatpak) scripts written, not run.

## Phase 6 — Subscriptions, education, administration

- **Single entitlement service** on the server side: Stripe, App Store (StoreKit), Google Play; one purchase unlocks all platforms; trials, proration, grace periods, refunds.
- **Organizations**: per-seat licenses, admin console, OIDC SSO (no SAML), managed configuration (ADMX, .mobileconfig, Android).
- **Offer names** localized from the identifier; suggestion of the smallest offer at each limit.
- **Not verified**: no real Stripe, Apple, or Google account.

## Phase 7 — Polish

- **Languages**: 23 languages, all texts in the 4 applications go through `nb-i18n` (Fluent). FR and EN proofread; **the other 21 are automatic drafts**.
- **Web accessibility**: axe-core 771 issues → 0 across 30 screens; full keyboard support; AA contrast; text at 200%. Android: TalkBack bridge in Rust. No test with a real screen reader.
- **Compliance**: data export and deletion, age gate, school-managed accounts, FR/EN privacy policy, App Store / Play responses, DPA template (`docs/conformite/`). **No legal review.**
- **Stores**: FR/EN listings and checklists (`docs/publication/`); Sign in with Apple, account deletion, AI consent, iOS privacy manifest.

## Synchronization (completed during these phases)

Library (folders, renames, trash, folder restore), attachments (images, PDF, audio, resumption after disconnection), server-side duplication, real-time notifications, errors cleared on resumption, collision-free temporary IDs. Major undo bug fixed in `nb-model` (256 random sequences).

## What blocks without you

1. **Xcode** (to run iPad / iPhone) and an **iPad + Apple Pencil**.
2. A real **Android phone** (latency, stylus, microphone, live subtitles).
3. **Windows** and **Linux** machines.
4. **An AI provider key** (or a "bring your own key" mode, to be decided).
5. **Apple Developer**, **Google Play Console**, **Stripe** accounts.
6. A **domain name** (server, emails, Flathub) and **model hosting** for recognition (`DOWZE_NOTE_MODELS_BASE`).
7. **Native proofreaders** for 21 languages; a **lawyer** for privacy and the choice of AI provider.

## Open decisions

- **"Bring your own API key" mode** for AI (DeepSeek, OpenAI, Anthropic, Mistral, local AI) — not started.
- **Project model**: open source only, or with a paid service (a change that affects who is responsible for the data).
- **Google Play Billing**: include the Google library (non-free license) or limit to Stripe.
