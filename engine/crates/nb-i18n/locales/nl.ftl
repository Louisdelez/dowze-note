# Dowze Note — Dutch catalog. MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.

## Notaties

month-long-1 = januari
month-long-2 = februari
month-long-3 = maart
month-long-4 = april
month-long-5 = mei
month-long-6 = juni
month-long-7 = juli
month-long-8 = augustus
month-long-9 = september
month-long-10 = oktober
month-long-11 = november
month-long-12 = december
month-short-1 = jan.
month-short-2 = feb.
month-short-3 = mrt.
month-short-4 = apr.
month-short-5 = mei
month-short-6 = jun.
month-short-7 = jul.
month-short-8 = aug.
month-short-9 = sep.
month-short-10 = okt.
month-short-11 = nov.
month-short-12 = dec.
weekday-long-1 = maandag
weekday-long-2 = dinsdag
weekday-long-3 = woensdag
weekday-long-4 = donderdag
weekday-long-5 = vrijdag
weekday-long-6 = zaterdag
weekday-long-7 = zondag
weekday-short-1 = ma
weekday-short-2 = di
weekday-short-3 = wo
weekday-short-4 = do
weekday-short-5 = vr
weekday-short-6 = za
weekday-short-7 = zo
date-short = { $day } { $month }
date-long = { $day } { $month } { $year }
date-weekday = { $weekday } { $day } { $month }
clock-style = h24
time-am = a.m.
time-pm = p.m.
relative-now = zojuist
relative-minutes-ago = { $count ->
    [one] 1 minuut geleden
   *[other] { $count } minuten geleden
}
relative-hours-ago = { $count ->
    [one] 1 uur geleden
   *[other] { $count } uur geleden
}
relative-days-ago = { $count ->
    [one] 1 dag geleden
   *[other] { $count } dagen geleden
}
relative-in-minutes = { $count ->
    [one] over 1 minuut
   *[other] over { $count } minuten
}
relative-in-hours = { $count ->
    [one] over 1 uur
   *[other] over { $count } uur
}
relative-in-days = { $count ->
    [one] over 1 dag
   *[other] over { $count } dagen
}
relative-today-at = vandaag, { $time }
relative-yesterday-at = gisteren, { $time }
relative-tomorrow-at = morgen, { $time }
day-today = Vandaag
day-tomorrow = Morgen
day-yesterday = Gisteren
duration-under-minute = minder dan een minuut
duration-minutes-short = { $count } min
duration-hours-short = { $count } u
duration-days-short = { $count } d
duration-months = { $count ->
    [one] { $count } maand
   *[other] { $count } maanden
}
duration-years = { $count ->
    [one] { $count } jaar
   *[other] { $count } jaar
}

## Bibliotheek

library-all-notes = Alle notities
library-recents = Recent
library-favorites = Favorieten
library-unfiled = Niet ingedeeld
library-unfiled-one = Niet ingedeeld
library-trash = Recent verwijderd
library-shared-with-me = Gedeeld met mij
library-my-library = Mijn bibliotheek
library-empty-all = Je notities en imports verschijnen hier.
library-empty-folder = De map ‘{ $name }’ is leeg.
library-empty-search = Niets komt overeen met deze zoekopdracht.
library-empty-trash = Verwijderde notities worden hier 30 dagen bewaard.
library-empty-favorites = Markeer notities als favoriet om ze hier terug te vinden.
library-empty-recents = Notities die je opent, verschijnen hier.
library-search-results = Resultaten voor ‘{ $query }’
library-untitled-divider = Naamloze scheidingslijn
library-untitled-subject = Naamloos onderwerp
library-untitled-folder = Naamloze map
library-untitled-note = Naamloze notitie
library-dated-note = Notitie van { $date }
library-untitled = Naamloos
library-folders = Mappen
library-copy-title = { $title } (kopie)
library-export-archive-name = Dowze Note-bibliotheek.zip
library-folder-not-found = Map niet gevonden.
library-folder-too-deep = Mappen kunnen maximaal zes niveaus diep worden genest.
library-move-impossible = Verplaatsen niet mogelijk: dit zou een lus of te veel niveaus opleveren.

