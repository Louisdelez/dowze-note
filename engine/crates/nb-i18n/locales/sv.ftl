# Dowze Note — Swedish catalog. MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.

## Format

month-long-1 = januari
month-long-2 = februari
month-long-3 = mars
month-long-4 = april
month-long-5 = maj
month-long-6 = juni
month-long-7 = juli
month-long-8 = augusti
month-long-9 = september
month-long-10 = oktober
month-long-11 = november
month-long-12 = december
month-short-1 = jan.
month-short-2 = feb.
month-short-3 = mars
month-short-4 = apr.
month-short-5 = maj
month-short-6 = juni
month-short-7 = juli
month-short-8 = aug.
month-short-9 = sep.
month-short-10 = okt.
month-short-11 = nov.
month-short-12 = dec.
weekday-long-1 = måndag
weekday-long-2 = tisdag
weekday-long-3 = onsdag
weekday-long-4 = torsdag
weekday-long-5 = fredag
weekday-long-6 = lördag
weekday-long-7 = söndag
weekday-short-1 = mån
weekday-short-2 = tis
weekday-short-3 = ons
weekday-short-4 = tors
weekday-short-5 = fre
weekday-short-6 = lör
weekday-short-7 = sön
date-short = { $day } { $month }
date-long = { $day } { $month } { $year }
date-weekday = { $weekday } { $day } { $month }
clock-style = h24
time-am = fm
time-pm = em
relative-now = alldeles nyss
relative-minutes-ago = { $count ->
    [one] för 1 minut sedan
   *[other] för { $count } minuter sedan
}
relative-hours-ago = { $count ->
    [one] för 1 timme sedan
   *[other] för { $count } timmar sedan
}
relative-days-ago = { $count ->
    [one] för 1 dag sedan
   *[other] för { $count } dagar sedan
}
relative-in-minutes = { $count ->
    [one] om 1 minut
   *[other] om { $count } minuter
}
relative-in-hours = { $count ->
    [one] om 1 timme
   *[other] om { $count } timmar
}
relative-in-days = { $count ->
    [one] om 1 dag
   *[other] om { $count } dagar
}
relative-today-at = i dag { $time }
relative-yesterday-at = i går { $time }
relative-tomorrow-at = i morgon { $time }
day-today = I dag
day-tomorrow = I morgon
day-yesterday = I går
duration-under-minute = mindre än en minut
duration-minutes-short = { $count } min
duration-hours-short = { $count } h
duration-days-short = { $count } d
duration-months = { $count ->
    [one] { $count } månad
   *[other] { $count } månader
}
duration-years = { $count ->
    [one] { $count } år
   *[other] { $count } år
}

## Bibliotek

library-all-notes = Alla anteckningar
library-recents = Senaste
library-favorites = Favoriter
library-unfiled = Ej sorterade
library-unfiled-one = Ej sorterad
library-trash = Nyligen raderade
library-shared-with-me = Delat med mig
library-my-library = Mitt bibliotek
library-empty-all = Dina anteckningar och importer visas här.
library-empty-folder = Mappen ”{ $name }” är tom.
library-empty-search = Inget matchar sökningen.
library-empty-trash = Raderade anteckningar sparas här i 30 dagar.
library-empty-favorites = Markera anteckningar som favoriter för att hitta dem här.
library-empty-recents = Anteckningar du öppnar visas här.
library-search-results = Resultat för ”{ $query }”
library-untitled-divider = Namnlös avdelare
library-untitled-subject = Namnlöst ämne
library-untitled-folder = Namnlös mapp
library-untitled-note = Namnlös anteckning
library-dated-note = Anteckning från { $date }
library-untitled = Namnlös
library-folders = Mappar
library-copy-title = { $title } (kopia)
library-export-archive-name = Dowze Note-bibliotek.zip
library-folder-not-found = Mappen hittades inte.
library-folder-too-deep = Mappar kan som mest ligga sex nivåer djupt.
library-move-impossible = Kan inte flyttas: det skulle skapa en slinga eller för många nivåer.

## Redigerare

