# Dowze Note — Norwegian Bokmål catalog. MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.

## Formater

month-long-1 = januar
month-long-2 = februar
month-long-3 = mars
month-long-4 = april
month-long-5 = mai
month-long-6 = juni
month-long-7 = juli
month-long-8 = august
month-long-9 = september
month-long-10 = oktober
month-long-11 = november
month-long-12 = desember
month-short-1 = jan.
month-short-2 = feb.
month-short-3 = mar.
month-short-4 = apr.
month-short-5 = mai
month-short-6 = jun.
month-short-7 = jul.
month-short-8 = aug.
month-short-9 = sep.
month-short-10 = okt.
month-short-11 = nov.
month-short-12 = des.
weekday-long-1 = mandag
weekday-long-2 = tirsdag
weekday-long-3 = onsdag
weekday-long-4 = torsdag
weekday-long-5 = fredag
weekday-long-6 = lørdag
weekday-long-7 = søndag
weekday-short-1 = man.
weekday-short-2 = tir.
weekday-short-3 = ons.
weekday-short-4 = tor.
weekday-short-5 = fre.
weekday-short-6 = lør.
weekday-short-7 = søn.
date-short = { $day }. { $month }
date-long = { $day }. { $month } { $year }
date-weekday = { $weekday } { $day }. { $month }
clock-style = h24
time-am = a.m.
time-pm = p.m.
relative-now = akkurat nå
relative-minutes-ago = { $count ->
    [one] for 1 minutt siden
   *[other] for { $count } minutter siden
}
relative-hours-ago = { $count ->
    [one] for 1 time siden
   *[other] for { $count } timer siden
}
relative-days-ago = { $count ->
    [one] for 1 dag siden
   *[other] for { $count } dager siden
}
relative-in-minutes = { $count ->
    [one] om 1 minutt
   *[other] om { $count } minutter
}
relative-in-hours = { $count ->
    [one] om 1 time
   *[other] om { $count } timer
}
relative-in-days = { $count ->
    [one] om 1 dag
   *[other] om { $count } dager
}
relative-today-at = i dag, { $time }
relative-yesterday-at = i går, { $time }
relative-tomorrow-at = i morgen, { $time }
day-today = I dag
day-tomorrow = I morgen
day-yesterday = I går
duration-under-minute = under ett minutt
duration-minutes-short = { $count } min
duration-hours-short = { $count } t
duration-days-short = { $count } d
duration-months = { $count ->
    [one] { $count } måned
   *[other] { $count } måneder
}
duration-years = { $count ->
    [one] { $count } år
   *[other] { $count } år
}

## Bibliotek

library-all-notes = Alle notater
library-recents = Nylige
library-favorites = Favoritter
library-unfiled = Ikke sortert
library-unfiled-one = Ikke sortert
library-trash = Nylig slettet
library-shared-with-me = Delt med meg
library-my-library = Mitt bibliotek
library-empty-all = Notatene og importene dine vises her.
library-empty-folder = Mappen «{ $name }» er tom.
library-empty-search = Ingenting samsvarer med dette søket.
library-empty-trash = Slettede notater oppbevares her i 30 dager.
library-empty-favorites = Merk notater som favoritter for å finne dem her.
library-empty-recents = Notater du åpner, vises her.
library-search-results = Resultater for «{ $query }»
library-untitled-divider = Skillelinje uten navn
library-untitled-subject = Emne uten navn
library-untitled-folder = Mappe uten navn
library-untitled-note = Notat uten navn
library-dated-note = Notat fra { $date }
library-untitled = Uten navn
library-folders = Mapper
library-copy-title = { $title } (kopi)
library-export-archive-name = Dowze Note-bibliotek.zip
library-folder-not-found = Fant ikke mappen.
library-folder-too-deep = Mapper kan nestes i høyst seks nivåer.
library-move-impossible = Kan ikke flyttes: det ville gi en løkke eller for mange nivåer.

## Redigering

