# Dowze Note — English catalog (written alongside the French reference; same keys).

## Formats

month-long-1 = January
month-long-2 = February
month-long-3 = March
month-long-4 = April
month-long-5 = May
month-long-6 = June
month-long-7 = July
month-long-8 = August
month-long-9 = September
month-long-10 = October
month-long-11 = November
month-long-12 = December
month-short-1 = Jan
month-short-2 = Feb
month-short-3 = Mar
month-short-4 = Apr
month-short-5 = May
month-short-6 = Jun
month-short-7 = Jul
month-short-8 = Aug
month-short-9 = Sep
month-short-10 = Oct
month-short-11 = Nov
month-short-12 = Dec
weekday-long-1 = Monday
weekday-long-2 = Tuesday
weekday-long-3 = Wednesday
weekday-long-4 = Thursday
weekday-long-5 = Friday
weekday-long-6 = Saturday
weekday-long-7 = Sunday
weekday-short-1 = Mon
weekday-short-2 = Tue
weekday-short-3 = Wed
weekday-short-4 = Thu
weekday-short-5 = Fri
weekday-short-6 = Sat
weekday-short-7 = Sun
date-short = { $month } { $day }
date-long = { $month } { $day }, { $year }
date-weekday = { $weekday }, { $month } { $day }
clock-style = h12
time-am = AM
time-pm = PM
relative-now = just now
relative-minutes-ago = { $count ->
    [one] 1 minute ago
   *[other] { $count } minutes ago
}
relative-hours-ago = { $count ->
    [one] 1 hour ago
   *[other] { $count } hours ago
}
relative-days-ago = { $count ->
    [one] 1 day ago
   *[other] { $count } days ago
}
relative-in-minutes = { $count ->
    [one] in 1 minute
   *[other] in { $count } minutes
}
relative-in-hours = { $count ->
    [one] in 1 hour
   *[other] in { $count } hours
}
relative-in-days = { $count ->
    [one] in 1 day
   *[other] in { $count } days
}
relative-today-at = today, { $time }
relative-yesterday-at = yesterday, { $time }
relative-tomorrow-at = tomorrow, { $time }
day-today = Today
day-tomorrow = Tomorrow
day-yesterday = Yesterday
duration-under-minute = less than a minute
duration-minutes-short = { $count } min
duration-hours-short = { $count } h
duration-days-short = { $count } d
duration-months = { $count ->
    [one] { $count } month
   *[other] { $count } months
}
duration-years = { $count ->
    [one] { $count } year
   *[other] { $count } years
}

## Library

library-all-notes = All notes
library-recents = Recent
library-favorites = Favorites
library-unfiled = Unfiled
library-unfiled-one = Unfiled
library-trash = Recently deleted
library-shared-with-me = Shared with me
library-my-library = My library
library-empty-all = Your notes and imports will show up here.
library-empty-folder = The folder “{ $name }” is empty.
library-empty-search = Nothing matches this search.
library-empty-trash = Deleted notes are kept here for 30 days.
library-empty-favorites = Mark notes as favorites to find them here.
library-empty-recents = Notes you open will show up here.
library-search-results = Results for “{ $query }”
library-untitled-divider = Untitled divider
library-untitled-subject = Untitled subject
library-untitled-folder = Untitled folder
library-untitled-note = Untitled note
library-dated-note = Note from { $date }
library-untitled = Untitled
library-folders = Folders
library-copy-title = { $title } (copy)
library-export-archive-name = Dowze Note Library.zip
library-folder-not-found = Folder not found.
library-folder-too-deep = Folders can be nested six levels deep at most.
library-move-impossible = Can't move this: it would create a loop or too many levels.

## Editor

editor-unknown-panel = This view no longer exists.
editor-invalid-id = Invalid identifier.
editor-unknown-sticker = Sticker not found.
editor-unknown-template = Template not found.
editor-no-thumbnail = No thumbnail available.
editor-select-two = Select at least two items.
editor-no-group = The selection has no group.
editor-empty-selection = Nothing is selected.
editor-select-one-image = Select a single image.
editor-feature-unavailable = This feature isn't available here.
editor-last-page = You can't delete the last page.
editor-unknown-page = Page not found.
editor-image-unreadable = This image can't be read.
editor-no-strokes-in-image = No strokes were found in the image.
editor-no-image-selected = No image selected.
editor-image-missing = The image is missing from storage.
editor-unknown-tool = Unknown tool.
editor-templates-whiteboard = Templates don't apply to a whiteboard.
editor-unknown-deck = Flashcard deck not found.
editor-unknown-card = Flashcard not found.
editor-no-text-editing = No text is being edited.
editor-no-table-cell = No table cell is being edited.
editor-not-a-formula = This isn't a formula.
editor-pageless-hint = Switch to the pageless layout to write outside the pages.
editor-read-only = This note is read-only.
editor-no-open-note = No note is open.

