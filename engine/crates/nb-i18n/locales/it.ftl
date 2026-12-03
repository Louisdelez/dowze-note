# Dowze Note — Italian catalog. MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.

## Formati

month-long-1 = gennaio
month-long-2 = febbraio
month-long-3 = marzo
month-long-4 = aprile
month-long-5 = maggio
month-long-6 = giugno
month-long-7 = luglio
month-long-8 = agosto
month-long-9 = settembre
month-long-10 = ottobre
month-long-11 = novembre
month-long-12 = dicembre
month-short-1 = gen
month-short-2 = feb
month-short-3 = mar
month-short-4 = apr
month-short-5 = mag
month-short-6 = giu
month-short-7 = lug
month-short-8 = ago
month-short-9 = set
month-short-10 = ott
month-short-11 = nov
month-short-12 = dic
weekday-long-1 = lunedì
weekday-long-2 = martedì
weekday-long-3 = mercoledì
weekday-long-4 = giovedì
weekday-long-5 = venerdì
weekday-long-6 = sabato
weekday-long-7 = domenica
weekday-short-1 = lun
weekday-short-2 = mar
weekday-short-3 = mer
weekday-short-4 = gio
weekday-short-5 = ven
weekday-short-6 = sab
weekday-short-7 = dom
date-short = { $day } { $month }
date-long = { $day } { $month } { $year }
date-weekday = { $weekday } { $day } { $month }
clock-style = h24
time-am = AM
time-pm = PM
relative-now = proprio ora
relative-minutes-ago = { $count ->
    [one] 1 minuto fa
   *[other] { $count } minuti fa
}
relative-hours-ago = { $count ->
    [one] 1 ora fa
   *[other] { $count } ore fa
}
relative-days-ago = { $count ->
    [one] 1 giorno fa
   *[other] { $count } giorni fa
}
relative-in-minutes = { $count ->
    [one] tra 1 minuto
   *[other] tra { $count } minuti
}
relative-in-hours = { $count ->
    [one] tra 1 ora
   *[other] tra { $count } ore
}
relative-in-days = { $count ->
    [one] tra 1 giorno
   *[other] tra { $count } giorni
}
relative-today-at = oggi, { $time }
relative-yesterday-at = ieri, { $time }
relative-tomorrow-at = domani, { $time }
day-today = Oggi
day-tomorrow = Domani
day-yesterday = Ieri
duration-under-minute = meno di un minuto
duration-minutes-short = { $count } min
duration-hours-short = { $count } h
duration-days-short = { $count } g
duration-months = { $count ->
    [one] { $count } mese
   *[other] { $count } mesi
}
duration-years = { $count ->
    [one] { $count } anno
   *[other] { $count } anni
}

## Libreria

library-all-notes = Tutte le note
library-recents = Recenti
library-favorites = Preferiti
library-unfiled = Non archiviate
library-unfiled-one = Non archiviata
library-trash = Eliminate di recente
library-shared-with-me = Condivise con me
library-my-library = La mia libreria
library-empty-all = Le tue note e le tue importazioni appariranno qui.
library-empty-folder = La cartella «{ $name }» è vuota.
library-empty-search = Nessun risultato per questa ricerca.
library-empty-trash = Le note eliminate restano qui per 30 giorni.
library-empty-favorites = Aggiungi le note ai preferiti per ritrovarle qui.
library-empty-recents = Le note che apri appariranno qui.
library-search-results = Risultati per «{ $query }»
library-untitled-divider = Divisore senza titolo
library-untitled-subject = Argomento senza titolo
library-untitled-folder = Cartella senza titolo
library-untitled-note = Nota senza titolo
library-dated-note = Nota del { $date }
library-untitled = Senza titolo
library-folders = Cartelle
library-copy-title = { $title } (copia)
library-export-archive-name = Libreria Dowze Note.zip
library-folder-not-found = Cartella non trovata.
library-folder-too-deep = Le cartelle possono essere annidate al massimo su sei livelli.
library-move-impossible = Impossibile spostare: si creerebbe un ciclo o troppi livelli.

