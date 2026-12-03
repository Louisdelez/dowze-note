# Dowze Note — Danish catalog. MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.

## Formater

month-long-1 = januar
month-long-2 = februar
month-long-3 = marts
month-long-4 = april
month-long-5 = maj
month-long-6 = juni
month-long-7 = juli
month-long-8 = august
month-long-9 = september
month-long-10 = oktober
month-long-11 = november
month-long-12 = december
month-short-1 = jan.
month-short-2 = feb.
month-short-3 = mar.
month-short-4 = apr.
month-short-5 = maj
month-short-6 = jun.
month-short-7 = jul.
month-short-8 = aug.
month-short-9 = sep.
month-short-10 = okt.
month-short-11 = nov.
month-short-12 = dec.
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
date-weekday = { $weekday } den { $day }. { $month }
clock-style = h24
time-am = AM
time-pm = PM
relative-now = lige nu
relative-minutes-ago = { $count ->
    [one] for 1 minut siden
   *[other] for { $count } minutter siden
}
relative-hours-ago = { $count ->
    [one] for 1 time siden
   *[other] for { $count } timer siden
}
relative-days-ago = { $count ->
    [one] for 1 dag siden
   *[other] for { $count } dage siden
}
relative-in-minutes = { $count ->
    [one] om 1 minut
   *[other] om { $count } minutter
}
relative-in-hours = { $count ->
    [one] om 1 time
   *[other] om { $count } timer
}
relative-in-days = { $count ->
    [one] om 1 dag
   *[other] om { $count } dage
}
relative-today-at = i dag, { $time }
relative-yesterday-at = i går, { $time }
relative-tomorrow-at = i morgen, { $time }
day-today = I dag
day-tomorrow = I morgen
day-yesterday = I går
duration-under-minute = under et minut
duration-minutes-short = { $count } min.
duration-hours-short = { $count } t
duration-days-short = { $count } d.
duration-months = { $count ->
    [one] { $count } måned
   *[other] { $count } måneder
}
duration-years = { $count ->
    [one] { $count } år
   *[other] { $count } år
}

## Bibliotek

library-all-notes = Alle noter
library-recents = Seneste
library-favorites = Favoritter
library-unfiled = Ikke arkiveret
library-unfiled-one = Ikke arkiveret
library-trash = Nyligt slettet
library-shared-with-me = Delt med mig
library-my-library = Mit bibliotek
library-empty-all = Dine noter og importer vises her.
library-empty-folder = Mappen »{ $name }« er tom.
library-empty-search = Intet matcher denne søgning.
library-empty-trash = Slettede noter gemmes her i 30 dage.
library-empty-favorites = Markér noter som favoritter for at finde dem her.
library-empty-recents = Noter, du åbner, vises her.
library-search-results = Resultater for »{ $query }«
library-untitled-divider = Unavngivet skillelinje
library-untitled-subject = Unavngivet emne
library-untitled-folder = Unavngivet mappe
library-untitled-note = Unavngivet note
library-dated-note = Note fra { $date }
library-untitled = Uden titel
library-folders = Mapper
library-copy-title = { $title } (kopi)
library-export-archive-name = Dowze Note-bibliotek.zip
library-folder-not-found = Mappen blev ikke fundet.
library-folder-too-deep = Mapper kan højst indlejres seks niveauer.
library-move-impossible = Kan ikke flyttes: det ville skabe en løkke eller for mange niveauer.

## Editor

editor-unknown-panel = Denne visning findes ikke længere.
editor-invalid-id = Ugyldigt id.
editor-unknown-sticker = Mærkatet blev ikke fundet.
editor-unknown-template = Skabelonen blev ikke fundet.
editor-no-thumbnail = Ingen miniature tilgængelig.
editor-select-two = Vælg mindst to elementer.
editor-no-group = Markeringen indeholder ingen gruppe.
editor-empty-selection = Intet er markeret.
editor-select-one-image = Vælg ét billede.
editor-feature-unavailable = Denne funktion er ikke tilgængelig her.
editor-last-page = Du kan ikke slette den sidste side.
editor-unknown-page = Siden blev ikke fundet.
editor-image-unreadable = Billedet kan ikke læses.
editor-no-strokes-in-image = Der blev ikke fundet nogen streger i billedet.
editor-no-image-selected = Intet billede valgt.
editor-image-missing = Billedet mangler i lageret.
editor-unknown-tool = Ukendt værktøj.
editor-templates-whiteboard = Skabeloner gælder ikke for en whiteboard.
editor-unknown-deck = Bunken med studiekort blev ikke fundet.
editor-unknown-card = Studiekortet blev ikke fundet.
editor-no-text-editing = Der redigeres ingen tekst.
editor-no-table-cell = Der redigeres ingen tabelcelle.
editor-not-a-formula = Dette er ikke en formel.
editor-pageless-hint = Skift til layoutet uden sider for at skrive uden for siderne.
editor-read-only = Denne note er skrivebeskyttet.
editor-no-open-note = Ingen note er åben.

