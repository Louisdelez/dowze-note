# Dowze Note — German catalog. MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.

## Formate

month-long-1 = Januar
month-long-2 = Februar
month-long-3 = März
month-long-4 = April
month-long-5 = Mai
month-long-6 = Juni
month-long-7 = Juli
month-long-8 = August
month-long-9 = September
month-long-10 = Oktober
month-long-11 = November
month-long-12 = Dezember
month-short-1 = Jan.
month-short-2 = Feb.
month-short-3 = März
month-short-4 = Apr.
month-short-5 = Mai
month-short-6 = Juni
month-short-7 = Juli
month-short-8 = Aug.
month-short-9 = Sept.
month-short-10 = Okt.
month-short-11 = Nov.
month-short-12 = Dez.
weekday-long-1 = Montag
weekday-long-2 = Dienstag
weekday-long-3 = Mittwoch
weekday-long-4 = Donnerstag
weekday-long-5 = Freitag
weekday-long-6 = Samstag
weekday-long-7 = Sonntag
weekday-short-1 = Mo.
weekday-short-2 = Di.
weekday-short-3 = Mi.
weekday-short-4 = Do.
weekday-short-5 = Fr.
weekday-short-6 = Sa.
weekday-short-7 = So.
date-short = { $day }. { $month }
date-long = { $day }. { $month } { $year }
date-weekday = { $weekday }, { $day }. { $month }
clock-style = h24
time-am = AM
time-pm = PM
relative-now = gerade eben
relative-minutes-ago = { $count ->
    [one] vor 1 Minute
   *[other] vor { $count } Minuten
}
relative-hours-ago = { $count ->
    [one] vor 1 Stunde
   *[other] vor { $count } Stunden
}
relative-days-ago = { $count ->
    [one] vor 1 Tag
   *[other] vor { $count } Tagen
}
relative-in-minutes = { $count ->
    [one] in 1 Minute
   *[other] in { $count } Minuten
}
relative-in-hours = { $count ->
    [one] in 1 Stunde
   *[other] in { $count } Stunden
}
relative-in-days = { $count ->
    [one] in 1 Tag
   *[other] in { $count } Tagen
}
relative-today-at = heute, { $time }
relative-yesterday-at = gestern, { $time }
relative-tomorrow-at = morgen, { $time }
day-today = Heute
day-tomorrow = Morgen
day-yesterday = Gestern
duration-under-minute = weniger als eine Minute
duration-minutes-short = { $count } Min.
duration-hours-short = { $count } Std.
duration-days-short = { $count } T.
duration-months = { $count ->
    [one] { $count } Monat
   *[other] { $count } Monate
}
duration-years = { $count ->
    [one] { $count } Jahr
   *[other] { $count } Jahre
}

## Bibliothek

library-all-notes = Alle Notizen
library-recents = Zuletzt verwendet
library-favorites = Favoriten
library-unfiled = Nicht abgelegt
library-unfiled-one = Nicht abgelegt
library-trash = Zuletzt gelöscht
library-shared-with-me = Mit mir geteilt
library-my-library = Meine Bibliothek
library-empty-all = Deine Notizen und Importe erscheinen hier.
library-empty-folder = Der Ordner „{ $name }“ ist leer.
library-empty-search = Keine Treffer für diese Suche.
library-empty-trash = Gelöschte Notizen werden hier 30 Tage lang aufbewahrt.
library-empty-favorites = Markiere Notizen als Favoriten, um sie hier wiederzufinden.
library-empty-recents = Notizen, die du öffnest, erscheinen hier.
library-search-results = Ergebnisse für „{ $query }“
library-untitled-divider = Unbenannter Trenner
library-untitled-subject = Unbenanntes Thema
library-untitled-folder = Unbenannter Ordner
library-untitled-note = Unbenannte Notiz
library-dated-note = Notiz vom { $date }
library-untitled = Ohne Titel
library-folders = Ordner
library-copy-title = { $title } (Kopie)
library-export-archive-name = Dowze Note-Bibliothek.zip
library-folder-not-found = Ordner nicht gefunden.
library-folder-too-deep = Ordner können höchstens sechs Ebenen tief verschachtelt werden.
library-move-impossible = Verschieben nicht möglich: Es entstünde eine Schleife oder zu viele Ebenen.

## Editor