editor-unknown-panel = Denne visningen finnes ikke lenger.
editor-invalid-id = Ugyldig identifikator.
editor-unknown-sticker = Fant ikke klistremerket.
editor-unknown-template = Fant ikke malen.
editor-no-thumbnail = Ingen miniatyrbilde tilgjengelig.
editor-select-two = Velg minst to elementer.
editor-no-group = Utvalget inneholder ingen gruppe.
editor-empty-selection = Ingenting er valgt.
editor-select-one-image = Velg ett enkelt bilde.
editor-feature-unavailable = Denne funksjonen er ikke tilgjengelig her.
editor-last-page = Du kan ikke slette den siste siden.
editor-unknown-page = Fant ikke siden.
editor-image-unreadable = Dette bildet kan ikke leses.
editor-no-strokes-in-image = Fant ingen strøk i bildet.
editor-no-image-selected = Ingen bilde valgt.
editor-image-missing = Bildet mangler i lagringen.
editor-unknown-tool = Ukjent verktøy.
editor-templates-whiteboard = Maler kan ikke brukes på en tavle.
editor-unknown-deck = Fant ikke kortstokken.
editor-unknown-card = Fant ikke kortet.
editor-no-text-editing = Ingen tekst redigeres.
editor-no-table-cell = Ingen tabellcelle redigeres.
editor-not-a-formula = Dette er ikke en formel.
editor-pageless-hint = Bytt til sideløs layout for å skrive utenfor sidene.
editor-read-only = Dette notatet er skrivebeskyttet.
editor-no-open-note = Ingen notater er åpne.

## Lyd

audio-recording-elsewhere = Et opptak pågår allerede i et annet notat.
audio-recording-other-tab = Et opptak pågår i en annen fane.
audio-mic-permission-denied = Dowze Note kan ikke bruke mikrofonen. Gi tillatelse i systeminnstillingene.
audio-no-microphone = Ingen mikrofon tilgjengelig. Koble til eller slå på en mikrofon.
audio-mic-in-use = En annen app bruker mikrofonen.
audio-format-unsupported = Dette lydformatet støttes ikke.
audio-could-not-start = Opptaket startet ikke. Prøv igjen.
audio-mic-muted = Mikrofonen er dempet: ingenting tas opp.
audio-mic-unplugged = Mikrofonen ble koblet fra. Opptaket ble stoppet og lagret.
audio-error = Problem med opptaket.
audio-error-detail = Problem med opptaket: { $detail }
audio-playback-failed = Dette opptaket kan ikke spilles av.
audio-stopped = Opptaket er stoppet.
audio-input-from = Tar opp fra { $device }
audio-poor-input = Lyden som kommer inn, har dårlig kvalitet.
audio-no-sound = Ingen lyd kommer inn.
audio-stopped-silence = Opptaket ble stoppet etter 15 minutter med stillhet.
audio-stopped-meeting-ended = Møtet er avsluttet, så opptaket ble stoppet.
audio-stopped-note-deleted = Notatet ble slettet, så opptaket ble stoppet.
audio-recording-deleted = Opptaket er slettet.
audio-recovered = Et avbrutt opptak ble gjenopprettet.
audio-cannot-delete-recording-note = Du kan ikke slette et notat mens det tar opp.
audio-still-saving = Et øyeblikk: opptaket lagres fortsatt.
audio-recording-in-progress = Et opptak pågår.
audio-stop-before-update = Stopp opptaket før du installerer oppdateringen.
audio-system-audio-unavailable = Datamaskinlyd er ikke tilgjengelig. Gi Dowze Note tillatelse i systeminnstillingene.
audio-unavailable = Lyd er ikke tilgjengelig.
audio-unknown-recording = Fant ikke opptaket.

## Transkripsjon og gjenkjenning