editor-unknown-panel = Den här vyn finns inte längre.
editor-invalid-id = Ogiltig identifierare.
editor-unknown-sticker = Klistermärket hittades inte.
editor-unknown-template = Mallen hittades inte.
editor-no-thumbnail = Ingen miniatyr tillgänglig.
editor-select-two = Markera minst två objekt.
editor-no-group = Markeringen innehåller ingen grupp.
editor-empty-selection = Inget är markerat.
editor-select-one-image = Markera en enda bild.
editor-feature-unavailable = Funktionen är inte tillgänglig här.
editor-last-page = Du kan inte radera den sista sidan.
editor-unknown-page = Sidan hittades inte.
editor-image-unreadable = Bilden kan inte läsas.
editor-no-strokes-in-image = Inga penndrag hittades i bilden.
editor-no-image-selected = Ingen bild markerad.
editor-image-missing = Bilden saknas i lagringen.
editor-unknown-tool = Okänt verktyg.
editor-templates-whiteboard = Mallar kan inte användas på en whiteboard.
editor-unknown-deck = Kortleken hittades inte.
editor-unknown-card = Kortet hittades inte.
editor-no-text-editing = Ingen text redigeras.
editor-no-table-cell = Ingen tabellcell redigeras.
editor-not-a-formula = Det här är ingen formel.
editor-pageless-hint = Byt till sidlös layout för att skriva utanför sidorna.
editor-read-only = Anteckningen är skrivskyddad.
editor-no-open-note = Ingen anteckning är öppen.

## Ljud

audio-recording-elsewhere = En inspelning pågår redan i en annan anteckning.
audio-recording-other-tab = En inspelning pågår i en annan flik.
audio-mic-permission-denied = Dowze Note kan inte använda mikrofonen. Tillåt det i systeminställningarna.
audio-no-microphone = Ingen mikrofon tillgänglig. Anslut eller slå på en mikrofon.
audio-mic-in-use = En annan app använder mikrofonen.
audio-format-unsupported = Ljudformatet stöds inte.
audio-could-not-start = Inspelningen startade inte. Försök igen.
audio-mic-muted = Mikrofonen är avstängd: inget spelas in.
audio-mic-unplugged = Mikrofonen kopplades från. Inspelningen stoppades och sparades.
audio-error = Problem med inspelningen.
audio-error-detail = Problem med inspelningen: { $detail }
audio-playback-failed = Inspelningen kan inte spelas upp.
audio-stopped = Inspelningen stoppades.
audio-input-from = Spelar in från { $device }
audio-poor-input = Det inkommande ljudet håller låg kvalitet.
audio-no-sound = Inget ljud kommer in.
audio-stopped-silence = Inspelningen stoppades efter 15 minuters tystnad.
audio-stopped-meeting-ended = Mötet avslutades, så inspelningen stoppades.
audio-stopped-note-deleted = Anteckningen raderades, så inspelningen stoppades.
audio-recording-deleted = Inspelningen raderades.
audio-recovered = En avbruten inspelning återställdes.
audio-cannot-delete-recording-note = Du kan inte radera en anteckning medan den spelar in.
audio-still-saving = Ett ögonblick: inspelningen sparas fortfarande.
audio-recording-in-progress = En inspelning pågår.
audio-stop-before-update = Stoppa inspelningen innan du installerar uppdateringen.
audio-system-audio-unavailable = Datorns ljud är inte tillgängligt. Tillåt Dowze Note i systeminställningarna.
audio-unavailable = Ljud är inte tillgängligt.
audio-unknown-recording = Inspelningen hittades inte.

## Transkribering och igenkänning

transcribe-unknown-language = Okänt språk.
transcribe-unknown-model = Okänd transkriberingsmodell.
transcribe-no-note = Ingen anteckning.
transcribe-unknown-recording = Inspelningen hittades inte.
transcribe-cut-passage = Avsnitt borttaget ur inspelningen
transcribe-local-unavailable-web = På webben sker transkriberingen på servern.
transcribe-local-unavailable = Transkribering på enheten är inte tillgänglig.
transcribe-audio-missing = Inspelningens ljud saknas.
transcribe-not-recording = Inget spelas in i den här anteckningen.
transcribe-auto-detect = Identifiera automatiskt
recognize-no-handwriting = Markeringen innehåller ingen handskrift.
recognize-unavailable = Handskriftsigenkänning är inte tillgänglig på den här enheten.
recognize-math-disabled = Matematikkonvertering är avstängd i inställningarna.
recognize-nothing = Ingen text kändes igen.
recognize-ocr-unavailable = Textigenkänning i bilder är inte tillgänglig.
graph-not-a-function = ”{ $expression }” är inte en funktion av x.
graph-unreadable = Uttrycket kan inte läsas.
graph-key-root = Nollställe för { $name }
graph-key-minimum = Minimum för { $name }
graph-key-maximum = Maximum för { $name }
graph-key-intersection = Skärning { $f } ∩ { $g }