## Editor

editor-unknown-panel = Deze weergave bestaat niet meer.
editor-invalid-id = Ongeldige ID.
editor-unknown-sticker = Sticker niet gevonden.
editor-unknown-template = Sjabloon niet gevonden.
editor-no-thumbnail = Geen miniatuur beschikbaar.
editor-select-two = Selecteer minstens twee onderdelen.
editor-no-group = De selectie bevat geen groep.
editor-empty-selection = Er is niets geselecteerd.
editor-select-one-image = Selecteer één afbeelding.
editor-feature-unavailable = Deze functie is hier niet beschikbaar.
editor-last-page = Je kunt de laatste pagina niet verwijderen.
editor-unknown-page = Pagina niet gevonden.
editor-image-unreadable = Deze afbeelding kan niet worden gelezen.
editor-no-strokes-in-image = Er zijn geen streken gevonden in de afbeelding.
editor-no-image-selected = Geen afbeelding geselecteerd.
editor-image-missing = De afbeelding ontbreekt in de opslag.
editor-unknown-tool = Onbekend gereedschap.
editor-templates-whiteboard = Sjablonen zijn niet van toepassing op een whiteboard.
editor-unknown-deck = Stapel flashcards niet gevonden.
editor-unknown-card = Flashcard niet gevonden.
editor-no-text-editing = Er wordt geen tekst bewerkt.
editor-no-table-cell = Er wordt geen tabelcel bewerkt.
editor-not-a-formula = Dit is geen formule.
editor-pageless-hint = Schakel over naar de indeling zonder pagina's om buiten de pagina's te schrijven.
editor-read-only = Deze notitie is alleen-lezen.
editor-no-open-note = Er is geen notitie geopend.

## Audio

audio-recording-elsewhere = Er loopt al een opname in een andere notitie.
audio-recording-other-tab = Er loopt een opname in een ander tabblad.
audio-mic-permission-denied = Dowze Note kan de microfoon niet gebruiken. Sta dit toe in je systeeminstellingen.
audio-no-microphone = Geen microfoon beschikbaar. Sluit een microfoon aan of zet er een aan.
audio-mic-in-use = Een andere app gebruikt de microfoon.
audio-format-unsupported = Deze audio-indeling wordt niet ondersteund.
audio-could-not-start = De opname is niet gestart. Probeer het opnieuw.
audio-mic-muted = De microfoon staat op stil: er wordt niets opgenomen.
audio-mic-unplugged = De microfoon is losgekoppeld. De opname is gestopt en bewaard.
audio-error = Probleem met de opname.
audio-error-detail = Probleem met de opname: { $detail }
audio-playback-failed = Deze opname kan niet worden afgespeeld.
audio-stopped = Opname gestopt.
audio-input-from = Opname via { $device }
audio-poor-input = Het binnenkomende geluid is van slechte kwaliteit.
audio-no-sound = Er komt geen geluid binnen.
audio-stopped-silence = Opname gestopt na 15 minuten stilte.
audio-stopped-meeting-ended = De vergadering is afgelopen, dus de opname is gestopt.
audio-stopped-note-deleted = De notitie is verwijderd, dus de opname is gestopt.
audio-recording-deleted = Opname verwijderd.
audio-recovered = Een onderbroken opname is hersteld.
audio-cannot-delete-recording-note = Je kunt een notitie niet verwijderen terwijl die opneemt.
audio-still-saving = Even geduld: de opname wordt nog bewaard.
audio-recording-in-progress = Er loopt een opname.
audio-stop-before-update = Stop de opname voordat je de update installeert.
audio-system-audio-unavailable = Computergeluid is niet beschikbaar. Sta Dowze Note toe in je systeeminstellingen.
audio-unavailable = Audio is niet beschikbaar.
audio-unknown-recording = Opname niet gevonden.

## Transcriptie en herkenning