transcribe-unknown-language = Ukjent språk.
transcribe-unknown-model = Ukjent transkripsjonsmodell.
transcribe-no-note = Ingen notat.
transcribe-unknown-recording = Fant ikke opptaket.
transcribe-cut-passage = Avsnitt fjernet fra opptaket
transcribe-local-unavailable-web = På nettet kjøres transkripsjonen på serveren.
transcribe-local-unavailable = Transkripsjon på enheten er ikke tilgjengelig.
transcribe-audio-missing = Lyden i opptaket mangler.
transcribe-not-recording = Ingenting tas opp i dette notatet.
transcribe-auto-detect = Gjenkjenn automatisk
recognize-no-handwriting = Utvalget inneholder ingen håndskrift.
recognize-unavailable = Håndskriftgjenkjenning er ikke tilgjengelig på denne enheten.
recognize-math-disabled = Matematikkonvertering er slått av i innstillingene.
recognize-nothing = Ingen tekst ble gjenkjent.
recognize-ocr-unavailable = Tekstgjenkjenning i bilder er ikke tilgjengelig.
graph-not-a-function = «{ $expression }» er ikke en funksjon av x.
graph-unreadable = Dette uttrykket kan ikke leses.
graph-key-root = Nullpunkt for { $name }
graph-key-minimum = Minimum for { $name }
graph-key-maximum = Maksimum for { $name }
graph-key-intersection = Skjæringspunkt { $f } ∩ { $g }

## Synkronisering

sync-disabled = Synkronisering av
sync-connecting = Kobler til …
sync-synced = Oppdatert
sync-offline = Frakoblet
sync-note-reloaded = Notatet ble lastet inn på nytt fra serveren. Åpne det igjen.
sync-change-rejected = Serveren avviste en endring.
sync-connection-error = Kan ikke koble til: { $detail }

## Studier

study-due-under-minute = < 1 min
study-unknown-extension = Ukjent format. Bruk en .txt-, .csv- eller .apkg-fil.

## Maler og verktøy

template-day = Dag
template-todo = Gjøremålsliste
template-month = Måned
template-cornell = Cornell-notater
template-timeline = Tidslinje
template-music = Notelinjer
template-tablature = Tabulatur (6 strenger)
template-engineering = Ingeniørrutenett
template-dot-grid = Prikkrutenett
template-category-creative = Kreativ
template-my-week = Min uke
template-my-day = Min dag
template-priorities = Prioriteringer
template-deadline = Frist
template-cues = Stikkord og spørsmål
template-summary = Sammendrag
template-empty = Denne malen er tom.
tool-selection = Velg
tool-insert = Sett inn
tool-study-tape = Studietape
tool-ruler = Linjal
tool-laser = Laserpeker
tool-arrow = Pil

## Import og eksport

import-pdf-unreadable = Denne PDF-en kan ikke åpnes.
import-ntb-unreadable = Denne .ntb-filen kan ikke åpnes.
import-legacy-unreadable = Dette iOS-notatet kan ikke åpnes.
import-image-format = Ukjent bildeformat.
import-image-format-named = «{ $name }»: ukjent bildeformat.
import-image-unreadable-named = «{ $name }»: bildet kan ikke leses.
import-office-failed = Office-dokumentet kunne ikke konverteres.
import-pdf-pending = PDF-import kommer snart.
export-pdf-failed = PDF-eksporten mislyktes.
export-ntb-failed = .ntb-eksporten mislyktes.
export-render-failed = Siden kunne ikke gjengis.
export-no-image = Ingen bilder å eksportere.
export-font-unreadable = Eksportskriften kunne ikke lastes inn.

## KI