## Synkronisering

sync-disabled = Synkronisering av
sync-connecting = Ansluter…
sync-synced = Uppdaterad
sync-offline = Offline
sync-note-reloaded = Anteckningen lästes in på nytt från servern. Öppna den igen.
sync-change-rejected = Servern avvisade en ändring.
sync-connection-error = Kan inte ansluta: { $detail }

## Studier

study-due-under-minute = < 1 min
study-unknown-extension = Okänt format. Använd en .txt-, .csv- eller .apkg-fil.

## Mallar och verktyg

template-day = Dag
template-todo = Att göra-lista
template-month = Månad
template-cornell = Cornellanteckningar
template-timeline = Tidslinje
template-music = Notsystem
template-tablature = Tabulatur (6 strängar)
template-engineering = Ingenjörsrutnät
template-dot-grid = Punktrutnät
template-category-creative = Kreativt
template-my-week = Min vecka
template-my-day = Min dag
template-priorities = Prioriteringar
template-deadline = Förfaller
template-cues = Nyckelord och frågor
template-summary = Sammanfattning
template-empty = Mallen är tom.
tool-selection = Markera
tool-insert = Infoga
tool-study-tape = Studietejp
tool-ruler = Linjal
tool-laser = Laserpekare
tool-arrow = Pil

## Import och export

import-pdf-unreadable = PDF-filen kan inte öppnas.
import-ntb-unreadable = .ntb-filen kan inte öppnas.
import-legacy-unreadable = iOS-anteckningen kan inte öppnas.
import-image-format = Okänt bildformat.
import-image-format-named = ”{ $name }”: okänt bildformat.
import-image-unreadable-named = ”{ $name }”: bilden kan inte läsas.
import-office-failed = Office-dokumentet kunde inte konverteras.
import-pdf-pending = PDF-import kommer snart.
export-pdf-failed = PDF-exporten misslyckades.
export-ntb-failed = .ntb-exporten misslyckades.
export-render-failed = Sidan kunde inte återges.
export-no-image = Ingen bild att exportera.
export-font-unreadable = Typsnittet för export kunde inte läsas in.

## AI