transcribe-unknown-language = Onbekende taal.
transcribe-unknown-model = Onbekend transcriptiemodel.
transcribe-no-note = Geen notitie.
transcribe-unknown-recording = Opname niet gevonden.
transcribe-cut-passage = Fragment verwijderd uit de opname
transcribe-local-unavailable-web = Op het web wordt de transcriptie op de server gemaakt.
transcribe-local-unavailable = Transcriptie op het apparaat is niet beschikbaar.
transcribe-audio-missing = De audio van de opname ontbreekt.
transcribe-not-recording = Er wordt niets opgenomen in deze notitie.
transcribe-auto-detect = Automatisch herkennen
recognize-no-handwriting = De selectie bevat geen handschrift.
recognize-unavailable = Handschriftherkenning is niet beschikbaar op dit apparaat.
recognize-math-disabled = Omzetten van wiskunde staat uit in de instellingen.
recognize-nothing = Er is geen tekst herkend.
recognize-ocr-unavailable = Tekstherkenning in afbeeldingen is niet beschikbaar.
graph-not-a-function = ‘{ $expression }’ is geen functie van x.
graph-unreadable = Deze uitdrukking kan niet worden gelezen.
graph-key-root = Nulpunt van { $name }
graph-key-minimum = Minimum van { $name }
graph-key-maximum = Maximum van { $name }
graph-key-intersection = Snijpunt { $f } ∩ { $g }

## Synchronisatie

sync-disabled = Synchronisatie uit
sync-connecting = Verbinden…
sync-synced = Bijgewerkt
sync-offline = Offline
sync-note-reloaded = De notitie is opnieuw geladen vanaf de server. Open hem opnieuw.
sync-change-rejected = De server heeft een wijziging geweigerd.
sync-connection-error = Kan geen verbinding maken: { $detail }

## Studeren

study-due-under-minute = < 1 min
study-unknown-extension = Onbekende indeling. Gebruik een .txt-, .csv- of .apkg-bestand.

## Sjablonen en gereedschap

template-day = Dag
template-todo = Takenlijst
template-month = Maand
template-cornell = Cornell-notities
template-timeline = Tijdlijn
template-music = Notenbalken
template-tablature = Tabulatuur (6 snaren)
template-engineering = Technisch raster
template-dot-grid = Puntraster
template-category-creative = Creatief
template-my-week = Mijn week
template-my-day = Mijn dag
template-priorities = Prioriteiten
template-deadline = Deadline
template-cues = Trefwoorden en vragen
template-summary = Samenvatting
template-empty = Dit sjabloon is leeg.
tool-selection = Selecteren
tool-insert = Invoegen
tool-study-tape = Studietape
tool-ruler = Liniaal
tool-laser = Laseraanwijzer
tool-arrow = Pijl

## Importeren en exporteren

import-pdf-unreadable = Deze pdf kan niet worden geopend.
import-ntb-unreadable = Dit .ntb-bestand kan niet worden geopend.
import-legacy-unreadable = Deze iOS-notitie kan niet worden geopend.
import-image-format = Onbekende afbeeldingsindeling.
import-image-format-named = ‘{ $name }’: onbekende afbeeldingsindeling.
import-image-unreadable-named = ‘{ $name }’: de afbeelding kan niet worden gelezen.
import-office-failed = Het Office-document kon niet worden geconverteerd.
import-pdf-pending = Pdf-import komt binnenkort.
export-pdf-failed = Pdf-export mislukt.
export-ntb-failed = .ntb-export mislukt.
export-render-failed = De pagina kon niet worden weergegeven.
export-no-image = Geen afbeelding om te exporteren.
export-font-unreadable = Het exportlettertype kon niet worden geladen.

## AI