## Audio

audio-recording-elsewhere = A recording is already running in another note.
audio-recording-other-tab = A recording is running in another tab.
audio-mic-permission-denied = Dowze Note can't use the microphone. Allow it in your system settings.
audio-no-microphone = No microphone available. Connect or turn on a microphone.
audio-mic-in-use = Another app is using the microphone.
audio-format-unsupported = This audio format isn't supported.
audio-could-not-start = The recording didn't start. Try again.
audio-mic-muted = The microphone is muted: nothing is being recorded.
audio-mic-unplugged = The microphone was disconnected. The recording was stopped and saved.
audio-error = Recording problem.
audio-error-detail = Recording problem: { $detail }
audio-playback-failed = This recording can't be played.
audio-stopped = Recording stopped.
audio-input-from = Recording from { $device }
audio-poor-input = The incoming sound is poor quality.
audio-no-sound = No sound is coming in.
audio-stopped-silence = Recording stopped after 15 minutes of silence.
audio-stopped-meeting-ended = The meeting ended, so recording stopped.
audio-stopped-note-deleted = The note was deleted, so recording stopped.
audio-recording-deleted = Recording deleted.
audio-recovered = An interrupted recording was recovered.
audio-cannot-delete-recording-note = You can't delete a note while it's recording.
audio-still-saving = One moment: the recording is still being saved.
audio-recording-in-progress = A recording is in progress.
audio-stop-before-update = Stop recording before installing the update.
audio-system-audio-unavailable = Computer audio isn't available. Allow Dowze Note in your system settings.
audio-unavailable = Audio isn't available.
audio-unknown-recording = Recording not found.

## Transcription and recognition

transcribe-unknown-language = Unknown language.
transcribe-unknown-model = Unknown transcription model.
transcribe-no-note = No note.
transcribe-unknown-recording = Recording not found.
transcribe-cut-passage = Passage removed from the recording
transcribe-local-unavailable-web = On the web, transcription runs on the server.
transcribe-local-unavailable = On-device transcription isn't available.
transcribe-audio-missing = The recording's audio is missing.
transcribe-not-recording = Nothing is recording in this note.
transcribe-auto-detect = Detect automatically
recognize-no-handwriting = The selection has no handwriting.
recognize-unavailable = Handwriting recognition isn't available on this device.
recognize-math-disabled = Math conversion is turned off in settings.
recognize-nothing = No text was recognized.
recognize-ocr-unavailable = Text recognition in images isn't available.
graph-not-a-function = “{ $expression }” isn't a function of x.
graph-unreadable = This expression can't be read.
graph-key-root = Root of { $name }
graph-key-minimum = Minimum of { $name }
graph-key-maximum = Maximum of { $name }
graph-key-intersection = Intersection { $f } ∩ { $g }

## Sync

sync-disabled = Sync off
sync-connecting = Connecting…
sync-synced = Up to date
sync-offline = Offline
sync-note-reloaded = The note was reloaded from the server. Open it again.
sync-change-rejected = The server rejected a change.
sync-connection-error = Can't connect: { $detail }

## Study

study-due-under-minute = < 1 min
study-unknown-extension = Unrecognized format. Use a .txt, .csv, or .apkg file.

## Templates and toolbox

template-day = Day
template-todo = To-do list
template-month = Month
template-cornell = Cornell notes
template-timeline = Timeline
template-music = Music staves
template-tablature = Tablature (6 strings)
template-engineering = Engineering grid
template-dot-grid = Dot grid
template-category-creative = Creative
template-my-week = My week
template-my-day = My day
template-priorities = Priorities
template-deadline = Due
template-cues = Cues and questions
template-summary = Summary
template-empty = This template is empty.
tool-selection = Select
tool-insert = Insert
tool-study-tape = Study tape
tool-ruler = Ruler
tool-laser = Laser pointer
tool-arrow = Arrow