ai-error-server-missing-title = Ingen server inställd
ai-error-server-missing-body = Ange serveradressen i Inställningar › Synkronisering för att använda AI.
ai-error-offline-title = Ingen anslutning
ai-error-offline-body = Kontrollera anslutningen och försök sedan igen.
ai-error-session-title = Sessionen har gått ut
ai-error-session-body = Logga in igen i Inställningar › Synkronisering.
ai-error-quota-title = Du har nått din gräns för AI-användning
ai-error-quota-resets = Din kvot förnyas { $date }.
ai-error-quota-lifetime = Den här kvoten förnyas inte.
ai-error-capability-title = Funktionen ingår inte i din plan
ai-error-capability-body = Uppgradera din plan för att använda den.
ai-error-disabled-title = AI avstängd
ai-error-disabled-body = AI är avstängd för det här kontot eller av din organisation.
ai-error-context-title = Inte tillräckligt med information
ai-error-context-body = Dina anteckningar innehåller inte tillräckligt för att svara.
ai-error-too-short-title = För kort
ai-error-too-short-body = Ett quiz eller studiekort kräver minst { $count } ord. Fyll på anteckningen och försök igen.
ai-error-too-long-title = Mycket lång anteckning
ai-error-too-long-body = Endast de första { $count } orden används.
ai-error-no-transcript-title = Ingen transkription
ai-error-no-transcript-body = Spela in och transkribera ljud i den här anteckningen för att komplettera dina anteckningar.
ai-error-note-missing-title = Anteckningen finns inte på servern än
ai-error-note-missing-body = Synkronisera anteckningen och försök sedan igen.
ai-error-model-title = Modellen svarade inte
ai-error-model-body = Försök igen om en stund.
ai-error-superseded-title = Begäran ersattes
ai-error-superseded-body = En nyare begäran tog dess plats.
ai-error-cancelled = Avbrutet
ai-error-busy = Servern är mycket upptagen. Försök igen snart.
ai-error-turn-conflict-title = Konversationen ändrades någon annanstans
ai-error-turn-conflict-body = Konversationen ändrades på en annan enhet och har lästs in på nytt.
ai-error-interrupted-title = Svaret avbröts
ai-error-interrupted-body = Anslutningen bröts under svaret.
ai-error-no-captions-title = Inga undertexter
ai-error-no-captions-body = Videon har inga användbara undertexter.
ai-error-youtube-off-title = YouTube-import inte tillgänglig
ai-error-youtube-off-body = Servern är inte inställd för att importera videor.
ai-error-convert-off-title = Konvertering inte tillgänglig
ai-error-convert-off-body = Servern kan inte konvertera Office-dokument.
ai-error-too-large-title = Filen är för stor
ai-error-stale-title = Anteckningen ändrades under bearbetningen
ai-error-stale-body = Dina ändringar har sparats. Kör kompletteringen igen.
ai-error-max-images = Högst fyra bilder per meddelande.
ai-error-images-only-title = Endast bilder
ai-error-images-only-body = Andra filer importerar du som en anteckning från biblioteket.
ai-error-image-too-large-title = Bilden är för stor
ai-error-image-too-large-body = Högst 20 MB per bild.
ai-error-uploading-title = Bilderna laddas upp
ai-error-uploading-body = Vänta tills bilderna har laddats upp.
ai-error-nothing-to-insert-title = Inget att infoga
ai-error-nothing-to-insert-body = Generera innehållet först.
ai-error-outdated-title = Uppdatering krävs
ai-error-outdated-body = Den här versionen av Dowze Note är för gammal för servern.
ai-error-generic-title = Något gick fel
ai-error-generic-body = Kod: { $code }
ai-progress-summary = Skriver sammanfattningen…
ai-progress-key-points = Hittar nyckelpunkter…
ai-progress-actions = Hittar åtgärdspunkter…
ai-progress-quiz = Förbereder quizet…
ai-progress-flashcards = Förbereder studiekort…
ai-progress-blanks = Förbereder luckövningar…
ai-progress-finish = Läser dina anteckningar…
ai-progress-thinking = Tänker…
ai-progress-waiting = Väntar…
ai-progress-retry = Försöker igen…
ai-progress-searching = Söker i dina anteckningar…
ai-progress-indexing = Förbereder dina anteckningar för chatten…
ai-progress-youtube = Importerar videon…
ai-progress-captions = Läser undertexter…
ai-progress-upload = Laddar upp dokumentet…
ai-progress-convert = Konverterar till PDF…
ai-progress-download = Hämtar PDF-filen…
ai-failed = Misslyckades: { $detail }
ai-approve-record = Låta chatten starta en inspelning?
ai-approve-open-note = Låta chatten öppna en anteckning?
ai-approve-create-note-named = Låta chatten skapa anteckningen ”{ $title }”?
ai-approve-create-note = Låta chatten skapa en anteckning?
ai-approve-read-note = Låta chatten läsa en anteckning?
ai-approve-open-study = Låta chatten öppna studieläget?
ai-approve-tool = Låta chatten använda ”{ $tool }”?
ai-tool-record-ok = Inspelningen startade
ai-tool-record-denied = Inspelning nekad
ai-tool-open-ok = Anteckningen öppnades
ai-tool-open-denied = Öppning nekad
ai-tool-create-ok = Anteckningen skapades
ai-tool-create-denied = Skapande nekat
ai-tool-read-ok = Anteckningen lästes
ai-tool-read-denied = Läsning nekad
ai-tool-study-ok = Studieläget öppnades
ai-tool-ok = Åtgärden tilläts
ai-tool-denied = Åtgärden nekades
ai-usage-actions = AI-åtgärder
ai-usage-summaries = Sammanfattningar
ai-usage-uploads = Skickade bilder
ai-usage-youtube = YouTube-importer
ai-usage-flashcards = Importerade studiekort
ai-usage-transcription = Transkribering (sekunder)
ai-usage-unlimited = AI: ingen gräns
ai-new-conversation = Ny konversation
ai-todo = Att göra
ai-youtube-invalid = YouTube-länken är ogiltig.
ai-youtube-imported = Videon importerades
ai-youtube-imported-body = ”{ $title }” importerades: anteckningen kommer med nästa synkronisering.
ai-document-converted = Dokumentet konverterades
ai-deck-added = { $count ->
    [one] Kortleken ”{ $deck }” (1 kort) lades till i anteckningen och kommer med nästa synkronisering.
   *[other] Kortleken ”{ $deck }” ({ $count } kort) lades till i anteckningen och kommer med nästa synkronisering.
}
ai-connector-default-name = En AI-app
ai-connector-scope-search = Söka i dina anteckningar
ai-connector-scope-read = Läsa dina anteckningar och deras sammanfattningar
ai-connector-scope-transcripts = Läsa dina transkriptioner
ai-error-busy-title = Servern är upptagen
ai-index-ready = { $count ->
    [one] 1 anteckning redo för chatt
   *[other] { $count } anteckningar redo för chatt
}
ai-notice-prefix = AI: { $text }
ai-usage-badge = AI: { $used } / { $limit }
ai-usage-other = Räknare
ai-deck-default-name = Kort
ai-report-reason-inaccurate = Felaktigt eller vilseledande
ai-report-reason-harmful = Skadligt
ai-report-reason-offensive = Kränkande eller hatiskt
ai-report-reason-sexual = Sexuellt innehåll
ai-report-reason-self-harm = Självskada
ai-report-reason-privacy = Integritetsintrång
ai-report-reason-copyright = Upphovsrätt
ai-report-reason-other = Annat
ai-report-unknown-reason = Okänd anledning till rapport
ai-report-answer-missing-title = Svaret hittades inte
ai-report-answer-missing-body = Det här svaret är inte sparat på servern ännu.
ai-report-result-missing = Resultatet hittades inte
ai-report-sent = Tack: din rapport har skickats.
ai-report-already = Du har redan rapporterat det här svaret.
ai-report-rate-title = För många rapporter
ai-report-rate-body = Du har nått dagens gräns för rapporter. Försök igen i morgon.