ai-error-server-missing-title = Geen server ingesteld
ai-error-server-missing-body = Vul het serveradres in bij Instellingen › Synchronisatie om AI te gebruiken.
ai-error-offline-title = Geen verbinding
ai-error-offline-body = Controleer je verbinding en probeer het opnieuw.
ai-error-session-title = Sessie verlopen
ai-error-session-body = Log opnieuw in bij Instellingen › Synchronisatie.
ai-error-quota-title = Je hebt je AI-gebruikslimiet bereikt
ai-error-quota-resets = Je tegoed wordt vernieuwd op { $date }.
ai-error-quota-lifetime = Dit tegoed wordt niet vernieuwd.
ai-error-capability-title = Deze functie zit niet in je abonnement
ai-error-capability-body = Upgrade je abonnement om deze te gebruiken.
ai-error-disabled-title = AI uitgeschakeld
ai-error-disabled-body = AI is uitgeschakeld voor dit account of door je organisatie.
ai-error-context-title = Niet genoeg informatie
ai-error-context-body = Je notities bevatten niet genoeg om te antwoorden.
ai-error-too-short-title = Te kort
ai-error-too-short-body = Voor een quiz of flashcards zijn minstens { $count } woorden nodig. Vul de notitie aan en probeer het opnieuw.
ai-error-too-long-title = Zeer lange notitie
ai-error-too-long-body = Alleen de eerste { $count } woorden worden gebruikt.
ai-error-no-transcript-title = Geen transcriptie
ai-error-no-transcript-body = Neem audio op in deze notitie en transcribeer die om je notities aan te vullen.
ai-error-note-missing-title = Notitie nog niet op de server
ai-error-note-missing-body = Synchroniseer de notitie en probeer het opnieuw.
ai-error-model-title = Het model reageerde niet
ai-error-model-body = Probeer het zo meteen opnieuw.
ai-error-superseded-title = Verzoek vervangen
ai-error-superseded-body = Een nieuwer verzoek heeft de plaats ervan ingenomen.
ai-error-cancelled = Geannuleerd
ai-error-busy = De server is erg druk. Probeer het straks opnieuw.
ai-error-turn-conflict-title = Gesprek elders gewijzigd
ai-error-turn-conflict-body = Het gesprek is op een ander apparaat gewijzigd en opnieuw geladen.
ai-error-interrupted-title = Antwoord onderbroken
ai-error-interrupted-body = De verbinding viel weg tijdens het antwoord.
ai-error-no-captions-title = Geen ondertiteling
ai-error-no-captions-body = Deze video heeft geen bruikbare ondertiteling.
ai-error-youtube-off-title = YouTube-import niet beschikbaar
ai-error-youtube-off-body = De server is niet ingesteld om video's te importeren.
ai-error-convert-off-title = Conversie niet beschikbaar
ai-error-convert-off-body = De server kan geen Office-documenten converteren.
ai-error-too-large-title = Bestand te groot
ai-error-stale-title = De notitie is tijdens de verwerking gewijzigd
ai-error-stale-body = Je wijzigingen blijven behouden. Voer de aanvulling opnieuw uit.
ai-error-max-images = Maximaal vier afbeeldingen per bericht.
ai-error-images-only-title = Alleen afbeeldingen
ai-error-images-only-body = Importeer andere bestanden als notitie vanuit de bibliotheek.
ai-error-image-too-large-title = Afbeelding te groot
ai-error-image-too-large-body = Maximaal 20 MB per afbeelding.
ai-error-uploading-title = Afbeeldingen worden geüpload
ai-error-uploading-body = Wacht tot de afbeeldingen klaar zijn met uploaden.
ai-error-nothing-to-insert-title = Niets om in te voegen
ai-error-nothing-to-insert-body = Genereer eerst de inhoud.
ai-error-outdated-title = Update nodig
ai-error-outdated-body = Deze versie van Dowze Note is te oud voor de server.
ai-error-generic-title = Er ging iets mis
ai-error-generic-body = Code: { $code }
ai-progress-summary = Samenvatting schrijven…
ai-progress-key-points = Kernpunten zoeken…
ai-progress-actions = Actiepunten zoeken…
ai-progress-quiz = Quiz voorbereiden…
ai-progress-flashcards = Flashcards voorbereiden…
ai-progress-blanks = Invuloefeningen voorbereiden…
ai-progress-finish = Je notities lezen…
ai-progress-thinking = Nadenken…
ai-progress-waiting = Wachten…
ai-progress-retry = Opnieuw proberen…
ai-progress-searching = Je notities doorzoeken…
ai-progress-indexing = Je notities klaarmaken voor de chat…
ai-progress-youtube = Video importeren…
ai-progress-captions = Ondertiteling lezen…
ai-progress-upload = Document uploaden…
ai-progress-convert = Converteren naar pdf…
ai-progress-download = Pdf downloaden…
ai-failed = Mislukt: { $detail }
ai-approve-record = De chat een opname laten starten?
ai-approve-open-note = De chat een notitie laten openen?
ai-approve-create-note-named = De chat de notitie ‘{ $title }’ laten maken?
ai-approve-create-note = De chat een notitie laten maken?
ai-approve-read-note = De chat een notitie laten lezen?
ai-approve-open-study = De chat de studiemodus laten openen?
ai-approve-tool = De chat ‘{ $tool }’ laten gebruiken?
ai-tool-record-ok = Opname gestart
ai-tool-record-denied = Opname geweigerd
ai-tool-open-ok = Notitie geopend
ai-tool-open-denied = Openen geweigerd
ai-tool-create-ok = Notitie gemaakt
ai-tool-create-denied = Maken geweigerd
ai-tool-read-ok = Notitie gelezen
ai-tool-read-denied = Lezen geweigerd
ai-tool-study-ok = Studiemodus geopend
ai-tool-ok = Actie toegestaan
ai-tool-denied = Actie geweigerd
ai-usage-actions = AI-acties
ai-usage-summaries = Samenvattingen
ai-usage-uploads = Verstuurde afbeeldingen
ai-usage-youtube = YouTube-imports
ai-usage-flashcards = Geïmporteerde flashcards
ai-usage-transcription = Transcriptie (seconden)
ai-usage-unlimited = AI: geen limiet
ai-new-conversation = Nieuw gesprek
ai-todo = Te doen
ai-youtube-invalid = Deze YouTube-link is ongeldig.
ai-youtube-imported = Video geïmporteerd
ai-youtube-imported-body = ‘{ $title }’ is geïmporteerd: de notitie verschijnt bij de volgende synchronisatie.
ai-document-converted = Document geconverteerd
ai-deck-added = { $count ->
    [one] De stapel ‘{ $deck }’ (1 kaart) is aan de notitie toegevoegd en verschijnt bij de volgende synchronisatie.
   *[other] De stapel ‘{ $deck }’ ({ $count } kaarten) is aan de notitie toegevoegd en verschijnt bij de volgende synchronisatie.
}
ai-connector-default-name = Een AI-app
ai-connector-scope-search = Je notities doorzoeken
ai-connector-scope-read = Je notities en de samenvattingen ervan lezen
ai-connector-scope-transcripts = Je transcripties lezen
ai-error-busy-title = Server bezet
ai-index-ready = { $count ->
    [one] 1 notitie klaar voor de chat
   *[other] { $count } notities klaar voor de chat
}
ai-notice-prefix = AI: { $text }
ai-usage-badge = AI: { $used } / { $limit }
ai-usage-other = Teller
ai-deck-default-name = Kaarten
ai-report-reason-inaccurate = Onjuist of misleidend
ai-report-reason-harmful = Schadelijk
ai-report-reason-offensive = Beledigend of haatdragend
ai-report-reason-sexual = Seksuele inhoud
ai-report-reason-self-harm = Zelfbeschadiging
ai-report-reason-privacy = Schending van privacy
ai-report-reason-copyright = Auteursrecht
ai-report-reason-other = Overig
ai-report-unknown-reason = Onbekende reden voor melding
ai-report-answer-missing-title = Antwoord niet gevonden
ai-report-answer-missing-body = Dit antwoord is nog niet op de server opgeslagen.
ai-report-result-missing = Resultaat niet gevonden
ai-report-sent = Bedankt: je melding is verzonden.
ai-report-already = Je hebt dit antwoord al gemeld.
ai-report-rate-title = Te veel meldingen
ai-report-rate-body = Je hebt de meldingslimiet voor vandaag bereikt. Probeer het morgen opnieuw.