## Lyd

audio-recording-elsewhere = Der er allerede en optagelse i gang i en anden note.
audio-recording-other-tab = Der er en optagelse i gang i en anden fane.
audio-mic-permission-denied = Dowze Note kan ikke bruge mikrofonen. Giv adgang i dine systemindstillinger.
audio-no-microphone = Ingen mikrofon tilgængelig. Tilslut eller tænd en mikrofon.
audio-mic-in-use = En anden app bruger mikrofonen.
audio-format-unsupported = Dette lydformat understøttes ikke.
audio-could-not-start = Optagelsen startede ikke. Prøv igen.
audio-mic-muted = Mikrofonen er slået fra: der optages ikke noget.
audio-mic-unplugged = Mikrofonen blev frakoblet. Optagelsen blev stoppet og gemt.
audio-error = Problem med optagelsen.
audio-error-detail = Problem med optagelsen: { $detail }
audio-playback-failed = Optagelsen kan ikke afspilles.
audio-stopped = Optagelsen er stoppet.
audio-input-from = Optager fra { $device }
audio-poor-input = Den indkommende lyd er af dårlig kvalitet.
audio-no-sound = Der kommer ingen lyd ind.
audio-stopped-silence = Optagelsen stoppede efter 15 minutters stilhed.
audio-stopped-meeting-ended = Mødet sluttede, så optagelsen blev stoppet.
audio-stopped-note-deleted = Noten blev slettet, så optagelsen blev stoppet.
audio-recording-deleted = Optagelsen er slettet.
audio-recovered = En afbrudt optagelse blev gendannet.
audio-cannot-delete-recording-note = Du kan ikke slette en note, mens den optager.
audio-still-saving = Et øjeblik: optagelsen gemmes stadig.
audio-recording-in-progress = En optagelse er i gang.
audio-stop-before-update = Stop optagelsen, før du installerer opdateringen.
audio-system-audio-unavailable = Computerens lyd er ikke tilgængelig. Giv Dowze Note adgang i dine systemindstillinger.
audio-unavailable = Lyd er ikke tilgængelig.
audio-unknown-recording = Optagelsen blev ikke fundet.

## Transskription og genkendelse

transcribe-unknown-language = Ukendt sprog.
transcribe-unknown-model = Ukendt transskriptionsmodel.
transcribe-no-note = Ingen note.
transcribe-unknown-recording = Optagelsen blev ikke fundet.
transcribe-cut-passage = Afsnit fjernet fra optagelsen
transcribe-local-unavailable-web = På nettet foregår transskriptionen på serveren.
transcribe-local-unavailable = Transskription på enheden er ikke tilgængelig.
transcribe-audio-missing = Optagelsens lyd mangler.
transcribe-not-recording = Der optages ikke i denne note.
transcribe-auto-detect = Registrer automatisk
recognize-no-handwriting = Markeringen indeholder ingen håndskrift.
recognize-unavailable = Genkendelse af håndskrift er ikke tilgængelig på denne enhed.
recognize-math-disabled = Konvertering af matematik er slået fra i indstillingerne.
recognize-nothing = Der blev ikke genkendt nogen tekst.
recognize-ocr-unavailable = Tekstgenkendelse i billeder er ikke tilgængelig.
graph-not-a-function = »{ $expression }« er ikke en funktion af x.
graph-unreadable = Udtrykket kan ikke læses.
graph-key-root = Nulpunkt for { $name }
graph-key-minimum = Minimum for { $name }
graph-key-maximum = Maksimum for { $name }
graph-key-intersection = Skæring { $f } ∩ { $g }

## Synkronisering