## Editor

editor-unknown-panel = Questa vista non esiste più.
editor-invalid-id = Identificativo non valido.
editor-unknown-sticker = Adesivo non trovato.
editor-unknown-template = Modello non trovato.
editor-no-thumbnail = Nessuna miniatura disponibile.
editor-select-two = Seleziona almeno due elementi.
editor-no-group = La selezione non contiene gruppi.
editor-empty-selection = Nessun elemento selezionato.
editor-select-one-image = Seleziona una sola immagine.
editor-feature-unavailable = Questa funzione non è disponibile qui.
editor-last-page = Non puoi eliminare l'ultima pagina.
editor-unknown-page = Pagina non trovata.
editor-image-unreadable = Impossibile leggere questa immagine.
editor-no-strokes-in-image = Nessun tratto trovato nell'immagine.
editor-no-image-selected = Nessuna immagine selezionata.
editor-image-missing = L'immagine non è presente nell'archivio.
editor-unknown-tool = Strumento sconosciuto.
editor-templates-whiteboard = I modelli non si applicano a una lavagna.
editor-unknown-deck = Mazzo di flashcard non trovato.
editor-unknown-card = Flashcard non trovata.
editor-no-text-editing = Nessun testo in modifica.
editor-no-table-cell = Nessuna cella di tabella in modifica.
editor-not-a-formula = Questa non è una formula.
editor-pageless-hint = Passa al layout senza pagine per scrivere fuori dalle pagine.
editor-read-only = Questa nota è di sola lettura.
editor-no-open-note = Nessuna nota aperta.

## Audio

audio-recording-elsewhere = È già in corso una registrazione in un'altra nota.
audio-recording-other-tab = È in corso una registrazione in un'altra scheda.
audio-mic-permission-denied = Dowze Note non può usare il microfono. Consenti l'accesso nelle impostazioni di sistema.
audio-no-microphone = Nessun microfono disponibile. Collega o accendi un microfono.
audio-mic-in-use = Un'altra app sta usando il microfono.
audio-format-unsupported = Questo formato audio non è supportato.
audio-could-not-start = La registrazione non è partita. Riprova.
audio-mic-muted = Il microfono è disattivato: non viene registrato nulla.
audio-mic-unplugged = Il microfono è stato scollegato. La registrazione è stata interrotta e salvata.
audio-error = Problema di registrazione.
audio-error-detail = Problema di registrazione: { $detail }
audio-playback-failed = Impossibile riprodurre questa registrazione.
audio-stopped = Registrazione interrotta.
audio-input-from = Registrazione da { $device }
audio-poor-input = L'audio in ingresso è di scarsa qualità.
audio-no-sound = Non arriva alcun suono.
audio-stopped-silence = Registrazione interrotta dopo 15 minuti di silenzio.
audio-stopped-meeting-ended = La riunione è terminata, quindi la registrazione è stata interrotta.
audio-stopped-note-deleted = La nota è stata eliminata, quindi la registrazione è stata interrotta.
audio-recording-deleted = Registrazione eliminata.
audio-recovered = È stata recuperata una registrazione interrotta.
audio-cannot-delete-recording-note = Non puoi eliminare una nota mentre sta registrando.
audio-still-saving = Un momento: la registrazione è ancora in fase di salvataggio.
audio-recording-in-progress = Registrazione in corso.
audio-stop-before-update = Interrompi la registrazione prima di installare l'aggiornamento.
audio-system-audio-unavailable = L'audio del computer non è disponibile. Autorizza Dowze Note nelle impostazioni di sistema.
audio-unavailable = L'audio non è disponibile.
audio-unknown-recording = Registrazione non trovata.

## Trascrizione e riconoscimento