ai-error-server-missing-title = Ingen server er satt opp
ai-error-server-missing-body = Skriv inn serveradressen i Innstillinger › Synkronisering for å bruke KI.
ai-error-offline-title = Ingen tilkobling
ai-error-offline-body = Sjekk tilkoblingen, og prøv igjen.
ai-error-session-title = Økten er utløpt
ai-error-session-body = Logg på igjen i Innstillinger › Synkronisering.
ai-error-quota-title = Du har nådd grensen for KI-bruk
ai-error-quota-resets = Kvoten din fornyes { $date }.
ai-error-quota-lifetime = Denne kvoten fornyes ikke.
ai-error-capability-title = Denne funksjonen er ikke med i abonnementet ditt
ai-error-capability-body = Oppgrader abonnementet for å bruke den.
ai-error-disabled-title = KI er slått av
ai-error-disabled-body = KI er slått av for denne kontoen eller av organisasjonen din.
ai-error-context-title = Ikke nok informasjon
ai-error-context-body = Notatene dine inneholder ikke nok til å svare.
ai-error-too-short-title = For kort
ai-error-too-short-body = En quiz eller studiekort krever minst { $count } ord. Skriv mer i notatet, og prøv igjen.
ai-error-too-long-title = Svært langt notat
ai-error-too-long-body = Bare de første { $count } ordene brukes.
ai-error-no-transcript-title = Ingen transkripsjon
ai-error-no-transcript-body = Ta opp og transkriber lyd i dette notatet for å fullføre notatene dine.
ai-error-note-missing-title = Notatet er ikke på serveren ennå
ai-error-note-missing-body = Synkroniser notatet, og prøv igjen.
ai-error-model-title = Modellen svarte ikke
ai-error-model-body = Prøv igjen om et øyeblikk.
ai-error-superseded-title = Forespørselen ble erstattet
ai-error-superseded-body = En nyere forespørsel tok plassen.
ai-error-cancelled = Avbrutt
ai-error-busy = Serveren er svært opptatt. Prøv igjen snart.
ai-error-turn-conflict-title = Samtalen ble endret et annet sted
ai-error-turn-conflict-body = Samtalen ble endret på en annen enhet og er lastet inn på nytt.
ai-error-interrupted-title = Svaret ble avbrutt
ai-error-interrupted-body = Tilkoblingen ble brutt under svaret.
ai-error-no-captions-title = Ingen teksting
ai-error-no-captions-body = Denne videoen har ingen brukbar teksting.
ai-error-youtube-off-title = YouTube-import er ikke tilgjengelig
ai-error-youtube-off-body = Serveren er ikke satt opp til å importere videoer.
ai-error-convert-off-title = Konvertering er ikke tilgjengelig
ai-error-convert-off-body = Serveren kan ikke konvertere Office-dokumenter.
ai-error-too-large-title = Filen er for stor
ai-error-stale-title = Notatet ble endret under behandlingen
ai-error-stale-body = Endringene dine er beholdt. Kjør fullføringen på nytt.
ai-error-max-images = Høyst fire bilder per melding.
ai-error-images-only-title = Bare bilder
ai-error-images-only-body = Andre filer kan du importere som notat fra biblioteket.
ai-error-image-too-large-title = Bildet er for stort
ai-error-image-too-large-body = Høyst 20 MB per bilde.
ai-error-uploading-title = Bildene lastes opp
ai-error-uploading-body = Vent til bildene er ferdig lastet opp.
ai-error-nothing-to-insert-title = Ingenting å sette inn
ai-error-nothing-to-insert-body = Generer innholdet først.
ai-error-outdated-title = Oppdatering kreves
ai-error-outdated-body = Denne versjonen av Dowze Note er for gammel for serveren.
ai-error-generic-title = Noe gikk galt
ai-error-generic-body = Kode: { $code }
ai-progress-summary = Skriver sammendraget …
ai-progress-key-points = Finner hovedpunktene …
ai-progress-actions = Finner oppgavene …
ai-progress-quiz = Forbereder quizen …
ai-progress-flashcards = Forbereder studiekortene …
ai-progress-blanks = Forbereder utfyllingsoppgaver …
ai-progress-finish = Leser notatene dine …
ai-progress-thinking = Tenker …
ai-progress-waiting = Venter …
ai-progress-retry = Prøver igjen …
ai-progress-searching = Søker i notatene dine …
ai-progress-indexing = Gjør notatene dine klare for chat …
ai-progress-youtube = Importerer videoen …
ai-progress-captions = Leser tekstingen …
ai-progress-upload = Laster opp dokumentet …
ai-progress-convert = Konverterer til PDF …
ai-progress-download = Laster ned PDF-en …
ai-failed = Mislyktes: { $detail }
ai-approve-record = Vil du la chatten starte et opptak?
ai-approve-open-note = Vil du la chatten åpne et notat?
ai-approve-create-note-named = Vil du la chatten opprette notatet «{ $title }»?
ai-approve-create-note = Vil du la chatten opprette et notat?
ai-approve-read-note = Vil du la chatten lese et notat?
ai-approve-open-study = Vil du la chatten åpne studiemodus?
ai-approve-tool = Vil du la chatten bruke «{ $tool }»?
ai-tool-record-ok = Opptaket er startet
ai-tool-record-denied = Opptak avslått
ai-tool-open-ok = Notatet er åpnet
ai-tool-open-denied = Åpning avslått
ai-tool-create-ok = Notatet er opprettet
ai-tool-create-denied = Oppretting avslått
ai-tool-read-ok = Notatet er lest
ai-tool-read-denied = Lesing avslått
ai-tool-study-ok = Studiemodus er åpnet
ai-tool-ok = Handlingen er tillatt
ai-tool-denied = Handlingen er avslått
ai-usage-actions = KI-handlinger
ai-usage-summaries = Sammendrag
ai-usage-uploads = Sendte bilder
ai-usage-youtube = YouTube-importer
ai-usage-flashcards = Importerte studiekort
ai-usage-transcription = Transkripsjon (sekunder)
ai-usage-unlimited = KI: ingen grense
ai-new-conversation = Ny samtale
ai-todo = Å gjøre
ai-youtube-invalid = Denne YouTube-lenken er ugyldig.
ai-youtube-imported = Videoen er importert
ai-youtube-imported-body = «{ $title }» ble importert: notatet kommer med neste synkronisering.
ai-document-converted = Dokumentet er konvertert
ai-deck-added = { $count ->
    [one] Kortstokken «{ $deck }» (1 kort) ble lagt til i notatet og kommer med neste synkronisering.
   *[other] Kortstokken «{ $deck }» ({ $count } kort) ble lagt til i notatet og kommer med neste synkronisering.
}
ai-connector-default-name = En KI-app
ai-connector-scope-search = Søke i notatene dine
ai-connector-scope-read = Lese notatene dine og sammendragene av dem
ai-connector-scope-transcripts = Lese transkripsjonene dine
ai-error-busy-title = Serveren er opptatt
ai-index-ready = { $count ->
    [one] 1 notat klart for chat
   *[other] { $count } notater klare for chat
}
ai-notice-prefix = KI: { $text }
ai-usage-badge = KI: { $used } / { $limit }
ai-usage-other = Teller
ai-deck-default-name = Kort
ai-report-reason-inaccurate = Unøyaktig eller villedende
ai-report-reason-harmful = Skadelig
ai-report-reason-offensive = Støtende eller hatefullt
ai-report-reason-sexual = Seksuelt innhold
ai-report-reason-self-harm = Selvskading
ai-report-reason-privacy = Brudd på personvern
ai-report-reason-copyright = Opphavsrett
ai-report-reason-other = Annet
ai-report-unknown-reason = Ukjent årsak til rapport
ai-report-answer-missing-title = Fant ikke svaret
ai-report-answer-missing-body = Dette svaret er ikke lagret på serveren ennå.
ai-report-result-missing = Fant ikke resultatet
ai-report-sent = Takk: rapporten din er sendt.
ai-report-already = Du har allerede rapportert dette svaret.
ai-report-rate-title = For mange rapporter
ai-report-rate-body = Du har nådd dagens grense for rapporter. Prøv igjen i morgen.