## Agenda

calendar-new-course = Nieuw vak
calendar-meeting = Vergadering
calendar-event = Afspraak
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = Actiepunten van { $date }
calendar-recurrence-daily = elke dag
calendar-recurrence-weekdays = op werkdagen
calendar-recurrence-weekends = in het weekend
calendar-recurrence-every-two-weeks = om de week
calendar-recurrence-weekly = wekelijks
calendar-recurrence-monthly = maandelijks
calendar-recurrence-yearly = jaarlijks
calendar-recurrence-frequent = meerdere keren per dag
calendar-recurrence-recurring = terugkerend
calendar-happening-now = Nu
calendar-starting-soon = Binnenkort
calendar-no-more-today = Niets meer vandaag
calendar-coming-up = Hierna
calendar-start-note = Notitie starten
calendar-start-note-for = Notitie starten voor { $title }
calendar-open-note = Notitie openen
calendar-record = Opnemen
calendar-join = Deelnemen aan vergadering
calendar-join-prompt = Ook deelnemen aan de vergadering?
calendar-reminder-title = { $title } begint
calendar-reminder-title-untitled = Er begint een gesprek
calendar-reminder-subtitle = Neem het op in een nieuwe notitie.
calendar-reminder-mute-cant-record = Ik kan niet opnemen
calendar-reminder-mute-no-notes = Ik heb geen notities nodig
calendar-recording-consent = Door op te nemen bevestig je dat je de deelnemers hebt ingelicht.
calendar-connect-title = Een agenda koppelen
calendar-connecting = Verbinden…
calendar-finish-in-browser = Rond het koppelen af in je browser en kom dan hier terug.
calendar-connected-as = Verbonden met { $service } als { $email }
calendar-link-connected-to = Verbonden met { $host }
calendar-sync-complete = Agenda gesynchroniseerd.
calendar-sync-failed = Synchronisatie van de agenda mislukt.
calendar-disconnect-failed = Ontkoppelen mislukt. Probeer het opnieuw.
calendar-connect-failed = Koppelen kon niet starten. Probeer het opnieuw.
calendar-microsoft-revoke-hint = Open de instellingen van je Microsoft-account om de toegang volledig in te trekken.
calendar-link-invalid = Deze link is ongeldig.
calendar-link-not-calendar = Deze link opent een webpagina. Plak de link die eindigt op .ics.
calendar-link-failed = De agenda kon niet worden geladen. Probeer het opnieuw.
calendar-link-too-large = Deze agenda is te groot.
calendar-state-not-connected = Koppel je agenda om voor elke les of vergadering een notitie te krijgen.
calendar-state-no-calendar = Geen agenda? Voeg je afspraken zelf toe.
calendar-state-loading = Afspraken laden…
calendar-state-no-events = Deze agenda heeft geen afspraken.
calendar-state-no-access = Dowze Note kan je agenda niet zien. Koppel hem opnieuw en geef toegang tot je agenda.
calendar-state-reconnect = Koppel je agenda opnieuw om je afspraken te zien.
calendar-state-load-failed = De agenda kon niet worden geladen. Probeer het opnieuw.
calendar-form-missing-name = Geef de afspraak een naam.
calendar-form-missing-time = Kies een tijd.
calendar-form-missing-date = Kies een datum of de dagen waarop het zich herhaalt.
calendar-error-server-required = Log in om deze functie te gebruiken.
calendar-error-unknown-event = Afspraak niet gevonden.
calendar-error-unknown-course = Vak niet gevonden.
calendar-error-empty-name = De naam mag niet leeg zijn.
calendar-error-past-date = Deze datum is al voorbij.
calendar-error-folder-not-created = De map kon niet worden gemaakt.
calendar-error-no-card = Er wordt geen herinnering getoond.
calendar-error-no-file = Geen bestand geselecteerd.
calendar-error-no-retry = Opnieuw proberen is niet mogelijk.
calendar-error-no-review = Niets om te controleren.
calendar-error-nothing-to-add = Niets om toe te voegen.
calendar-error-adding = Toevoegen…
calendar-error-folder-deleted = De map is verwijderd.
syllabus-analyzing-title = Je studiewijzer lezen…
syllabus-analyzing-body = Lessen, tentamens en deadlines zoeken.
syllabus-not-syllabus-title = Dit lijkt geen studiewijzer te zijn
syllabus-not-syllabus-body = Probeer een document met lestijden, tentamens of deadlines.
syllabus-invalid-pdf-title = Kan het bestand niet lezen
syllabus-invalid-pdf-body = Dit bestand opent niet als pdf. Exporteer het opnieuw of kies een ander bestand.
syllabus-too-large-title = Bestand te groot
syllabus-too-large-body = Studiewijzers mogen maximaal { $limit } groot zijn.
syllabus-rate-limited-title = Uurlimiet bereikt
syllabus-rate-limited-body = Je hebt in korte tijd veel studiewijzers geïmporteerd.
syllabus-retry-at = Probeer het opnieuw na { $time }.
syllabus-unavailable-title = Niet beschikbaar
syllabus-unavailable-body = Studiewijzers importeren is niet beschikbaar voor dit account.
syllabus-busy-title = Servers zijn druk
syllabus-busy-body = Er worden nu veel studiewijzers gelezen. Probeer het straks opnieuw.
syllabus-network-blocked = Je netwerk blokkeert misschien de import. Probeer een ander netwerk.
syllabus-generic-error = Er ging iets mis. Probeer het opnieuw.
syllabus-import-anyway = Document importeren als notitie
syllabus-report = Een probleem melden
syllabus-banner-review = Controleer het vak en de datums: ze worden aan je agenda toegevoegd.
syllabus-banner-all-past = Alles ligt in het verleden: er wordt niets toegevoegd.
syllabus-banner-no-dates = Controleer de naam van het vak.
syllabus-no-classes = Geen lessen gevonden.
syllabus-classes-all-past = Deze lessen zijn afgelopen.
syllabus-no-dates = Geen komende datums.
syllabus-dates-all-past = Alle datums zijn voorbij.
syllabus-end-before-start = De eindtijd moet na de begintijd liggen.
syllabus-fill-required = Vul de verplichte velden in om te bewaren.
syllabus-add-course = Vak toevoegen