editor-unknown-panel = Diese Ansicht existiert nicht mehr.
editor-invalid-id = Ungültige Kennung.
editor-unknown-sticker = Sticker nicht gefunden.
editor-unknown-template = Vorlage nicht gefunden.
editor-no-thumbnail = Keine Miniatur verfügbar.
editor-select-two = Wähle mindestens zwei Elemente aus.
editor-no-group = Die Auswahl enthält keine Gruppe.
editor-empty-selection = Nichts ausgewählt.
editor-select-one-image = Wähle ein einzelnes Bild aus.
editor-feature-unavailable = Diese Funktion ist hier nicht verfügbar.
editor-last-page = Die letzte Seite kann nicht gelöscht werden.
editor-unknown-page = Seite nicht gefunden.
editor-image-unreadable = Dieses Bild kann nicht gelesen werden.
editor-no-strokes-in-image = Im Bild wurden keine Striche gefunden.
editor-no-image-selected = Kein Bild ausgewählt.
editor-image-missing = Das Bild fehlt im Speicher.
editor-unknown-tool = Unbekanntes Werkzeug.
editor-templates-whiteboard = Vorlagen gelten nicht für ein Whiteboard.
editor-unknown-deck = Lernkartenstapel nicht gefunden.
editor-unknown-card = Lernkarte nicht gefunden.
editor-no-text-editing = Es wird gerade kein Text bearbeitet.
editor-no-table-cell = Es wird gerade keine Tabellenzelle bearbeitet.
editor-not-a-formula = Das ist keine Formel.
editor-pageless-hint = Wechsle zum seitenlosen Layout, um außerhalb der Seiten zu schreiben.
editor-read-only = Diese Notiz ist schreibgeschützt.
editor-no-open-note = Keine Notiz geöffnet.

## Audio

audio-recording-elsewhere = In einer anderen Notiz läuft bereits eine Aufnahme.
audio-recording-other-tab = In einem anderen Tab läuft eine Aufnahme.
audio-mic-permission-denied = Dowze Note kann das Mikrofon nicht verwenden. Erlaube den Zugriff in den Systemeinstellungen.
audio-no-microphone = Kein Mikrofon verfügbar. Schließe ein Mikrofon an oder schalte es ein.
audio-mic-in-use = Eine andere App verwendet das Mikrofon.
audio-format-unsupported = Dieses Audioformat wird nicht unterstützt.
audio-could-not-start = Die Aufnahme wurde nicht gestartet. Versuche es erneut.
audio-mic-muted = Das Mikrofon ist stummgeschaltet: Es wird nichts aufgenommen.
audio-mic-unplugged = Das Mikrofon wurde getrennt. Die Aufnahme wurde beendet und gespeichert.
audio-error = Problem bei der Aufnahme.
audio-error-detail = Problem bei der Aufnahme: { $detail }
audio-playback-failed = Diese Aufnahme kann nicht abgespielt werden.
audio-stopped = Aufnahme beendet.
audio-input-from = Aufnahme über { $device }
audio-poor-input = Der eingehende Ton ist von schlechter Qualität.
audio-no-sound = Es kommt kein Ton an.
audio-stopped-silence = Aufnahme nach 15 Minuten Stille beendet.
audio-stopped-meeting-ended = Das Meeting ist zu Ende, daher wurde die Aufnahme beendet.
audio-stopped-note-deleted = Die Notiz wurde gelöscht, daher wurde die Aufnahme beendet.
audio-recording-deleted = Aufnahme gelöscht.
audio-recovered = Eine unterbrochene Aufnahme wurde wiederhergestellt.
audio-cannot-delete-recording-note = Eine Notiz kann während einer Aufnahme nicht gelöscht werden.
audio-still-saving = Einen Moment: Die Aufnahme wird noch gespeichert.
audio-recording-in-progress = Eine Aufnahme läuft.
audio-stop-before-update = Beende die Aufnahme, bevor du das Update installierst.
audio-system-audio-unavailable = Computer-Audio ist nicht verfügbar. Erlaube Dowze Note den Zugriff in den Systemeinstellungen.
audio-unavailable = Audio ist nicht verfügbar.
audio-unknown-recording = Aufnahme nicht gefunden.

## Transkription und Erkennung