sync-disabled = Synkronisering slået fra
sync-connecting = Opretter forbindelse…
sync-synced = Opdateret
sync-offline = Offline
sync-note-reloaded = Noten blev genindlæst fra serveren. Åbn den igen.
sync-change-rejected = Serveren afviste en ændring.
sync-connection-error = Kan ikke oprette forbindelse: { $detail }

## Studie

study-due-under-minute = < 1 min.
study-unknown-extension = Ukendt format. Brug en .txt-, .csv- eller .apkg-fil.

## Skabeloner og værktøjer

template-day = Dag
template-todo = Opgaveliste
template-month = Måned
template-cornell = Cornell-noter
template-timeline = Tidslinje
template-music = Nodelinjer
template-tablature = Tabulatur (6 strenge)
template-engineering = Teknisk gitter
template-dot-grid = Prikgitter
template-category-creative = Kreativ
template-my-week = Min uge
template-my-day = Min dag
template-priorities = Prioriteter
template-deadline = Frist
template-cues = Stikord og spørgsmål
template-summary = Opsummering
template-empty = Denne skabelon er tom.
tool-selection = Markér
tool-insert = Indsæt
tool-study-tape = Studietape
tool-ruler = Lineal
tool-laser = Laserpointer
tool-arrow = Pil

## Import og eksport

import-pdf-unreadable = Denne PDF kan ikke åbnes.
import-ntb-unreadable = Denne .ntb-fil kan ikke åbnes.
import-legacy-unreadable = Denne iOS-note kan ikke åbnes.
import-image-format = Ukendt billedformat.
import-image-format-named = »{ $name }«: ukendt billedformat.
import-image-unreadable-named = »{ $name }«: billedet kan ikke læses.
import-office-failed = Office-dokumentet kunne ikke konverteres.
import-pdf-pending = Import af PDF kommer snart.
export-pdf-failed = PDF-eksporten mislykkedes.
export-ntb-failed = .ntb-eksporten mislykkedes.
export-render-failed = Siden kunne ikke gengives.
export-no-image = Intet billede at eksportere.
export-font-unreadable = Eksportskrifttypen kunne ikke indlæses.

## AI