## Kalender

calendar-new-course = Nytt kurs
calendar-meeting = Møte
calendar-event = Hendelse
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = Oppgaver fra { $date }
calendar-recurrence-daily = hver dag
calendar-recurrence-weekdays = ukedager
calendar-recurrence-weekends = helger
calendar-recurrence-every-two-weeks = annenhver uke
calendar-recurrence-weekly = hver uke
calendar-recurrence-monthly = hver måned
calendar-recurrence-yearly = hvert år
calendar-recurrence-frequent = flere ganger om dagen
calendar-recurrence-recurring = gjentakende
calendar-happening-now = Nå
calendar-starting-soon = Snart
calendar-no-more-today = Ikke mer i dag
calendar-coming-up = Kommende
calendar-start-note = Start et notat
calendar-start-note-for = Start et notat for { $title }
calendar-open-note = Åpne notatet
calendar-record = Ta opp
calendar-join = Bli med i møtet
calendar-join-prompt = Vil du også bli med i møtet?
calendar-reminder-title = { $title } starter
calendar-reminder-title-untitled = En samtale starter
calendar-reminder-subtitle = Ta det opp i et nytt notat.
calendar-reminder-mute-cant-record = Jeg kan ikke ta opp
calendar-reminder-mute-no-notes = Jeg trenger ikke notater
calendar-recording-consent = Ved å ta opp bekrefter du at du har informert deltakerne.
calendar-connect-title = Koble til en kalender
calendar-connecting = Kobler til …
calendar-finish-in-browser = Fullfør tilkoblingen i nettleseren, og kom så tilbake hit.
calendar-connected-as = Koblet til { $service } som { $email }
calendar-link-connected-to = Koblet til { $host }
calendar-sync-complete = Kalenderen er synkronisert.
calendar-sync-failed = Synkroniseringen av kalenderen mislyktes.
calendar-disconnect-failed = Kunne ikke koble fra. Prøv igjen.
calendar-connect-failed = Kunne ikke starte tilkoblingen. Prøv igjen.
calendar-microsoft-revoke-hint = For å fjerne tilgangen helt åpner du innstillingene for Microsoft-kontoen din.
calendar-link-invalid = Denne lenken er ugyldig.
calendar-link-not-calendar = Denne lenken åpner en nettside. Lim inn lenken som slutter på .ics.
calendar-link-failed = Kalenderen kunne ikke lastes inn. Prøv igjen.
calendar-link-too-large = Denne kalenderen er for stor.
calendar-state-not-connected = Koble til kalenderen din for å få et notat for hver time eller hvert møte.
calendar-state-no-calendar = Ingen kalender? Legg til hendelsene dine selv.
calendar-state-loading = Laster inn hendelser …
calendar-state-no-events = Denne kalenderen har ingen hendelser.
calendar-state-no-access = Dowze Note kan ikke se kalenderen din. Koble den til på nytt, og gi tilgang til kalenderen.
calendar-state-reconnect = Koble til kalenderen på nytt for å se hendelsene dine.
calendar-state-load-failed = Kalenderen kunne ikke lastes inn. Prøv igjen.
calendar-form-missing-name = Gi hendelsen et navn.
calendar-form-missing-time = Velg et klokkeslett.
calendar-form-missing-date = Velg en dato eller dagene den gjentas.
calendar-error-server-required = Logg på for å bruke denne funksjonen.
calendar-error-unknown-event = Fant ikke hendelsen.
calendar-error-unknown-course = Fant ikke kurset.
calendar-error-empty-name = Navnet kan ikke være tomt.
calendar-error-past-date = Denne datoen har allerede vært.
calendar-error-folder-not-created = Mappen kunne ikke opprettes.
calendar-error-no-card = Ingen påminnelse vises.
calendar-error-no-file = Ingen fil er valgt.
calendar-error-no-retry = Kan ikke prøve igjen.
calendar-error-no-review = Ingenting å gjennomgå.
calendar-error-nothing-to-add = Ingenting å legge til.
calendar-error-adding = Legger til …
calendar-error-folder-deleted = Mappen ble slettet.
syllabus-analyzing-title = Leser emneplanen din …
syllabus-analyzing-body = Finner undervisning, eksamener og frister.
syllabus-not-syllabus-title = Dette ser ikke ut som en emneplan
syllabus-not-syllabus-body = Prøv et dokument med undervisningstider, eksamener eller frister.
syllabus-invalid-pdf-title = Kan ikke lese filen
syllabus-invalid-pdf-body = Denne filen åpnes ikke som PDF. Eksporter den på nytt, eller velg en annen.
syllabus-too-large-title = Filen er for stor
syllabus-too-large-body = Emneplaner kan være opptil { $limit }.
syllabus-rate-limited-title = Timegrensen er nådd
syllabus-rate-limited-body = Du har importert mange emneplaner på kort tid.
syllabus-retry-at = Prøv igjen etter { $time }.
syllabus-unavailable-title = Ikke tilgjengelig
syllabus-unavailable-body = Import av emneplaner tilbys ikke for denne kontoen.
syllabus-busy-title = Serverne er opptatt
syllabus-busy-body = Mange emneplaner leses akkurat nå. Prøv igjen snart.
syllabus-network-blocked = Nettverket ditt blokkerer kanskje importen. Prøv et annet nettverk.
syllabus-generic-error = Noe gikk galt. Prøv igjen.
syllabus-import-anyway = Importer dokumentet som et notat
syllabus-report = Rapporter et problem
syllabus-banner-review = Sjekk kurset og datoene: de legges til i kalenderen din.
syllabus-banner-all-past = Alt har allerede vært: ingenting legges til.
syllabus-banner-no-dates = Sjekk navnet på kurset.
syllabus-no-classes = Fant ingen undervisningstimer.
syllabus-classes-all-past = Disse timene er avsluttet.
syllabus-no-dates = Ingen kommende datoer.
syllabus-dates-all-past = Alle datoene har vært.
syllabus-end-before-start = Sluttidspunktet må være etter starttidspunktet.
syllabus-fill-required = Fyll ut de obligatoriske feltene for å lagre.
syllabus-add-course = Legg til kurs