transcribe-unknown-language = Unbekannte Sprache.
transcribe-unknown-model = Unbekanntes Transkriptionsmodell.
transcribe-no-note = Keine Notiz.
transcribe-unknown-recording = Aufnahme nicht gefunden.
transcribe-cut-passage = Abschnitt aus der Aufnahme entfernt
transcribe-local-unavailable-web = Im Web erfolgt die Transkription auf dem Server.
transcribe-local-unavailable = Transkription auf dem Gerät ist nicht verfügbar.
transcribe-audio-missing = Der Ton der Aufnahme fehlt.
transcribe-not-recording = In dieser Notiz läuft keine Aufnahme.
transcribe-auto-detect = Automatisch erkennen
recognize-no-handwriting = Die Auswahl enthält keine Handschrift.
recognize-unavailable = Handschrifterkennung ist auf diesem Gerät nicht verfügbar.
recognize-math-disabled = Die Umwandlung von Mathematik ist in den Einstellungen deaktiviert.
recognize-nothing = Es wurde kein Text erkannt.
recognize-ocr-unavailable = Texterkennung in Bildern ist nicht verfügbar.
graph-not-a-function = „{ $expression }“ ist keine Funktion von x.
graph-unreadable = Dieser Ausdruck kann nicht gelesen werden.
graph-key-root = Nullstelle von { $name }
graph-key-minimum = Minimum von { $name }
graph-key-maximum = Maximum von { $name }
graph-key-intersection = Schnittpunkt { $f } ∩ { $g }

## Synchronisierung

sync-disabled = Synchronisierung aus
sync-connecting = Verbinden…
sync-synced = Auf dem neuesten Stand
sync-offline = Offline
sync-note-reloaded = Die Notiz wurde vom Server neu geladen. Öffne sie erneut.
sync-change-rejected = Der Server hat eine Änderung abgelehnt.
sync-connection-error = Verbindung nicht möglich: { $detail }

## Lernen

study-due-under-minute = < 1 Min.
study-unknown-extension = Unbekanntes Format. Verwende eine .txt-, .csv- oder .apkg-Datei.

## Vorlagen und Werkzeuge

template-day = Tag
template-todo = To-do-Liste
template-month = Monat
template-cornell = Cornell-Notizen
template-timeline = Zeitleiste
template-music = Notenlinien
template-tablature = Tabulatur (6 Saiten)
template-engineering = Technisches Raster
template-dot-grid = Punktraster
template-category-creative = Kreativ
template-my-week = Meine Woche
template-my-day = Mein Tag
template-priorities = Prioritäten
template-deadline = Fällig
template-cues = Stichworte und Fragen
template-summary = Zusammenfassung
template-empty = Diese Vorlage ist leer.
tool-selection = Auswählen
tool-insert = Einfügen
tool-study-tape = Lernband
tool-ruler = Lineal
tool-laser = Laserpointer
tool-arrow = Pfeil

## Import und Export

import-pdf-unreadable = Dieses PDF kann nicht geöffnet werden.
import-ntb-unreadable = Diese .ntb-Datei kann nicht geöffnet werden.
import-legacy-unreadable = Diese iOS-Notiz kann nicht geöffnet werden.
import-image-format = Unbekanntes Bildformat.
import-image-format-named = „{ $name }“: unbekanntes Bildformat.
import-image-unreadable-named = „{ $name }“: Das Bild kann nicht gelesen werden.
import-office-failed = Das Office-Dokument konnte nicht konvertiert werden.
import-pdf-pending = Der PDF-Import kommt bald.
export-pdf-failed = PDF-Export fehlgeschlagen.
export-ntb-failed = .ntb-Export fehlgeschlagen.
export-render-failed = Die Seite konnte nicht gerendert werden.
export-no-image = Kein Bild zum Exportieren.
export-font-unreadable = Die Exportschrift konnte nicht geladen werden.

## KI