## Kalender

calendar-new-course = Ny kurs
calendar-meeting = Möte
calendar-event = Händelse
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = Åtgärdspunkter från { $date }
calendar-recurrence-daily = varje dag
calendar-recurrence-weekdays = vardagar
calendar-recurrence-weekends = helger
calendar-recurrence-every-two-weeks = varannan vecka
calendar-recurrence-weekly = varje vecka
calendar-recurrence-monthly = varje månad
calendar-recurrence-yearly = varje år
calendar-recurrence-frequent = flera gånger om dagen
calendar-recurrence-recurring = återkommande
calendar-happening-now = Nu
calendar-starting-soon = Snart
calendar-no-more-today = Inget mer i dag
calendar-coming-up = Kommande
calendar-start-note = Starta en anteckning
calendar-start-note-for = Starta en anteckning för { $title }
calendar-open-note = Öppna anteckningen
calendar-record = Spela in
calendar-join = Anslut till mötet
calendar-join-prompt = Ansluta till mötet också?
calendar-reminder-title = { $title } börjar
calendar-reminder-title-untitled = Ett samtal börjar
calendar-reminder-subtitle = Spela in det i en ny anteckning.
calendar-reminder-mute-cant-record = Jag kan inte spela in
calendar-reminder-mute-no-notes = Jag behöver inga anteckningar
calendar-recording-consent = Genom att spela in bekräftar du att du har informerat deltagarna.
calendar-connect-title = Anslut en kalender
calendar-connecting = Ansluter…
calendar-finish-in-browser = Slutför anslutningen i webbläsaren och kom sedan tillbaka hit.
calendar-connected-as = Ansluten till { $service } som { $email }
calendar-link-connected-to = Ansluten till { $host }
calendar-sync-complete = Kalendern har synkroniserats.
calendar-sync-failed = Kalendersynkroniseringen misslyckades.
calendar-disconnect-failed = Det gick inte att koppla från. Försök igen.
calendar-connect-failed = Det gick inte att starta anslutningen. Försök igen.
calendar-microsoft-revoke-hint = Om du vill ta bort åtkomsten helt öppnar du inställningarna för ditt Microsoft-konto.
calendar-link-invalid = Länken är ogiltig.
calendar-link-not-calendar = Länken öppnar en webbsida. Klistra in länken som slutar på .ics.
calendar-link-failed = Kalendern kunde inte läsas in. Försök igen.
calendar-link-too-large = Kalendern är för stor.
calendar-state-not-connected = Anslut din kalender för att få en anteckning för varje lektion eller möte.
calendar-state-no-calendar = Ingen kalender? Lägg till dina händelser själv.
calendar-state-loading = Läser in händelser…
calendar-state-no-events = Kalendern har inga händelser.
calendar-state-no-access = Dowze Note kan inte se din kalender. Anslut den igen och tillåt kalenderåtkomst.
calendar-state-reconnect = Anslut din kalender igen för att se dina händelser.
calendar-state-load-failed = Kalendern kunde inte läsas in. Försök igen.
calendar-form-missing-name = Ge händelsen ett namn.
calendar-form-missing-time = Välj en tid.
calendar-form-missing-date = Välj ett datum eller de dagar den upprepas.
calendar-error-server-required = Logga in för att använda den här funktionen.
calendar-error-unknown-event = Händelsen hittades inte.
calendar-error-unknown-course = Kursen hittades inte.
calendar-error-empty-name = Namnet får inte vara tomt.
calendar-error-past-date = Datumet har redan passerat.
calendar-error-folder-not-created = Mappen kunde inte skapas.
calendar-error-no-card = Ingen påminnelse visas.
calendar-error-no-file = Ingen fil vald.
calendar-error-no-retry = Kan inte försöka igen.
calendar-error-no-review = Inget att granska.
calendar-error-nothing-to-add = Inget att lägga till.
calendar-error-adding = Lägger till…
calendar-error-folder-deleted = Mappen har raderats.
syllabus-analyzing-title = Läser din kursplan…
syllabus-analyzing-body = Letar efter lektioner, prov och deadlines.
syllabus-not-syllabus-title = Det här ser inte ut som en kursplan
syllabus-not-syllabus-body = Prova ett dokument med lektionstider, prov eller deadlines.
syllabus-invalid-pdf-title = Kan inte läsa filen
syllabus-invalid-pdf-body = Filen öppnas inte som en PDF. Exportera den igen eller välj en annan.
syllabus-too-large-title = Filen är för stor
syllabus-too-large-body = Kursplaner får vara högst { $limit }.
syllabus-rate-limited-title = Timgränsen har nåtts
syllabus-rate-limited-body = Du har importerat många kursplaner på kort tid.
syllabus-retry-at = Försök igen efter { $time }.
syllabus-unavailable-title = Inte tillgänglig
syllabus-unavailable-body = Import av kursplaner erbjuds inte för det här kontot.
syllabus-busy-title = Servrarna är upptagna
syllabus-busy-body = Många kursplaner läses just nu. Försök igen snart.
syllabus-network-blocked = Ditt nätverk kan blockera importen. Prova ett annat nätverk.
syllabus-generic-error = Något gick fel. Försök igen.
syllabus-import-anyway = Importera dokumentet som en anteckning
syllabus-report = Rapportera ett problem
syllabus-banner-review = Kontrollera kursen och datumen: de läggs till i din kalender.
syllabus-banner-all-past = Allt har redan passerat: inget läggs till.
syllabus-banner-no-dates = Kontrollera kursnamnet.
syllabus-no-classes = Inga lektioner hittades.
syllabus-classes-all-past = De här lektionerna är avslutade.
syllabus-no-dates = Inga kommande datum.
syllabus-dates-all-past = Alla datum har passerat.
syllabus-end-before-start = Sluttiden måste vara efter starttiden.
syllabus-fill-required = Fyll i de obligatoriska fälten för att spara.
syllabus-add-course = Lägg till kurs