ai-error-server-missing-title = Ingen server konfigureret
ai-error-server-missing-body = Angiv serveradressen under Indstillinger › Synkronisering for at bruge AI.
ai-error-offline-title = Ingen forbindelse
ai-error-offline-body = Tjek din forbindelse, og prøv så igen.
ai-error-session-title = Sessionen er udløbet
ai-error-session-body = Log ind igen under Indstillinger › Synkronisering.
ai-error-quota-title = Du har nået din grænse for brug af AI
ai-error-quota-resets = Din kvote fornyes den { $date }.
ai-error-quota-lifetime = Denne kvote fornyes ikke.
ai-error-capability-title = Denne funktion er ikke med i dit abonnement
ai-error-capability-body = Opgrader dit abonnement for at bruge den.
ai-error-disabled-title = AI er slået fra
ai-error-disabled-body = AI er slået fra for denne konto eller af din organisation.
ai-error-context-title = Ikke nok oplysninger
ai-error-context-body = Dine noter indeholder ikke nok til at svare.
ai-error-too-short-title = For kort
ai-error-too-short-body = En quiz eller studiekort kræver mindst { $count } ord. Udbyg noten, og prøv igen.
ai-error-too-long-title = Meget lang note
ai-error-too-long-body = Kun de første { $count } ord bruges.
ai-error-no-transcript-title = Ingen transskription
ai-error-no-transcript-body = Optag og transskribér lyd i denne note for at færdiggøre dine noter.
ai-error-note-missing-title = Noten er ikke på serveren endnu
ai-error-note-missing-body = Synkroniser noten, og prøv så igen.
ai-error-model-title = Modellen svarede ikke
ai-error-model-body = Prøv igen om et øjeblik.
ai-error-superseded-title = Anmodningen er erstattet
ai-error-superseded-body = En nyere anmodning har overtaget dens plads.
ai-error-cancelled = Annulleret
ai-error-busy = Serveren har meget travlt. Prøv igen snart.
ai-error-turn-conflict-title = Samtalen er ændret et andet sted
ai-error-turn-conflict-body = Samtalen blev ændret på en anden enhed og er blevet genindlæst.
ai-error-interrupted-title = Svaret blev afbrudt
ai-error-interrupted-body = Forbindelsen blev afbrudt under svaret.
ai-error-no-captions-title = Ingen undertekster
ai-error-no-captions-body = Denne video har ingen brugbare undertekster.
ai-error-youtube-off-title = YouTube-import er ikke tilgængelig
ai-error-youtube-off-body = Serveren er ikke sat op til at importere videoer.
ai-error-convert-off-title = Konvertering er ikke tilgængelig
ai-error-convert-off-body = Serveren kan ikke konvertere Office-dokumenter.
ai-error-too-large-title = Filen er for stor
ai-error-stale-title = Noten blev ændret under behandlingen
ai-error-stale-body = Dine ændringer er bevaret. Kør udfyldningen igen.
ai-error-max-images = Højst fire billeder pr. besked.
ai-error-images-only-title = Kun billeder
ai-error-images-only-body = Andre filer kan du importere som en note fra biblioteket.
ai-error-image-too-large-title = Billedet er for stort
ai-error-image-too-large-body = Højst 20 MB pr. billede.
ai-error-uploading-title = Billederne uploades
ai-error-uploading-body = Vent, til billederne er færdige med at uploade.
ai-error-nothing-to-insert-title = Intet at indsætte
ai-error-nothing-to-insert-body = Generér indholdet først.
ai-error-outdated-title = Opdatering påkrævet
ai-error-outdated-body = Denne version af Dowze Note er for gammel til serveren.
ai-error-generic-title = Noget gik galt
ai-error-generic-body = Kode: { $code }
ai-progress-summary = Skriver opsummeringen…
ai-progress-key-points = Finder hovedpunkter…
ai-progress-actions = Finder opgaver…
ai-progress-quiz = Forbereder quizzen…
ai-progress-flashcards = Forbereder studiekort…
ai-progress-blanks = Forbereder udfyldningsopgaver…
ai-progress-finish = Læser dine noter…
ai-progress-thinking = Tænker…
ai-progress-waiting = Venter…
ai-progress-retry = Prøver igen…
ai-progress-searching = Søger i dine noter…
ai-progress-indexing = Gør dine noter klar til chatten…
ai-progress-youtube = Importerer videoen…
ai-progress-captions = Læser undertekster…
ai-progress-upload = Uploader dokumentet…
ai-progress-convert = Konverterer til PDF…
ai-progress-download = Downloader PDF'en…
ai-failed = Mislykkedes: { $detail }
ai-approve-record = Lad chatten starte en optagelse?
ai-approve-open-note = Lad chatten åbne en note?
ai-approve-create-note-named = Lad chatten oprette noten »{ $title }«?
ai-approve-create-note = Lad chatten oprette en note?
ai-approve-read-note = Lad chatten læse en note?
ai-approve-open-study = Lad chatten åbne studietilstand?
ai-approve-tool = Lad chatten bruge »{ $tool }«?
ai-tool-record-ok = Optagelse startet
ai-tool-record-denied = Optagelse afvist
ai-tool-open-ok = Note åbnet
ai-tool-open-denied = Åbning afvist
ai-tool-create-ok = Note oprettet
ai-tool-create-denied = Oprettelse afvist
ai-tool-read-ok = Note læst
ai-tool-read-denied = Læsning afvist
ai-tool-study-ok = Studietilstand åbnet
ai-tool-ok = Handling tilladt
ai-tool-denied = Handling afvist
ai-usage-actions = AI-handlinger
ai-usage-summaries = Opsummeringer
ai-usage-uploads = Sendte billeder
ai-usage-youtube = YouTube-importer
ai-usage-flashcards = Importerede studiekort
ai-usage-transcription = Transskription (sekunder)
ai-usage-unlimited = AI: ingen grænse
ai-new-conversation = Ny samtale
ai-todo = Skal gøres
ai-youtube-invalid = Dette YouTube-link er ugyldigt.
ai-youtube-imported = Video importeret
ai-youtube-imported-body = »{ $title }« blev importeret: noten kommer med næste synkronisering.
ai-document-converted = Dokument konverteret
ai-deck-added = { $count ->
    [one] Bunken »{ $deck }« (1 kort) blev føjet til noten og kommer med næste synkronisering.
   *[other] Bunken »{ $deck }« ({ $count } kort) blev føjet til noten og kommer med næste synkronisering.
}
ai-connector-default-name = En AI-app
ai-connector-scope-search = Søge i dine noter
ai-connector-scope-read = Læse dine noter og deres opsummeringer
ai-connector-scope-transcripts = Læse dine transskriptioner
ai-error-busy-title = Serveren er optaget
ai-index-ready = { $count ->
    [one] 1 note klar til chat
   *[other] { $count } noter klar til chat
}
ai-notice-prefix = AI: { $text }
ai-usage-badge = AI: { $used } / { $limit }
ai-usage-other = Tæller
ai-deck-default-name = Kort
ai-report-reason-inaccurate = Upræcist eller vildledende
ai-report-reason-harmful = Skadeligt
ai-report-reason-offensive = Stødende eller hadefuldt
ai-report-reason-sexual = Seksuelt indhold
ai-report-reason-self-harm = Selvskade
ai-report-reason-privacy = Krænkelse af privatlivet
ai-report-reason-copyright = Ophavsret
ai-report-reason-other = Andet
ai-report-unknown-reason = Ukendt årsag til anmeldelse
ai-report-answer-missing-title = Svaret blev ikke fundet
ai-report-answer-missing-body = Dette svar er endnu ikke gemt på serveren.
ai-report-result-missing = Resultatet blev ikke fundet
ai-report-sent = Tak: din anmeldelse er sendt.
ai-report-already = Du har allerede anmeldt dette svar.
ai-report-rate-title = For mange anmeldelser
ai-report-rate-body = Du har nået dagens grænse for anmeldelser. Prøv igen i morgen.