ai-error-server-missing-title = Kein Server eingerichtet
ai-error-server-missing-body = Gib die Serveradresse unter Einstellungen › Synchronisierung ein, um die KI zu verwenden.
ai-error-offline-title = Keine Verbindung
ai-error-offline-body = Prüfe deine Verbindung und versuche es dann erneut.
ai-error-session-title = Sitzung abgelaufen
ai-error-session-body = Melde dich unter Einstellungen › Synchronisierung erneut an.
ai-error-quota-title = Du hast dein KI-Nutzungslimit erreicht
ai-error-quota-resets = Dein Kontingent wird am { $date } erneuert.
ai-error-quota-lifetime = Dieses Kontingent wird nicht erneuert.
ai-error-capability-title = Diese Funktion ist nicht in deinem Tarif enthalten
ai-error-capability-body = Wechsle zu einem höheren Tarif, um sie zu nutzen.
ai-error-disabled-title = KI deaktiviert
ai-error-disabled-body = Die KI ist für dieses Konto oder von deiner Organisation deaktiviert.
ai-error-context-title = Nicht genug Informationen
ai-error-context-body = Deine Notizen enthalten nicht genug, um zu antworten.
ai-error-too-short-title = Zu kurz
ai-error-too-short-body = Ein Quiz oder Lernkarten brauchen mindestens { $count } Wörter. Ergänze die Notiz und versuche es erneut.
ai-error-too-long-title = Sehr lange Notiz
ai-error-too-long-body = Nur die ersten { $count } Wörter werden verwendet.
ai-error-no-transcript-title = Kein Transkript
ai-error-no-transcript-body = Nimm in dieser Notiz Audio auf und transkribiere es, um deine Notizen zu vervollständigen.
ai-error-note-missing-title = Notiz noch nicht auf dem Server
ai-error-note-missing-body = Synchronisiere die Notiz und versuche es dann erneut.
ai-error-model-title = Das Modell hat nicht geantwortet
ai-error-model-body = Versuche es gleich noch einmal.
ai-error-superseded-title = Anfrage ersetzt
ai-error-superseded-body = Eine neuere Anfrage ist an ihre Stelle getreten.
ai-error-cancelled = Abgebrochen
ai-error-busy = Der Server ist stark ausgelastet. Versuche es bald erneut.
ai-error-turn-conflict-title = Unterhaltung woanders geändert
ai-error-turn-conflict-body = Die Unterhaltung wurde auf einem anderen Gerät geändert und neu geladen.
ai-error-interrupted-title = Antwort unterbrochen
ai-error-interrupted-body = Die Verbindung ist während der Antwort abgebrochen.
ai-error-no-captions-title = Keine Untertitel
ai-error-no-captions-body = Dieses Video hat keine verwendbaren Untertitel.
ai-error-youtube-off-title = YouTube-Import nicht verfügbar
ai-error-youtube-off-body = Der Server ist nicht für den Import von Videos eingerichtet.
ai-error-convert-off-title = Konvertierung nicht verfügbar
ai-error-convert-off-body = Der Server kann keine Office-Dokumente konvertieren.
ai-error-too-large-title = Datei zu groß
ai-error-stale-title = Die Notiz hat sich während der Verarbeitung geändert
ai-error-stale-body = Deine Änderungen bleiben erhalten. Starte die Vervollständigung erneut.
ai-error-max-images = Höchstens vier Bilder pro Nachricht.
ai-error-images-only-title = Nur Bilder
ai-error-images-only-body = Andere Dateien importierst du in der Bibliothek als Notiz.
ai-error-image-too-large-title = Bild zu groß
ai-error-image-too-large-body = Höchstens 20 MB pro Bild.
ai-error-uploading-title = Bilder werden hochgeladen
ai-error-uploading-body = Warte, bis die Bilder hochgeladen sind.
ai-error-nothing-to-insert-title = Nichts zum Einfügen
ai-error-nothing-to-insert-body = Erzeuge zuerst den Inhalt.
ai-error-outdated-title = Update erforderlich
ai-error-outdated-body = Diese Version von Dowze Note ist zu alt für den Server.
ai-error-generic-title = Etwas ist schiefgelaufen
ai-error-generic-body = Code: { $code }
ai-progress-summary = Zusammenfassung wird geschrieben…
ai-progress-key-points = Kernpunkte werden gesucht…
ai-progress-actions = Aufgaben werden gesucht…
ai-progress-quiz = Quiz wird vorbereitet…
ai-progress-flashcards = Lernkarten werden vorbereitet…
ai-progress-blanks = Lückentexte werden vorbereitet…
ai-progress-finish = Deine Notizen werden gelesen…
ai-progress-thinking = Denkt nach…
ai-progress-waiting = Warten…
ai-progress-retry = Neuer Versuch…
ai-progress-searching = Deine Notizen werden durchsucht…
ai-progress-indexing = Deine Notizen werden für den Chat vorbereitet…
ai-progress-youtube = Video wird importiert…
ai-progress-captions = Untertitel werden gelesen…
ai-progress-upload = Dokument wird hochgeladen…
ai-progress-convert = Wird in PDF umgewandelt…
ai-progress-download = PDF wird heruntergeladen…
ai-failed = Fehlgeschlagen: { $detail }
ai-approve-record = Dem Chat erlauben, eine Aufnahme zu starten?
ai-approve-open-note = Dem Chat erlauben, eine Notiz zu öffnen?
ai-approve-create-note-named = Dem Chat erlauben, die Notiz „{ $title }“ zu erstellen?
ai-approve-create-note = Dem Chat erlauben, eine Notiz zu erstellen?
ai-approve-read-note = Dem Chat erlauben, eine Notiz zu lesen?
ai-approve-open-study = Dem Chat erlauben, den Lernmodus zu öffnen?
ai-approve-tool = Dem Chat erlauben, „{ $tool }“ zu verwenden?
ai-tool-record-ok = Aufnahme gestartet
ai-tool-record-denied = Aufnahme abgelehnt
ai-tool-open-ok = Notiz geöffnet
ai-tool-open-denied = Öffnen abgelehnt
ai-tool-create-ok = Notiz erstellt
ai-tool-create-denied = Erstellen abgelehnt
ai-tool-read-ok = Notiz gelesen
ai-tool-read-denied = Lesen abgelehnt
ai-tool-study-ok = Lernmodus geöffnet
ai-tool-ok = Aktion erlaubt
ai-tool-denied = Aktion abgelehnt
ai-usage-actions = KI-Aktionen
ai-usage-summaries = Zusammenfassungen
ai-usage-uploads = Gesendete Bilder
ai-usage-youtube = YouTube-Importe
ai-usage-flashcards = Importierte Lernkarten
ai-usage-transcription = Transkription (Sekunden)
ai-usage-unlimited = KI: unbegrenzt
ai-new-conversation = Neue Unterhaltung
ai-todo = Zu erledigen
ai-youtube-invalid = Dieser YouTube-Link ist ungültig.
ai-youtube-imported = Video importiert
ai-youtube-imported-body = „{ $title }“ wurde importiert: Die Notiz kommt mit der nächsten Synchronisierung.
ai-document-converted = Dokument konvertiert
ai-deck-added = { $count ->
    [one] Der Stapel „{ $deck }“ (1 Karte) wurde der Notiz hinzugefügt und kommt mit der nächsten Synchronisierung.
   *[other] Der Stapel „{ $deck }“ ({ $count } Karten) wurde der Notiz hinzugefügt und kommt mit der nächsten Synchronisierung.
}
ai-connector-default-name = Eine KI-App
ai-connector-scope-search = Deine Notizen durchsuchen
ai-connector-scope-read = Deine Notizen und ihre Zusammenfassungen lesen
ai-connector-scope-transcripts = Deine Transkripte lesen
ai-error-busy-title = Server ausgelastet
ai-index-ready = { $count ->
    [one] 1 Notiz bereit für den Chat
   *[other] { $count } Notizen bereit für den Chat
}
ai-notice-prefix = KI: { $text }
ai-usage-badge = KI: { $used } / { $limit }
ai-usage-other = Zähler
ai-deck-default-name = Karten
ai-report-reason-inaccurate = Ungenau oder irreführend
ai-report-reason-harmful = Schädlich
ai-report-reason-offensive = Beleidigend oder hasserfüllt
ai-report-reason-sexual = Sexuelle Inhalte
ai-report-reason-self-harm = Selbstverletzung
ai-report-reason-privacy = Verletzung der Privatsphäre
ai-report-reason-copyright = Urheberrecht
ai-report-reason-other = Sonstiges
ai-report-unknown-reason = Unbekannter Meldegrund
ai-report-answer-missing-title = Antwort nicht gefunden
ai-report-answer-missing-body = Diese Antwort ist noch nicht auf dem Server gespeichert.
ai-report-result-missing = Ergebnis nicht gefunden
ai-report-sent = Danke: Deine Meldung wurde gesendet.
ai-report-already = Du hast diese Antwort bereits gemeldet.
ai-report-rate-title = Zu viele Meldungen
ai-report-rate-body = Du hast das heutige Meldelimit erreicht. Versuche es morgen erneut.