## Abonnementen en aankopen

billing-current-plan = Huidig abonnement
billing-renews-on = Wordt automatisch verlengd op { $date }
billing-expires-on = Verloopt op { $date }
billing-ends-on = Eindigt op { $date }
billing-trial-ends = { $count ->
    [one] Proefperiode: nog 1 dag
   *[other] Proefperiode: nog { $count } dagen
}
billing-trial-ends-today = Je proefperiode eindigt vandaag.
billing-payment-issue = Betaling mislukt. Werk je betaalmethode bij vóór { $date }.
billing-manage = Abonnement beheren
billing-managed-by-apple = Dit abonnement wordt beheerd door Apple, in de instellingen van je Apple-account.
billing-managed-by-google = Dit abonnement wordt beheerd in Google Play.
billing-contact-admin = Neem contact op met de beheerder van je organisatie.
billing-note-limit = Notitielimiet
billing-note-count = { $used } / { $limit } notities
billing-note-limit-reached = Je hebt de notitielimiet van je abonnement bereikt.
billing-ai-usage = AI-gebruik
billing-ai-usage-percent = { $percent }% gebruikt
billing-ai-resets-on = Wordt vernieuwd op { $date }
billing-ai-never-resets = Wordt niet vernieuwd
billing-upgrade = Upgraden
billing-restore = Aankopen herstellen
billing-start-trial = Gratis proberen
billing-subscribed-title = Welkom bij { $plan }
billing-activating = Je abonnement activeren…
billing-pending = Aankoop wacht op goedkeuring.
billing-org-inactive-title = Het abonnement van je organisatie is niet actief
billing-org-inactive-owner = Werk de facturering bij om door te gaan.
billing-org-inactive-member = Neem contact op met de eigenaar van de organisatie.
billing-org-inactive-notes = Je kunt je notities nog steeds bekijken.
paywall-note-limit-title = Notitielimiet bereikt
paywall-note-limit-body = { $allowed ->
    [0] Upgrade je abonnement om meer notities te maken.
    [one] Je kunt nog 1 notitie maken. Upgrade om de limiet op te heffen.
   *[other] Je kunt nog { $allowed } notities maken. Upgrade om de limiet op te heffen.
}
paywall-recover-blocked = Deze notities kunnen niet worden hersteld zolang je aan de limiet zit.
paywall-capability-title = Beschikbaar in hogere abonnementen
paywall-quota-monthly = Je hebt het tegoed van deze maand opgebruikt. Het wordt vernieuwd op { $date }.
paywall-quota-lifetime = Je hebt je tegoed opgebruikt en het wordt niet vernieuwd.
paywall-history-locked = { $days ->
    [one] Je abonnement bevat 1 dag geschiedenis.
   *[other] Je abonnement bevat { $days } dagen geschiedenis.
}
paywall-flashcard-limit = { $remaining ->
    [one] Je kunt nog 1 kaart importeren.
   *[other] Je kunt nog { $remaining } kaarten importeren.
}
purchase-error-cancelled = Aankoop geannuleerd.
purchase-error-not-allowed = Aankopen zijn uitgeschakeld op dit apparaat.
purchase-error-unavailable = Dit product is niet beschikbaar.
purchase-error-other-account = Deze aankoop hoort bij een ander Dowze Note-account.
purchase-error-invalid = De aankoop kon niet worden geverifieerd.
purchase-error-store = De appwinkel reageert niet.
purchase-error-network = Je hebt een verbinding nodig om te kopen.
purchase-error-session-expired = De betaalsessie is verlopen. Begin opnieuw.
purchase-error-no-subscription = Geen abonnement om te beheren.