## Kalender

calendar-new-course = Nyt kursus
calendar-meeting = Møde
calendar-event = Begivenhed
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = Opgaver fra { $date }
calendar-recurrence-daily = hver dag
calendar-recurrence-weekdays = på hverdage
calendar-recurrence-weekends = i weekenden
calendar-recurrence-every-two-weeks = hver anden uge
calendar-recurrence-weekly = ugentligt
calendar-recurrence-monthly = månedligt
calendar-recurrence-yearly = årligt
calendar-recurrence-frequent = flere gange om dagen
calendar-recurrence-recurring = tilbagevendende
calendar-happening-now = Nu
calendar-starting-soon = Snart
calendar-no-more-today = Ikke mere i dag
calendar-coming-up = Kommende
calendar-start-note = Start en note
calendar-start-note-for = Start en note til { $title }
calendar-open-note = Åbn note
calendar-record = Optag
calendar-join = Deltag i møde
calendar-join-prompt = Vil du også deltage i mødet?
calendar-reminder-title = { $title } begynder
calendar-reminder-title-untitled = Et opkald begynder
calendar-reminder-subtitle = Optag det i en ny note.
calendar-reminder-mute-cant-record = Jeg kan ikke optage
calendar-reminder-mute-no-notes = Jeg har ikke brug for noter
calendar-recording-consent = Ved at optage bekræfter du, at du har informeret deltagerne.
calendar-connect-title = Forbind en kalender
calendar-connecting = Opretter forbindelse…
calendar-finish-in-browser = Gør forbindelsen færdig i din browser, og vend så tilbage hertil.
calendar-connected-as = Forbundet til { $service } som { $email }
calendar-link-connected-to = Forbundet til { $host }
calendar-sync-complete = Kalenderen er synkroniseret.
calendar-sync-failed = Synkronisering af kalenderen mislykkedes.
calendar-disconnect-failed = Kunne ikke afbryde forbindelsen. Prøv igen.
calendar-connect-failed = Kunne ikke begynde at oprette forbindelse. Prøv igen.
calendar-microsoft-revoke-hint = Åbn indstillingerne for din Microsoft-konto for at fjerne adgangen helt.
calendar-link-invalid = Dette link er ugyldigt.
calendar-link-not-calendar = Dette link åbner en webside. Indsæt linket, der ender på .ics.
calendar-link-failed = Kalenderen kunne ikke indlæses. Prøv igen.
calendar-link-too-large = Denne kalender er for stor.
calendar-state-not-connected = Forbind din kalender for at få en note til hver undervisningstime eller hvert møde.
calendar-state-no-calendar = Ingen kalender? Tilføj selv dine begivenheder.
calendar-state-loading = Indlæser begivenheder…
calendar-state-no-events = Denne kalender har ingen begivenheder.
calendar-state-no-access = Dowze Note kan ikke se din kalender. Forbind den igen, og giv adgang til kalenderen.
calendar-state-reconnect = Forbind din kalender igen for at se dine begivenheder.
calendar-state-load-failed = Kalenderen kunne ikke indlæses. Prøv igen.
calendar-form-missing-name = Giv begivenheden et navn.
calendar-form-missing-time = Vælg et tidspunkt.
calendar-form-missing-date = Vælg en dato eller de dage, den gentages.
calendar-error-server-required = Log ind for at bruge denne funktion.
calendar-error-unknown-event = Begivenheden blev ikke fundet.
calendar-error-unknown-course = Kurset blev ikke fundet.
calendar-error-empty-name = Navnet må ikke være tomt.
calendar-error-past-date = Denne dato er allerede passeret.
calendar-error-folder-not-created = Mappen kunne ikke oprettes.
calendar-error-no-card = Der vises ingen påmindelse.
calendar-error-no-file = Ingen fil valgt.
calendar-error-no-retry = Kan ikke prøve igen.
calendar-error-no-review = Intet at gennemgå.
calendar-error-nothing-to-add = Intet at tilføje.
calendar-error-adding = Tilføjer…
calendar-error-folder-deleted = Mappen blev slettet.
syllabus-analyzing-title = Læser din kursusplan…
syllabus-analyzing-body = Finder undervisningstimer, eksamener og frister.
syllabus-not-syllabus-title = Det ligner ikke en kursusplan
syllabus-not-syllabus-body = Prøv et dokument med undervisningstider, eksamener eller frister.
syllabus-invalid-pdf-title = Filen kan ikke læses
syllabus-invalid-pdf-body = Filen kan ikke åbnes som PDF. Eksportér den igen, eller vælg en anden.
syllabus-too-large-title = Filen er for stor
syllabus-too-large-body = Kursusplaner må højst fylde { $limit }.
syllabus-rate-limited-title = Timegrænsen er nået
syllabus-rate-limited-body = Du har importeret mange kursusplaner på kort tid.
syllabus-retry-at = Prøv igen efter { $time }.
syllabus-unavailable-title = Ikke tilgængelig
syllabus-unavailable-body = Import af kursusplaner tilbydes ikke for denne konto.
syllabus-busy-title = Serverne har travlt
syllabus-busy-body = Der læses mange kursusplaner lige nu. Prøv igen snart.
syllabus-network-blocked = Dit netværk blokerer måske importen. Prøv et andet netværk.
syllabus-generic-error = Noget gik galt. Prøv igen.
syllabus-import-anyway = Importér dokumentet som en note
syllabus-report = Rapportér et problem
syllabus-banner-review = Tjek kurset og datoerne: de bliver føjet til din kalender.
syllabus-banner-all-past = Alt ligger i fortiden: intet bliver tilføjet.
syllabus-banner-no-dates = Tjek kursets navn.
syllabus-no-classes = Ingen undervisningstimer fundet.
syllabus-classes-all-past = Disse undervisningstimer er slut.
syllabus-no-dates = Ingen kommende datoer.
syllabus-dates-all-past = Alle datoerne er passeret.
syllabus-end-before-start = Sluttidspunktet skal ligge efter starttidspunktet.
syllabus-fill-required = Udfyld de påkrævede felter for at gemme.
syllabus-add-course = Tilføj kursus