## Kalender

calendar-new-course = Neuer Kurs
calendar-meeting = Meeting
calendar-event = Termin
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = Aufgaben vom { $date }
calendar-recurrence-daily = täglich
calendar-recurrence-weekdays = werktags
calendar-recurrence-weekends = am Wochenende
calendar-recurrence-every-two-weeks = alle zwei Wochen
calendar-recurrence-weekly = wöchentlich
calendar-recurrence-monthly = monatlich
calendar-recurrence-yearly = jährlich
calendar-recurrence-frequent = mehrmals täglich
calendar-recurrence-recurring = wiederkehrend
calendar-happening-now = Jetzt
calendar-starting-soon = Gleich
calendar-no-more-today = Heute nichts mehr
calendar-coming-up = Demnächst
calendar-start-note = Notiz beginnen
calendar-start-note-for = Notiz für { $title } beginnen
calendar-open-note = Notiz öffnen
calendar-record = Aufnehmen
calendar-join = Meeting beitreten
calendar-join-prompt = Auch dem Meeting beitreten?
calendar-reminder-title = { $title } beginnt
calendar-reminder-title-untitled = Ein Anruf beginnt
calendar-reminder-subtitle = Nimm ihn in einer neuen Notiz auf.
calendar-reminder-mute-cant-record = Ich kann nicht aufnehmen
calendar-reminder-mute-no-notes = Ich brauche keine Notizen
calendar-recording-consent = Mit der Aufnahme bestätigst du, dass du die Teilnehmenden informiert hast.
calendar-connect-title = Kalender verbinden
calendar-connecting = Verbinden…
calendar-finish-in-browser = Schließe die Verbindung in deinem Browser ab und kehre dann hierher zurück.
calendar-connected-as = Mit { $service } verbunden als { $email }
calendar-link-connected-to = Verbunden mit { $host }
calendar-sync-complete = Kalender synchronisiert.
calendar-sync-failed = Kalendersynchronisierung fehlgeschlagen.
calendar-disconnect-failed = Trennen nicht möglich. Versuche es erneut.
calendar-connect-failed = Die Verbindung konnte nicht gestartet werden. Versuche es erneut.
calendar-microsoft-revoke-hint = Um den Zugriff vollständig zu entfernen, öffne die Einstellungen deines Microsoft-Kontos.
calendar-link-invalid = Dieser Link ist ungültig.
calendar-link-not-calendar = Dieser Link öffnet eine Webseite. Füge den Link ein, der auf .ics endet.
calendar-link-failed = Der Kalender konnte nicht geladen werden. Versuche es erneut.
calendar-link-too-large = Dieser Kalender ist zu groß.
calendar-state-not-connected = Verbinde deinen Kalender, um für jeden Kurs und jedes Meeting eine Notiz zu erhalten.
calendar-state-no-calendar = Kein Kalender? Füge deine Termine selbst hinzu.
calendar-state-loading = Termine werden geladen…
calendar-state-no-events = Dieser Kalender enthält keine Termine.
calendar-state-no-access = Dowze Note kann deinen Kalender nicht sehen. Verbinde ihn erneut und erlaube den Kalenderzugriff.
calendar-state-reconnect = Verbinde deinen Kalender erneut, um deine Termine zu sehen.
calendar-state-load-failed = Der Kalender konnte nicht geladen werden. Versuche es erneut.
calendar-form-missing-name = Gib dem Termin einen Namen.
calendar-form-missing-time = Wähle eine Uhrzeit.
calendar-form-missing-date = Wähle ein Datum oder die Tage, an denen er sich wiederholt.
calendar-error-server-required = Melde dich an, um diese Funktion zu nutzen.
calendar-error-unknown-event = Termin nicht gefunden.
calendar-error-unknown-course = Kurs nicht gefunden.
calendar-error-empty-name = Der Name darf nicht leer sein.
calendar-error-past-date = Dieses Datum liegt bereits in der Vergangenheit.
calendar-error-folder-not-created = Der Ordner konnte nicht erstellt werden.
calendar-error-no-card = Es wird keine Erinnerung angezeigt.
calendar-error-no-file = Keine Datei ausgewählt.
calendar-error-no-retry = Erneuter Versuch nicht möglich.
calendar-error-no-review = Nichts zu überprüfen.
calendar-error-nothing-to-add = Nichts hinzuzufügen.
calendar-error-adding = Wird hinzugefügt…
calendar-error-folder-deleted = Der Ordner wurde gelöscht.
syllabus-analyzing-title = Dein Kursplan wird gelesen…
syllabus-analyzing-body = Kurse, Prüfungen und Fristen werden gesucht.
syllabus-not-syllabus-title = Das sieht nicht nach einem Kursplan aus
syllabus-not-syllabus-body = Versuche es mit einem Dokument mit Kurszeiten, Prüfungen oder Fristen.
syllabus-invalid-pdf-title = Datei kann nicht gelesen werden
syllabus-invalid-pdf-body = Diese Datei lässt sich nicht als PDF öffnen. Exportiere sie erneut oder wähle eine andere.
syllabus-too-large-title = Datei zu groß
syllabus-too-large-body = Kurspläne dürfen bis zu { $limit } groß sein.
syllabus-rate-limited-title = Stündliches Limit erreicht
syllabus-rate-limited-body = Du hast in kurzer Zeit viele Kurspläne importiert.
syllabus-retry-at = Versuche es nach { $time } erneut.
syllabus-unavailable-title = Nicht verfügbar
syllabus-unavailable-body = Der Import von Kursplänen ist für dieses Konto nicht verfügbar.
syllabus-busy-title = Server ausgelastet
syllabus-busy-body = Gerade werden viele Kurspläne gelesen. Versuche es bald erneut.
syllabus-network-blocked = Dein Netzwerk blockiert möglicherweise den Import. Versuche es mit einem anderen Netzwerk.
syllabus-generic-error = Etwas ist schiefgelaufen. Versuche es erneut.
syllabus-import-anyway = Dokument als Notiz importieren
syllabus-report = Problem melden
syllabus-banner-review = Prüfe den Kurs und die Termine: Sie werden deinem Kalender hinzugefügt.
syllabus-banner-all-past = Alles liegt in der Vergangenheit: Es wird nichts hinzugefügt.
syllabus-banner-no-dates = Prüfe den Kursnamen.
syllabus-no-classes = Keine Kurstermine gefunden.
syllabus-classes-all-past = Diese Kurstermine sind vorbei.
syllabus-no-dates = Keine anstehenden Termine.
syllabus-dates-all-past = Alle Termine sind vorbei.
syllabus-end-before-start = Die Endzeit muss nach der Startzeit liegen.
syllabus-fill-required = Fülle die Pflichtfelder aus, um zu speichern.
syllabus-add-course = Kurs hinzufügen