transcribe-unknown-language = Lingua sconosciuta.
transcribe-unknown-model = Modello di trascrizione sconosciuto.
transcribe-no-note = Nessuna nota.
transcribe-unknown-recording = Registrazione non trovata.
transcribe-cut-passage = Passaggio rimosso dalla registrazione
transcribe-local-unavailable-web = Sul web la trascrizione viene eseguita sul server.
transcribe-local-unavailable = La trascrizione sul dispositivo non è disponibile.
transcribe-audio-missing = L'audio della registrazione è mancante.
transcribe-not-recording = Nessuna registrazione in corso in questa nota.
transcribe-auto-detect = Rileva automaticamente
recognize-no-handwriting = La selezione non contiene scrittura a mano.
recognize-unavailable = Il riconoscimento della scrittura a mano non è disponibile su questo dispositivo.
recognize-math-disabled = La conversione matematica è disattivata nelle impostazioni.
recognize-nothing = Nessun testo riconosciuto.
recognize-ocr-unavailable = Il riconoscimento del testo nelle immagini non è disponibile.
graph-not-a-function = «{ $expression }» non è una funzione di x.
graph-unreadable = Impossibile leggere questa espressione.
graph-key-root = Radice di { $name }
graph-key-minimum = Minimo di { $name }
graph-key-maximum = Massimo di { $name }
graph-key-intersection = Intersezione { $f } ∩ { $g }

## Sincronizzazione

sync-disabled = Sincronizzazione disattivata
sync-connecting = Connessione…
sync-synced = Aggiornato
sync-offline = Offline
sync-note-reloaded = La nota è stata ricaricata dal server. Riaprila.
sync-change-rejected = Il server ha rifiutato una modifica.
sync-connection-error = Impossibile connettersi: { $detail }

## Studio

study-due-under-minute = < 1 min
study-unknown-extension = Formato non riconosciuto. Usa un file .txt, .csv o .apkg.

## Modelli e strumenti

template-day = Giorno
template-todo = Elenco di cose da fare
template-month = Mese
template-cornell = Appunti Cornell
template-timeline = Linea del tempo
template-music = Pentagrammi
template-tablature = Intavolatura (6 corde)
template-engineering = Griglia tecnica
template-dot-grid = Griglia a punti
template-category-creative = Creativi
template-my-week = La mia settimana
template-my-day = La mia giornata
template-priorities = Priorità
template-deadline = Scadenza
template-cues = Parole chiave e domande
template-summary = Riepilogo
template-empty = Questo modello è vuoto.
tool-selection = Seleziona
tool-insert = Inserisci
tool-study-tape = Nastro di studio
tool-ruler = Righello
tool-laser = Puntatore laser
tool-arrow = Freccia

## Importazione ed esportazione

import-pdf-unreadable = Impossibile aprire questo PDF.
import-ntb-unreadable = Impossibile aprire questo file .ntb.
import-legacy-unreadable = Impossibile aprire questa nota iOS.
import-image-format = Formato immagine non riconosciuto.
import-image-format-named = «{ $name }»: formato immagine non riconosciuto.
import-image-unreadable-named = «{ $name }»: impossibile leggere l'immagine.
import-office-failed = Impossibile convertire il documento Office.
import-pdf-pending = L'importazione dei PDF arriverà presto.
export-pdf-failed = Esportazione PDF non riuscita.
export-ntb-failed = Esportazione .ntb non riuscita.
export-render-failed = Impossibile eseguire il rendering della pagina.
export-no-image = Nessuna immagine da esportare.
export-font-unreadable = Impossibile caricare il font di esportazione.

## IA