## Abonnementer og kjøp

billing-current-plan = Nåværende abonnement
billing-renews-on = Fornyes automatisk { $date }
billing-expires-on = Utløper { $date }
billing-ends-on = Avsluttes { $date }
billing-trial-ends = { $count ->
    [one] Prøveperiode: 1 dag igjen
   *[other] Prøveperiode: { $count } dager igjen
}
billing-trial-ends-today = Prøveperioden din avsluttes i dag.
billing-payment-issue = Betalingen mislyktes. Oppdater betalingsmåten din før { $date }.
billing-manage = Administrer abonnementet
billing-managed-by-apple = Dette abonnementet administreres av Apple, i innstillingene for Apple-kontoen din.
billing-managed-by-google = Dette abonnementet administreres i Google Play.
billing-contact-admin = Kontakt administratoren for organisasjonen din.
billing-note-limit = Notatgrense
billing-note-count = { $used } / { $limit } notater
billing-note-limit-reached = Du har nådd notatgrensen for abonnementet ditt.
billing-ai-usage = KI-bruk
billing-ai-usage-percent = { $percent } % brukt
billing-ai-resets-on = Fornyes { $date }
billing-ai-never-resets = Fornyes ikke
billing-upgrade = Oppgrader
billing-restore = Gjenopprett kjøp
billing-start-trial = Prøv gratis
billing-subscribed-title = Velkommen til { $plan }
billing-activating = Aktiverer abonnementet ditt …
billing-pending = Kjøpet venter på godkjenning.
billing-org-inactive-title = Organisasjonens abonnement er inaktivt
billing-org-inactive-owner = Oppdater faktureringen for å fortsette.
billing-org-inactive-member = Kontakt eieren av organisasjonen.
billing-org-inactive-notes = Du kan fortsatt se notatene dine.
paywall-note-limit-title = Notatgrensen er nådd
paywall-note-limit-body = { $allowed ->
    [0] Oppgrader abonnementet for å opprette flere notater.
    [one] Du kan opprette 1 notat til. Oppgrader for å fjerne grensen.
   *[other] Du kan opprette { $allowed } notater til. Oppgrader for å fjerne grensen.
}
paywall-recover-blocked = Disse notatene kan ikke gjenopprettes mens du er på grensen.
paywall-capability-title = Tilgjengelig i høyere abonnementer
paywall-quota-monthly = Du har brukt opp kvoten for denne måneden. Den fornyes { $date }.
paywall-quota-lifetime = Du har brukt opp kvoten din, og den fornyes ikke.
paywall-history-locked = { $days ->
    [one] Abonnementet ditt inkluderer 1 dag med historikk.
   *[other] Abonnementet ditt inkluderer { $days } dager med historikk.
}
paywall-flashcard-limit = { $remaining ->
    [one] Du kan importere 1 kort til.
   *[other] Du kan importere { $remaining } kort til.
}
purchase-error-cancelled = Kjøpet ble avbrutt.
purchase-error-not-allowed = Kjøp er slått av på denne enheten.
purchase-error-unavailable = Dette produktet er ikke tilgjengelig.
purchase-error-other-account = Dette kjøpet tilhører en annen Dowze Note-konto.
purchase-error-invalid = Kjøpet kunne ikke bekreftes.
purchase-error-store = Appbutikken svarer ikke.
purchase-error-network = Du trenger en tilkobling for å kjøpe.
purchase-error-session-expired = Betalingsøkten er utløpt. Start på nytt.
purchase-error-no-subscription = Ingen abonnement å administrere.