## Abonnementer og køb

billing-current-plan = Nuværende abonnement
billing-renews-on = Fornyes automatisk den { $date }
billing-expires-on = Udløber den { $date }
billing-ends-on = Slutter den { $date }
billing-trial-ends = { $count ->
    [one] Prøveperiode: 1 dag tilbage
   *[other] Prøveperiode: { $count } dage tilbage
}
billing-trial-ends-today = Din prøveperiode slutter i dag.
billing-payment-issue = Betalingen mislykkedes. Opdater din betalingsmetode inden den { $date }.
billing-manage = Administrer abonnement
billing-managed-by-apple = Dette abonnement administreres af Apple i indstillingerne for din Apple-konto.
billing-managed-by-google = Dette abonnement administreres i Google Play.
billing-contact-admin = Kontakt din organisations administrator.
billing-note-limit = Grænse for noter
billing-note-count = { $used } / { $limit } noter
billing-note-limit-reached = Du har nået dit abonnements grænse for noter.
billing-ai-usage = Brug af AI
billing-ai-usage-percent = { $percent } % brugt
billing-ai-resets-on = Fornyes den { $date }
billing-ai-never-resets = Fornyes ikke
billing-upgrade = Opgrader
billing-restore = Gendan køb
billing-start-trial = Prøv gratis
billing-subscribed-title = Velkommen til { $plan }
billing-activating = Aktiverer dit abonnement…
billing-pending = Købet venter på godkendelse.
billing-org-inactive-title = Din organisations abonnement er inaktivt
billing-org-inactive-owner = Opdater faktureringen for at fortsætte.
billing-org-inactive-member = Kontakt organisationens ejer.
billing-org-inactive-notes = Du kan stadig se dine noter.
paywall-note-limit-title = Grænsen for noter er nået
paywall-note-limit-body = { $allowed ->
    [0] Opgrader dit abonnement for at oprette flere noter.
    [one] Du kan oprette 1 note mere. Opgrader for at fjerne grænsen.
   *[other] Du kan oprette { $allowed } noter mere. Opgrader for at fjerne grænsen.
}
paywall-recover-blocked = Disse noter kan ikke gendannes, så længe du er ved grænsen.
paywall-capability-title = Tilgængelig i højere abonnementer
paywall-quota-monthly = Du har brugt denne måneds kvote. Den fornyes den { $date }.
paywall-quota-lifetime = Du har brugt din kvote, og den fornyes ikke.
paywall-history-locked = { $days ->
    [one] Dit abonnement omfatter 1 dags historik.
   *[other] Dit abonnement omfatter { $days } dages historik.
}
paywall-flashcard-limit = { $remaining ->
    [one] Du kan importere 1 kort mere.
   *[other] Du kan importere { $remaining } kort mere.
}
purchase-error-cancelled = Købet blev annulleret.
purchase-error-not-allowed = Køb er slået fra på denne enhed.
purchase-error-unavailable = Dette produkt er ikke tilgængeligt.
purchase-error-other-account = Dette køb tilhører en anden Dowze Note-konto.
purchase-error-invalid = Købet kunne ikke bekræftes.
purchase-error-store = Appbutikken svarer ikke.
purchase-error-network = Du skal have forbindelse for at købe.
purchase-error-session-expired = Betalingssessionen er udløbet. Start forfra.
purchase-error-no-subscription = Intet abonnement at administrere.