## Planer och köp

billing-current-plan = Nuvarande plan
billing-renews-on = Förnyas automatiskt { $date }
billing-expires-on = Upphör { $date }
billing-ends-on = Slutar { $date }
billing-trial-ends = { $count ->
    [one] Provperiod: 1 dag kvar
   *[other] Provperiod: { $count } dagar kvar
}
billing-trial-ends-today = Din provperiod slutar i dag.
billing-payment-issue = Betalningen misslyckades. Uppdatera din betalningsmetod före { $date }.
billing-manage = Hantera prenumeration
billing-managed-by-apple = Prenumerationen hanteras av Apple, i inställningarna för ditt Apple-konto.
billing-managed-by-google = Prenumerationen hanteras i Google Play.
billing-contact-admin = Kontakta administratören för din organisation.
billing-note-limit = Anteckningsgräns
billing-note-count = { $used } / { $limit } anteckningar
billing-note-limit-reached = Du har nått din plans gräns för anteckningar.
billing-ai-usage = AI-användning
billing-ai-usage-percent = { $percent } % använt
billing-ai-resets-on = Förnyas { $date }
billing-ai-never-resets = Förnyas inte
billing-upgrade = Uppgradera
billing-restore = Återställ köp
billing-start-trial = Prova gratis
billing-subscribed-title = Välkommen till { $plan }
billing-activating = Aktiverar din prenumeration…
billing-pending = Köpet väntar på godkännande.
billing-org-inactive-title = Din organisations prenumeration är inaktiv
billing-org-inactive-owner = Uppdatera faktureringen för att fortsätta.
billing-org-inactive-member = Kontakta organisationens ägare.
billing-org-inactive-notes = Du kan fortfarande visa dina anteckningar.
paywall-note-limit-title = Anteckningsgränsen har nåtts
paywall-note-limit-body = { $allowed ->
    [0] Uppgradera din plan för att skapa fler anteckningar.
    [one] Du kan skapa 1 anteckning till. Uppgradera för att ta bort gränsen.
   *[other] Du kan skapa { $allowed } anteckningar till. Uppgradera för att ta bort gränsen.
}
paywall-recover-blocked = Anteckningarna kan inte återställas så länge du är vid gränsen.
paywall-capability-title = Finns i högre planer
paywall-quota-monthly = Du har använt månadens kvot. Den förnyas { $date }.
paywall-quota-lifetime = Du har använt din kvot, som inte förnyas.
paywall-history-locked = { $days ->
    [one] Din plan omfattar 1 dags historik.
   *[other] Din plan omfattar { $days } dagars historik.
}
paywall-flashcard-limit = { $remaining ->
    [one] Du kan importera 1 kort till.
   *[other] Du kan importera { $remaining } kort till.
}
purchase-error-cancelled = Köpet avbröts.
purchase-error-not-allowed = Köp är avstängda på den här enheten.
purchase-error-unavailable = Produkten är inte tillgänglig.
purchase-error-other-account = Köpet tillhör ett annat Dowze Note-konto.
purchase-error-invalid = Köpet kunde inte verifieras.
purchase-error-store = Appbutiken svarar inte.
purchase-error-network = Du behöver en anslutning för att köpa.
purchase-error-session-expired = Betalningssessionen har gått ut. Börja om.
purchase-error-no-subscription = Ingen prenumeration att hantera.