## Import and export

import-pdf-unreadable = This PDF can't be opened.
import-ntb-unreadable = This .ntb file can't be opened.
import-legacy-unreadable = This iOS note can't be opened.
import-image-format = Unrecognized image format.
import-image-format-named = “{ $name }”: unrecognized image format.
import-image-unreadable-named = “{ $name }”: the image can't be read.
import-office-failed = The Office document couldn't be converted.
import-pdf-pending = PDF import is coming soon.
export-pdf-failed = PDF export failed.
export-ntb-failed = .ntb export failed.
export-render-failed = The page couldn't be rendered.
export-no-image = No image to export.
export-font-unreadable = The export font couldn't be loaded.

## AI

ai-error-server-missing-title = No server set up
ai-error-server-missing-body = Enter the server address in Settings › Sync to use AI.
ai-error-offline-title = No connection
ai-error-offline-body = Check your connection, then try again.
ai-error-session-title = Session expired
ai-error-session-body = Sign in again in Settings › Sync.
ai-error-quota-title = You've reached your AI usage limit
ai-error-quota-resets = Your allowance renews on { $date }.
ai-error-quota-lifetime = This allowance doesn't renew.
ai-error-capability-title = This feature isn't in your plan
ai-error-capability-body = Upgrade your plan to use it.
ai-error-disabled-title = AI turned off
ai-error-disabled-body = AI is turned off for this account or by your organization.
ai-error-context-title = Not enough information
ai-error-context-body = Your notes don't contain enough to answer.
ai-error-too-short-title = Too short
ai-error-too-short-body = A quiz or flashcards need at least { $count } words. Add to the note and try again.
ai-error-too-long-title = Very long note
ai-error-too-long-body = Only the first { $count } words are used.
ai-error-no-transcript-title = No transcript
ai-error-no-transcript-body = Record and transcribe audio in this note to complete your notes.
ai-error-note-missing-title = Note not on the server yet
ai-error-note-missing-body = Sync the note, then try again.
ai-error-model-title = The model didn't respond
ai-error-model-body = Try again in a moment.
ai-error-superseded-title = Request replaced
ai-error-superseded-body = A newer request took its place.
ai-error-cancelled = Cancelled
ai-error-busy = The server is very busy. Try again soon.
ai-error-turn-conflict-title = Conversation changed elsewhere
ai-error-turn-conflict-body = The conversation changed on another device and has been reloaded.
ai-error-interrupted-title = Answer interrupted
ai-error-interrupted-body = The connection dropped during the answer.
ai-error-no-captions-title = No captions
ai-error-no-captions-body = This video has no usable captions.
ai-error-youtube-off-title = YouTube import unavailable
ai-error-youtube-off-body = The server isn't set up to import videos.
ai-error-convert-off-title = Conversion unavailable
ai-error-convert-off-body = The server can't convert Office documents.
ai-error-too-large-title = File too large
ai-error-stale-title = The note changed during processing
ai-error-stale-body = Your edits are kept. Run the completion again.
ai-error-max-images = Four images at most per message.
ai-error-images-only-title = Images only
ai-error-images-only-body = For other files, import them as a note from the library.
ai-error-image-too-large-title = Image too large
ai-error-image-too-large-body = 20 MB at most per image.
ai-error-uploading-title = Images are uploading
ai-error-uploading-body = Wait until the images finish uploading.
ai-error-nothing-to-insert-title = Nothing to insert
ai-error-nothing-to-insert-body = Generate the content first.
ai-error-outdated-title = Update needed
ai-error-outdated-body = This version of Dowze Note is too old for the server.
ai-error-generic-title = Something went wrong
ai-error-generic-body = Code: { $code }
ai-progress-summary = Writing the summary…
ai-progress-key-points = Finding key points…
ai-progress-actions = Finding action items…
ai-progress-quiz = Preparing the quiz…
ai-progress-flashcards = Preparing flashcards…
ai-progress-blanks = Preparing fill-in-the-blanks…
ai-progress-finish = Reading your notes…
ai-progress-thinking = Thinking…
ai-progress-waiting = Waiting…
ai-progress-retry = Trying again…
ai-progress-searching = Searching your notes…
ai-progress-indexing = Getting your notes ready for chat…
ai-progress-youtube = Importing the video…
ai-progress-captions = Reading captions…
ai-progress-upload = Uploading the document…
ai-progress-convert = Converting to PDF…
ai-progress-download = Downloading the PDF…
ai-failed = Failed: { $detail }
ai-approve-record = Let the chat start a recording?
ai-approve-open-note = Let the chat open a note?
ai-approve-create-note-named = Let the chat create the note “{ $title }”?
ai-approve-create-note = Let the chat create a note?
ai-approve-read-note = Let the chat read a note?
ai-approve-open-study = Let the chat open study mode?
ai-approve-tool = Let the chat use “{ $tool }”?
ai-tool-record-ok = Recording started
ai-tool-record-denied = Recording declined
ai-tool-open-ok = Note opened
ai-tool-open-denied = Opening declined
ai-tool-create-ok = Note created
ai-tool-create-denied = Creation declined
ai-tool-read-ok = Note read
ai-tool-read-denied = Reading declined
ai-tool-study-ok = Study opened
ai-tool-ok = Action allowed
ai-tool-denied = Action declined
ai-usage-actions = AI actions
ai-usage-summaries = Summaries
ai-usage-uploads = Images sent
ai-usage-youtube = YouTube imports
ai-usage-flashcards = Imported flashcards
ai-usage-transcription = Transcription (seconds)
ai-usage-unlimited = AI: no limit
ai-new-conversation = New conversation
ai-todo = To do
ai-youtube-invalid = This YouTube link isn't valid.
ai-youtube-imported = Video imported
ai-youtube-imported-body = “{ $title }” was imported: the note will arrive with the next sync.
ai-document-converted = Document converted
ai-deck-added = { $count ->
    [one] The deck “{ $deck }” (1 card) was added to the note and will arrive with the next sync.
   *[other] The deck “{ $deck }” ({ $count } cards) was added to the note and will arrive with the next sync.
}
ai-connector-default-name = An AI app
ai-connector-scope-search = Search your notes
ai-connector-scope-read = Read your notes and their summaries
ai-connector-scope-transcripts = Read your transcripts
ai-error-busy-title = Server busy
ai-index-ready = { $count ->
    [one] 1 note ready for chat
   *[other] { $count } notes ready for chat
}
ai-notice-prefix = AI: { $text }
ai-usage-badge = AI: { $used } / { $limit }
ai-usage-other = Counter
ai-deck-default-name = Cards
ai-report-reason-inaccurate = Inaccurate or misleading
ai-report-reason-harmful = Harmful
ai-report-reason-offensive = Offensive or hateful
ai-report-reason-sexual = Sexual content
ai-report-reason-self-harm = Self-harm
ai-report-reason-privacy = Privacy violation
ai-report-reason-copyright = Copyright
ai-report-reason-other = Other
ai-report-unknown-reason = Unknown report reason
ai-report-answer-missing-title = Answer not found
ai-report-answer-missing-body = This answer isn't saved on the server yet.
ai-report-result-missing = Result not found
ai-report-sent = Thank you: your report was sent.
ai-report-already = You've already reported this answer.
ai-report-rate-title = Too many reports
ai-report-rate-body = You've reached today's report limit. Try again tomorrow.