## Tarife und Käufe

billing-current-plan = Aktueller Tarif
billing-renews-on = Verlängert sich automatisch am { $date }
billing-expires-on = Läuft am { $date } ab
billing-ends-on = Endet am { $date }
billing-trial-ends = { $count ->
    [one] Testphase: noch 1 Tag
   *[other] Testphase: noch { $count } Tage
}
billing-trial-ends-today = Deine Testphase endet heute.
billing-payment-issue = Zahlung fehlgeschlagen. Aktualisiere deine Zahlungsmethode vor dem { $date }.
billing-manage = Abo verwalten
billing-managed-by-apple = Dieses Abo wird von Apple verwaltet, in den Einstellungen deines Apple-Kontos.
billing-managed-by-google = Dieses Abo wird in Google Play verwaltet.
billing-contact-admin = Wende dich an die Administration deiner Organisation.
billing-note-limit = Notizlimit
billing-note-count = { $used } / { $limit } Notizen
billing-note-limit-reached = Du hast das Notizlimit deines Tarifs erreicht.
billing-ai-usage = KI-Nutzung
billing-ai-usage-percent = { $percent } % genutzt
billing-ai-resets-on = Wird am { $date } erneuert
billing-ai-never-resets = Wird nicht erneuert
billing-upgrade = Upgraden
billing-restore = Käufe wiederherstellen
billing-start-trial = Kostenlos testen
billing-subscribed-title = Willkommen bei { $plan }
billing-activating = Dein Abo wird aktiviert…
billing-pending = Kauf wartet auf Genehmigung.
billing-org-inactive-title = Das Abo deiner Organisation ist inaktiv
billing-org-inactive-owner = Aktualisiere die Abrechnung, um fortzufahren.
billing-org-inactive-member = Wende dich an die Inhaberin oder den Inhaber der Organisation.
billing-org-inactive-notes = Du kannst deine Notizen weiterhin ansehen.
paywall-note-limit-title = Notizlimit erreicht
paywall-note-limit-body = { $allowed ->
    [0] Wechsle zu einem höheren Tarif, um weitere Notizen zu erstellen.
    [one] Du kannst noch 1 Notiz erstellen. Mit einem Upgrade entfällt das Limit.
   *[other] Du kannst noch { $allowed } Notizen erstellen. Mit einem Upgrade entfällt das Limit.
}
paywall-recover-blocked = Diese Notizen können nicht wiederhergestellt werden, solange du am Limit bist.
paywall-capability-title = In höheren Tarifen verfügbar
paywall-quota-monthly = Du hast das Kontingent dieses Monats aufgebraucht. Es wird am { $date } erneuert.
paywall-quota-lifetime = Du hast dein Kontingent aufgebraucht. Es wird nicht erneuert.
paywall-history-locked = { $days ->
    [one] Dein Tarif umfasst 1 Tag Verlauf.
   *[other] Dein Tarif umfasst { $days } Tage Verlauf.
}
paywall-flashcard-limit = { $remaining ->
    [one] Du kannst noch 1 Karte importieren.
   *[other] Du kannst noch { $remaining } Karten importieren.
}
purchase-error-cancelled = Kauf abgebrochen.
purchase-error-not-allowed = Käufe sind auf diesem Gerät deaktiviert.
purchase-error-unavailable = Dieses Produkt ist nicht verfügbar.
purchase-error-other-account = Dieser Kauf gehört zu einem anderen Dowze Note-Konto.
purchase-error-invalid = Der Kauf konnte nicht überprüft werden.
purchase-error-store = Der Store antwortet nicht.
purchase-error-network = Für einen Kauf ist eine Verbindung erforderlich.
purchase-error-session-expired = Die Zahlungssitzung ist abgelaufen. Beginne von vorn.
purchase-error-no-subscription = Kein Abo zum Verwalten.