ai-error-server-missing-title = Nessun server configurato
ai-error-server-missing-body = Inserisci l'indirizzo del server in Impostazioni › Sincronizzazione per usare l'IA.
ai-error-offline-title = Nessuna connessione
ai-error-offline-body = Controlla la connessione, poi riprova.
ai-error-session-title = Sessione scaduta
ai-error-session-body = Accedi di nuovo in Impostazioni › Sincronizzazione.
ai-error-quota-title = Hai raggiunto il limite di utilizzo dell'IA
ai-error-quota-resets = La tua quota si rinnova il { $date }.
ai-error-quota-lifetime = Questa quota non si rinnova.
ai-error-capability-title = Questa funzione non è inclusa nel tuo piano
ai-error-capability-body = Passa a un piano superiore per usarla.
ai-error-disabled-title = IA disattivata
ai-error-disabled-body = L'IA è disattivata per questo account o dalla tua organizzazione.
ai-error-context-title = Informazioni insufficienti
ai-error-context-body = Le tue note non contengono abbastanza elementi per rispondere.
ai-error-too-short-title = Troppo breve
ai-error-too-short-body = Per un quiz o delle flashcard servono almeno { $count } parole. Completa la nota e riprova.
ai-error-too-long-title = Nota molto lunga
ai-error-too-long-body = Vengono usate solo le prime { $count } parole.
ai-error-no-transcript-title = Nessuna trascrizione
ai-error-no-transcript-body = Registra e trascrivi l'audio in questa nota per completare i tuoi appunti.
ai-error-note-missing-title = Nota non ancora sul server
ai-error-note-missing-body = Sincronizza la nota, poi riprova.
ai-error-model-title = Il modello non ha risposto
ai-error-model-body = Riprova tra un momento.
ai-error-superseded-title = Richiesta sostituita
ai-error-superseded-body = Una richiesta più recente ha preso il suo posto.
ai-error-cancelled = Annullato
ai-error-busy = Il server è molto occupato. Riprova a breve.
ai-error-turn-conflict-title = Conversazione modificata altrove
ai-error-turn-conflict-body = La conversazione è stata modificata su un altro dispositivo ed è stata ricaricata.
ai-error-interrupted-title = Risposta interrotta
ai-error-interrupted-body = La connessione si è interrotta durante la risposta.
ai-error-no-captions-title = Nessun sottotitolo
ai-error-no-captions-body = Questo video non ha sottotitoli utilizzabili.
ai-error-youtube-off-title = Importazione da YouTube non disponibile
ai-error-youtube-off-body = Il server non è configurato per importare video.
ai-error-convert-off-title = Conversione non disponibile
ai-error-convert-off-body = Il server non può convertire documenti Office.
ai-error-too-large-title = File troppo grande
ai-error-stale-title = La nota è cambiata durante l'elaborazione
ai-error-stale-body = Le tue modifiche sono state mantenute. Avvia di nuovo il completamento.
ai-error-max-images = Al massimo quattro immagini per messaggio.
ai-error-images-only-title = Solo immagini
ai-error-images-only-body = Per gli altri file, importali come nota dalla libreria.
ai-error-image-too-large-title = Immagine troppo grande
ai-error-image-too-large-body = Al massimo 20 MB per immagine.
ai-error-uploading-title = Caricamento delle immagini in corso
ai-error-uploading-body = Attendi che le immagini finiscano di caricarsi.
ai-error-nothing-to-insert-title = Niente da inserire
ai-error-nothing-to-insert-body = Genera prima il contenuto.
ai-error-outdated-title = Aggiornamento necessario
ai-error-outdated-body = Questa versione di Dowze Note è troppo vecchia per il server.
ai-error-generic-title = Si è verificato un problema
ai-error-generic-body = Codice: { $code }
ai-progress-summary = Scrittura del riepilogo…
ai-progress-key-points = Ricerca dei punti chiave…
ai-progress-actions = Ricerca delle azioni da fare…
ai-progress-quiz = Preparazione del quiz…
ai-progress-flashcards = Preparazione delle flashcard…
ai-progress-blanks = Preparazione degli esercizi a completamento…
ai-progress-finish = Lettura delle tue note…
ai-progress-thinking = Sto pensando…
ai-progress-waiting = In attesa…
ai-progress-retry = Nuovo tentativo…
ai-progress-searching = Ricerca nelle tue note…
ai-progress-indexing = Preparazione delle tue note per la chat…
ai-progress-youtube = Importazione del video…
ai-progress-captions = Lettura dei sottotitoli…
ai-progress-upload = Caricamento del documento…
ai-progress-convert = Conversione in PDF…
ai-progress-download = Download del PDF…
ai-failed = Non riuscito: { $detail }
ai-approve-record = Consentire alla chat di avviare una registrazione?
ai-approve-open-note = Consentire alla chat di aprire una nota?
ai-approve-create-note-named = Consentire alla chat di creare la nota «{ $title }»?
ai-approve-create-note = Consentire alla chat di creare una nota?
ai-approve-read-note = Consentire alla chat di leggere una nota?
ai-approve-open-study = Consentire alla chat di aprire la modalità studio?
ai-approve-tool = Consentire alla chat di usare «{ $tool }»?
ai-tool-record-ok = Registrazione avviata
ai-tool-record-denied = Registrazione rifiutata
ai-tool-open-ok = Nota aperta
ai-tool-open-denied = Apertura rifiutata
ai-tool-create-ok = Nota creata
ai-tool-create-denied = Creazione rifiutata
ai-tool-read-ok = Nota letta
ai-tool-read-denied = Lettura rifiutata
ai-tool-study-ok = Modalità studio aperta
ai-tool-ok = Azione consentita
ai-tool-denied = Azione rifiutata
ai-usage-actions = Azioni IA
ai-usage-summaries = Riepiloghi
ai-usage-uploads = Immagini inviate
ai-usage-youtube = Importazioni da YouTube
ai-usage-flashcards = Flashcard importate
ai-usage-transcription = Trascrizione (secondi)
ai-usage-unlimited = IA: nessun limite
ai-new-conversation = Nuova conversazione
ai-todo = Da fare
ai-youtube-invalid = Questo link di YouTube non è valido.
ai-youtube-imported = Video importato
ai-youtube-imported-body = «{ $title }» è stato importato: la nota arriverà con la prossima sincronizzazione.
ai-document-converted = Documento convertito
ai-deck-added = { $count ->
    [one] Il mazzo «{ $deck }» (1 scheda) è stato aggiunto alla nota e arriverà con la prossima sincronizzazione.
   *[other] Il mazzo «{ $deck }» ({ $count } schede) è stato aggiunto alla nota e arriverà con la prossima sincronizzazione.
}
ai-connector-default-name = Un'app di IA
ai-connector-scope-search = Cercare nelle tue note
ai-connector-scope-read = Leggere le tue note e i relativi riepiloghi
ai-connector-scope-transcripts = Leggere le tue trascrizioni
ai-error-busy-title = Server occupato
ai-index-ready = { $count ->
    [one] 1 nota pronta per la chat
   *[other] { $count } note pronte per la chat
}
ai-notice-prefix = IA: { $text }
ai-usage-badge = IA: { $used } / { $limit }
ai-usage-other = Contatore
ai-deck-default-name = Schede
ai-report-reason-inaccurate = Inesatta o fuorviante
ai-report-reason-harmful = Pericolosa
ai-report-reason-offensive = Offensiva o d'odio
ai-report-reason-sexual = Contenuti sessuali
ai-report-reason-self-harm = Autolesionismo
ai-report-reason-privacy = Violazione della privacy
ai-report-reason-copyright = Diritto d'autore
ai-report-reason-other = Altro
ai-report-unknown-reason = Motivo della segnalazione sconosciuto
ai-report-answer-missing-title = Risposta non trovata
ai-report-answer-missing-body = Questa risposta non è ancora salvata sul server.
ai-report-result-missing = Risultato non trovato
ai-report-sent = Grazie: la segnalazione è stata inviata.
ai-report-already = Hai già segnalato questa risposta.
ai-report-rate-title = Troppe segnalazioni
ai-report-rate-body = Hai raggiunto il limite di segnalazioni di oggi. Riprova domani.