## Verktøy, figurer og maler (etiketter)

tool-pen = Penn
tool-pencil = Blyant
tool-highlighter = Merkepenn
tool-calligraphy = Kalligrafipenn
tool-eraser = Viskelær
tool-shapes = Figurer
tool-text = Tekst
tool-hand = Panorer
tool-zoom = Forstørrelsesglass
tool-comment = Kommentar
tool-record = Ta opp
shape-line = Linje
shape-rectangle = Rektangel
shape-ellipse = Ellipse
shape-triangle = Trekant
shape-star = Stjerne
shape-diamond = Rombe
shape-polygon = Mangekant
template-week = Uke
template-hexagons = Sekskanter
template-storyboard = Storyboard
template-category-organization = Planlegging
template-category-study = Studier
template-category-music = Musikk
template-category-grids = Rutenett

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = Økten er utløpt
sync-update-required = Oppdatering kreves
sync-asset-rejected = Et vedlegg ble avvist av serveren.
sync-asset-retry = Et vedlegg kom ufullstendig fram; prøver på nytt.
sync-request-failed = En synkroniseringsforespørsel mislyktes (status { $status }).
sync-log-unreadable = Synkroniseringsloggen kan ikke leses.
editor-sample-outside-stroke = Dette punktet hører ikke til den gjeldende streken.
recognize-language-unsupported = Språket { $language } støttes ikke.
recognize-math-blocks-unavailable = Matteblokker er ikke tilgjengelige i denne versjonen.

## Plans: name from the server's plan id (the server's display name is only a fallback)
plan-name-free = Gratis
plan-name-notes = Notater
plan-name-study = Studie
plan-name-study-max = Studie Max
plan-name-team = Team
plan-name-team-max = Team Max
plan-name-school = Skole
plan-name-perpetual = Engangskjøp
plan-name-unlimited = Egendriftet
recognize-model-too-long = { $file }: svaret er lengre enn forventet
recognize-model-incomplete = { $file }: ufullstendig nedlasting ({ $have } / { $size } byte)
recognize-model-checksum = Kontrollsummen stemmer ikke: { $file }