## Calendar

calendar-new-course = New course
calendar-meeting = Meeting
calendar-event = Event
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = Action items from { $date }
calendar-recurrence-daily = every day
calendar-recurrence-weekdays = weekdays
calendar-recurrence-weekends = weekends
calendar-recurrence-every-two-weeks = every other week
calendar-recurrence-weekly = weekly
calendar-recurrence-monthly = monthly
calendar-recurrence-yearly = yearly
calendar-recurrence-frequent = several times a day
calendar-recurrence-recurring = recurring
calendar-happening-now = Now
calendar-starting-soon = Soon
calendar-no-more-today = Nothing else today
calendar-coming-up = Coming up
calendar-start-note = Start a note
calendar-start-note-for = Start a note for { $title }
calendar-open-note = Open note
calendar-record = Record
calendar-join = Join meeting
calendar-join-prompt = Join the meeting too?
calendar-reminder-title = { $title } is starting
calendar-reminder-title-untitled = A call is starting
calendar-reminder-subtitle = Record it in a new note.
calendar-reminder-mute-cant-record = I can't record
calendar-reminder-mute-no-notes = I don't need notes
calendar-recording-consent = By recording, you confirm you've told the participants.
calendar-connect-title = Connect a calendar
calendar-connecting = Connecting…
calendar-finish-in-browser = Finish connecting in your browser, then come back here.
calendar-connected-as = Connected to { $service } as { $email }
calendar-link-connected-to = Connected to { $host }
calendar-sync-complete = Calendar synced.
calendar-sync-failed = Calendar sync failed.
calendar-disconnect-failed = Couldn't disconnect. Try again.
calendar-connect-failed = Couldn't start connecting. Try again.
calendar-microsoft-revoke-hint = To remove access completely, open your Microsoft account settings.
calendar-link-invalid = This link isn't valid.
calendar-link-not-calendar = This link opens a web page. Paste the link that ends in .ics.
calendar-link-failed = The calendar couldn't be loaded. Try again.
calendar-link-too-large = This calendar is too large.
calendar-state-not-connected = Connect your calendar to get a note for every class or meeting.
calendar-state-no-calendar = No calendar? Add your events yourself.
calendar-state-loading = Loading events…
calendar-state-no-events = This calendar has no events.
calendar-state-no-access = Dowze Note can't see your calendar. Reconnect it and allow calendar access.
calendar-state-reconnect = Reconnect your calendar to see your events.
calendar-state-load-failed = The calendar couldn't be loaded. Try again.
calendar-form-missing-name = Give the event a name.
calendar-form-missing-time = Pick a time.
calendar-form-missing-date = Pick a date or the days it repeats.
calendar-error-server-required = Sign in to use this feature.
calendar-error-unknown-event = Event not found.
calendar-error-unknown-course = Course not found.
calendar-error-empty-name = The name can't be empty.
calendar-error-past-date = This date has already passed.
calendar-error-folder-not-created = The folder couldn't be created.
calendar-error-no-card = No reminder is showing.
calendar-error-no-file = No file selected.
calendar-error-no-retry = Can't try again.
calendar-error-no-review = Nothing to review.
calendar-error-nothing-to-add = Nothing to add.
calendar-error-adding = Adding…
calendar-error-folder-deleted = The folder was deleted.
syllabus-analyzing-title = Reading your syllabus…
syllabus-analyzing-body = Finding classes, exams, and deadlines.
syllabus-not-syllabus-title = This doesn't look like a syllabus
syllabus-not-syllabus-body = Try a document with class times, exams, or deadlines.
syllabus-invalid-pdf-title = Can't read the file
syllabus-invalid-pdf-body = This file doesn't open as a PDF. Export it again or choose another one.
syllabus-too-large-title = File too large
syllabus-too-large-body = Syllabi can be up to { $limit }.
syllabus-rate-limited-title = Hourly limit reached
syllabus-rate-limited-body = You've imported many syllabi in a short time.
syllabus-retry-at = Try again after { $time }.
syllabus-unavailable-title = Unavailable
syllabus-unavailable-body = Syllabus import isn't offered for this account.
syllabus-busy-title = Servers are busy
syllabus-busy-body = Many syllabi are being read right now. Try again soon.
syllabus-network-blocked = Your network may be blocking the import. Try another network.
syllabus-generic-error = Something went wrong. Try again.
syllabus-import-anyway = Import the document as a note
syllabus-report = Report a problem
syllabus-banner-review = Check the course and dates: they'll be added to your calendar.
syllabus-banner-all-past = Everything is in the past: nothing will be added.
syllabus-banner-no-dates = Check the course name.
syllabus-no-classes = No classes found.
syllabus-classes-all-past = These classes have ended.
syllabus-no-dates = No upcoming dates.
syllabus-dates-all-past = All the dates have passed.
syllabus-end-before-start = The end time must be after the start time.
syllabus-fill-required = Fill in the required fields to save.
syllabus-add-course = Add course