## Calendario

calendar-new-course = Nuovo corso
calendar-meeting = Riunione
calendar-event = Evento
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = Azioni da fare del { $date }
calendar-recurrence-daily = ogni giorno
calendar-recurrence-weekdays = nei giorni feriali
calendar-recurrence-weekends = nel fine settimana
calendar-recurrence-every-two-weeks = a settimane alterne
calendar-recurrence-weekly = ogni settimana
calendar-recurrence-monthly = ogni mese
calendar-recurrence-yearly = ogni anno
calendar-recurrence-frequent = più volte al giorno
calendar-recurrence-recurring = ricorrente
calendar-happening-now = In corso
calendar-starting-soon = Tra poco
calendar-no-more-today = Nient'altro per oggi
calendar-coming-up = In arrivo
calendar-start-note = Inizia una nota
calendar-start-note-for = Inizia una nota per { $title }
calendar-open-note = Apri la nota
calendar-record = Registra
calendar-join = Partecipa alla riunione
calendar-join-prompt = Vuoi anche partecipare alla riunione?
calendar-reminder-title = { $title } sta per iniziare
calendar-reminder-title-untitled = Una chiamata sta per iniziare
calendar-reminder-subtitle = Registrala in una nuova nota.
calendar-reminder-mute-cant-record = Non posso registrare
calendar-reminder-mute-no-notes = Non mi servono appunti
calendar-recording-consent = Registrando, confermi di aver informato i partecipanti.
calendar-connect-title = Collega un calendario
calendar-connecting = Connessione in corso…
calendar-finish-in-browser = Completa il collegamento nel browser, poi torna qui.
calendar-connected-as = Collegato a { $service } come { $email }
calendar-link-connected-to = Collegato a { $host }
calendar-sync-complete = Calendario sincronizzato.
calendar-sync-failed = Sincronizzazione del calendario non riuscita.
calendar-disconnect-failed = Impossibile scollegare. Riprova.
calendar-connect-failed = Impossibile avviare il collegamento. Riprova.
calendar-microsoft-revoke-hint = Per rimuovere completamente l'accesso, apri le impostazioni del tuo account Microsoft.
calendar-link-invalid = Questo link non è valido.
calendar-link-not-calendar = Questo link apre una pagina web. Incolla il link che termina con .ics.
calendar-link-failed = Impossibile caricare il calendario. Riprova.
calendar-link-too-large = Questo calendario è troppo grande.
calendar-state-not-connected = Collega il tuo calendario per avere una nota per ogni lezione o riunione.
calendar-state-no-calendar = Nessun calendario? Aggiungi tu i tuoi eventi.
calendar-state-loading = Caricamento degli eventi…
calendar-state-no-events = Questo calendario non ha eventi.
calendar-state-no-access = Dowze Note non riesce a vedere il tuo calendario. Ricollegalo e consenti l'accesso al calendario.
calendar-state-reconnect = Ricollega il tuo calendario per vedere i tuoi eventi.
calendar-state-load-failed = Impossibile caricare il calendario. Riprova.
calendar-form-missing-name = Dai un nome all'evento.
calendar-form-missing-time = Scegli un orario.
calendar-form-missing-date = Scegli una data o i giorni in cui si ripete.
calendar-error-server-required = Accedi per usare questa funzione.
calendar-error-unknown-event = Evento non trovato.
calendar-error-unknown-course = Corso non trovato.
calendar-error-empty-name = Il nome non può essere vuoto.
calendar-error-past-date = Questa data è già passata.
calendar-error-folder-not-created = Impossibile creare la cartella.
calendar-error-no-card = Nessun promemoria visualizzato.
calendar-error-no-file = Nessun file selezionato.
calendar-error-no-retry = Impossibile riprovare.
calendar-error-no-review = Niente da rivedere.
calendar-error-nothing-to-add = Niente da aggiungere.
calendar-error-adding = Aggiunta in corso…
calendar-error-folder-deleted = La cartella è stata eliminata.
syllabus-analyzing-title = Lettura del programma del corso…
syllabus-analyzing-body = Ricerca di lezioni, esami e scadenze.
syllabus-not-syllabus-title = Non sembra un programma del corso
syllabus-not-syllabus-body = Prova con un documento che contenga orari delle lezioni, esami o scadenze.
syllabus-invalid-pdf-title = Impossibile leggere il file
syllabus-invalid-pdf-body = Questo file non si apre come PDF. Esportalo di nuovo o scegline un altro.
syllabus-too-large-title = File troppo grande
syllabus-too-large-body = I programmi dei corsi possono arrivare fino a { $limit }.
syllabus-rate-limited-title = Limite orario raggiunto
syllabus-rate-limited-body = Hai importato molti programmi in poco tempo.
syllabus-retry-at = Riprova dopo le { $time }.
syllabus-unavailable-title = Non disponibile
syllabus-unavailable-body = L'importazione dei programmi dei corsi non è disponibile per questo account.
syllabus-busy-title = Server molto occupati
syllabus-busy-body = In questo momento si stanno leggendo molti programmi. Riprova a breve.
syllabus-network-blocked = La tua rete potrebbe bloccare l'importazione. Prova un'altra rete.
syllabus-generic-error = Si è verificato un problema. Riprova.
syllabus-import-anyway = Importa il documento come nota
syllabus-report = Segnala un problema
syllabus-banner-review = Controlla il corso e le date: verranno aggiunti al tuo calendario.
syllabus-banner-all-past = È tutto nel passato: non verrà aggiunto nulla.
syllabus-banner-no-dates = Controlla il nome del corso.
syllabus-no-classes = Nessuna lezione trovata.
syllabus-classes-all-past = Queste lezioni sono terminate.
syllabus-no-dates = Nessuna data imminente.
syllabus-dates-all-past = Tutte le date sono passate.
syllabus-end-before-start = L'ora di fine deve essere successiva all'ora di inizio.
syllabus-fill-required = Compila i campi obbligatori per salvare.
syllabus-add-course = Aggiungi corso