## Werkzeuge, Formen und Vorlagen (Beschriftungen)

tool-pen = Stift
tool-pencil = Bleistift
tool-highlighter = Textmarker
tool-calligraphy = Kalligrafiestift
tool-eraser = Radierer
tool-shapes = Formen
tool-text = Text
tool-hand = Verschieben
tool-zoom = Lupe
tool-comment = Kommentar
tool-record = Aufnehmen
shape-line = Linie
shape-rectangle = Rechteck
shape-ellipse = Ellipse
shape-triangle = Dreieck
shape-star = Stern
shape-diamond = Raute
shape-polygon = Vieleck
template-week = Woche
template-hexagons = Sechsecke
template-storyboard = Storyboard
template-category-organization = Planung
template-category-study = Lernen
template-category-music = Musik
template-category-grids = Raster

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = Sitzung abgelaufen
sync-update-required = Update erforderlich
sync-asset-rejected = Ein Anhang wurde vom Server abgelehnt.
sync-asset-retry = Ein Anhang kam unvollständig an; neuer Versuch.
sync-request-failed = Eine Synchronisierungsanfrage ist fehlgeschlagen (Status { $status }).
sync-log-unreadable = Das Synchronisierungsprotokoll kann nicht gelesen werden.
editor-sample-outside-stroke = Dieser Messpunkt gehört nicht zum aktuellen Strich.
recognize-language-unsupported = Die Sprache { $language } wird nicht unterstützt.
recognize-math-blocks-unavailable = Mathe-Blöcke sind in dieser Version nicht verfügbar.

## Plans: name from the server's plan id (the server's display name is only a fallback)
plan-name-free = Kostenlos
plan-name-notes = Notizen
plan-name-study = Studium
plan-name-study-max = Studium Max
plan-name-team = Team
plan-name-team-max = Team Max
plan-name-school = Schule
plan-name-perpetual = Einmalkauf
plan-name-unlimited = Selbst gehostet
recognize-model-too-long = { $file }: Antwort länger als erwartet
recognize-model-incomplete = { $file }: unvollständiger Download ({ $have } / { $size } Bytes)
recognize-model-checksum = Prüfsumme stimmt nicht: { $file }