## Plans and purchases

billing-current-plan = Current plan
billing-renews-on = Renews automatically on { $date }
billing-expires-on = Expires on { $date }
billing-ends-on = Ends on { $date }
billing-trial-ends = { $count ->
    [one] Trial: 1 day left
   *[other] Trial: { $count } days left
}
billing-trial-ends-today = Your trial ends today.
billing-payment-issue = Payment failed. Update your payment method before { $date }.
billing-manage = Manage subscription
billing-managed-by-apple = This subscription is managed by Apple, in your Apple account settings.
billing-managed-by-google = This subscription is managed in Google Play.
billing-contact-admin = Contact your organization's administrator.
billing-note-limit = Note limit
billing-note-count = { $used } / { $limit } notes
billing-note-limit-reached = You've reached your plan's note limit.
billing-ai-usage = AI usage
billing-ai-usage-percent = { $percent }% used
billing-ai-resets-on = Renews on { $date }
billing-ai-never-resets = Doesn't renew
billing-upgrade = Upgrade
billing-restore = Restore purchases
billing-start-trial = Try it free
billing-subscribed-title = Welcome to { $plan }
billing-activating = Activating your subscription…
billing-pending = Purchase waiting for approval.
billing-org-inactive-title = Your organization's subscription is inactive
billing-org-inactive-owner = Update billing to continue.
billing-org-inactive-member = Contact the organization's owner.
billing-org-inactive-notes = You can still view your notes.
paywall-note-limit-title = Note limit reached
paywall-note-limit-body = { $allowed ->
    [0] Upgrade your plan to create more notes.
    [one] You can create 1 more note. Upgrade to remove the limit.
   *[other] You can create { $allowed } more notes. Upgrade to remove the limit.
}
paywall-recover-blocked = These notes can't be restored while you're at the limit.
paywall-capability-title = Available on higher plans
paywall-quota-monthly = You've used this month's allowance. It renews on { $date }.
paywall-quota-lifetime = You've used your allowance, which doesn't renew.
paywall-history-locked = { $days ->
    [one] Your plan includes 1 day of history.
   *[other] Your plan includes { $days } days of history.
}
paywall-flashcard-limit = { $remaining ->
    [one] You can import 1 more card.
   *[other] You can import { $remaining } more cards.
}
purchase-error-cancelled = Purchase cancelled.
purchase-error-not-allowed = Purchases are turned off on this device.
purchase-error-unavailable = This product isn't available.
purchase-error-other-account = This purchase belongs to another Dowze Note account.
purchase-error-invalid = The purchase couldn't be verified.
purchase-error-store = The app store isn't responding.
purchase-error-network = You need a connection to buy.
purchase-error-session-expired = The payment session expired. Start again.
purchase-error-no-subscription = No subscription to manage.