## Piani e acquisti

billing-current-plan = Piano attuale
billing-renews-on = Si rinnova automaticamente il { $date }
billing-expires-on = Scade il { $date }
billing-ends-on = Termina il { $date }
billing-trial-ends = { $count ->
    [one] Prova: manca 1 giorno
   *[other] Prova: mancano { $count } giorni
}
billing-trial-ends-today = La tua prova termina oggi.
billing-payment-issue = Pagamento non riuscito. Aggiorna il metodo di pagamento entro il { $date }.
billing-manage = Gestisci abbonamento
billing-managed-by-apple = Questo abbonamento è gestito da Apple, nelle impostazioni del tuo account Apple.
billing-managed-by-google = Questo abbonamento è gestito in Google Play.
billing-contact-admin = Contatta l'amministratore della tua organizzazione.
billing-note-limit = Limite di note
billing-note-count = { $used } / { $limit } note
billing-note-limit-reached = Hai raggiunto il limite di note del tuo piano.
billing-ai-usage = Utilizzo dell'IA
billing-ai-usage-percent = { $percent }% utilizzato
billing-ai-resets-on = Si rinnova il { $date }
billing-ai-never-resets = Non si rinnova
billing-upgrade = Passa a un piano superiore
billing-restore = Ripristina acquisti
billing-start-trial = Prova gratis
billing-subscribed-title = Benvenuto in { $plan }
billing-activating = Attivazione dell'abbonamento…
billing-pending = Acquisto in attesa di approvazione.
billing-org-inactive-title = L'abbonamento della tua organizzazione non è attivo
billing-org-inactive-owner = Aggiorna i dati di fatturazione per continuare.
billing-org-inactive-member = Contatta il proprietario dell'organizzazione.
billing-org-inactive-notes = Puoi comunque visualizzare le tue note.
paywall-note-limit-title = Limite di note raggiunto
paywall-note-limit-body = { $allowed ->
    [0] Passa a un piano superiore per creare altre note.
    [one] Puoi creare ancora 1 nota. Passa a un piano superiore per rimuovere il limite.
   *[other] Puoi creare ancora { $allowed } note. Passa a un piano superiore per rimuovere il limite.
}
paywall-recover-blocked = Queste note non possono essere ripristinate finché hai raggiunto il limite.
paywall-capability-title = Disponibile nei piani superiori
paywall-quota-monthly = Hai esaurito la quota di questo mese. Si rinnova il { $date }.
paywall-quota-lifetime = Hai esaurito la tua quota, che non si rinnova.
paywall-history-locked = { $days ->
    [one] Il tuo piano include 1 giorno di cronologia.
   *[other] Il tuo piano include { $days } giorni di cronologia.
}
paywall-flashcard-limit = { $remaining ->
    [one] Puoi importare ancora 1 scheda.
   *[other] Puoi importare ancora { $remaining } schede.
}
purchase-error-cancelled = Acquisto annullato.
purchase-error-not-allowed = Gli acquisti sono disattivati su questo dispositivo.
purchase-error-unavailable = Questo prodotto non è disponibile.
purchase-error-other-account = Questo acquisto appartiene a un altro account Dowze Note.
purchase-error-invalid = Impossibile verificare l'acquisto.
purchase-error-store = Lo store delle app non risponde.
purchase-error-network = Per acquistare serve una connessione.
purchase-error-session-expired = La sessione di pagamento è scaduta. Ricomincia.
purchase-error-no-subscription = Nessun abbonamento da gestire.