## Gereedschap, vormen en sjablonen (labels)

tool-pen = Pen
tool-pencil = Potlood
tool-highlighter = Markeerstift
tool-calligraphy = Kalligrafiepen
tool-eraser = Gum
tool-shapes = Vormen
tool-text = Tekst
tool-hand = Verschuiven
tool-zoom = Vergrootglas
tool-comment = Opmerking
tool-record = Opnemen
shape-line = Lijn
shape-rectangle = Rechthoek
shape-ellipse = Ellips
shape-triangle = Driehoek
shape-star = Ster
shape-diamond = Ruit
shape-polygon = Veelhoek
template-week = Week
template-hexagons = Zeshoeken
template-storyboard = Storyboard
template-category-organization = Planning
template-category-study = Studie
template-category-music = Muziek
template-category-grids = Rasters

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = Sessie verlopen
sync-update-required = Update vereist
sync-asset-rejected = Een bijlage is door de server geweigerd.
sync-asset-retry = Een bijlage kwam onvolledig binnen; nieuwe poging.
sync-request-failed = Een synchronisatieverzoek is mislukt (status { $status }).
sync-log-unreadable = Het synchronisatielogboek kan niet worden gelezen.
editor-sample-outside-stroke = Dit meetpunt hoort niet bij de huidige streek.
recognize-language-unsupported = De taal { $language } wordt niet ondersteund.
recognize-math-blocks-unavailable = Wiskundeblokken zijn niet beschikbaar in deze versie.

## Plans: name from the server's plan id (the server's display name is only a fallback)
plan-name-free = Gratis
plan-name-notes = Notities
plan-name-study = Studie
plan-name-study-max = Studie Max
plan-name-team = Team
plan-name-team-max = Team Max
plan-name-school = School
plan-name-perpetual = Eenmalige aankoop
plan-name-unlimited = Zelf gehost
recognize-model-too-long = { $file }: antwoord langer dan verwacht
recognize-model-incomplete = { $file }: onvolledige download ({ $have } / { $size } bytes)
recognize-model-checksum = Controlesom klopt niet: { $file }