## Tools, shapes and templates (labels)

tool-pen = Pen
tool-pencil = Pencil
tool-highlighter = Highlighter
tool-calligraphy = Calligraphy pen
tool-eraser = Eraser
tool-shapes = Shapes
tool-text = Text
tool-hand = Pan
tool-zoom = Magnifier
tool-comment = Comment
tool-record = Record
shape-line = Line
shape-rectangle = Rectangle
shape-ellipse = Ellipse
shape-triangle = Triangle
shape-star = Star
shape-diamond = Diamond
shape-polygon = Polygon
template-week = Week
template-hexagons = Hexagons
template-storyboard = Storyboard
template-category-organization = Planning
template-category-study = Study
template-category-music = Music
template-category-grids = Grids

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = Session expired
sync-update-required = Update required
sync-asset-rejected = An attachment was rejected by the server.
sync-asset-retry = An attachment arrived incomplete; retrying.
sync-request-failed = A sync request failed (status { $status }).
sync-log-unreadable = The sync log can't be read.
editor-sample-outside-stroke = This sample isn't part of the current stroke.
recognize-language-unsupported = The language { $language } isn't supported.
recognize-math-blocks-unavailable = Math blocks aren't available in this version.

## Plans: name from the server's plan id (the server's display name is only a fallback)
plan-name-free = Free
plan-name-notes = Notes
plan-name-study = Study
plan-name-study-max = Study Max
plan-name-team = Team
plan-name-team-max = Team Max
plan-name-school = School
plan-name-perpetual = One-time purchase
plan-name-unlimited = Self-hosted
recognize-model-too-long = { $file }: response longer than expected
recognize-model-incomplete = { $file }: incomplete download ({ $have } / { $size } bytes)
recognize-model-checksum = Checksum mismatch: { $file }