## Strumenti, forme e modelli (etichette)

tool-pen = Penna
tool-pencil = Matita
tool-highlighter = Evidenziatore
tool-calligraphy = Penna calligrafica
tool-eraser = Gomma
tool-shapes = Forme
tool-text = Testo
tool-hand = Sposta
tool-zoom = Lente
tool-comment = Commento
tool-record = Registra
shape-line = Linea
shape-rectangle = Rettangolo
shape-ellipse = Ellisse
shape-triangle = Triangolo
shape-star = Stella
shape-diamond = Rombo
shape-polygon = Poligono
template-week = Settimana
template-hexagons = Esagoni
template-storyboard = Storyboard
template-category-organization = Pianificazione
template-category-study = Studio
template-category-music = Musica
template-category-grids = Griglie

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = Sessione scaduta
sync-update-required = Aggiornamento necessario
sync-asset-rejected = Il server ha rifiutato un allegato.
sync-asset-retry = Un allegato è arrivato incompleto; nuovo tentativo.
sync-request-failed = Una richiesta di sincronizzazione non è riuscita (stato { $status }).
sync-log-unreadable = Impossibile leggere il registro di sincronizzazione.
editor-sample-outside-stroke = Questo campione non appartiene al tratto in corso.
recognize-language-unsupported = La lingua { $language } non è supportata.
recognize-math-blocks-unavailable = I blocchi matematici non sono disponibili in questa versione.

## Plans: name from the server's plan id (the server's display name is only a fallback)
plan-name-free = Gratuito
plan-name-notes = Note
plan-name-study = Studio
plan-name-study-max = Studio Max
plan-name-team = Team
plan-name-team-max = Team Max
plan-name-school = Scuola
plan-name-perpetual = Acquisto una tantum
plan-name-unlimited = Self-hosting
recognize-model-too-long = { $file }: risposta più lunga del previsto
recognize-model-incomplete = { $file }: download incompleto ({ $have } / { $size } byte)
recognize-model-checksum = Checksum non corrispondente: { $file }
