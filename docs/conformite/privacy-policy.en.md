# Dowze Note Privacy Policy

> Draft of 14 November 2026, to be reviewed by a lawyer. `<TO DECIDE>` marks missing details.
> The French version (`politique-confidentialite.md`) is the reference.

**Controller**: `<TO DECIDE: company name, address, registration number>`.
**Privacy contact**: `<TO DECIDE: privacy@…>`. **Data protection officer**: `<TO DECIDE>`.

Dowze Note is a note-taking app (handwriting, text, PDFs, audio recordings) with sync, sharing, a
calendar and AI-assisted study features. This policy explains what data we process, why, for how
long, and how to exercise your rights.

## 1. Data we process

**Your account.** Email address, display name, profile picture (optional), language, time zone,
app settings. If you set a password, we only keep a hash of it (Argon2). If you sign in with
Apple, Google, Microsoft or your organisation's single sign-on, we receive the identifier and
email address that service sends us. You may describe how you use the app (student, teacher,
professional…); this is optional.

**Your age, as a range only.** When the app asks, we keep only the range (under 13, under 16,
16 and over) and the date you told us, never your date of birth.

**Your content.** Notes, handwriting, text, images, PDFs, audio recordings, folders, comments,
stickers, plus the thumbnails and indexed text used for search. They are stored on our servers so
they can sync across your devices and be shared with people you invite.

**Your devices and sessions.** Device name and type, app version and last activity, so you can
see and sign out your devices.

**AI features (if you use them).** The text of the note concerned, its transcript, your questions
and the generated answers, quiz and flashcard results, usage counters. See section 4.

**Transcription.** Text segments produced from your recordings.

**Calendar (if you connect one).** The calendar account's email address, an access token stored
encrypted, and the events (title, times, location, meeting link) in the period shown. For an ICS
link calendar, the link address, stored encrypted.

**Subscription.** Your plan, its status and dates; transaction identifiers sent by the App Store,
Google Play or Stripe; a Stripe customer identifier. **We never receive your card details**: Apple,
Google or Stripe process payments.

**Organisation.** If you join a team or a school: your membership, your role, and a log of
administrative actions.

**Community gallery (if you publish).** The published note and any reports it receives.

**Support.** The content of your requests and any diagnostics you choose to attach.

**Anonymous usage measurements, only if you accept them.** They are linked neither to your account
nor to your device: we strip every identifier on receipt.

**What we do not do**: no advertising, no advertising identifier, no third-party trackers, no
selling or renting of data, no location tracking, no access to your contacts. Your IP address is
only used in memory to limit abuse and is not stored.

## 2. Purposes and legal bases

| Purpose | Legal basis |
|---|---|
| Providing the service: account, sync, sharing, search, transcription, AI on request | performance of the contract |
| Security: sessions, devices, abuse prevention | legitimate interest |
| Billing and keeping accounting records | contract; legal obligation |
| Connecting a calendar, publishing to the gallery, usage measurements | consent, which you can withdraw at any time |
| Proof that your requests (export, deletion) were handled | legal obligation |

## 3. Retention

* Your content and account: as long as the account exists. Notes in the trash are deleted after
  30 days; detailed note history is condensed after 90 days.
* After you ask to delete your account: a 30-day grace period (signing in again cancels it), then
  permanent erasure of your data and the related files.
* Export archives: 7 days. Finished AI and transcription jobs: 90 days. Support requests: 2 years.
  Anonymous usage measurements: 90 days.
* Accounting records: the legal period (10 years in France), as opaque identifiers.
* Backups: 35 days; erased data leaves backups as they rotate, and every erasure is replayed if a
  backup is ever restored.

Current values are public: `GET /v1/privacy/retention`.

## 4. Artificial intelligence

AI features (summaries, key points, quizzes, flashcards, chat about your notes, syllabus import)
send the content they need to our processor **Anthropic** through our server, only when you start
the action. Our agreement does not allow your data to be used to train models
`<TO VERIFY: Anthropic's current commercial terms>`. You can turn AI off in settings; your
organisation or managed device can also turn it off. **AI is off by default for users under 16.**

## 5. Children and students

Dowze Note is not intended for children under 13 outside a school setting. If someone states they are
under 13 on a personal account, the account is refused and erased immediately. In a school,
student accounts are created or managed by the school, which acts as controller and can request
the export or erasure of a student's data; we then act as processor (see the data processing
agreement offered to schools). The community gallery is for people aged 16 and over.

## 6. Sharing

Your data is only disclosed to the people you share a note with, to your organisation if your
account belongs to one, and to our processors to run the service (hosting, AI, payments, email;
current list: `<URL of sous-traitants.md>`). Some are located outside the European Union; transfers
rely on the European Commission's standard contractual clauses or the EU–US Data Privacy
Framework.

## 7. Your rights

At any time, from the app or by writing to us, you can:

* **access** your data and **take it with you**: a full export as a ZIP file;
* **correct** it: profile and settings;
* **erase** it: account deletion, effective after 30 days;
* **object** to processing or ask to **restrict** it: turn AI off, decline usage measurements,
  disconnect a calendar, remove a publication;
* withdraw consent, without affecting what was done before;
* view the **log** of your requests (`Settings > Privacy` `<screen to be built in the shells; server route GET /v1/me/privacy/events>`).

You can also complain to your data protection authority (in France, the CNIL: www.cnil.fr).

## 8. Security

Encrypted connections (TLS), calendar tokens and ICS links encrypted (AES-256-GCM), passwords
stored as Argon2 hashes, restricted and logged access to data, encrypted backups
`<TO VERIFY: encryption at rest at the hosting provider>`.

## 9. Changes

We will tell you in the app about any significant change. Version of
`<TO DECIDE: publication date>`.