## Verktyg, former och mallar (etiketter)

tool-pen = Penna
tool-pencil = Blyertspenna
tool-highlighter = Överstrykningspenna
tool-calligraphy = Kalligrafipenna
tool-eraser = Suddgummi
tool-shapes = Former
tool-text = Text
tool-hand = Panorera
tool-zoom = Förstoringsglas
tool-comment = Kommentar
tool-record = Spela in
shape-line = Linje
shape-rectangle = Rektangel
shape-ellipse = Ellips
shape-triangle = Triangel
shape-star = Stjärna
shape-diamond = Romb
shape-polygon = Polygon
template-week = Vecka
template-hexagons = Hexagoner
template-storyboard = Storyboard
template-category-organization = Planering
template-category-study = Studier
template-category-music = Musik
template-category-grids = Rutnät

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = Sessionen har gått ut
sync-update-required = Uppdatering krävs
sync-asset-rejected = En bilaga avvisades av servern.
sync-asset-retry = En bilaga kom fram ofullständig; försöker igen.
sync-request-failed = En synkroniseringsbegäran misslyckades (status { $status }).
sync-log-unreadable = Synkroniseringsloggen kan inte läsas.
editor-sample-outside-stroke = Den här punkten hör inte till det aktuella strecket.
recognize-language-unsupported = Språket { $language } stöds inte.
recognize-math-blocks-unavailable = Matteblock är inte tillgängliga i den här versionen.

## Plans: name from the server's plan id (the server's display name is only a fallback)
plan-name-free = Gratis
plan-name-notes = Anteckningar
plan-name-study = Studier
plan-name-study-max = Studier Max
plan-name-team = Team
plan-name-team-max = Team Max
plan-name-school = Skola
plan-name-perpetual = Engångsköp
plan-name-unlimited = Egen server
recognize-model-too-long = { $file }: svaret är längre än väntat
recognize-model-incomplete = { $file }: ofullständig nedladdning ({ $have } / { $size } byte)
recognize-model-checksum = Kontrollsumman stämmer inte: { $file }