## Værktøjer, figurer og skabeloner (etiketter)

tool-pen = Pen
tool-pencil = Blyant
tool-highlighter = Overstregningspen
tool-calligraphy = Kalligrafipen
tool-eraser = Viskelæder
tool-shapes = Figurer
tool-text = Tekst
tool-hand = Panorer
tool-zoom = Lup
tool-comment = Kommentar
tool-record = Optag
shape-line = Linje
shape-rectangle = Rektangel
shape-ellipse = Ellipse
shape-triangle = Trekant
shape-star = Stjerne
shape-diamond = Rombe
shape-polygon = Polygon
template-week = Uge
template-hexagons = Sekskanter
template-storyboard = Storyboard
template-category-organization = Planlægning
template-category-study = Studie
template-category-music = Musik
template-category-grids = Gitre

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = Sessionen er udløbet
sync-update-required = Opdatering påkrævet
sync-asset-rejected = En vedhæftet fil blev afvist af serveren.
sync-asset-retry = En vedhæftet fil kom ufuldstændig frem; prøver igen.
sync-request-failed = En synkroniseringsanmodning mislykkedes (status { $status }).
sync-log-unreadable = Synkroniseringsloggen kan ikke læses.
editor-sample-outside-stroke = Dette punkt hører ikke til den aktuelle streg.
recognize-language-unsupported = Sproget { $language } understøttes ikke.
recognize-math-blocks-unavailable = Matematikblokke er ikke tilgængelige i denne version.

## Plans: name from the server's plan id (the server's display name is only a fallback)
plan-name-free = Gratis
plan-name-notes = Noter
plan-name-study = Studie
plan-name-study-max = Studie Max
plan-name-team = Team
plan-name-team-max = Team Max
plan-name-school = Skole
plan-name-perpetual = Engangskøb
plan-name-unlimited = Selvhostet
recognize-model-too-long = { $file }: svaret er længere end forventet
recognize-model-incomplete = { $file }: ufuldstændig download ({ $have } / { $size } byte)
recognize-model-checksum = Kontrolsum passer ikke: { $file }
