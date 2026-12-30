# MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.
# Dowze Note — shell texts (Italian).

## Comune
common-ok = OK
common-cancel = Annulla
common-close = Chiudi
common-later = Più tardi
settings-title = Impostazioni

## Accesso
auth-title = Accedi
auth-intro = Accedi per sincronizzare le tue note e usare Learn, la chat e il calendario.
auth-server = Server Dowze Note
auth-server-missing = Inserisci prima l'indirizzo del server Dowze Note.
auth-email = Indirizzo email
auth-send-link = Inviami un link di accesso via email
auth-link-sent = Link inviato a { $email }: aprilo su questo dispositivo.
auth-apple = Continua con Apple
auth-or = oppure
auth-signing-in = Accesso in corso…
auth-signed-in = Accesso effettuato come { $email }.
auth-invalid-email = Indirizzo email non valido.
auth-offline = Impossibile raggiungere il server. Controlla la connessione e l'indirizzo del server.
auth-sso-required = La tua organizzazione richiede il proprio sistema di accesso (SSO).
auth-link-expired = Questo link è scaduto o è già stato usato. Richiedine uno nuovo.
auth-not-supported = Questo server non supporta ancora questo metodo di accesso.
auth-too-many = Troppi tentativi. Riprova tra qualche minuto.
auth-failed = Accesso non riuscito.
auth-apple-failed = L'accesso con Apple non è stato completato.
auth-session-expired = La sessione è scaduta: accedi di nuovo.

## Account (impostazioni)
account-header = Account
account-signed-in-as = Accesso effettuato: { $email }
account-signed-out = Accesso non effettuato
account-sign-in = Accedi…
account-sign-out = Esci
account-sign-out-title = Uscire?
account-sign-out-message = Le tue note restano su questo dispositivo; la sincronizzazione si interrompe finché non accedi di nuovo.
account-delete = Elimina account…
account-delete-title = Eliminare il tuo account?
account-delete-message = Il tuo account e tutti i tuoi dati sul server (note, registrazioni, abbonamento collegato) verranno cancellati definitivamente dopo { $days } giorni. Verrai disconnesso da tutti i tuoi dispositivi. In questo periodo, basta accedere di nuovo per annullare. Un abbonamento dell'App Store si annulla nelle impostazioni degli abbonamenti Apple.
account-delete-confirm = Elimina
account-delete-scheduled = Eliminazione programmata per il { $date }.
account-delete-cancel-hint = Accedi di nuovo prima di questa data per annullare l'eliminazione.
account-delete-cancel = Annulla eliminazione (accedi)…
account-delete-failed = Impossibile richiedere l'eliminazione: { $reason }
account-subscriptions = Gestisci abbonamento App Store

## Consenso IA
consent-title-learn = Learn usa l'IA
consent-title-chat = La chat usa l'IA
consent-title-syllabus = L'analisi del programma del corso usa l'IA
consent-body = Per rispondere, il contenuto pertinente (testo delle note, trascrizioni, la tua domanda, il documento del programma del corso) viene inviato al nostro server e poi ad Anthropic, che lo elabora per produrre la risposta. Anthropic non lo usa per addestrare i propri modelli. Puoi revocare questo consenso in qualsiasi momento in Impostazioni › Account.
consent-body-minor = L'IA è disattivata per impostazione predefinita sul tuo account. Se la attivi, il contenuto pertinente verrà inviato ad Anthropic per l'elaborazione.
consent-accept = Accetto
consent-enable = Attiva l'IA
consent-decline = Non usare l'IA
consent-blocked-minor = Le funzioni IA non sono disponibili per la tua fascia d'età.
consent-blocked-org = La tua scuola ha disattivato le funzioni IA.
consent-settings = Funzioni IA (Learn, chat, programma del corso)
consent-on = Consenso dato il { $date }
consent-off = Nessun consenso
consent-withdraw = Revoca consenso
consent-withdrawn = Consenso revocato: nessun contenuto viene più inviato all'IA.
consent-grant = Dai il consenso…

## Segnalazione di una risposta IA
report-button = Segnala questa risposta
report-title = Perché segnali questa risposta?
report-reason-inaccurate = Inesatta o fuorviante
report-reason-harmful = Dannosa
report-reason-offensive = Offensiva
report-reason-sexual = Contenuti sessuali
report-reason-self-harm = Autolesionismo o suicidio
report-reason-privacy = Violazione della privacy
report-reason-copyright = Violazione del diritto d'autore
report-reason-other = Altro
report-comment = Aggiungi dettagli (facoltativo)
report-send = Invia
report-thanks = Grazie: la segnalazione è stata inviata.
report-queued = Segnalazione salvata: verrà inviata appena possibile.

## Editor e libreria
editor-assets-loading = { $count ->
    [one] Download di 1 elemento…
   *[other] Download di { $count } elementi…
}
library-duplicate-remote = La copia arriverà tramite la sincronizzazione.
transcribe-disk-full = Spazio insufficiente: servono { $needed } MB, disponibili { $free } MB.
billing-restore-none = Nessun acquisto da ripristinare.
billing-restore-failed = Impossibile ripristinare gli acquisti: { $reason }

## Interfaccia della shell (testi migrati, chiavi ios-<schermata>-…)
ios-app-defaut = Predefinito
ios-app-import-impossible = Importazione non riuscita
ios-app-ouvrir-note = Apri nota
ios-app-presentation = Presentazione
ios-audio-aucun-enregistrement-cette-note = Nessuna registrazione in questa nota.
ios-audio-avancer-10-secondes = Avanti di 10 secondi
ios-audio-exporter-wav = Esporta (WAV)…
ios-audio-lire = Riproduci
ios-audio-masquer-encre-venir = Nascondi l'inchiostro successivo
ios-audio-montrer-encre-venir = Mostra l'inchiostro successivo
ios-audio-passer-decompte = Salta il conto alla rovescia
ios-audio-pause = Pausa
ios-audio-reculer-10-secondes = Indietro di 10 secondi
ios-audio-renommer-enregistrement = Rinomina registrazione
ios-audio-reprendre = Riprendi
ios-audio-transcriptions = Trascrizioni…
ios-audio-vitesse = Velocità
ios-audio-vitesse-lecture = Velocità di riproduzione
ios-billing-abonnement = Abbonamento
ios-billing-abonnement-gere-par-votre-organisation = Abbonamento gestito dalla tua organizzazione: contatta l'amministratore.
ios-billing-abonnement-indisponible = Abbonamento non disponibile.
ios-billing-abonnement-votre-organisation-n-est = L'abbonamento della tua organizzazione non è più attivo.
ios-billing-achat-attente-autorisation = Acquisto in attesa di approvazione.
ios-billing-activation-abonnement = Attivazione dell'abbonamento…
ios-billing-actualiser = Aggiorna
ios-billing-code-offre = Codice offerta
ios-billing-gere-par-apple = Gestito da Apple
ios-billing-gerer-abonnement = Gestisci abbonamento
ios-billing-ne-se-reinitialise-jamais = , non si azzera mai
ios-billing-offres = Piani
ios-billing-ouverture-app-store = Apertura dell'App Store…
ios-billing-plus-tard = Più tardi
ios-billing-restaurer-achats = Ripristina acquisti
ios-billing-utiliser-code = Riscatta un codice
ios-billing-valider = Riscatta
ios-billing-verification-achat = Verifica dell'acquisto…
ios-billing-vie = a vita
ios-billing-voir-offres = Vedi i piani
ios-calendar-acces-calendrier-expire-reconnectez = L'accesso al calendario è scaduto: ricollegalo.
ios-calendar-ajout-cours = Aggiunta del corso…
ios-calendar-ajouter-cours = Aggiungi corso
ios-calendar-ajouter-url-calendrier = Aggiungi un URL di calendario…
ios-calendar-analyse-syllabus-echoue = Analisi del programma del corso non riuscita.
ios-calendar-aucun-evenement-venir = Nessun evento in arrivo.
ios-calendar-calendrier = Calendario
ios-calendar-calendrier-indisponible = Calendario non disponibile.
ios-calendar-chargement-evenements = Caricamento degli eventi…
ios-calendar-compte-connecte-ne-donne-pas = L'account collegato non dà accesso al suo calendario: ricollegalo e seleziona la casella del calendario.
ios-calendar-comptes = Account
ios-calendar-connecte = Collegato
ios-calendar-connecter-google-agenda = Collega Google Calendar
ios-calendar-connecter-outlook-microsoft = Collega Outlook (Microsoft)
ios-calendar-cours = Corsi
ios-calendar-cours-2 = In corso
ios-calendar-deconnecter = Scollega
ios-calendar-deconnecter-ce-calendrier = Scollegare questo calendario?
ios-calendar-evenements-ce-compte-ne-seront = Gli eventi di questo account non verranno più mostrati.
ios-calendar-fermer = Chiudi
ios-calendar-flux-ics-webcal = Feed ICS o webcal
ios-calendar-ignorer = Ignora
ios-calendar-importer-syllabus = Importa un programma del corso…
ios-calendar-impossible-charger-evenements = Impossibile caricare gli eventi.
ios-calendar-jour-precedent = Giorno precedente
ios-calendar-jour-suivant = Giorno successivo
ios-calendar-nom-cours = Nome del corso
ios-calendar-nom-cours-toucher-modifier = Nome del corso (tocca per modificare)
ios-calendar-ouvre-note-lance-enregistrement = Apre la nota e avvia la registrazione
ios-calendar-pdf-plan-cours = PDF del programma del corso
ios-calendar-pensez-prevenir-participants-avant-enregistrer = Ricordati di avvisare i partecipanti prima di registrare.
ios-calendar-reconnecter = Da ricollegare
ios-calendar-rejoindre-reunion = Partecipa alla riunione
ios-calendar-sans-acces-agenda = Nessun accesso al calendario
ios-calendar-synchronisation = Sincronizzazione…
ios-calendar-synchroniser = Sincronizza
ios-calendar-termine = Terminato
ios-calendar-toucher-retirer = Tocca per rimuovere
ios-calendar-toute-journee = Tutto il giorno
ios-calendar-url-calendrier = URL del calendario
ios-canvas-aucun-format-surface = nessun formato di superficie
ios-canvas-ecrivez-avec-apple-pencil-pincez = Scrivi con Apple Pencil. Pizzica per ingrandire.
ios-canvas-page-note = Pagina della nota
ios-canvas-surface-non-prise-charge = superficie non supportata
ios-common-ajouter = Aggiungi
ios-common-ajouter-page = Aggiungi pagina
ios-common-annuler = Annulla
ios-common-application-non-prete = app non pronta
ios-common-arreter-enregistrement = Interrompi registrazione
ios-common-bibliotheque = Libreria
ios-common-calendrier = Calendario…
ios-common-desactive = Disattivato
ios-common-dupliquer = Duplica
ios-common-ecriture = Scrittura
ios-common-enregistrer = Registra
ios-common-export-impossible = Esportazione non riuscita
ios-common-image = Immagine
ios-common-inserer = Inserisci
ios-common-langue = Lingua
ios-common-legal-us = Legal USA
ios-common-lettre-us = Letter USA
ios-common-ligne = A righe
ios-common-modeles = Modelli
ios-common-note-fermee = nota chiusa
ios-common-note-sans-titre = Nota senza titolo
ios-common-ok = OK
ios-common-ouvrir-nouvelle-fenetre = Apri in una nuova finestra
ios-common-palette = Tavolozza
ios-common-papier = Carta
ios-common-pointille = Puntinato
ios-common-quadrille = A quadretti
ios-common-reessayer = Riprova
ios-common-reglages = Impostazioni
ios-common-renommer = Rinomina
ios-common-renommer-2 = Rinomina…
ios-common-retirer = Rimuovi
ios-common-supprimer = Elimina
ios-common-transcriptions = Trascrizioni
ios-common-uni = Bianco
ios-editor-arreter-presentation = Interrompi presentazione
ios-editor-aucun-ecran-externe = Nessuno schermo esterno
ios-editor-audio-note = Audio della nota…
ios-editor-autocollants = Adesivi…
ios-editor-autorisez-encre-utiliser-micro-reglages = Consenti a Dowze Note di usare il microfono in Impostazioni › Privacy.
ios-editor-branchez-ecran-choisissez-recopie-ecran = Collega uno schermo o scegli “Duplica schermo” su una TV AirPlay, poi riprova.
ios-editor-cartes-etude = Schede di studio…
ios-editor-changer-note = Cambia nota…
ios-editor-conversion-impossible = Conversione non riuscita
ios-editor-disposition = Layout
ios-editor-enregistrement-impossible = Impossibile registrare
ios-editor-enregistrer-fichiers = Salva in File
ios-editor-formule = Formula
ios-editor-gestionnaire-pages = Gestione pagine
ios-editor-graphique = Grafico…
ios-editor-image-depuis-fichiers = Immagine da File…
ios-editor-image-encre-depuis-fichiers = Immagine → inchiostro da File…
ios-editor-learn-chat = Learn e chat…
ios-editor-micro-non-autorise = Microfono non autorizzato
ios-editor-mode-concentration = Modalità concentrazione
ios-editor-modele = Modello…
ios-editor-modeles-page = Modelli di pagina…
ios-editor-ntb-fichiers = .ntb in File…
ios-editor-options-note = Opzioni della nota
ios-editor-page-vierge = Pagina vuota
ios-editor-papier-format = Carta e formato…
ios-editor-partager-exporter = Condividi ed esporta
ios-editor-pdf-fichiers = PDF in File…
ios-editor-photo = Foto…
ios-editor-photo-encre = Foto → inchiostro…
ios-editor-photos-pages = Foto come pagine…
ios-editor-presenter-ecran-externe = Presenta su schermo esterno
ios-editor-quitter-mode-concentration = Esci dalla modalità concentrazione
ios-editor-rechercher-note = Cerca nella nota…
ios-editor-retablir = Ripeti
ios-editor-tableau = Tabella
ios-editor-zone-texte = Casella di testo
ios-features-aucun-autocollant-selectionnez-encre-puis = Nessun adesivo. Seleziona dell'inchiostro, poi “Salva come adesivo”.
ios-features-autocollant = Adesivo
ios-features-autocollants = Adesivi
ios-features-modele = Modello
ios-features-nouvel-autocollant = Nuovo adesivo
ios-features-nouvelle-page = Nuova pagina
ios-features-recherche = Ricerca
ios-features-rechercher = Cerca
ios-features-rechercher-note = Cerca nella nota
ios-files-creation-impossible = impossibile creare
ios-files-identifiant-invalide = identificativo non valido
ios-files-note-introuvable = nota non trovata
ios-files-notes-note-ne-sont-pas = I file .note non possono ancora essere importati su iPad (funzione note legacy).
ios-files-url-sans-chemin = URL senza percorso
ios-graph-active = Attivato
ios-graph-ajouter-fonction = Aggiungi una funzione
ios-graph-axes = Assi
ios-graph-bornes-x = Intervallo x
ios-graph-bornes-y = Intervallo y
ios-graph-convertir-aussi-formules = Converti anche le formule
ios-graph-courbes-seules = Solo curve
ios-graph-ecriture-manuscrite = Scrittura a mano
ios-graph-exemples-x-2-sin-x = Esempi: x^2, sin(x), y = 2x + 1, g(x) = ln x.
ios-graph-fonction = Funzione
ios-graph-fonctions = Funzioni
ios-graph-graduations = Tacche in π
ios-graph-graphique = Grafico
ios-graph-indexer-ecriture-recherche = Indicizza la scrittura a mano per la ricerca
ios-graph-langue-ecriture = Lingua della scrittura a mano
ios-graph-modifier-graphique = Modifica grafico
ios-graph-nouvelle-fonction = Nuova funzione
ios-graph-placer = Posiziona
ios-graph-points-remarquables = Punti notevoli
ios-graph-quadrillage = Griglia
ios-graph-reconnaissance-indisponible-cet-appareil = Riconoscimento non disponibile su questo dispositivo.
ios-graph-reconnaissance-utilise-apple-vision-appareil = Il riconoscimento usa Apple Vision sul dispositivo. L'indicizzazione avviene quando il dispositivo è inattivo, una pagina alla volta.
ios-keys-affichage = Vista
ios-learn-actions-mener = Azioni da fare
ios-learn-ajoute-note = , aggiunte alla nota
ios-learn-annule = Annullato
ios-learn-arreter = Interrompi
ios-learn-autoriser = Consenti
ios-learn-commencer-quiz = Inizia il quiz
ios-learn-completer-mes-notes = Completa i miei appunti
ios-learn-conversations-precedentes = Conversazioni precedenti
ios-learn-discuter-cette-note = Chatta su questa nota
ios-learn-discuter-toutes-mes-notes = Chatta su tutte le mie note
ios-learn-ecrire-message = Scrivi un messaggio…
ios-learn-envoyer = Invia
ios-learn-etudier-cette-note = Studia questa nota
ios-learn-explique-moi = Spiegami
ios-learn-fermer-quiz = Chiudi il quiz
ios-learn-fiches = Flashcard
ios-learn-learn-chat-utilisent-serveur-encre = Learn e la chat usano il server Dowze Note: accedi in Impostazioni › Account.
ios-learn-message = Messaggio
ios-learn-nouvelle-conversation = Nuova conversazione
ios-learn-passer = Salta
ios-learn-points-cles = Punti chiave
ios-learn-pret = Pronto
ios-learn-question-precedente = Domanda precedente
ios-learn-question-suivante = Domanda successiva
ios-learn-quota-ia-atteint-cette-periode = Quota IA raggiunta per questo periodo.
ios-learn-recommencer = Ricomincia
ios-learn-refuser = Rifiuta
ios-learn-synthese = Riepilogo
ios-learn-textes-trous = Esercizi a completamento
ios-learn-vous = Tu
ios-library-ajouter-aux-favorites = Aggiungi ai preferiti
ios-library-cette-action-est-irreversible = Questa azione non può essere annullata.
ios-library-corbeille = Cestino
ios-library-date-creation = Data di creazione
ios-library-date-modification = Data di modifica
ios-library-deplacer-vers = Sposta in
ios-library-deplier = Espandi
ios-library-discuter-mes-notes = Chatta sulle mie note…
ios-library-dossiers = Cartelle
ios-library-favorite = Preferita
ios-library-favorites = Preferiti
ios-library-grille = Griglia
ios-library-importer = Importa…
ios-library-impossible-ouvrir-note = Impossibile aprire la nota
ios-library-liste = Elenco
ios-library-mettre-corbeille = Sposta nel cestino
ios-library-non-classees = Non archiviate
ios-library-notes-seront-supprimees-definitivement = Le note verranno eliminate definitivamente.
ios-library-nouveau-dossier = Nuova cartella
ios-library-nouveau-separateur = Nuovo divisore
ios-library-nouveau-sujet = Nuovo argomento
ios-library-nouveau-sujet-separateur = Nuovo argomento o divisore
ios-library-nouvelle-note = Nuova nota
ios-library-ouvrir = Apri
ios-library-partager-ntb = Condividi come .ntb…
ios-library-partager-pdf = Condividi come PDF…
ios-library-presentation-tri = Vista e ordinamento
ios-library-recentes = Recenti
ios-library-rechercher-notes = Cerca nelle note
ios-library-recuperer = Recupera
ios-library-renommer-dossier = Rinomina cartella
ios-library-renommer-note = Rinomina nota
ios-library-replier = Comprimi
ios-library-retirer-favorites = Rimuovi dai preferiti
ios-library-sujets = Argomenti
ios-library-supprimees-recemment = Eliminate di recente
ios-library-supprimer = Elimina…
ios-library-supprimer-definitivement = Eliminare definitivamente?
ios-library-supprimer-definitivement-2 = Elimina definitivamente…
ios-library-supprimer-dossier = Eliminare la cartella?
ios-library-titre = Titolo
ios-library-touchez-deux-fois-ouvrir-actions = Tocca due volte per aprire. Azioni nel rotore.
ios-library-trier-par = Ordina per
ios-library-vider = Svuota
ios-library-vider-corbeille = Svuotare il cestino?
ios-library-vider-corbeille-2 = Svuota cestino…
ios-pages-pages = Pagine
ios-pages-pivoter-droite = Ruota a destra
ios-pages-pivoter-gauche = Ruota a sinistra
ios-pages-signet = , con segnalibro
ios-pages-signet-2 = Segnalibro
ios-pages-supprimer-page = Elimina pagina
ios-pages-touchez-deux-fois-y-aller = Tocca due volte per andarci.
ios-paper-cette-page = Questa pagina
ios-paper-toutes-pages = Tutte le pagine
ios-photos-aucun-trait-insere = Nessun tratto inserito.
ios-photos-aucun-trait-reconnu-image = Nessun tratto trovato nell'immagine.
ios-photos-image-illisible = immagine illeggibile
ios-photos-photos-indisponibles = Foto non disponibili
ios-photos-selecteur-photos-n-est-pas = Il selettore di foto non è disponibile su questo dispositivo.
ios-services-achats-desactives-cet-appareil = Gli acquisti sono disattivati su questo dispositivo.
ios-services-calendrier-synchronise = Calendario sincronizzato.
ios-services-connexion-calendrier-impossible = Impossibile collegare il calendario.
ios-services-deconnexion-impossible = Impossibile scollegare.
ios-services-lien-calendrier-illisible = Link del calendario illeggibile.
ios-services-produit-indisponible-app-store = Prodotto non disponibile nell'App Store.
ios-services-rejoindre = Partecipa
ios-services-retirez-aussi-acces-encre-votre = Rimuovi anche l'accesso di Dowze Note nel tuo account Microsoft.
ios-services-synchronisation-calendrier-echoue = Sincronizzazione del calendario non riuscita.
ios-settings-abonnement = Abbonamento…
ios-settings-apercu-pointe-survol = Anteprima della punta al passaggio
ios-settings-apparence = Aspetto
ios-settings-clair = Chiaro
ios-settings-comme-reglages-systeme = Come nelle impostazioni di sistema
ios-settings-dessiner-doigt = Disegna con il dito
ios-settings-double-tap = Doppio tocco
ios-settings-exporter-bibliotheque = Esporta libreria…
ios-settings-format = Formato
ios-settings-formes-parfaites-tracer-puis-maintenir = Forme perfette (traccia e tieni premuto)
ios-settings-gestes = Gesti
ios-settings-gomme-temporaire = Gomma temporanea
ios-settings-importer-notes-pdf-images-cartes = Importa (note, PDF, immagini, schede, archivio)…
ios-settings-nouvelles-notes = Nuove note
ios-settings-outil-actuel-gomme = Strumento attuale ↔ gomma
ios-settings-outil-actuel-precedent = Strumento attuale ↔ precedente
ios-settings-outil-precedent = Strumento precedente
ios-settings-outil-precedent-temporaire = Strumento precedente temporaneo
ios-settings-palette-couleurs = Tavolozza dei colori
ios-settings-prediction-trait = Previsione del tratto
ios-settings-pression-breve-pencil-pro = Pressione (Pencil Pro)
ios-settings-pression-maintenue = Pressione prolungata
ios-settings-propos = Informazioni
ios-settings-reconnaissance-ecriture = Riconoscimento della scrittura a mano…
ios-settings-scribble-zones-texte = Scribble nelle caselle di testo
ios-settings-sombre = Scuro
ios-settings-style-outil = Stile dello strumento
ios-settings-synchronisation = Sincronizzazione
ios-settings-synchroniser-maintenant = Sincronizza ora
ios-settings-systeme = Sistema
ios-settings-theme = Tema
ios-settings-toucher-deux-doigts-annuler = Tocco con due dita per annullare
ios-settings-toucher-trois-doigts-retablir = Tocco con tre dita per ripetere
ios-share-export = Esportazione
ios-share-image-non-inseree = Immagine non inserita
ios-share-import-cartes = Importazione di schede
ios-share-import-incomplet = Importazione incompleta
ios-share-lecture-impossible = Impossibile leggere il file
ios-share-rien-exporter = Niente da esportare.
ios-study-afficher-reponse = Mostra risposta
ios-study-ajouter-carte = Aggiungi una scheda…
ios-study-aucun-paquet-cette-note = Nessun mazzo in questa nota.
ios-study-cartes-etude = Schede di studio
ios-study-creer = Crea
ios-study-exporter-csv = Esporta come CSV…
ios-study-importer-cartes = Importa schede…
ios-study-nouveau-paquet = Nuovo mazzo
ios-study-nouveau-paquet-2 = Nuovo mazzo…
ios-study-recto = Fronte
ios-study-renommer-paquet = Rinomina mazzo
ios-study-reviser = Ripassa
ios-study-revision = Ripasso
ios-study-seance-terminee = Sessione completata.
ios-study-suivant = Avanti
ios-study-supprimer-paquet = Elimina mazzo
ios-study-terminer = Fine
ios-study-toutes-cartes-jour-sont-revues = Hai ripassato tutte le schede di oggi.
ios-study-txt-csv-apkg-3-000 = TXT, CSV o .apkg (fino a 3.000 schede)
ios-study-verso = Retro
ios-switcher-aucune-note = Nessuna nota.
ios-switcher-changer-note = Cambia nota
ios-switcher-rechercher-note = Cerca una nota
ios-toolbox-bas = In basso
ios-toolbox-boite-outils = Strumenti
ios-toolbox-droite = A destra
ios-toolbox-gauche = A sinistra
ios-toolbox-haut = In alto
ios-toolbox-position-boite-outils = Posizione degli strumenti
ios-tools-autre-couleur = Altro colore
ios-tools-autre-couleur-2 = Altro colore…
ios-tools-couleur = Colore
ios-tools-epaisseur = Spessore
ios-tools-fixe = Fisso
ios-tools-forme = Forma
ios-tools-formes = Forme
ios-tools-gomme = Gomma
ios-tools-lasso-libre = Lazo a mano libera
ios-tools-mode = Modalità
ios-tools-partielle = Parziale
ios-tools-plume = Pennino
ios-tools-points = Punti
ios-tools-rectangle = Rettangolo
ios-tools-selection = Selezione
ios-tools-stabilisation = Stabilizzazione
ios-tools-taille = Dimensione
ios-tools-texte = Testo
ios-tools-tirets = Trattini
ios-tools-touchez-page-creer-zone-texte = Tocca la pagina per creare una casella di testo, oppure scrivici con Pencil (Scribble).
ios-tools-trait = Tratto
ios-tools-trait-entier = Tratto intero
ios-transcript-actives-pendant-enregistrements = Attivi durante le registrazioni
ios-transcript-aucun-enregistrement-transcrire = Nessuna registrazione da trascrivere.
ios-transcript-desactives = Disattivati
ios-transcript-detection-automatique = Rilevamento automatico
ios-transcript-direct = In diretta
ios-transcript-ecoute = In ascolto…
ios-transcript-interrompre = Pausa
ios-transcript-langue-parlee = Lingua parlata
ios-transcript-modeles-sont-telecharges-fois-puis = I modelli vengono scaricati una volta, poi la trascrizione avviene sul dispositivo.
ios-transcript-moteur-local-indisponible-transcription-passe = Motore locale non disponibile: la trascrizione passa dal server.
ios-transcript-sous-titres-direct = Sottotitoli in diretta
ios-transcript-telecharger = Scarica
ios-transcript-transcription-direct-interrompue = Trascrizione in diretta interrotta.
ios-transcript-transcrire = Trascrivi
ios-transcript-utiliser-ce-modele = Usa questo modello
ios-billing-prix-indisponible = prezzo non disponibile
ios-settings-indisponible = Non disponibile
ios-learn-interrompu = (interrotto)
ios-learn-recherche-notes = (ricerca nelle tue note)

## Messaggi con argomenti
ios-learn-note-created = Nota “{ $title }” creata.
ios-calendar-ics-connected = Calendario { $host } aggiunto.
ios-files-unsupported = Formato non supportato: { $name }
ios-files-not-a-note = { $name }: non è una nota
ios-features-preview = Anteprima: { $name }
ios-features-find-none = “{ $query }”: nessun risultato.
ios-features-find-count = “{ $query }”: { $count ->
    [one] 1 risultato
   *[other] { $count } risultati
}. ⌘G successivo, ⇧⌘G precedente.
ios-billing-renews = Si rinnova automaticamente il { $date }
ios-billing-expires = Scade il { $date }
ios-billing-ends = Termina il { $date }
ios-billing-trial-ends = Prova: termina il { $date } ({ $days } g)
ios-billing-payment-issue = Aggiorna il metodo di pagamento entro il { $date }
ios-billing-failed = Acquisto non riuscito ({ $error }).
ios-billing-welcome = Benvenuto nel piano { $plan }!
ios-billing-plan = Piano { $plan }
ios-billing-note-limit = Limite di note · { $used }/{ $limit } note
ios-billing-resets = , si azzera il { $date }
ios-billing-ai-usage = Utilizzo dell'IA · { $percent }%{ $reset }
ios-billing-current = { $price } · piano attuale
ios-learn-quota = Piano { $plan } · { $badge }
ios-learn-deck = Mazzo “{ $name }”: { $count } flashcard{ $added }
ios-learn-insert = Inserisci “{ $kind }” nella nota
ios-learn-quiz-progress = Quiz · { $index }/{ $total }
ios-learn-score = Punteggio: { $percent }% ({ $correct } corrette, { $incorrect } sbagliate, { $skipped } saltate)
ios-learn-turns = { $count ->
    [one] 1 scambio
   *[other] { $count } scambi
}
ios-library-folder-count = { $title }, { $count ->
    [one] 1 nota
   *[other] { $count } note
}
ios-library-folder-delete-notes = { $count ->
    [one] 1 nota verrà spostata
   *[other] { $count } note verranno spostate
} in “Eliminate di recente”.
ios-transcript-speaker = Persona { $n }
ios-study-deck-stats = { $cards } schede · { $new } nuove · { $learning } in apprendimento · { $review } da ripassare
ios-graph-range-prompt = { $label } (vuoto: automatico)
ios-graph-engine = Motore: { $engine }
ios-calendar-in-minutes = Tra { $minutes } min
ios-calendar-upcoming = In arrivo · { $day }
ios-calendar-connecting = Completa il collegamento a { $provider } nella finestra di accesso.
ios-calendar-connect-error = Impossibile collegare ({ $reason }).
ios-calendar-ics-link = Link ICS · { $host }
ios-calendar-last-update = Ultimo aggiornamento: { $time }
ios-calendar-parsing = Analisi di “{ $name }”…
ios-settings-about = Dowze Note { $version } — motore PDF: { $engine }
ios-pages-page = Pagina { $n }
ios-audio-recording-in = Registrazione in “{ $note }”

## Logica della shell (dowze-note-ios-core)
ios-a11y-touchez-deux-fois-activer-desactiver = Tocca due volte per attivare o disattivare.
ios-a11y-outil-actif-touchez-deux-fois = Strumento attivo. Tocca due volte per regolarne lo stile.
ios-a11y-outil-actif = Strumento attivo.
ios-a11y-touchez-deux-fois-choisir-cet = Tocca due volte per scegliere questo strumento.
ios-a11y-note-sans-titre = Nota senza titolo
ios-a11y-encre-noire = Nero inchiostro
ios-a11y-ardoise = Ardesia
ios-a11y-sarcelle = Verde acqua
ios-a11y-bleu = Blu
ios-a11y-violet = Viola
ios-a11y-framboise = Lampone
ios-a11y-rouge = Rosso
ios-a11y-orange = Arancione
ios-a11y-jaune = Giallo
ios-a11y-vert = Verde
ios-a11y-brun = Marrone
ios-a11y-blanc = Bianco
ios-bar-enregistrement = Registrazione
ios-bar-pause = In pausa
ios-bar-ecriture = Salvataggio…
ios-menu-appliquer-rognage = Applica ritaglio
ios-menu-image-entiere = Immagine intera
ios-menu-annuler = Annulla
ios-menu-coller = Incolla
ios-menu-deverrouiller-page = Sblocca pagina
ios-menu-couper = Taglia
ios-menu-copier = Copia
ios-menu-dupliquer = Duplica
ios-menu-couleur = Colore
ios-menu-grouper = Raggruppa
ios-menu-degrouper = Separa
ios-menu-ordre = Disponi
ios-menu-premier-plan = Porta in primo piano
ios-menu-avancer = Porta avanti
ios-menu-reculer = Porta indietro
ios-menu-arriere-plan = Porta in fondo
ios-menu-verrouiller = Blocca
ios-menu-enregistrer-comme-autocollant = Salva come adesivo…
ios-menu-modifier-graphique = Modifica grafico…
ios-menu-convertir = Converti
ios-menu-texte = In testo
ios-menu-formule-latex = In formula (LaTeX)
ios-menu-graphique = In grafico
ios-menu-rogner = Ritaglia
ios-menu-pivoter-gauche = Ruota a sinistra
ios-menu-pivoter-droite = Ruota a destra
ios-menu-miroir-horizontal = Rifletti orizzontalmente
ios-menu-miroir-vertical = Rifletti verticalmente
ios-menu-supprimer = Elimina
ios-export-note-encre-ntb = Nota Dowze Note (.ntb)
ios-export-texte-enrichi-rtf = Testo formattato (RTF)
ios-export-texte-brut = Testo semplice
ios-export-images-png-pages = Immagini PNG (pagine)
ios-export-images-jpeg-pages = Immagini JPEG (pagine)
ios-graph-minimum-doit-etre-inferieur-maximum = Il minimo deve essere inferiore al massimo.
ios-graph-automatique = Automatico
ios-graph-saisissez-expression-par-exemple-x = Inserisci un'espressione, ad esempio x^2 o sin(x).
ios-graph-deux-fonctions-plus-par-graphique = Al massimo due funzioni per grafico.
ios-paywall-fonction-offre-superieure = Funzione di un piano superiore
ios-paywall-cette-fonction-n-est-pas = Questa funzione non è inclusa nel tuo piano.
ios-paywall-quota-atteint = Quota raggiunta
ios-paywall-vous-avez-utilise-tout-quota = Hai usato tutta la quota di questo periodo.
ios-paywall-contactez-administrateur-votre-organisation = Contatta l'amministratore della tua organizzazione.
ios-reminder-evenement = Evento
ios-reminder-commence-maintenant-touchez-enregistrer-prendre = Inizia ora — tocca “Registra” per prendere appunti.
ios-reminder-commence-1-minute = Inizia tra 1 minuto.
ios-shortcut-nouvelle-note = Nuova nota
ios-shortcut-nouvelle-note-depuis-modele = Nuova nota da modello
ios-shortcut-nouvelle-fenetre = Nuova finestra
ios-shortcut-reglages = Impostazioni
ios-shortcut-afficher-masquer-bibliotheque = Mostra o nascondi la libreria
ios-shortcut-aide = Aiuto
ios-shortcut-rechercher = Cerca
ios-shortcut-resultat-suivant = Risultato successivo
ios-shortcut-resultat-precedent = Risultato precedente
ios-shortcut-dupliquer = Duplica
ios-shortcut-mettre-corbeille = Sposta nel cestino
ios-shortcut-annuler = Annulla
ios-shortcut-retablir = Ripeti
ios-shortcut-imprimer = Stampa
ios-shortcut-partager = Condividi
ios-shortcut-gestionnaire-pages = Gestione pagine
ios-shortcut-selecteur-notes = Selettore di note
ios-shortcut-mode-concentration = Modalità concentrazione
ios-shortcut-mode-nuit = Modalità notte
ios-shortcut-zoom-100 = Zoom 100%
ios-shortcut-zoom-avant = Ingrandisci
ios-shortcut-zoom-arriere = Riduci
ios-shortcut-page-precedente = Pagina precedente
ios-shortcut-page-suivante = Pagina successiva
ios-shortcut-vue-suivante = Vista successiva
ios-shortcut-vue-precedente = Vista precedente
ios-shortcut-zone-texte = Casella di testo
ios-shortcut-photo = Foto
ios-shortcut-maths = Matematica
ios-shortcut-graphe = Grafico
ios-shortcut-audio-10-s = Audio −10 s
ios-shortcut-audio-10-s-2 = Audio +10 s
ios-shortcut-enregistrer = Registra
ios-shortcut-fermer = Chiudi
ios-shortcut-copier = Copia
ios-shortcut-couper = Taglia
ios-shortcut-coller = Incolla
ios-shortcut-tout-selectionner = Seleziona tutto
ios-shortcut-supprimer-selection = Elimina selezione
ios-shortcut-gras = Grassetto
ios-shortcut-italique = Corsivo
ios-shortcut-souligne = Sottolineato
ios-shortcut-augmenter-retrait = Aumenta rientro
ios-shortcut-diminuer-retrait = Riduci rientro
ios-shortcut-terminer-saisie = Termina modifica
ios-shortcut-supprimer = Elimina
ios-shortcut-outil-1 = Strumento 1
ios-shortcut-outil-2 = Strumento 2
ios-shortcut-outil-3 = Strumento 3
ios-shortcut-outil-4 = Strumento 4
ios-shortcut-outil-5 = Strumento 5
ios-shortcut-outil-6 = Strumento 6
ios-shortcut-outil-7 = Strumento 7
ios-shortcut-outil-8 = Strumento 8
ios-shortcut-outil-9 = Strumento 9
ios-store-transaction-sans-identifiant = transazione senza identificativo
ios-store-achat-refuse-par-app-store = acquisto rifiutato dall'App Store
ios-study-revoir = Di nuovo
ios-study-difficile = Difficile
ios-study-bien = Bene
ios-study-facile = Facile
ios-sync-adresse-doit-commencer-par-ws = L'indirizzo deve iniziare con ws:// o wss://
ios-sync-adresse-incomplete = Indirizzo incompleto
ios-sync-desactivee-vos-notes-restent-cet = Disattivata — le tue note restano su questo dispositivo.
ios-transcript-file-attente = In coda
ios-transcript-chargement-modele = Caricamento del modello…
ios-transcript-prete = Pronta
ios-transcript-aucune-parole-detectee = Nessun parlato rilevato
ios-transcript-echec = Non riuscita
ios-transcript-annulee = Annullata
ios-transcript-pas-encore-transcrit = Non ancora trascritto
ios-transcript-model-ready = pronto
ios-transcript-model-failed = non riuscito
ios-transcript-model-to-download = da scaricare

## Logica della shell: messaggi con argomenti
ios-paywall-note-limit-title = Limite di note raggiunto
ios-paywall-note-limit = Il tuo piano consente { $limit } note.
ios-paywall-recover-title = Impossibile recuperare
ios-paywall-recover = Il tuo piano consente { $limit } note: libera spazio o cambia piano.
ios-paywall-history-title = Cronologia limitata
ios-paywall-history = Il tuo piano conserva { $days } giorni di cronologia.
ios-paywall-cards-title = Limite di schede
ios-paywall-cards = Puoi importare altre { $remaining } schede.
ios-reminder-starts-in = Inizia tra { $minutes } minuti.
ios-transcript-downloading-model = Download del modello… { $pct }%
ios-transcript-transcribing = Trascrizione… { $pct }%
ios-transcript-failed-reason = Non riuscita: { $error }
ios-transcript-model-paused = in pausa al { $pct }%
ios-transcript-model-downloading = download… { $pct }%
ios-transcript-model-line = { $id } — { $size } MB, { $state }
ios-a11y-page-zoom = Pagina { $page } di { $pages }, zoom { $zoom }%
ios-a11y-favorite = preferita
ios-a11y-color-hex = Colore #{ $hex }
ios-sync-pending = { $count ->
    [one] 1 modifica in sospeso
   *[other] { $count } modifiche in sospeso
}
ios-sync-peers = { $count ->
    [one] 1 dispositivo connesso
   *[other] { $count } dispositivi connessi
}
ios-graph-two-numbers = “{ $input }”: sono attesi due numeri, ad esempio −10, 10

## Shell web (apps/dowze-note-web), chiavi `web-<module>-…`; aggiunte il 14 novembre 2026.

# web : account
web-account-connexion-impossible = Accesso non riuscito
web-account-lien-ne-correspond-demande = Questo link non corrisponde a una richiesta di accesso da questo browser.
web-account-connecte-bibliotheque-compte-arrive = Accesso effettuato a { $server } ({ $email }): la libreria del tuo account arriva tramite la sincronizzazione.
web-account-jeton-absent = token mancante
web-account-appareil-non-enregistre = dispositivo non registrato
web-account-deconnecte-notes-restent-cet = Disconnesso: le tue note restano su questo dispositivo.

# web : audio
web-audio-audio-non-disponible-version = L'audio non è disponibile in questa versione.
web-audio-enregistrement-impossible = Registrazione non riuscita
web-audio-micro-indisponible = Microfono non disponibile: { $e }
web-audio-audio = Audio
web-audio-enregistrement-cours-autre-note = Registrazione in corso in un'altra nota
web-audio-depart = Inizio tra { $countdown }
web-audio-reprendre-enregistrement = Riprendi la registrazione
web-audio-mettre-enregistrement-pause = Metti in pausa la registrazione
web-audio-arreter = Interrompi
web-audio-reculer-10-secondes = Indietro di 10 secondi
web-audio-pause = Pausa
web-audio-lire = Riproduci
web-audio-avancer-10-secondes = Avanti di 10 secondi
web-audio-position-lecture = Posizione di riproduzione
web-audio-vitesse-lecture = Velocità di riproduzione
web-audio-pendant-lecture-encre-ecrite = Durante la riproduzione, l'inchiostro scritto dopo viene attenuato o nascosto
web-audio-encre-venir-masquee = Inchiostro successivo nascosto
web-audio-encre-venir-attenuee = Inchiostro successivo attenuato
web-audio-enregistrements = Registrazioni
web-audio-nouvel-enregistrement = Nuova registrazione
web-audio-lire-2 = Riproduci { $name }
web-audio-nom-enregistrement = Nome della registrazione
web-audio-exporter-ogg = Esporta (Ogg)
web-audio-exporter-ogg-2 = Esporta { $name } in Ogg
web-audio-exporter-wav = Esporta (WAV)
web-audio-exporter-wav-2 = Esporta { $name } in WAV
web-audio-transcrire = Trascrivi
web-audio-transcrire-2 = Trascrivi { $name }
web-audio-supprimer = Elimina { $name }

# web : billing
web-billing-contactez-administrateur-organisation = Contatta l'amministratore della tua organizzazione.
web-billing-fonction-desactivee-organisation = Funzione disattivata dalla tua organizzazione.
web-billing-limite-notes-atteinte = Limite di note raggiunto
web-billing-offre-permet-notes-vous =
    Il tuo piano consente { $limit ->
        [one] { $limit } nota
       *[other] { $limit } note
    }: puoi crearne ancora { $allowed }.
web-billing-offre-permet-notes-passez =
    Il tuo piano consente { $limit ->
        [one] { $limit } nota
       *[other] { $limit } note
    }. Passa a un piano superiore per crearne altre.
web-billing-restauration-impossible = Ripristino non riuscito
web-billing-offre-permet-notes =
    Il tuo piano consente { $limit ->
        [one] { $limit } nota
       *[other] { $limit } note
    }.
web-billing-fonction-offre-superieure = Funzione di un piano superiore
web-billing-chat-avec-notes-fait = La chat con le tue note fa parte del piano superiore.
web-billing-syntheses-ia-font-partie = I riepiloghi IA fanno parte del piano superiore.
web-billing-quiz-fiches-ia-font = I quiz e le flashcard IA fanno parte del piano superiore.
web-billing-transcription-fait-partie-offre = La trascrizione fa parte del piano superiore.
web-billing-conversion-maths-fait-partie = La conversione matematica fa parte del piano superiore.
web-billing-fonction-fait-partie-offre = Questa funzione ({ $c }) fa parte del piano superiore.
web-billing-quota-atteint = Quota raggiunta
web-billing-vous-avez-utilise-tout = Hai usato tutta la quota del piano gratuito.
web-billing-quota-se-reinitialise = La tua quota si azzera il { $v0 }.
web-billing-quota-epuise-periode = La tua quota per questo periodo è esaurita.
web-billing-historique-limite = Cronologia limitata
web-billing-offre-garde-jours-historique =
    Il tuo piano conserva { $unlocked_days ->
        [one] { $unlocked_days } giorno di cronologia
       *[other] { $unlocked_days } giorni di cronologia
    }.
web-billing-limite-cartes = Limite di schede
web-billing-vous-pouvez-encore-importer =
    Puoi ancora importare { $remaining ->
        [one] { $remaining } scheda
       *[other] { $remaining } schede
    }.
web-billing-fermer = Chiudi
web-billing-organisation-gere-abonnement-contactez = Il tuo abbonamento è gestito dalla tua organizzazione: contatta l'amministratore.
web-billing-compris = Ho capito
web-billing-passer = Passa a { $plan }
web-billing-voir-offres = Vedi i piani
web-billing-renouvellement-automatique = Rinnovo automatico il { $v0 }
web-billing-expire = Scade il { $v0 }
web-billing-se-termine = Termina il { $v0 }
web-billing-essai-se-termine-j = Prova: termina il { $v0 } ({ $days_left } g)
web-billing-paiement-refuse-mettez-jour = Pagamento rifiutato: aggiorna il metodo di pagamento entro il { $v0 }
web-billing-ouverture-paiement = Apertura del pagamento…
web-billing-activation-abonnement = Attivazione dell'abbonamento…
web-billing-paiement-attente = Pagamento in sospeso
web-billing-achat-impossible = Acquisto non riuscito ({ $error })
web-billing-abonnement-actif-merci = Abbonamento { $plan } attivo. Grazie!
web-billing-abonnement = Abbonamento
web-billing-payant = A pagamento
web-billing-gerer-abonnement = Gestisci abbonamento
web-billing-utilisation-ia = Utilizzo IA · { $percent } %
web-billing-code-cadeau-ou-promotionnel = Codice regalo o promozionale
web-billing-utiliser = Riscatta
web-billing-actualiser = Aggiorna

# web : calendar
web-calendar-calendrier-synchronise = Calendario sincronizzato.
web-calendar-synchronisation-calendrier-impossible = Sincronizzazione del calendario non riuscita.
web-calendar-deconnexion-impossible-reessayez = Disconnessione non riuscita: riprova.
web-calendar-lien-calendrier-refuse = Link del calendario rifiutato ({ $v0 }).
web-calendar-calendrier-ajoute = Calendario { $v0 } aggiunto.
web-calendar-connexion-calendrier-impossible = Collegamento del calendario non riuscito.
web-calendar-pensez-aussi-retirer-acces = Ricorda di rimuovere anche l'accesso di Dowze Note dal tuo account Microsoft.
web-calendar-min-ouvrez-encre-prendre = Tra { $minutes_until_start } min · apri Dowze Note per prendere appunti
web-calendar-maintenant-ouvrez-encre-prendre = Adesso · apri Dowze Note per prendere appunti
web-calendar-commande-illisible = comando illeggibile: { $e }
web-calendar-toute-journee = Tutto il giorno
web-calendar-cours = In corso
web-calendar-bientot = A breve
web-calendar-termine = Terminato
web-calendar-ouvrir-note = Apri la nota
web-calendar-enregistrer = Registra
web-calendar-prendre-notes = Prendi appunti
web-calendar-rejoindre = Partecipa
web-calendar-rappel-active = Promemoria attivo
web-calendar-rappel-desactive = Promemoria disattivato
web-calendar-rappel-avant-evenement = Promemoria prima dell'evento
web-calendar-venir = In arrivo
web-calendar-calendrier = Calendario
web-calendar-connectez-calendrier-retrouver-cours = Collega il tuo calendario per vedere qui lezioni e riunioni, con una nota pronta per ognuna.
web-calendar-connecter-calendrier = Collega un calendario
web-calendar-je-ai-calendrier = Non ho un calendario
web-calendar-ajoutez-cours-main-ou = Aggiungi le lezioni a mano o importa un programma del corso dal calendario.
web-calendar-chargement-evenements = Caricamento degli eventi…
web-calendar-encre-acces-agenda-reconnectez = Dowze Note non può accedere al tuo calendario: ricollegalo e consenti la lettura.
web-calendar-connexion-calendrier-expire = Il collegamento al calendario è scaduto.
web-calendar-reconnecter = Ricollega
web-calendar-evenements-indisponibles = Eventi non disponibili.
web-calendar-reessayer = Riprova
web-calendar-rien-prevu-prochains-jours = Niente in programma nei prossimi giorni.
web-calendar-min = Tra { $minutes_until_start } min
web-calendar-maintenant = Adesso
web-calendar-rappel = Promemoria
web-calendar-ignorer-rappel = Ignora il promemoria
web-calendar-demandez-accord-participants-avant = Chiedi il consenso dei partecipanti prima di registrare.
web-calendar-ne-plus-prevenir = Non avvisarmi più
web-calendar-recevoir-aussi-notification-systeme = Ricevi anche una notifica di sistema
web-calendar-synchronisation = Sincronizzazione…
web-calendar-synchroniser = Sincronizza
web-calendar-journee = Giornata
web-calendar-jour-precedent = Giorno precedente
web-calendar-jour-suivant = Giorno successivo
web-calendar-plus-evenements-aujourd-hui = Nessun altro evento oggi.
web-calendar-aucun-evenement-jour = Nessun evento in quel giorno.
web-calendar-sources-evenements = Fonti ed eventi
web-calendar-sources = Fonti
web-calendar-connectez-vous-compte-encre = Accedi a un account Dowze Note (Impostazioni → Account) per collegare Google Calendar o Outlook.
web-calendar-deconnecter = Scollega
web-calendar-connexion = Collegamento…
web-calendar-acces-agenda-refuse = Accesso al calendario negato.
web-calendar-connexion-impossible = Collegamento non riuscito.
web-calendar-google-agenda = Google Calendar
web-calendar-outlook = Outlook
web-calendar-retirer = Rimuovi
web-calendar-lien-calendrier-ics = Link del calendario ICS
web-calendar-ajouter = Aggiungi
web-calendar-ajouter-evenement = Aggiungi un evento
web-calendar-nom-cours-reunion = Nome (lezione, riunione…)
web-calendar-nom-evenement = Nome dell'evento
web-calendar-date = Data
web-calendar-heure = Ora
web-calendar-chaque-semaine = {" "}Ogni settimana
web-calendar-syllabus = Programma del corso
web-calendar-analyse-syllabus = Analisi del programma del corso…
web-calendar-ajout-cours = Aggiunta del corso…
web-calendar-echec-analyse-syllabus = Analisi del programma del corso non riuscita
web-calendar-importez-syllabus-cours-pdf = Importa il programma di un corso (PDF): Dowze Note suggerisce le lezioni e gli esami da aggiungere.
web-calendar-importer-syllabus = Importa un programma del corso…
web-calendar-cours-2 = Corsi
web-calendar-exporter-seances-ics = Esporta le lezioni (ICS)
web-calendar-nom-cours = Nome del corso
web-calendar-ajouter-cours = Aggiungi il corso
web-calendar-annuler = Annulla

# web : canvas
web-canvas-surface-non-configurable = impossibile configurare la superficie

# web : capture
web-capture-webaudio-indisponible = WebAudio non disponibile

# web : core
web-core-identifiant-invalide = identificatore non valido
web-core-ouverture-impossible = Impossibile aprire
web-core-encre-ouverte-ecriture-autre = Dowze Note è aperto in modifica in un'altra scheda.
web-core-creation-impossible = Impossibile creare
web-core-note-placee-supprimees-recemment = Nota spostata in Eliminate di recente.
web-core-notes-placees-supprimees-recemment =
    { $n ->
        [one] { $n } nota spostata
       *[other] { $n } note spostate
    } in Eliminate di recente.
web-core-suppression-impossible = Impossibile eliminare

# web : io
web-io-import = Importazione di “{ $name }” ({ $v1 }/{ $n })…
web-io-import-2 = Importazione di “{ $name }”…
web-io-import-incomplet = Importazione incompleta
web-io-importe = Importato: { $v0 }
web-io-fichiers-importes =
    { $len ->
        [one] { $len } file importato
       *[other] { $len } file importati
    }.
web-io-documents-ne-peuvent-encore = i documenti non possono ancora essere inseriti in una lavagna; importalo in una nuova nota
web-io-pages-ajoutees =
    { $name } ({ $n ->
        [one] { $n } pagina aggiunta
       *[other] { $n } pagine aggiunte
    })
web-io-note-ios-illisible = Nota iOS illeggibile: { $e }
web-io-image-illisible-png-jpeg = immagine illeggibile (PNG, JPEG, GIF o WebP)
web-io-aucune-note-ouverte = nessuna nota aperta
web-io-format-non-pris-charge = formato non supportato (PDF, immagini, .ntb, .note)
web-io-files = File
web-io-note = Nota
web-io-format-non-pris-charge-2 = formato non supportato
web-io-export = Esportazione…
web-io-exporte = Esportato: { $v0 }
web-io-fichiers-exportes =
    { $n ->
        [one] { $n } file esportato
       *[other] { $n } file esportati
    }
web-io-export-impossible = Esportazione non riuscita
web-io-note-exportee = Nota esportata.
web-io-notes-exportees =
    { $len ->
        [one] { $len } nota esportata
       *[other] { $len } note esportate
    }.
web-io-export-incomplet = Esportazione incompleta
web-io-impression-impossible = Impossibile stampare
web-io-archive-bibliotheque = Archivio della libreria…
web-io-archive-exportee-ko = Archivio esportato ({ $v0 } KB)
web-io-archive-impossible = Archiviazione non riuscita
web-io-restauration = Ripristino…
web-io-bibliotheque-restauree-note-deja =
    Libreria ripristinata: { $restored ->
        [one] { $restored } nota
       *[other] { $restored } note
    }, { $skipped ->
        [one] { $skipped } già presente
       *[other] { $skipped } già presenti
    }

# web : learn
web-learn-note-ouverte = Nota aperta
web-learn-note-inconnue = Nota sconosciuta
web-learn-enregistrement-demarre = Registrazione avviata
web-learn-learn-ouvert = Learn aperto
web-learn-outil-indisponible-web = Lo strumento { $other } non è disponibile sul Web
web-learn-note-creee-elle-arrive = Nota “{ $title }” creata: arriva tramite la sincronizzazione.
web-learn-aucun-resultat-inserer = Nessun risultato da inserire.
web-learn-note-change-depuis-demande = La nota è cambiata dopo la richiesta: esegui di nuovo “Completa i miei appunti”.
web-learn-regenerer = Rigenera
web-learn-generer = Genera
web-learn-ajoute-note = Aggiunto alla nota.
web-learn-inserer-note = Inserisci nella nota
web-learn-bonnes-reponses-erreurs-passees =
    { $correct ->
        [one] { $correct } corretta
       *[other] { $correct } corrette
    }, { $incorrect ->
        [one] { $incorrect } sbagliata
       *[other] { $incorrect } sbagliate
    }, { $skipped ->
        [one] { $skipped } saltata
       *[other] { $skipped } saltate
    }.
web-learn-recommencer = Ricomincia
web-learn-question = Domanda { $v0 } di { $total }
web-learn-precedente = Precedente
web-learn-passer = Salta
web-learn-explication = Spiegazione…
web-learn-terminer = Termina
web-learn-suivante = Successiva
web-learn-quiz-choix-multiples-contenu = Un quiz a scelta multipla sul contenuto della nota.
web-learn-nouveau-quiz = Nuovo quiz
web-learn-creer-quiz = Crea un quiz
web-learn-commencer-questions =
    Inizia ({ $n ->
        [one] { $n } domanda
       *[other] { $n } domande
    })
web-learn-portee-discussion = Ambito della conversazione
web-learn-note = Questa nota
web-learn-toutes-notes = Tutte le note
web-learn-discussions-precedentes = Conversazioni precedenti
web-learn-discussions = Conversazioni…
web-learn-historique = Cronologia
web-learn-posez-question-notes-assistant = Fai una domanda sulle tue note: l'assistente cita le note che usa e chiede la tua approvazione prima di agire.
web-learn-recherche-notes = Ricerca nelle tue note
web-learn-autoriser = Consenti
web-learn-refuser = Rifiuta
web-learn-note-citee = Nota citata
web-learn-quota-messages-atteint = Quota di messaggi raggiunta
web-learn-question-2 = La tua domanda…
web-learn-message = Messaggio
web-learn-envoyer = Invia
web-learn-learn = Learn
web-learn-utilisation-ia = Utilizzo IA
web-learn-fermer-learn = Chiudi Learn
web-learn-chargement-learn = Caricamento di Learn…
web-learn-learn-chat-passent-serveur = Learn e la chat passano dal server Dowze Note: accedi (Impostazioni → Account).
web-learn-se-connecter = Accedi
web-learn-synthese = Riepilogo
web-learn-quiz = Quiz
web-learn-fiches = Flashcard
web-learn-chat = Chat
web-learn-points-cles = Punti chiave
web-learn-actions = Azioni da fare
web-learn-completer-mes-notes = Completa i miei appunti
web-learn-fiches-question-reponse-tirees = Flashcard domanda / risposta tratte dalla nota, aggiunte alle sue schede di studio.
web-learn-fiches-2 =
    { $card_count ->
        [one] { $card_count } flashcard
       *[other] { $card_count } flashcard
    } in “{ $deck_name }”
web-learn-cours-synchronisation = {" "}(sincronizzazione in corso)
web-learn-reviser = Ripassa
web-learn-creer-fiches = Crea flashcard

# web : pdfimport
web-pdfimport-pdf-illisible = PDF illeggibile: { $e }
web-pdfimport-pdf-illisible-aucune-page = PDF illeggibile: nessuna pagina
web-pdfimport-modele-inconnu = modello sconosciuto
web-pdfimport-modele-vide = modello vuoto
web-pdfimport-page-inconnue = pagina sconosciuta
web-pdfimport-pages-ajoutees =
    { $n ->
        [one] { $n } pagina aggiunta
       *[other] { $n } pagine aggiunte
    } ({ $file_name }).
web-pdfimport-insertion-impossible = Inserimento non riuscito: { $e }

# web : pdfworker
web-pdfworker-worker-pdf-indisponible = Worker PDF non disponibile
web-pdfworker-worker-pdf-interrompu = Worker PDF interrotto
web-pdfworker-apercu-vide = anteprima vuota
web-pdfworker-stockage-indisponible = archiviazione non disponibile
web-pdfworker-document-pdf-absent = documento PDF mancante
web-pdfworker-page-vide = pagina vuota

# web : persist
web-persist-echec-requete-indexeddb = Richiesta IndexedDB non riuscita
web-persist-transaction-indexeddb-echec = Transazione IndexedDB non riuscita
web-persist-transaction-indexeddb-annulee-quota = Transazione IndexedDB annullata (quota?)
web-persist-indexeddb-indisponible = IndexedDB non disponibile

# web : present
web-present-presentation-impossible = Impossibile presentare
web-present-navigateur-bloque-fenetre-presentation = Il browser ha bloccato la finestra di presentazione (pop-up).
web-present-presentation-deplacez-fenetre-autre = Presentazione: sposta la finestra sull'altro schermo (Esc per interrompere).
web-present-presentation-autre-ecran-echap = Presentazione sull'altro schermo (Esc per interrompere).
web-present-presentation-seul-ecran-detecte = Presentazione: rilevato un solo schermo; la finestra resta qui.
web-present-document = nessun documento
web-present-encre-presentation = Dowze Note — presentazione
web-present-body = nessun body

# web : recognize
web-recognize-worker-reconnaissance-indisponible = worker di riconoscimento non disponibile
web-recognize-worker-interrompu = worker interrotto
web-recognize-formule-non-lue = formula non letta
web-recognize-selection-ne-contient-ecriture = La selezione non contiene scrittura a mano
web-recognize-conversion-maths-serveur-connectez = Conversione matematica tramite il server: accedi (Impostazioni → Account) oppure attiva il modello locale (Impostazioni → Scrittura a mano e disegno).
web-recognize-conversion-impossible = conversione non riuscita
web-recognize-rien-ete-reconnu = Non è stato riconosciuto nulla
web-recognize-ecriture-convertie-texte = Scrittura a mano convertita in testo.
web-recognize-formule-convertie-latex-modifiable = Formula convertita (LaTeX modificabile).
web-recognize-graphique-cree = Grafico creato.
web-recognize-texte-reconnu-page-il =
    Testo riconosciuto in { $n ->
        [one] { $n } pagina
       *[other] { $n } pagine
    }: ora è ricercabile.
web-recognize-image-absente = immagine mancante
web-recognize-reconnaissance-ecriture = Riconoscimento della scrittura a mano
web-recognize-convertir-ecriture-texte-chercher = Converti la scrittura a mano in testo, cerca nella scrittura a mano e nei PDF scansionati. I modelli aperti PP-OCRv5 funzionano nel browser (≈ 21 MB, scaricati una sola volta).
web-recognize-langue-ecriture = Lingua della scrittura a mano
web-recognize-recherche-ecriture = Ricerca nella scrittura a mano
web-recognize-pages-reconnues-repos-fois = Pagine riconosciute quando il dispositivo è inattivo, una alla volta.
web-recognize-modeles-presents-cet-appareil = Modelli presenti su questo dispositivo.
web-recognize-modele-ecriture-present-detecteur = Modello di scrittura a mano presente; rilevatore (OCR) ancora da scaricare.
web-recognize-modeles-non-telecharges = Modelli non scaricati.
web-recognize-telechargement-mo-fichiers =
    Download… { $v0 } MB ({ $files ->
        [one] { $files } file
       *[other] { $files } file
    })
web-recognize-telechargement-impossible = Download non riuscito: { $e }
web-recognize-telecharger-21-mo = Scarica (≈ 21 MB)
web-recognize-conversion-maths-appareil = Conversione matematica sul dispositivo
web-recognize-modele-pix2text-120-mo = Modello Pix2Text (≈ 120 MB). Altrimenti la formula viene letta dal server Dowze Note (account necessario).
web-recognize-modele-maths-indisponible = Modello matematico non disponibile: { $e }
web-recognize-telechargement-modele-reconnaissance-mo = Download del modello di riconoscimento… { $v0 } MB
web-recognize-reconnaissance = Riconoscimento…
web-recognize-bornes-ecrivez-min-max = Limiti “{ $s }”: scrivi “min ; max”
web-recognize-ecrivez-moins-fonction-exemple = Scrivi almeno una funzione (ad esempio “x^2” o “y = sin x”).
web-recognize-deux-fonctions-plus = Al massimo due funzioni.
web-recognize-modifier-graphique = Modifica grafico
web-recognize-graphique = Grafico
web-recognize-fonction = Funzione
web-recognize-seconde-fonction-facultative = Seconda funzione (facoltativa)
web-recognize-g-x-sin-x = g(x) = sin x
web-recognize-quadrillage = {" "}Griglia
web-recognize-points-remarquables = {" "}Punti notevoli
web-recognize-graduations = {" "}Tacche π
web-recognize-placer = Inserisci

# web : services
web-services-services-indisponibles-module-non = Servizi non disponibili (modulo non caricato).
web-services-module-services-non-charge = modulo dei servizi non caricato

# web : text
web-text-occupe = occupato
web-text-lien-non-pris-charge = Link non supportato.

# web : transcribe
web-transcribe-aucune-parole-detectee = Nessun parlato rilevato
web-transcribe-audio-illisible-serveur = Audio illeggibile per il server
web-transcribe-quota-transcription-epuise = Quota di trascrizione esaurita
web-transcribe-serveur-pu-transcrire-cet = Il server non è riuscito a trascrivere questa registrazione
web-transcribe-serveur-occupe-reessayez-plus = Server occupato: riprova più tardi
web-transcribe-echec-transcription = Trascrizione non riuscita
web-transcribe-echec-transcription-2 = Trascrizione non riuscita ({ $c })
web-transcribe-serveur-injoignable = Server non raggiungibile
web-transcribe-note-absente-serveur-attendez = Nota non ancora sul server: attendi la fine della sincronizzazione
web-transcribe-erreur-serveur = Errore del server ({ $status })
web-transcribe-connectez-vous-compte-encre = Accedi a un account Dowze Note (Impostazioni → Account) per trascrivere con il server.
web-transcribe-audio-enregistrement-introuvable-cet = Audio della registrazione non trovato su questo dispositivo.
web-transcribe-compte-deconnecte = Account disconnesso
web-transcribe-reponse-serveur-illisible = Risposta del server illeggibile
web-transcribe-delai-depasse = Tempo scaduto
web-transcribe-transcription-terminee-aucune-parole = Trascrizione terminata: nessun parlato rilevato.
web-transcribe-transcription-terminee-segments =
    Trascrizione terminata ({ $n ->
        [one] { $n } segmento
       *[other] { $n } segmenti
    }).
web-transcribe-transcription-copiee = Trascrizione copiata.
web-transcribe-transcriptions = Trascrizioni
web-transcribe-transcription = Trascrizione
web-transcribe-langue-transcription = Lingua della trascrizione
web-transcribe-copier-toute-transcription = Copia tutta la trascrizione
web-transcribe-rechercher-transcription = Cerca nella trascrizione
web-transcribe-resultats = Risultati
web-transcribe-aucun-passage-trouve = Nessun passaggio trovato
web-transcribe-file-serveur = In coda sul server…
web-transcribe-transcription-cours = Trascrizione in corso…
web-transcribe-lire-partir = Riproduci da { $time_label }

# web : dialogs
web-dialogs-supprimer-definitivement-note = Eliminare definitivamente questa nota?
web-dialogs-supprimer-definitivement-notes =
    Eliminare definitivamente { $len ->
        [one] { $len } nota
       *[other] { $len } note
    }?
web-dialogs-action-definitive-note-fichiers = L'azione è irreversibile: la nota e i suoi file verranno cancellati da questo dispositivo.
web-dialogs-supprimer-definitivement = Elimina definitivamente
web-dialogs-supprimee-definitivement = Eliminata definitivamente.
web-dialogs-supprimer = Eliminare “{ $title }”?
web-dialogs-sous-dossiers-sont-supprimes =
    Le sottocartelle vengono eliminate e { $n ->
        [one] { $n } nota va
       *[other] { $n } note vanno
    } in Eliminate di recente (30 giorni).
web-dialogs-dossier-sous-dossiers-sont = La cartella e le sue sottocartelle vengono eliminate.
web-dialogs-supprimer-2 = Elimina
web-dialogs-vider-supprimees-recemment = Svuotare Eliminate di recente?
web-dialogs-toutes-notes-corbeille-seront = Tutte le note nel cestino verranno cancellate definitivamente da questo dispositivo.
web-dialogs-vider = Svuota
web-dialogs-corbeille-videe = Cestino svuotato.
web-dialogs-passer-disposition-paginee = Passare al layout a pagine?
web-dialogs-contenu-suit-marges-limites = Il contenuto segue i margini e i bordi della pagina. Ciò che è fuori viene nascosto, ma non si perde nulla.
web-dialogs-continuer-paginee = Continua a pagine
web-dialogs-disposition-paginee-appliquee = Layout a pagine applicato.
web-dialogs-passer-disposition-sans-pages = Passare al layout senza pagine?
web-dialogs-plus-limites-page-contenu = Niente più bordi di pagina: il contenuto può essere leggermente riorganizzato, senza perdite.
web-dialogs-continuer-sans-pages = Continua senza pagine
web-dialogs-disposition-sans-pages-appliquee = Layout senza pagine applicato.
web-dialogs-renommer-note = Rinomina nota
web-dialogs-titre = Titolo
web-dialogs-renommer = Rinomina
web-dialogs-modifier-dossier = Modifica cartella
web-dialogs-nom = Nome
web-dialogs-couleur = Colore
web-dialogs-aucune-couleur = Nessun colore
web-dialogs-emoji-facultatif = Emoji (facoltativa)
web-dialogs-modification-impossible = Modifica non riuscita
web-dialogs-deplacer-note = Sposta nota
web-dialogs-deplacer-notes =
    Sposta { $n ->
        [one] { $n } nota
       *[other] { $n } note
    }
web-dialogs-destination = Destinazione
web-dialogs-deplacee-non-classees = Spostata in Non archiviate.
web-dialogs-non-classees = Non archiviate
web-dialogs-deplacee = Spostata in “{ $t }”.
web-dialogs-ouvrez-note-personnaliser-boite = Apri una nota per personalizzare gli strumenti.
web-dialogs-personnaliser-boite-outils = Personalizza gli strumenti
web-dialogs-position = Posizione
web-dialogs-position-boite-outils = Posizione degli strumenti
web-dialogs-haut = In alto
web-dialogs-bas = In basso
web-dialogs-outils-affiches = Strumenti visibili
web-dialogs-monter = Sposta su { $label }
web-dialogs-descendre = Sposta giù { $label }
web-dialogs-dupliquer = Duplica { $label }
web-dialogs-masquer = Nascondi { $label }
web-dialogs-outils-masques = Strumenti nascosti
web-dialogs-afficher = Mostra { $label }

# web : editor
web-editor-sans-titre = Senza titolo
web-editor-element-deverrouille =
    { $value ->
        [one] { $value } elemento sbloccato
       *[other] { $value } elementi sbloccati
    }
web-editor-canevas-ecriture = area di scrittura
web-editor-pages-note-ecrivez-stylet = Pagine della nota. Scrivi con lo stilo, il mouse o il dito; rotellina per scorrere, ⌘ + rotellina per lo zoom.
web-editor-saisie-texte-zone-selectionnee = Inserimento di testo per la casella selezionata
web-editor-notes-ouvertes = Note aperte
web-editor-fermer-onglet = Chiudi la scheda { $title }
web-editor-ouvrir-note-k = Apri una nota (⌘K)
web-editor-ouvrir-note = Apri una nota
web-editor-panneau-droite-actif = Pannello destro attivo
web-editor-panneau-gauche-actif = Pannello sinistro attivo
web-editor-echanger-panneaux = Scambia i pannelli
web-editor-echanger-deux-notes-vue = Scambia le due note della vista divisa
web-editor-echanger = Scambia
web-editor-fermer-vue-partagee = Chiudi la vista divisa
web-editor-vue-simple = Vista singola
web-editor-barre-note = Barra della nota
web-editor-bibliotheque = Libreria
web-editor-retour-bibliotheque = Torna alla libreria
web-editor-masquer-bibliotheque = Nascondi la libreria
web-editor-afficher-bibliotheque = Mostra la libreria
web-editor-titre-note = Titolo della nota
web-editor-lecture-seule = Sola lettura
web-editor-paginee = A pagine
web-editor-sans-pages = Senza pagine
web-editor-tableau-blanc = Lavagna
web-editor-pages-p = Pagine (⌥⌘P)
web-editor-gestionnaire-pages = Gestione pagine
web-editor-inserer = Inserisci
web-editor-learn-chat = Learn e chat
web-editor-rechercher-note-f = Cerca nella nota (⌘F)
web-editor-rechercher-note = Cerca nella nota
web-editor-vue-partagee-ouvrir-autre = Vista divisa: apri un'altra nota a destra
web-editor-vue-partagee = Vista divisa
web-editor-mode-concentration = Modalità concentrazione
web-editor-arreter-presentation = Interrompi presentazione
web-editor-presenter-autre-ecran = Presenta su un altro schermo
web-editor-presentation = Presentazione
web-editor-options-note = Opzioni della nota
web-editor-plus-options = Altre opzioni
web-editor-affichage = Vista
web-editor-disposition = Layout
web-editor-tableau-blanc-infini = Lavagna infinita
web-editor-niveaux-zoom = Livelli di zoom
web-editor-reinitialiser-zoom = Reimposta lo zoom
web-editor-exporter-pdf = Esporta in PDF
web-editor-exporter-ntb = Esporta in .ntb
web-editor-exporter-texte-markdown = Esporta il testo (Markdown)
web-editor-exporter-texte-rtf = Esporta il testo (RTF)
web-editor-exporter-texte-txt = Esporta il testo (TXT)
web-editor-exporter-pages-png = Esporta le pagine in PNG
web-editor-exporter-pages-jpeg = Esporta le pagine in JPEG
web-editor-impression-impossible-tableau-blanc = Una lavagna non si può stampare: esportala in PDF.
web-editor-imprimer = Stampa
web-editor-papier-page = Carta della pagina…
web-editor-inserer-page-modele = Inserisci una pagina modello…
web-editor-cartes-etude = Schede di studio
web-editor-personnaliser-boite-outils = Personalizza gli strumenti…
web-editor-copie-ouverte = Copia aperta.
web-editor-dupliquer = Duplica
web-editor-reglages-encre = Impostazioni di Dowze Note
web-editor-canevas-ne-peut-afficher = Impossibile visualizzare l'area di disegno
web-editor-navigateur-ni-webgpu-ni = Questo browser non dispone né di WebGPU né di WebGL 2 utilizzabili (accelerazione hardware disattivata?).
web-editor-recharger-note = Ricarica la nota
web-editor-quitter-mode-concentration-echap = Esci dalla modalità concentrazione (Esc)
web-editor-quitter-concentration = Esci dalla concentrazione
web-editor-telechargement-cours = { $label }: download in corso
web-editor-passer-sans-pages = Passa a senza pagine
web-editor-navigation-pages = Navigazione tra le pagine
web-editor-page-courante = Pagina corrente, di { $pages }
web-editor-zoom = Zoom
web-editor-zoom-arriere = Riduci
web-editor-zoom-reinitialiser-100 = Zoom { $zoom } %: reimposta al 100 %
web-editor-zoom-avant = Ingrandisci
web-editor-selection-objets =
    Selezione: { $count ->
        [one] { $count } oggetto
       *[other] { $count } oggetti
    }
web-editor-couper = Taglia
web-editor-copier = Copia
web-editor-copie = Copiato.
web-editor-coller = Incolla
web-editor-grouper = Raggruppa
web-editor-degrouper = Separa
web-editor-premier-plan = Porta in primo piano
web-editor-avancer = Porta avanti
web-editor-avancer-plan = Porta avanti di un livello
web-editor-reculer = Porta indietro
web-editor-reculer-plan = Porta indietro di un livello
web-editor-arriere-plan = Porta in fondo
web-editor-verrouiller = Blocca
web-editor-verrouiller-clic-droit-page = Blocca (clic destro sulla pagina per sbloccare)
web-editor-verrouille-clic-droit-page = Bloccato — clic destro sulla pagina per sbloccare.
web-editor-epaisseur-pt = Spessore { $w } pt
web-editor-rogner = Ritaglia
web-editor-rogner-image = Ritaglia l'immagine
web-editor-pivoter = Ruota
web-editor-pivoter-quart-tour = Ruota di un quarto di giro
web-editor-miroir-horizontal = Rifletti orizzontalmente
web-editor-miroir-vertical = Rifletti verticalmente
web-editor-convertir-encre = Converti in inchiostro
web-editor-convertir-image-encre = Converti l'immagine in inchiostro
web-editor-enregistrer-comme-autocollant = Salva come adesivo
web-editor-convertir-ecriture = Converti la scrittura a mano
web-editor-convertir-texte = Converti in testo
web-editor-convertir-ecriture-texte = Converti la scrittura a mano in testo
web-editor-convertir-formule-latex = Converti in formula (LaTeX)
web-editor-convertir-ecriture-formule = Converti la scrittura a mano in una formula
web-editor-convertir-graphique = Converti in grafico
web-editor-convertir-fonction-ecrite-graphique = Converti la funzione scritta in un grafico
web-editor-couleur-selection = Colore della selezione
web-editor-rognage-image = Ritaglio dell'immagine
web-editor-tirez-poignees-rogner = Trascina le maniglie per ritagliare
web-editor-reinitialiser = Reimposta

# web : extras
web-extras-ouvrir-droite-vue-partagee = Apri a destra (vista divisa)
web-extras-titre-ou-contenu = Titolo o contenuto…
web-extras-rechercher-note = Cerca una nota
web-extras-ouvrir-ouvrir-droite-vue = ⏎ apri · ⌥⏎ apri a destra (vista divisa)
web-extras-notes = Note
web-extras-ouverte = Aperta
web-extras-ouvrir-droite = Apri a destra
web-extras-ouvrir-droite-2 = Apri { $title } a destra
web-extras-modeles-page-appliquent-notes = I modelli di pagina si applicano alle note a pagine.
web-extras-modele = Modello
web-extras-modele-applique = Modello “{ $name }” applicato
web-extras-modele-impossible = Modello non riuscito
web-extras-nouvelle-note-partir-modele = Nuova nota da modello
web-extras-inserer-page-modele = Inserisci una pagina modello
web-extras-orientation = Orientamento
web-extras-portrait = Verticale
web-extras-paysage = Orizzontale
web-extras-modele-2 = Modello { $name }
web-extras-pdf-ou-image = PDF o immagine…
web-extras-image-convertie-encre = Immagine convertita in inchiostro…
web-extras-tableau-3-3 = Tabella (3 × 3)
web-extras-graphique = Grafico…
web-extras-page-modele = Pagina modello…
web-extras-autocollants = Adesivi
web-extras-selectionnez-traits-lasso-puis = Seleziona i tratti con il lazo, poi “Salva come adesivo”.
web-extras-inserer-autocollant = Inserisci l'adesivo { $name }
web-extras-autocollant-introuvable = Adesivo non trovato.
web-extras-autocollant = Adesivo { $v0 }
web-extras-enregistre-inserer-autocollants = “{ $name }” salvato (Inserisci ▸ Adesivi)
web-extras-selectionnez-abord-traits-ou = Seleziona prima dei tratti o delle forme.
web-extras-image-encre = Immagine in inchiostro
web-extras-image-illisible-ou-sans = Immagine illeggibile o senza linee utilizzabili.
web-extras-aucun-trace-trouve-image = Nessuna linea trovata nell'immagine
web-extras-trait-cree-partir-image =
    { $n ->
        [one] { $n } tratto creato
       *[other] { $n } tratti creati
    } dall'immagine
web-extras-image-absente-stockage = Immagine mancante nell'archivio.

# web : find
web-find-aucun-resultat = Nessun risultato
web-find-resultat =
    { $n ->
        [one] { $n } risultato
       *[other] { $n } risultati
    }
web-find-precedent = Precedente (⇧⏎)
web-find-occurrence-precedente = Occorrenza precedente
web-find-suivant = Successivo (⏎)
web-find-occurrence-suivante = Occorrenza successiva
web-find-respecter-casse = Maiuscole/minuscole
web-find-aa = Aa
web-find-mot-entier = Parola intera
web-find-mot = Parola
web-find-masquer-remplacement = Nascondi sostituzione
web-find-remplacer = Sostituisci…
web-find-remplacer-2 = Sostituisci
web-find-fermer-recherche = Chiudi la ricerca
web-find-remplacer-3 = Sostituisci con
web-find-tout-remplacer = Sostituisci tutto
web-find-lien = Link
web-find-adresse = Indirizzo
web-find-texte = Testo
web-find-retirer-lien = Rimuovi link
web-find-appliquer = Applica
web-find-mise-forme-texte = Formattazione del testo
web-find-gras-b = Grassetto (⌘B)
web-find-gras = Grassetto
web-find-italique-i = Corsivo (⌘I)
web-find-italique = Corsivo
web-find-souligne-u = Sottolineato (⌘U)
web-find-souligne = Sottolineato
web-find-barre = Barrato
web-find-liste-puces = Elenco puntato
web-find-liste-numerotee = Elenco numerato
web-find-cases-cocher = Caselle di controllo
web-find-taille-pt = Dimensione { $s } pt
web-find-couleur-texte = Colore del testo
web-find-lien-k = Link (⌘K)
web-find-rechercher-f = Cerca (⌘F)
web-find-ligne-dessous = Riga sotto
web-find-colonne-droite = Colonna a destra
web-find-supprimer-ligne = Elimina riga
web-find-supprimer-colonne = Elimina colonna
web-find-tete = Intestazione
web-find-commandes = Comandi
web-find-emojis = Emoji

# web : library
web-library-encre = Dowze Note
web-library-theme-clair = Tema chiaro
web-library-theme-sombre = Tema scuro
web-library-passer-theme-clair = Passa al tema chiaro
web-library-passer-theme-sombre = Passa al tema scuro
web-library-reglages = Impostazioni (⌘,)
web-library-reglages-2 = Impostazioni
web-library-collections = Raccolte
web-library-dossiers = Cartelle
web-library-nouveau-dossier = Nuova cartella
web-library-rangez-notes-dossiers = Organizza le tue note in cartelle.
web-library-enregistre-cet-appareil = Salvato su questo dispositivo
web-library-hors-ligne-enregistre-cet = Offline — salvato su questo dispositivo
web-library-stockage-persistant = {" "}· archiviazione persistente
web-library-rechercher-titre = Cerca per titolo
web-library-rechercher-notes-dossiers = Cerca note e cartelle
web-library-effacer-recherche = Cancella la ricerca
web-library-recherches-recentes = Ricerche recenti
web-library-retirer = Rimuovi “{ $r }”
web-library-note-deplacee = Nota spostata.
web-library-deplacement-impossible = Impossibile spostare
web-library-separateur = Divisore { $title }
web-library-options-separateur = Opzioni del divisore { $title }
web-library-deplacement-refuse-profondeur-maximale = Spostamento rifiutato (profondità massima o cartella principale).
web-library-replier = Comprimi
web-library-deplier = Espandi
web-library-nom-dossier = Nome della cartella
web-library-options-dossier = Opzioni della cartella { $title }
web-library-date-creation = Data di creazione
web-library-date-modification = Data di modifica
web-library-actions-liste = Azioni sull'elenco
web-library-trier-actuellement = Ordina (attuale: { $sort_label })
web-library-afficher-liste = Mostra come elenco
web-library-afficher-grille = Mostra come griglia
web-library-selectionner-notes = Seleziona note
web-library-importer-pdf-images-ntb = Importa (PDF, immagini, .ntb, .note)
web-library-importer-fichiers = Importa file
web-library-nouvelle-note = Nuova nota
web-library-autres-creations = Altre opzioni di creazione
web-library-dossiers-trouves = Cartelle trovate
web-library-creer-note = Crea una nota
web-library-importer-pdf = Importa un PDF
web-library-supprimee-definitivement-j = { $folder } · eliminata definitivamente tra { $d } g
web-library-trouve = Trovato in: { $source }
web-library-note-recuperee-non-classees = Nota recuperata in Non archiviate o nella sua cartella.
web-library-recuperer = Recupera
web-library-options = Opzioni per “{ $title }”
web-library-notes-selectionnees = Note selezionate
web-library-1-note-selectionnee = 1 nota selezionata
web-library-notes-selectionnees-2 =
    { $count ->
        [one] { $count } nota selezionata
       *[other] { $count } note selezionate
    }
web-library-tout-selectionner-deselectionner = Seleziona / deseleziona tutto
web-library-favori = Preferita
web-library-deplacer = Sposta
web-library-exporter = Esporta
web-library-decroissant = decrescente
web-library-trier = Ordina per
web-library-nouveau-tableau-blanc = Nuova lavagna
web-library-nouvelle-note-avec-papier = Nuova nota con carta…
web-library-importer = Importa…
web-library-ouvrir = Apri
web-library-retirer-favoris = Rimuovi dai preferiti
web-library-ajouter-favoris = Aggiungi ai preferiti
web-library-deplacer-2 = Sposta…
web-library-creer = Crea
web-library-dossier = Cartella
web-library-sujet = Argomento
web-library-separateur-2 = Divisore
web-library-profondeur-maximale-atteinte-6 = Profondità massima raggiunta (6 livelli).
web-library-nouveau-sous-dossier = Nuova sottocartella
web-library-nouvelle-note-ici = Nuova nota qui
web-library-modifier-couleur-emoji = Modifica (colore, emoji)…
web-library-importer-ici = Importa qui…

# web : app
web-app-encre-ouverte-autre-onglet = Dowze Note è aperto in un'altra scheda: questa scheda è in sola lettura.
web-app-utiliser-ici = Usa qui
web-app-enregistrement-impossible = Impossibile salvare: { $e }
web-app-nouvelle-version-encre-prete = È pronta una nuova versione di Dowze Note.
web-app-mettre-jour = Aggiorna
web-app-bienvenue-encre = Benvenuto in Dowze Note
web-app-prenez-notes-manuscrites-annotez = Prendi appunti a mano, annota i tuoi PDF e ritrova tutto, anche offline.
web-app-ecriture-fluide-stylet-souris = Scrittura fluida con stilo, mouse o dito
web-app-import-pdf-images-notes = Importa PDF, immagini e note .ntb / .note
web-app-notes-restent-cet-appareil = Le tue note restano su questo dispositivo (nessun account necessario)
web-app-commencer = Inizia
web-app-comptes-synchronisation-arriveront-avec = Accedi a un account Dowze Note dalle Impostazioni per sincronizzare le tue note.
web-app-deposez-importer-pdf-images = Rilascia per importare (PDF, immagini, .ntb, .note)

# web : pages
web-pages-vierge = Bianco
web-pages-lignes = A righe
web-pages-carreaux = A quadretti
web-pages-points = Puntinato
web-pages-lettre-us = US Letter
web-pages-legal-us = US Legal
web-pages-page = Pagina { $v0 }
web-pages-page-pdf = , pagina PDF { $p }
web-pages-page-affichee = , pagina visualizzata
web-pages-pages = Pagine
web-pages-fermer-gestionnaire-pages = Chiudi la gestione pagine
web-pages-pages-note-alt-fleches = Pagine della nota (Alt + frecce per spostare)
web-pages-pdf-p = PDF p. { $p }
web-pages-retirer-signet-page = Rimuovi il segnalibro dalla pagina { $v0 }
web-pages-ajouter-signet-page = Aggiungi un segnalibro alla pagina { $v0 }
web-pages-faire-pivoter-page = Ruota la pagina { $v0 }
web-pages-inserer-page-apres-page = Inserisci una pagina dopo la pagina { $v0 }
web-pages-inserer-page-apres = Inserisci una pagina dopo
web-pages-dupliquer-page = Duplica la pagina { $v0 }
web-pages-supprimer-page = Elimina la pagina { $v0 }
web-pages-page-supprimee-z-annuler = Pagina eliminata (⌘Z per annullare).
web-pages-ajouter-page = Aggiungi una pagina
web-pages-modele = Modello…
web-pages-papier = Carta…
web-pages-papier-page = Carta della pagina
web-pages-papier-2 = Carta
web-pages-format = Formato
web-pages-appliquer-toutes-pages = Applica a tutte le pagine
web-pages-utiliser-nouvelles-notes = Usa per le nuove note
web-pages-creer-note = Crea nota

# web : settings
web-settings-cours-reunions-venir-note = Lezioni e riunioni in arrivo, una nota pronta per ognuna, promemoria, importazione del programma del corso.
web-settings-ouvrir-calendrier = Apri il calendario
web-settings-archive-bibliotheque = Archivio della libreria
web-settings-toutes-notes-ntb-dossiers = Tutte le note (.ntb), le cartelle e le registrazioni in un unico file zip; il ripristino conserva le note già presenti.
web-settings-exporter-bibliotheque = Esporta la libreria
web-settings-restaurer-archive = Ripristina un archivio…
web-settings-theme = Tema
web-settings-clair = Chiaro
web-settings-sombre = Scuro
web-settings-systeme = Sistema
web-settings-papier-nouvelles-notes = Carta per le nuove note
web-settings-format-pages = Formato delle pagine
web-settings-titre-date = Titolo con data
web-settings-note-13-nov-2026 = “Nota del 13 nov 2026” invece di “Nota senza titolo”.
web-settings-bibliotheque-cote-note = Libreria accanto alla nota
web-settings-grand-ecran = Sugli schermi grandi.
web-settings-formes-parfaites = Forme perfette
web-settings-tracer-puis-maintenir-forme = Disegna e tieni premuto: la forma viene ridisegnata.
web-settings-lignes-droites = Linee rette
web-settings-tracer-puis-maintenir-redresse = Disegna e tieni premuto per raddrizzare il tratto.
web-settings-prediction-trait = Previsione del tratto
web-settings-reduit-retard-percu-encre = Riduce il ritardo percepito dell'inchiostro rispetto alla punta.
web-settings-ecrire-avec-souris-ou = Scrivi con il mouse o il dito
web-settings-sinon-seul-stylet-ecrit = Altrimenti scrive solo lo stilo; mouse e dito scorrono.
web-settings-stabilisation-defaut = Stabilizzazione predefinita
web-settings-aucune = Nessuna
web-settings-faible = Bassa
web-settings-moyenne = Media
web-settings-forte = Alta
web-settings-affichage-notes = Visualizzazione delle note
web-settings-grille = Griglia
web-settings-liste = Elenco
web-settings-effacer = Cancella
web-settings-notes-supprimees-restent-30 = Le note eliminate restano 30 giorni in Eliminate di recente, poi vengono cancellate.
web-settings-1-note-trouve-actuellement = Al momento c'è 1 nota.
web-settings-notes-trouvent-actuellement =
    { $n ->
        [one] Al momento c'è { $n } nota.
       *[other] Al momento ci sono { $n } note.
    }
web-settings-ouvrir-supprimees-recemment = Apri Eliminate di recente
web-settings-sections-reglages = Sezioni delle impostazioni
web-settings-fermer-reglages = Chiudi le impostazioni
web-settings-stockage = Archiviazione
web-settings-utilise-mo-go-disponibles = In uso: { $v0 } MB di { $v1 } GB disponibili.
web-settings-stockage-persistant-accorde-navigateur = Archiviazione persistente concessa: il browser non la cancellerà per liberare spazio.
web-settings-stockage-persistant-non-accorde = Archiviazione persistente non concessa: installa Dowze Note (PWA) per richiederla di nuovo.
web-settings-hayro-web-worker = hayro, in un Web Worker
web-settings-encre-web = Dowze Note { $v0 } (Web)
web-settings-coquille-dioxus-web-canevas = Shell web Dioxus, area di disegno nb-render (wgpu), testo nb-text, PDF nb-pdf ({ $pdf }), archiviazione nb-store (IndexedDB).
web-settings-mesures-session = Misurazioni della sessione: { $lat }
web-settings-licences = Licenze
web-settings-icones-lucide-isc-polices = Icone Lucide (ISC). Font Inter, JetBrains Mono, Noto Sans Arabic e Hebrew (SIL OFL 1.1). Motori: wgpu, lyon, parley, hayro, krilla (MIT / Apache-2.0).
web-settings-synchronisation-ne-tourne-que = La sincronizzazione funziona solo nella scheda in cui Dowze Note è aperto in modifica.
web-settings-statut = Stato
web-settings-op-attente-envoi =
    { $pending_ops ->
        [one] { $pending_ops } operazione in attesa di invio
       *[other] { $pending_ops } operazioni in attesa di invio
    }
web-settings-presents = Presenti:{" "}
web-settings-serveur = Server
web-settings-jeton-acces = Token di accesso
web-settings-synchronisation-desactivee = Sincronizzazione disattivata
web-settings-synchronisation-configuree = Sincronizzazione configurata
web-settings-desactiver = Disattiva
web-settings-compte-encre = Account Dowze Note
web-settings-compte = Account
web-settings-apparence = Aspetto
web-settings-editeur-notes = Editor delle note
web-settings-ecriture-dessin = Scrittura a mano e disegno
web-settings-synchronisation = Sincronizzazione
web-settings-supprimees-recemment = Eliminate di recente
web-settings-propos = Informazioni
web-settings-serveur-notes-compte-apparaissent = Server { $srv } · le note dell'account compaiono nella libreria e si sincronizzano all'apertura.
web-settings-mode-local = Modalità locale
web-settings-encre-fonctionne-sans-compte = Dowze Note funziona senza account: le tue note sono salvate in questo browser (IndexedDB) e restano disponibili offline.
web-settings-lien-connexion-envoye-adresse = Ti inviamo un link di accesso via email; aprilo in questo browser. La sincronizzazione si attiverà da sola.
web-settings-envoi-lien-impossible = Impossibile inviare il link

# web : study
web-study-cartes-importees = Schede importate
web-study-revision = Ripasso
web-study-revision-2 = Ripasso · { $deck_name }
web-study-terminer-seance = Termina la sessione
web-study-revisee-restante =
    { $done ->
        [one] { $done } ripassata
       *[other] { $done } ripassate
    } · { $remaining ->
        [one] { $remaining } rimanente
       *[other] { $remaining } rimanenti
    }
web-study-seance-terminee-bravo = Sessione terminata. Ottimo lavoro!
web-study-afficher-reponse-espace = Mostra la risposta (Spazio)
web-study-difficulte = Difficoltà
web-study-revoir = Di nuovo
web-study-difficile = Difficile
web-study-correct = Bene
web-study-facile = Facile
web-study-fermer-cartes-etude = Chiudi le schede di studio
web-study-cartes-nouvelles-cours-revoir =
    { $cards ->
        [one] { $cards } scheda
       *[other] { $cards } schede
    } · { $new ->
        [one] { $new } nuova
       *[other] { $new } nuove
    } · { $learning } in apprendimento · { $review } da ripassare
web-study-aucun-paquet-note = Nessun mazzo in questa nota.
web-study-nouveau-paquet = Nuovo mazzo
web-study-nom-nouveau-paquet = Nome del nuovo mazzo
web-study-retour-paquets = Torna ai mazzi
web-study-reactiver = Riattiva
web-study-suspendre = Sospendi
web-study-reactiver-carte = Riattiva la scheda
web-study-suspendre-carte = Sospendi la scheda
web-study-supprimer-carte = Elimina la scheda
web-study-recto = Fronte
web-study-recto-nouvelle-carte = Fronte della nuova scheda
web-study-verso = Retro
web-study-verso-nouvelle-carte = Retro della nuova scheda
web-study-ajouter-carte = Aggiungi scheda
web-study-exporter-csv = Esporta come CSV
web-study-supprimer-paquet = Elimina mazzo

# web : toolbox
web-toolbox-boite-outils = Strumenti
web-toolbox-annuler-z = Annulla (⌘Z)
web-toolbox-retablir-z = Ripeti (⇧⌘Z)
web-toolbox-retablir = Ripeti
web-toolbox-couleur-prise = Colore prelevato: { $to_hex }
web-toolbox-pipette-touchez-couleur-page = Contagocce: tocca un colore sulla pagina.
web-toolbox-touchez-page-creer-zone = Tocca la pagina per creare una casella di testo. Tocca una casella esistente per modificarla.
web-toolbox-reglages = Impostazioni: { $label }
web-toolbox-couleurs = Colori
web-toolbox-couleurs-recentes = Colori recenti
web-toolbox-palette-compacte = Tavolozza compatta
web-toolbox-plus-couleurs = Altri colori
web-toolbox-palette-etendue = Tavolozza estesa
web-toolbox-palette = Tavolozza
web-toolbox-hex = Hex
web-toolbox-code-hexadecimal-invalide-6 = Codice esadecimale non valido (6 caratteri).
web-toolbox-pipette = Contagocce
web-toolbox-pipette-prendre-couleur = Contagocce: preleva un colore
web-toolbox-epaisseur = Spessore
web-toolbox-cran = Livello { $step_label }
web-toolbox-style = Stile
web-toolbox-style-trait = Stile del tratto
web-toolbox-pression = Pressione
web-toolbox-fixe = Fisso
web-toolbox-tirets = Trattini
web-toolbox-stabilisation = Stabilizzazione
web-toolbox-plateau-styles = Vassoio degli stili
web-toolbox-plateau = Vassoio
web-toolbox-style-deja-present-ou = Stile già presente o vassoio pieno (8).
web-toolbox-retirer-style = Rimuovi lo stile { $v0 }
web-toolbox-type-gomme = Tipo di gomma
web-toolbox-trait-entier = Tratto intero
web-toolbox-partielle = Parziale
web-toolbox-taille = Dimensione
web-toolbox-cran-12 = Livello { $v0 } di 12
web-toolbox-mode-selection = Modalità di selezione
web-toolbox-main-levee = A mano libera
web-toolbox-rectangle = Rettangolo
web-toolbox-entourez-objets-puis-glissez = Cerchia gli oggetti, poi trascina l'interno per spostarli.
web-toolbox-forme = Forma
web-toolbox-remplissage = Riempimento
web-toolbox-astuce-avec-stylo-tracez = Suggerimento: con la penna, disegna una forma e tieni premuto per renderla perfetta.
web-toolbox-image-ou-pdf = Immagine o PDF…
web-settings-langue = Lingua
web-settings-langue-navigateur = Lingua del browser

# web : live
web-live-transcription-direct = Trascrizione in diretta
web-live-en-direct = In diretta
web-live-connexion = Connessione alla trascrizione in diretta…
web-live-interrompue = Trascrizione in diretta interrotta ({ $reason })
web-live-enregistree =
    Trascrizione in diretta salvata ({ $n ->
        [one] { $n } segmento
       *[other] { $n } segmenti
    }).

## Shell desktop (apps/dowze-note-desktop), chiavi `desktop-<module>-…`; abbonamento (schermata 43).
desktop-billing-per-month = / mese
desktop-billing-per-year = / anno
desktop-billing-price-at-checkout = Prezzo indicato al pagamento
desktop-billing-link-unknown = Link di pagamento non riconosciuto.
desktop-billing-browser-opened = Pagamento aperto nel browser.
desktop-billing-error-other = Acquisto non riuscito ({ $code }).
desktop-billing-hidden = Questa funzione è disattivata dalla tua organizzazione.
desktop-billing-quota-title = Limite raggiunto
desktop-billing-upgrade-body = Scegli il piano adatto a te: paghi nel browser e il piano è attivo appena torni.
desktop-billing-free-desc = Funzioni di base con { $limit } note modificabili, senza sincronizzazione né backup automatico.
desktop-billing-free-desc-unlimited = Accesso limitato alle funzioni avanzate.
desktop-billing-opening-checkout = Apertura del pagamento…
desktop-billing-verifying = Verifica dell'acquisto…
desktop-billing-refreshing = Aggiornamento del piano…
desktop-billing-bullets-notes = Note illimitate | Sincronizzazione e backup | Ricerca nella scrittura a mano
desktop-billing-bullets-study = Tutto di Notes | Riepiloghi, quiz e schede IA | Trascrizione delle registrazioni
desktop-billing-bullets-study-max = Tutto di Studio | Nessun limite mensile di IA | Trascrizione in diretta | Chat con tutta la libreria
desktop-billing-welcome-notes = Le tue note ora sono illimitate, sincronizzate e salvate.
desktop-billing-welcome-study = Riepiloghi, quiz, schede e trascrizioni sono pronti: apri una nota per iniziare.
desktop-billing-welcome-study-max = Tutta l'IA di Dowze Note senza limite mensile, inclusa la trascrizione in diretta.
desktop-billing-welcome-generic = Il tuo nuovo piano è attivo su tutti i tuoi dispositivi.
desktop-billing-cap-generic = Questa funzione non è inclusa nel tuo piano attuale.
desktop-billing-cap-ai-chat = La chat con le tue note è inclusa nei piani Studio.
desktop-billing-cap-ai-summaries = I riepiloghi IA sono inclusi nei piani Studio.
desktop-billing-cap-ai-study = I quiz e le schede IA sono inclusi nei piani Studio.
desktop-billing-cap-ai-realtime-notes = "Completa i miei appunti" è incluso nei piani Studio.
desktop-billing-cap-live-transcription = La trascrizione in diretta è inclusa nel piano Studio Max.
desktop-billing-cap-youtube-import = Imparare dai video di YouTube è incluso nei piani Studio.
desktop-billing-cap-link-sharing = La condivisione tramite link richiede un piano a pagamento.
desktop-billing-cap-live-collaboration = La collaborazione in tempo reale richiede un piano a pagamento.

# web : a11y (accessibility, phase 7)
web-a11y-aller-contenu = Vai al contenuto
web-a11y-editeur-note = Editor delle note
web-a11y-plan-note = Struttura della nota
web-a11y-texte-note = Testo della nota
web-a11y-page = Pagina { $n }
web-a11y-page-courante = (pagina corrente)
web-a11y-page-pdf = (pagina PDF)
web-a11y-page-signet = (con segnalibro)
web-a11y-aller-page = Mostra questa pagina
web-a11y-traits =
    { $n ->
        [one] { $n } tratto scritto a mano.
       *[other] { $n } tratti scritti a mano.
    }
web-a11y-ecriture-reconnue = Scrittura riconosciuta:
web-a11y-ecriture-non-reconnue = Scrittura non ancora riconosciuta (Impostazioni → Scrittura a mano e disegno → Riconoscimento).
web-a11y-ajouter-bloc-texte = Aggiungi una casella di testo
web-a11y-bloc-texte-ajoute = Casella di testo aggiunta: digita il testo, Esc per terminare.
web-a11y-modifier = Modifica
web-a11y-modifier-bloc = Modifica — { $text }
web-a11y-objets-page = Oggetti nella pagina
web-a11y-objet-texte = Casella di testo: { $text }
web-a11y-objet-image = Immagine
web-a11y-objet-forme = Forma
web-a11y-objet-formule = Formula: { $latex }
web-a11y-objet-tableau = Tabella
web-a11y-objet-enregistrement = Registrazione audio
web-a11y-objet-selectionne = Oggetto selezionato nell'area di scrittura.
web-a11y-sans-titre = Senza titolo
web-a11y-resume-note = Nota “{ $title }”, { $pages ->
        [one] { $pages } pagina
       *[other] { $pages } pagine
    }, pagina { $page } visualizzata; { $strokes ->
        [one] { $strokes } tratto
       *[other] { $strokes } tratti
    }, { $objects ->
        [one] { $objects } oggetto
       *[other] { $objects } oggetti
    }. Premi Tab per raggiungere la struttura della nota, che legge il testo ed elenca gli oggetti.
web-a11y-synchronisation = Sincronizzazione: { $status }
web-a11y-synchronisation-erreur = Errore di sincronizzazione: { $error }
web-a11y-enregistrement-demarre = Registrazione avviata
web-a11y-enregistrement-pause = Registrazione in pausa
web-a11y-enregistrement-arrete = Registrazione interrotta
web-a11y-raccourcis-clavier = Scorciatoie da tastiera
web-a11y-raccourcis-general = Generale
web-a11y-raccourcis-editeur = Editor
web-a11y-raccourcis-audio = Audio
web-a11y-raccourcis-lettres-canevas = Le scorciatoie a una lettera (strumenti) funzionano solo quando l'area di scrittura ha lo stato attivo.
web-a11y-raccourci-nouvelle-note = Nuova nota
web-a11y-raccourci-ouvrir-note = Apri una nota
web-a11y-raccourci-rechercher = Cerca (libreria o nota)
web-a11y-raccourci-reglages = Impostazioni
web-a11y-raccourci-aide = Questo elenco di scorciatoie
web-a11y-raccourci-echap = Chiudi la finestra, il menu o la selezione
web-a11y-raccourci-tab = Passa al controllo successivo o precedente
web-a11y-raccourci-fleches-barres = Spostati in una barra degli strumenti o in un menu
web-a11y-raccourci-annuler = Annulla · ripeti
web-a11y-raccourci-tout-selectionner = Seleziona tutto nella pagina
web-a11y-raccourci-copier = Copia · taglia · incolla
web-a11y-raccourci-dupliquer = Duplica la selezione
web-a11y-raccourci-grouper = Raggruppa · separa
web-a11y-raccourci-outil-numero = Scegli uno strumento in base alla sua posizione
web-a11y-raccourci-zoom = Ingrandisci · riduci · 100 %
web-a11y-raccourci-imprimer = Stampa · presenta
web-a11y-raccourci-pages = Pagina precedente · successiva
web-a11y-raccourci-defiler = Scorri la nota (area di scrittura)
web-a11y-raccourci-supprimer = Elimina la selezione
web-a11y-raccourci-espace = Tieni premuto per spostare la vista
web-a11y-raccourci-lettres = Strumenti: penna, evidenziatore, gomma, testo…
web-a11y-raccourci-enregistrer = Avvia · interrompi la registrazione
web-a11y-raccourci-lecture = Riproduci · pausa
web-a11y-raccourci-sauter = Indietro · avanti di 10 s
web-a11y-touche-echap = Esc
web-a11y-touche-espace = Spazio
web-a11y-touche-suppr = Canc
web-a11y-touches-pages = Pag ↑ · Pag ↓

## Coquille de bureau : reconnaissance, étude, bibliothèque, audio
desktop-recognize-langue-globale = Lingua globale
desktop-recognize-ecriture-reconnaissance = Scrittura a mano e riconoscimento
desktop-recognize-reconnaissance-ecriture-n-pas-incluse = Il riconoscimento della scrittura a mano non è incluso in questa versione.
desktop-recognize-aucun-moteur-ecriture-telechargez-modele = Nessun motore per la scrittura a mano: scarica il modello PP-OCRv5 qui sotto.
desktop-recognize-langue-ecriture = LINGUA DELLA SCRITTURA A MANO
desktop-recognize-defaut = Predefinita
desktop-recognize-convertir-formules-latex = Converti le formule in LaTeX
desktop-recognize-indexer-ecriture-documents = Indicizza scrittura a mano e documenti
desktop-recognize-indexation-tourne-repos-rend-ecriture = L'indicizzazione avviene quando l'app è inattiva e rende ricercabili la scrittura a mano, i PDF scansionati e le immagini.
desktop-recognize-modeles = MODELLI
desktop-recognize-telecharges-demande-cache-encre-jamais = Scaricati su richiesta nella cache di Dowze Note; mai inclusi nell'app.
desktop-recognize-installe = Installato
desktop-recognize-modele-installe = Modello installato.
desktop-recognize-nouveau-graphe = Nuovo grafico
desktop-recognize-modifier-graphe = Modifica grafico
desktop-recognize-fonctions = FUNZIONI
desktop-recognize-bornes = INTERVALLI
desktop-recognize-axe-x-automatique = Asse x automatico
desktop-recognize-x = x da / a
desktop-recognize-axe-y-automatique = Asse y automatico
desktop-recognize-y = y da / a
desktop-recognize-affichage = VISUALIZZAZIONE
desktop-recognize-courbes-seules-sans-axes = Solo curve (senza assi)
desktop-recognize-axe-x = asse x
desktop-recognize-etiquette = etichetta
desktop-recognize-axe-y = asse y
desktop-recognize-apercu = ANTEPRIMA
desktop-recognize-apercu-graphe = Anteprima del grafico
desktop-recognize-points-remarquables = PUNTI NOTEVOLI
desktop-learn-passez-offre-superieure-continuer = Passa a un piano superiore per continuare.
desktop-learn-fonction-non-incluse-offre = Non incluso nel tuo piano.
desktop-learn-fermer-etude = Chiudi lo studio
desktop-learn-fonctions-etude-ia-passent-serveur = Le funzioni di studio IA passano dal server Dowze Note. Inserisci il suo indirizzo in Impostazioni › Sincronizzazione.
desktop-learn-ouvrir-reglages = Apri le impostazioni
desktop-learn-bonne-reponse = , risposta corretta
desktop-learn-reponse-incorrecte = , risposta errata
desktop-learn-explication-cours = Spiegazione in corso…
desktop-learn-explication = SPIEGAZIONE
desktop-learn-precedent = Precedente
desktop-learn-continuer = Continua
desktop-learn-parfait = Perfetto!
desktop-learn-bien-joue = Ben fatto!
desktop-learn-continuez-reviser = Continua a ripassare
desktop-learn-resume-note-ses-points-cles = Un riepilogo della nota, i punti chiave e le azioni da fare.
desktop-learn-points-cles = PUNTI CHIAVE
desktop-learn-faire = DA FARE
desktop-learn-questions-choix-multiple-vous-tester = Domande a scelta multipla per metterti alla prova (almeno 250 parole).
desktop-learn-fiches-recto-verso-generees-depuis = Flashcard fronte-retro generate dalla nota e aggiunte alle sue schede di studio.
desktop-learn-ouvrir-cartes-etude = Apri le schede di studio
desktop-learn-reunit-notes-transcription-enregistrement-notes = Unisce i tuoi appunti e la trascrizione della registrazione in appunti completi; il tuo testo resta in grassetto.
desktop-learn-completer = Completa
desktop-learn-discuter-avec-notes = Chatta con le tue note
desktop-learn-posez-question-note-toute-bibliotheque = Fai una domanda su questa nota o su tutta la libreria.
desktop-learn-cours = In corso…
desktop-learn-renvoyer = Invia di nuovo
desktop-learn-discussion = Chat
desktop-learn-conversations = Conversazioni
desktop-learn-fermer-discussion = Chiudi la chat
desktop-learn-discussion-passe-serveur-encre-indiquez = La chat passa dal server Dowze Note. Inserisci il suo indirizzo in Impostazioni › Sincronizzazione.
desktop-learn-aucune-conversation = Nessuna conversazione.
desktop-learn-supprimer-conversation = Elimina la conversazione
desktop-learn-posez-question-toute-bibliotheque = Fai una domanda su tutta la libreria.
desktop-learn-posez-question-note = Fai una domanda su questa nota.
desktop-learn-assistant-repond-partir-notes-demande = L'assistente risponde a partire dalle tue note e chiede il tuo permesso prima di agire.
desktop-learn-limite-usage-ia-atteinte = Limite di utilizzo dell'IA raggiunto
desktop-learn-quota-discussions-epuise-periode = Hai esaurito la quota di chat per questo periodo.
desktop-learn-envoi-cours = , caricamento in corso
desktop-learn-echec = , non riuscito
desktop-learn-envoi = Invio…
desktop-learn-joindre-image-4-plus = Allega un'immagine (massimo 4)
desktop-learn-limite-usage-atteinte = Limite di utilizzo raggiunto
desktop-learn-demandez-notes = Chiedi alle tue note…
desktop-learn-arreter-reponse = Interrompi la risposta
desktop-library-modifier-dossier = Modifica cartella…
desktop-library-inserer-dossier = Inserisci una cartella
desktop-library-inserer-sujet = Inserisci un argomento
desktop-library-barre-laterale-bibliotheque = Barra laterale della libreria
desktop-library-favorite = , preferita
desktop-library-deplacer-vers = Sposta in…
desktop-library-exporter = Esporta…
desktop-library-terminer-selection = Fine selezione
desktop-library-discuter-avec-toute-bibliotheque = Chatta con tutta la libreria
desktop-library-nouvelle-note-avec-enregistrement = Nuova nota con registrazione
desktop-library-nouveau = Nuovo
desktop-library-nouvelle-note-depuis-modele = Nuova nota da un modello…
desktop-library-importer-fichier = Importa un file
desktop-library-notes-sont-supprimees-definitivement-apres = Le note vengono eliminate definitivamente dopo 30 giorni.
desktop-library-vider-corbeille = Svuota il cestino
desktop-library-dossiers = CARTELLE
desktop-library-aucune-note-selectionnee = Nessuna nota selezionata
desktop-library-tout-deselectionner = Deseleziona tutto
desktop-library-ordre-croissant = Crescente
desktop-library-ordre-decroissant = Decrescente
desktop-audio-extra-niveau-micro = Livello del microfono
desktop-audio-extra-niveau-son-ordinateur = Livello dell'audio del computer
desktop-audio-extra-enregistrer = REGISTRA
desktop-audio-extra-micro = Microfono
desktop-audio-extra-son-ordinateur = Audio del computer
desktop-audio-extra-visioconference-video = Videochiamata, video
desktop-audio-extra-micro-ordinateur = Microfono + computer
desktop-audio-extra-reunion-voix-celle-autres = Riunione: la tua voce e quella degli altri
desktop-audio-extra-acces-son-ordinateur-refuse = L'accesso all'audio del computer è stato negato.
desktop-audio-extra-ouvrir-reglages-systeme = Apri Impostazioni di Sistema
desktop-audio-extra-sources = SORGENTI
desktop-audio-extra-ordinateur = Computer
desktop-audio-extra-gain-micro = Guadagno del microfono
desktop-audio-extra-gain-ordinateur = Guadagno del computer
desktop-audio-extra-gain-son-ordinateur = Guadagno dell'audio del computer
desktop-audio-extra-j-utilise-ecouteurs = Uso le cuffie
desktop-audio-extra-voix-n-jamais-attenuee = La tua voce non viene mai abbassata.
desktop-audio-extra-sans-ecouteurs-micro-attenue-quand = Senza cuffie, il microfono viene abbassato mentre il computer riproduce audio (evita l'eco).
desktop-audio-extra-pret = , pronto
desktop-audio-extra-equilibre = bilanciato
desktop-audio-extra-precis = preciso
desktop-audio-extra-pret-utilise = Pronto · in uso
desktop-audio-extra-modeles-transcription = Modelli di trascrizione
desktop-audio-extra-transcription-se-fait-cet-ordinateur = La trascrizione avviene su questo computer. I modelli vengono scaricati al primo utilizzo nella cache di Dowze Note (mai inviati altrove); più il modello è grande, più è preciso e lento.
desktop-audio-extra-transcrit = Trascritto
desktop-audio-extra-transcription-indisponible-version = La trascrizione non è disponibile in questa versione.
desktop-audio-extra-modeles = Modelli…
desktop-audio-extra-pas-moteur-cet-appareil-transcription = Nessun motore su questo dispositivo: la trascrizione passa dal server.
desktop-audio-extra-direct = IN DIRETTA
desktop-audio-extra-transcription-direct-interrompue = Trascrizione in diretta interrotta
desktop-audio-extra-aucun-passage-trouve = Nessun passaggio trovato.
desktop-audio-extra-aucun-enregistrement-transcrire-note = Nessuna registrazione da trascrivere in questa nota.
desktop-audio-extra-relancer = Riprova
desktop-settings-language = Lingua
desktop-settings-language-hint = La lingua dell'interfaccia si applica subito a tutte le finestre.

## Bureau : application, éditeur, calendrier, abonnement
desktop-app-outils-boite = Strumenti della barra
desktop-app-outils-masques = STRUMENTI NASCOSTI
desktop-app-titre-dossier = Titolo della cartella
desktop-app-emoji = Emoji
desktop-app-facultatif-remplace-couleur = (facoltativa, sostituisce il colore)
desktop-app-papier-format = Carta e formato
desktop-app-page-courante = Pagina corrente
desktop-app-passer-tableau-blanc = Passare alla lavagna?
desktop-app-contenu-suivra-marges-limites-pages = Il contenuto seguirà i margini e i bordi delle pagine. Ciò che resta fuori sarà nascosto, ma recuperabile.
desktop-app-limites-page-disparaissent-contenu-peut = I bordi delle pagine scompaiono. Il contenuto può essere leggermente riorganizzato; non si perde nulla.
desktop-app-note-devient-surface-infinie = La nota diventa una superficie infinita.
desktop-app-glissez-poignee-reordonner-dupliquez-stylo = Trascina la maniglia per riordinare. Duplica una penna per tenere due impostazioni; nascondi gli strumenti che usi raramente. ⌘1…⌘9 seguono questo ordine.
desktop-app-pdf = PDF
desktop-app-note-encre-notability-ntb = Nota Dowze Note / Notability (.ntb)
desktop-app-images-png = Immagini PNG
desktop-app-images-jpeg = Immagini JPEG
desktop-app-texte-note-zones-corps-tableaux = Testo della nota (riquadri, corpo, tabelle, formule)
desktop-app-markdown = Markdown
desktop-app-rtf = RTF
desktop-app-rechercher-note = Cerca una nota…
desktop-app-ouvrir-ici = Apri qui
desktop-app-ajouter-page-depuis-modele = Aggiungi una pagina da un modello
desktop-app-format-celui-reglages = Formato: quello delle Impostazioni
desktop-app-connexion-reussie = Connesso
desktop-app-demande-refusee = Richiesta rifiutata
desktop-app-application-non-verifiee-n-autorisez = App non verificata: autorizzala solo se ti fidi.
desktop-app-creer-notes-accorde = Creare note (concesso)
desktop-app-ne-pourra-rien-creer-modifier = Non potrà creare, modificare né eliminare nulla
desktop-app-autoriser-aussi-creation-notes = Consenti anche la creazione di note
desktop-app-annuler-revenir-arriere = Annulla e torna indietro
desktop-app-signalement-aide-ameliorer-reponses-ia = La tua segnalazione aiuta a migliorare le risposte dell'IA. Un estratto della risposta viene inviato per la revisione.
desktop-app-motif = MOTIVO
desktop-app-commentaire-facultatif = Commento (facoltativo)
desktop-app-importer-video-youtube = Importa un video di YouTube
desktop-app-encre-cree-note-avec-transcription = Dowze Note crea una nota con la trascrizione del video con indicazioni temporali (se sono disponibili i sottotitoli).
desktop-app-https-www-youtube-com-watch = https://www.youtube.com/watch?v=…
desktop-app-importer = Importa
desktop-app-audio-transcription = Audio e trascrizione
desktop-app-ia-apps-ia = IA e app IA
desktop-app-afficher-bibliotheque-cote-editeur = Mostra la libreria accanto all'editor
desktop-app-francais = Français
desktop-app-english = English
desktop-app-reconnaissance-formes-tracer-puis-maintenir = Riconoscimento delle forme (disegna, poi tieni premuto)
desktop-app-ecrire-avec-souris-trackpad-sinon = Scrivi con il mouse o il trackpad (altrimenti: scorri)
desktop-app-titre-defaut-date = Titolo predefinito con data
desktop-app-tri = Ordinamento
desktop-app-archive = Archivio
desktop-app-toute-bibliotheque-fichier-zip-notes = Tutta la libreria in un unico file .zip (note .ntb, cartelle, registrazioni, ripassi), ripristinabile qui o su un altro dispositivo. Una nota già esistente viene ripristinata come copia.
desktop-app-audio-indisponible-cet-ordinateur = L'audio non è disponibile su questo computer.
desktop-app-transcription = TRASCRIZIONE
desktop-app-sous-titres-direct-pendant-enregistrement = Sottotitoli in diretta durante la registrazione
desktop-app-modeles-telecharges-premier-usage-cache = Modelli (scaricati al primo utilizzo nella cache di Dowze Note)
desktop-app-desactivee-defaut-notes-restent-cet = Disattivata per impostazione predefinita: le tue note restano su questo dispositivo finché non imposti un server.
desktop-app-adresse-serveur = Indirizzo del server
desktop-app-wss-serveur-exemple-v1-sync = wss://server.example/v1/sync (vuoto = disattivata)
desktop-app-jeton = Token
desktop-app-presents-note = Su questa nota ora
desktop-app-demarrage = Avvio
desktop-app-ouvrir-encre-ouverture-session = Apri Dowze Note al login
desktop-app-icone-barre-menus-reunions-enregistrement = Icona nella barra dei menu (riunioni, registrazione)
desktop-app-sans-icone-encre-ne-s = Senza l'icona, Dowze Note non si apre al login e si chiude con l'ultima finestra.
desktop-app-garder-ordinateur-eveille-pendant-enregistrement = Mantieni attivo il computer durante la registrazione
desktop-app-mises-jour = Aggiornamenti
desktop-app-canal = Canale
desktop-app-stable = Stabile
desktop-app-beta = Beta
desktop-app-rechercher-mises-jour = Cerca aggiornamenti
desktop-app-redemarrer-mettre-jour = Riavvia per aggiornare
desktop-app-services-systeme-inactifs-session-captures = I servizi di sistema sono disattivati in questa sessione (acquisizioni o test).
desktop-app-ia = IA
desktop-app-fonctions-ia-passent-serveur-encre = Le funzioni IA passano dal server Dowze Note: imposta il suo indirizzo in Sincronizzazione.
desktop-app-apps-ia = App IA
desktop-app-apps-ia-peuvent-chercher-lire = Le app IA possono cercare e leggere le tue note, senza modificarle.
desktop-app-revoquer = Revoca
desktop-app-aucune-app-connectee = Nessuna app connessa.
desktop-app-autoriser-app-lien-encre-mcp = Autorizza un'app (link dowze-note://mcp-consent…)
desktop-app-encre-mcp-consent-request-id = dowze-note://mcp-consent?request_id=…
desktop-app-afficher-notes-supprimees = Mostra le note eliminate
desktop-app-prise-notes-manuscrites-icones-lucide = Appunti scritti a mano. Icone Lucide (licenza ISC).
desktop-app-fichier = File
desktop-app-imprimer = Stampa…
desktop-app-exporter-pages-images = Esporta le pagine come immagini…
desktop-app-importer-video-youtube-2 = Importa un video di YouTube…
desktop-app-convertir-document-office-serveur = Converti un documento Office (server)…
desktop-app-reglages = Impostazioni…
desktop-app-fermer-fenetre = Chiudi la finestra
desktop-app-edition = Modifica
desktop-app-taille-reelle = Dimensioni reali
desktop-app-etude-ia = Studio (IA)
desktop-app-basculer-clair-sombre = Passa tra chiaro e scuro
desktop-app-propos-encre = Informazioni su Dowze Note
desktop-app-retourner-note = Torna alla nota
desktop-app-enregistrement-cours = È in corso una registrazione
desktop-app-enregistrement-sera-arrete-sauvegarde-sa = La registrazione verrà interrotta e salvata nella sua nota prima della chiusura della finestra.
desktop-app-continuer-enregistrement = Continua a registrare
desktop-app-arreter-fermer = Interrompi e chiudi
desktop-editor-retirer-plateau = Rimuovi dal vassoio
desktop-editor-autres-outils = Altri strumenti
desktop-editor-roue-chromatique-teinte-saturation = Ruota dei colori: tonalità e saturazione
desktop-editor-luminosite = Luminosità
desktop-editor-roue = Ruota
desktop-editor-pipette-prendre-couleur-page = Contagocce: preleva un colore dalla pagina
desktop-editor-palette-14-teintes-5-nuances = Tavolozza: 14 tonalità × 5 sfumature
desktop-editor-code-hexadecimal = Codice esadecimale
desktop-editor-ajouter-plateau = Aggiungi al vassoio
desktop-editor-cotes-polygone = Lati del poligono
desktop-editor-moins-cotes = Meno lati
desktop-editor-plus-cotes = Più lati
desktop-editor-image-cours-telechargement = Download dell'immagine in corso
desktop-editor-chargement-page = Caricamento della pagina…
desktop-editor-telechargement-image = Download dell'immagine…
desktop-editor-g = G
desktop-editor-i = C
desktop-editor-s = S
desktop-editor-b = B̶
desktop-editor-ligne = +riga
desktop-editor-ajouter-ligne-dessous = Aggiungi una riga sotto
desktop-editor-col = +col.
desktop-editor-ajouter-colonne-droite = Aggiungi una colonna a destra
desktop-editor-ligne-2 = −riga
desktop-editor-col-2 = −col.
desktop-editor-ligne-tete = Riga di intestazione
desktop-editor-avec-signet = , con segnalibro
desktop-editor-monter-page = Sposta la pagina su
desktop-editor-descendre-page = Sposta la pagina giù
desktop-editor-dupliquer-page = Duplica la pagina
desktop-editor-pivoter-page = Ruota la pagina
desktop-editor-enregistrement-cours-ecriture = Salvataggio della registrazione in corso
desktop-editor-enregistrer-audio-r = Registra audio (⌘R)
desktop-editor-mettre-pause-espace = Pausa (Spazio)
desktop-editor-lire-audio-espace = Riproduci audio (Spazio)
desktop-editor-telechargement-enregistrement = Download della registrazione…
desktop-editor-mettre-pause = Pausa
desktop-editor-lire-audio = Riproduci audio
desktop-editor-vitesse = VELOCITÀ
desktop-editor-0-7 = 0,7×
desktop-editor-normale = Normale
desktop-editor-1-25 = 1,25×
desktop-editor-1-5 = 1,5×
desktop-editor-2 = 2×
desktop-editor-reglage-son = AUDIO
desktop-editor-amplification-voix = Amplificazione voce
desktop-editor-egaliseur-neutre = Equalizzatore neutro
desktop-editor-microphone = MICROFONO
desktop-editor-aucun-enregistrement-bouton-enregistrer-barre = Nessuna registrazione. Il pulsante Registra nella barra superiore cattura l'audio mentre scrivi; il tuo inchiostro sarà sincronizzato con esso.
desktop-editor-monter = Sposta su
desktop-editor-descendre = Sposta giù
desktop-editor-modifier-extrait = Modifica il clip
desktop-editor-rogner-faites-glisser-debut-fin = Ritaglia: trascina l'inizio e la fine.
desktop-editor-debut = Inizio
desktop-editor-debut-extrait = Inizio del clip
desktop-editor-fin = Fine
desktop-editor-fin-extrait = Fine del clip
desktop-editor-scinder-ici = Dividi qui
desktop-editor-exporter-ogg = Esporta OGG
desktop-editor-wav = WAV
desktop-editor-m4a = M4A
desktop-editor-fusionner-enregistrements = Unisci le registrazioni
desktop-editor-enregistrement-commence = La registrazione inizia tra
desktop-editor-demarrer-maintenant = Inizia ora
desktop-editor-terminee = completata
desktop-editor-seance-terminee-cartes-reviendront-leur = Sessione completata. Le schede torneranno alla loro scadenza.
desktop-editor-arreter-seance = Termina la sessione
desktop-editor-paquets = MAZZI
desktop-editor-aucun-paquet-creez-importez-fichier = Nessun mazzo. Creane uno o importa un file TXT, CSV o Anki (.apkg).
desktop-editor-exporter-csv = Esporta CSV…
desktop-editor-reviser-paquet = Ripassa questo mazzo
desktop-editor-cartes = SCHEDE
desktop-editor-recto-terme-question = Fronte (termine, domanda)
desktop-editor-verso-definition-reponse = Retro (definizione, risposta)
desktop-editor-barre-superieure-note = Barra superiore della nota
desktop-editor-local = Locale
desktop-editor-changer-note-k = Cambia nota (⌘K)
desktop-editor-vue-partagee-deux-notes = Vista divisa (due note)
desktop-editor-intervertir-notes = Scambia le note
desktop-editor-mode-concentration = Modalità concentrazione (⌘.)
desktop-editor-statistiques-rendu = Statistiche di rendering
desktop-editor-partager-bientot-disponible = Condividi (presto disponibile)
desktop-editor-lecture-seule-acces-ecriture-note = Sola lettura: l'accesso in scrittura a questa nota è stato rimosso. Puoi leggerla, sfogliarla e copiarla.
desktop-editor-separateur-vue-partagee = Divisore della vista divisa
desktop-editor-navigateur-pages = Navigatore delle pagine
desktop-editor-page = Pagina
desktop-editor-menu-selection = Menu della selezione
desktop-editor-convertir-latex = Converti in LaTeX
desktop-editor-convertir-graphe = Converti in grafico
desktop-editor-recolorer = Ricolora
desktop-editor-https = https://…
desktop-editor-adresse-lien = Indirizzo del link
desktop-editor-texte-affiche = Testo visualizzato
desktop-editor-texte-lien = Testo del link
desktop-editor-tout = Tutto
desktop-editor-nouvelle-formule = Nuova formula
desktop-editor-latex-apercu-direct-page = LaTeX (anteprima dal vivo sulla pagina)
desktop-editor-source-latex-formule = Sorgente LaTeX della formula
desktop-editor-moins-lignes = Meno righe
desktop-editor-plus-lignes = Più righe
desktop-editor-colonnes = Colonne
desktop-editor-moins-colonnes = Meno colonne
desktop-editor-plus-colonnes = Più colonne
desktop-editor-inserer-tableau = Inserisci tabella
desktop-editor-quitter-concentration-echap = Esci dalla modalità concentrazione (Esc)
desktop-editor-pipette-cliquez-couleur-prendre-echap = Contagocce: fai clic sul colore da prelevare (Esc per annullare)
desktop-editor-document-pdf = Documento PDF…
desktop-editor-image = Immagine…
desktop-editor-graphe = Grafico…
desktop-editor-tableau = Tabella…
desktop-editor-formule = Formula…
desktop-editor-image-encre = Da immagine a inchiostro…
desktop-editor-page-depuis-modele = Pagina da un modello…
desktop-editor-autocollant = Adesivo…
desktop-editor-reinitialiser-0 = Reimposta (⌘0)
desktop-editor-langue-ecriture = Lingua della scrittura a mano…
desktop-editor-disposition = LAYOUT
desktop-editor-completer-mes-notes-ia = Completa i miei appunti (IA)
desktop-editor-imprimer-p = Stampa… (⌘P)
desktop-editor-recopie-note-gauche = Duplicazione: nota di sinistra
desktop-editor-recopie-note-droite = Duplicazione: nota di destra
desktop-editor-reglages-application = Impostazioni dell'app
desktop-calendar-ne-plus-me-prevenir-cet = Non avvisarmi più per questo evento
desktop-calendar-me-prevenir-avant-cet-evenement = Avvisami prima di questo evento
desktop-calendar-options-calendrier = Opzioni del calendario
desktop-calendar-plus-rien-prevu-aujourd-hui = Nient'altro in programma oggi.
desktop-calendar-importer-syllabus = Importa un programma del corso
desktop-calendar-mettre-jour-evenements = Aggiorna gli eventi…
desktop-calendar-cours-examens = Corsi ed esami…
desktop-calendar-ajouter-evenement = Aggiungi un evento…
desktop-calendar-connecter-calendrier = Collega un calendario…
desktop-calendar-note-cours-reunion-rappel-moment = Una nota per ogni lezione o riunione, e un promemoria quando è il momento di registrare.
desktop-calendar-microsoft-outlook = Microsoft Outlook
desktop-calendar-google-microsoft-passent-serveur-encre = Google e Microsoft passano dal tuo server Dowze Note: impostalo in Impostazioni ▸ Sincronizzazione.
desktop-calendar-lien-ics = LINK ICS
desktop-calendar-https-calendrier-ics = https://…/calendar.ics
desktop-calendar-cours-chimie-reunion-equipe = Lezione di chimica, riunione di team…
desktop-calendar-se-repete-chaque-semaine = Si ripete ogni settimana
desktop-calendar-date-aaaa-mm-jj = Data (AAAA-MM-GG)
desktop-calendar-jours = Giorni
desktop-calendar-heure-hh-mm = Ora (HH:MM)
desktop-calendar-duree-minutes = Durata (minuti)
desktop-calendar-mettre-jour-evenements-2 = Aggiorna gli eventi
desktop-calendar-choisissez-evenements-qui-apparaissent-venir = Scegli quali eventi compaiono in "Prossimi" e quali ti inviano un promemoria.
desktop-calendar-aucun-evenement-instant = Ancora nessun evento.
desktop-calendar-prevenir = Avvisa
desktop-calendar-supprimer-evenement = Elimina l'evento
desktop-calendar-enregistrer-modifications = Salva le modifiche
desktop-calendar-cours-examens-2 = Corsi ed esami
desktop-calendar-aucun-cours-ajoutez-importez-syllabus = Nessun corso. Aggiungine uno o importa un programma del corso.
desktop-calendar-ouvrir-dossier = Apri la cartella
desktop-calendar-creer-dossier = Crea la cartella
desktop-calendar-supprimer-cours = Elimina il corso
desktop-calendar-ajouter-examen = Aggiungi un esame
desktop-calendar-ajouter-seances = Aggiungi lezioni
desktop-calendar-modifier-date = Modifica la data
desktop-calendar-ajouter-date = Aggiungi una data
desktop-calendar-partiel-rendu-devoir = Esame intermedio, consegna compito…
desktop-calendar-heure-facultative = Ora (facoltativa)
desktop-calendar-hh-mm = HH:MM
desktop-calendar-modifier-seances = Modifica le lezioni
desktop-calendar-cours-magistral-td = Lezione frontale, esercitazione…
desktop-calendar-debut-hh-mm = Inizio (HH:MM)
desktop-calendar-fin-hh-mm = Fine (HH:MM)
desktop-calendar-lieu-facultatif = Luogo (facoltativo)
desktop-calendar-verifier-cours = Controlla il corso
desktop-calendar-import-syllabus = Importazione del programma del corso
desktop-calendar-seances = LEZIONI
desktop-calendar-ajouter-seance = Aggiungi una lezione
desktop-calendar-dates = DATE
desktop-calendar-cours-n-pas-pu-etre = Impossibile aggiungere il corso. Riprova.
desktop-calendar-ajout = Aggiunta…
desktop-calendar-encre-rappel = Dowze Note — promemoria
desktop-calendar-enregistrez-sa-note = Registralo nella sua nota.
desktop-billing-conseillee = Consigliato
desktop-billing-offre = Il tuo piano
desktop-billing-offre-geree-organisation-contactez-son = Il tuo piano è gestito dalla tua organizzazione: contatta l'amministratore per cambiarlo.
desktop-billing-paiement-s-ouvre-navigateur-paiement = Il pagamento si apre nel browser (pagamento sicuro). Poi torni automaticamente a Dowze Note.
desktop-billing-connectez-compte-encre-reglages-synchronisation = Collega il tuo account Dowze Note (Impostazioni ▸ Sincronizzazione) per cambiare piano.
desktop-billing-toujours-cours-paiement-bien-recu = Ancora in corso: il pagamento è stato ricevuto, l'attivazione può richiedere un minuto.
desktop-billing-instant-nous-confirmons-paiement = Un momento, stiamo confermando il pagamento.
desktop-billing-abonnement-lie-compte-encre-sans = L'abbonamento è legato al tuo account Dowze Note. Senza account (nessun server in Impostazioni ▸ Sincronizzazione), Dowze Note funziona su questo dispositivo senza limite di note; le funzioni IA e la sincronizzazione richiedono un account.
desktop-billing-offre-actuelle = PIANO ATTUALE
desktop-billing-abonne = Abbonato
desktop-billing-allez-plus-loin-avec-notes = Fai di più con le tue note
desktop-billing-notes-illimitees-synchronisation-resumes-quiz = Note illimitate, sincronizzazione, riepiloghi, quiz e trascrizione, a seconda del piano.
desktop-billing-code-essai = CODICE O PROVA
desktop-billing-actualiser-mes-droits = Aggiorna il mio piano
desktop-billing-questions-frequentes = DOMANDE FREQUENTI
desktop-billing-abonnement-suit-compte-encre-connectez = • L'abbonamento segue il tuo account Dowze Note: accedi con lo stesso account sugli altri dispositivi.
desktop-billing-vous-avez-paye-mais-offre = • Hai pagato ma il piano non è cambiato? Usa "Aggiorna il mio piano"; altrimenti contatta l'assistenza.

## Bureau : textes avec valeurs (Tr.t1 / t2 / t3)
desktop-app-deplacer = Sposta { $a }
desktop-app-dupliquer = Duplica { $a }
desktop-app-masquer = Nascondi { $a }
desktop-app-ajouter = Aggiungi { $a }
desktop-app-papier = Carta { $a }
desktop-app-exporter = Esporta “{ $a }”
desktop-app-ouverte = { " " }· aperta
desktop-app-modele = Modello { $a }, { $b }
desktop-app-connecter-encre = Collega { $a } a Dowze Note
desktop-app-pourra = { $a } POTRÀ:
desktop-app-autoriser = Autorizza { $a }
desktop-app-retournez-continuer = Torna su { $a } per continuare.
desktop-app-modification = Modifica
desktop-app-creation = Creazione
desktop-app-modification-s-attente-envoi = { $a } modifica/e in attesa di invio
desktop-app-serveur = Server: { $a }
desktop-app-usage-mois-ci = Utilizzo di questo mese: { $a }
desktop-app-note-s-recuperables-pendant-30 = { $a } nota/e. Recuperabili per 30 giorni, poi eliminate definitivamente. Una nota recuperata torna nella sua cartella o in “Non archiviate”.
desktop-app-enregistrement-cours-2 = Registrazione in corso in { $a }
desktop-app-enregistrement-cours-3 = Registrazione in corso in “{ $a }” · { $b }
desktop-audio-extra-source-enregistrement = Sorgente di registrazione: { $a }
desktop-audio-extra-autorise = Consentito
desktop-audio-extra-refuse-autorisez-encre-reglages-systeme = Negato: consenti Dowze Note in Impostazioni di Sistema
desktop-audio-extra-pas-encore-demande-systeme-demandera = Non ancora richiesto: il sistema lo chiederà alla prima registrazione
desktop-audio-extra-verifie-enregistrement-systeme-ne-permet = Verificato durante la registrazione (il sistema non consente alle app di leggerlo)
desktop-audio-extra-indisponible-cet-ordinateur = Non disponibile su questo computer
desktop-audio-extra-db = { $a } dB
desktop-audio-extra-telechargement = , download { $a }%
desktop-audio-extra-telechargement-2 = Download… { $a }%
desktop-audio-extra-telechargement-interrompu-reprise-possible = Download sospeso al { $a }% (riprendibile)
desktop-audio-extra-supprimer-modele = Elimina il modello { $a }
desktop-audio-extra-langue-transcription = Lingua di trascrizione: { $a }
desktop-audio-extra-telechargement-modele = Download del modello… { $a }%
desktop-audio-extra-transcription = Trascrizione… { $a }%
desktop-audio-extra-modele = Modello: { $a }
desktop-audio-extra-lire-passage = Riproduci da { $a }: { $b }
desktop-audio-extra-sous-titres-direct = Sottotitoli in diretta: { $a }
desktop-billing-mensuel = Mensile
desktop-billing-annuel = Annuale
desktop-billing-choisir = Scegli { $a }
desktop-calendar-connecte = Collegato a { $a }
desktop-calendar-ajoute-vous = { " " }· aggiunto da te
desktop-calendar-supprimer = Elimina “{ $a }”
desktop-calendar-examen = Esame
desktop-calendar-termine = { " " }· terminato
desktop-calendar-modifier = Modifica “{ $a }”
desktop-calendar-retirer = Rimuovi “{ $a }”
desktop-editor-style-favori = Stile preferito { $a }
desktop-editor-couleur-recente = Colore recente { $a }
desktop-editor-teinte-nuance = Tonalità { $a }, sfumatura { $b }
desktop-editor-page-note = Pagina della nota { $a }
desktop-editor-taille = Dimensione { $a }
desktop-editor-page-2 = Pagina { $a }
desktop-editor-arreter-enregistrement = Interrompi la registrazione, { $a }
desktop-editor-vitesse-2 = Velocità { $a }
desktop-editor-pause = In pausa ·{ " " }
desktop-editor-enregistrement = Registrazione ·{ " " }
desktop-editor-graves = Bassi
desktop-editor-bas-mediums = Medio-bassi
desktop-editor-mediums = Medi
desktop-editor-aigus = Acuti
desktop-editor-brillance = Presenza
desktop-editor-microphone-2 = Microfono { $a }
desktop-editor-enregistrement-commence-2 = La registrazione inizia tra { $a }
desktop-editor-restante-s = { $a } rimanenti
desktop-editor-vue-s = { $a } viste
desktop-editor-cartes-2 = { $a }, { $b } schede
desktop-editor-carte-s = { $a } scheda/e
desktop-editor-nouvelle-s = { $a } nuove
desktop-editor-cours-apprentissage = { $a } in apprendimento
desktop-editor-revoir = { $a } da ripassare
desktop-editor-supprimer-carte = Elimina la scheda { $a }
desktop-editor-modification-s-attente = , { $a } modifica/e in sospeso
desktop-editor-synthese-quiz-fiches = Riepilogo, quiz, flashcard
desktop-editor-etude-ia-serveur-non-configure = Studio IA: server non configurato
desktop-editor-discussion-serveur-non-configure = Chat: server non configurato
desktop-editor-fermer-onglet = Chiudi la scheda { $a }
desktop-editor-zoom = Zoom { $a }
desktop-editor-convertir-texte-indisponible-version = Converti in testo: non disponibile in questa versione
desktop-editor-convertir-latex-indisponible-version = Converti in LaTeX: non disponibile in questa versione
desktop-editor-convertir-graphe-indisponible-version = Converti in grafico: non disponibile in questa versione
desktop-editor-aucun-autocollant-selectionnez-traits-lasso = Nessun adesivo. Seleziona dei tratti con il lazo, poi scegli “Salva come adesivo”.
desktop-editor-autocollant-2 = Adesivo { $a }
desktop-learn-usage-ia = Utilizzo IA: { $a }
desktop-learn-question = Domanda { $a } di { $b }
desktop-learn-score = Punteggio: { $a }%
desktop-learn-juste-s-fausse-s-passee = { $a } giuste · { $b } sbagliate · { $c } saltate
desktop-learn-courte = Breve
desktop-learn-longue = Lungo
desktop-learn-synthese = Riepilogo { $a }
desktop-learn-questions-pretes = { $a } domande pronte
desktop-learn-paquet-fiches-ajoute-note-il = Mazzo “{ $a }” ({ $b } schede) aggiunto alla nota: arriverà con la sincronizzazione.
desktop-learn-fiches-generees-note-lecture-seule = { $a } schede generate (nota in sola lettura: non aggiunte).
desktop-learn-inserer-quand-meme = Inserisci comunque
desktop-learn-vous = Tu: { $a }
desktop-learn-image-s-jointe-s = { $a } immagine/i allegata/e
desktop-learn-interrompu = { " " }(interrotta)
desktop-learn-assistant = Assistente: { $a }
desktop-learn-sources-note-s-citee-s = Fonti: { $a } nota/e citata/e
desktop-learn-toute-bibliotheque = Tutta la libreria
desktop-learn-retirer = Rimuovi { $a }
desktop-library-separateur = Divisore { $a }
desktop-library-dossier-notes = Cartella { $a }, { $b } note
desktop-library-note = Nota { $a }, { $b }
desktop-library-supprimee-j-restants = Eliminata · { $a } giorni rimanenti
desktop-library-pages = { $a } pagine
desktop-library-page = { $a } pagina
desktop-library-menu-note = Menu della nota { $a }
desktop-library-notes-selectionnees = { $a } note selezionate
desktop-library-trier = Ordina per { $a }
desktop-recognize-langue-globale-2 = Lingua globale ({ $a })
desktop-recognize-non-reconnue-moteur = { " " }(non supportata da questo motore)
desktop-recognize-langue-ecriture-note = Lingua della scrittura a mano della nota: { $a }
desktop-recognize-langue-ecriture-2 = Lingua della scrittura a mano: { $a }
desktop-recognize-moteur-ecriture = Motore per la scrittura a mano: { $a }
desktop-recognize-mo = { $a } · { $b } MB
desktop-recognize-echec = Non riuscito: { $a }
desktop-recognize-telecharger = Scarica { $a }
desktop-recognize-taille-mo-enregistre-cache-encre = Dimensione: { $a } MB · salvato nella cache di Dowze Note (riutilizzato in seguito, eliminabile nelle Impostazioni).
desktop-recognize-telechargement-mo = Download… { $a }% ({ $b } / { $c } MB)
desktop-recognize-apercu-indisponible = Anteprima non disponibile: { $a }
desktop-audio-extra-transcrit-2 = Trascritto · { $a }

## Bureau : messages produits par Rust (toasts, erreurs, dialogues)
desktop-audio-enregistrement-exporte = Registrazione esportata
desktop-calendar-cours = CORSI
desktop-calendar-examens-echeances = ESAMI E SCADENZE
desktop-calendar-autres = ALTRI
desktop-calendar-min = { $a } · tra { $b } min
desktop-calendar-1-min = { $a } · tra 1 min
desktop-calendar-commence-maintenant = { $a } · inizia ora
desktop-calendar-cours-ajoute-calendrier = Corso aggiunto al calendario.
desktop-engines-copie-arrive = La copia è in arrivo…
desktop-engines-copies-creees-notes-synchronisees-arrivent = Copie create; le note sincronizzate sono in arrivo…
desktop-engines-importer-cartes = Importa schede
desktop-engines-cartes-txt-csv-anki = Schede (TXT, CSV, Anki)
desktop-engines-exporter-texte = Esporta testo
desktop-engines-exporter-pages-images = Esporta le pagine come immagini
desktop-engines-image-s-exportee-s = { $a } immagine/i esportata/e in { $b }
desktop-engines-images-ajoutees-pages = Immagini aggiunte come pagine
desktop-engines-images-importees-page-image = Immagini importate (una pagina per immagine)
desktop-engines-import-images-impossible = Impossibile importare le immagini
desktop-engines-export-bibliotheque-impossible = Impossibile esportare la libreria
desktop-engines-restaurer-archive = Ripristina un archivio
desktop-engines-archive-encre = Archivio Dowze Note
desktop-engines-note-s-restauree-s = { $a } nota/e ripristinata/e
desktop-engines-ignoree-s = , { $a } ignorata/e
desktop-engines-choisissez-abord-paquet = Scegli prima un mazzo
desktop-engines-exporter-cartes = Esporta schede
desktop-learn-importee-note-arrive-synchronisation = “{ $a }” importato: la nota arriverà con la sincronizzazione.
desktop-learn-note-n-pas-encore-cet = questa nota non è ancora su questo dispositivo
desktop-learn-ouverture-impossible = Impossibile aprire: { $a }
desktop-learn-page-s-ajoutee-s-depuis = { $a } pagina/e aggiunta/e da “{ $b }”
desktop-learn-importe-nouvelle-note = “{ $a }” importato come nuova nota
desktop-learn-creee-serveur-elle-arrive-synchronisation = “{ $a }” creata sul server: arriverà con la sincronizzazione
desktop-learn-ouvrez-abord-note = Apri prima una nota
desktop-learn-texte-transcriptions-reunis-notes-completes = Testo e trascrizioni uniti in appunti completi
desktop-learn-synthese-inseree-note-z-annuler = Riepilogo inserito nella nota (⌘Z per annullare)
desktop-learn-copie-presse-papiers-markdown = Copiato negli appunti (Markdown)
desktop-learn-joindre-images = Allega immagini
desktop-learn-images = Immagini
desktop-learn-lecture-impossible = Impossibile leggere: { $a }
desktop-learn-ouvrez-abord-note-qui-recevra = Apri prima la nota che riceverà il documento
desktop-learn-convertir-document-office-serveur = Converti un documento Office (server)
desktop-learn-conversion-serveur = Conversione di “{ $a }” sul server…
desktop-phase2-presentation-note-gauche-recopiee-autre = Presentazione: la nota di sinistra è duplicata sull'altro schermo (Esc per interrompere).
desktop-phase2-ouvrez-seconde-note-vue-partagee = Apri una seconda nota (vista divisa) per duplicarla.
desktop-phase2-reponse-inattendue = risposta inattesa
desktop-phase2-modele-applique = Modello “{ $a }” applicato
desktop-phase2-enregistre-inserer-autocollant = “{ $a }” salvato (Inserisci ▸ Adesivo)
desktop-phase2-trait-s-cree-s-partir = { $a } tratto/i creato/i dall'immagine
desktop-phase2-pipette-rien-lire-ici = Contagocce: niente da leggere qui.
desktop-phase2-import-impossible = Impossibile importare “{ $a }”
desktop-phase2-fichier-s-importe-s = { $a } file importato/i
desktop-phase2-aucune-note = Nessuna nota
desktop-platform-pdf-illisible-impression = Questo PDF non può essere letto per la stampa
desktop-platform-aucune-application-ne-sait-imprimer = Nessuna app è in grado di stampare i PDF
desktop-platform-ouverture-code = apertura di { $a }: codice { $b }
desktop-platform-ouverture = apertura di { $a }: { $b }
desktop-platform-lien-non-ouvert-schema-non = link non aperto (schema non supportato): { $a }
desktop-platform-affichage = visualizzazione di { $a }: { $b }
desktop-recognize-lecture-pdf-scannes-images-ecriture = Legge PDF scansionati e immagini, e la scrittura a mano al di fuori di macOS (Apache-2.0).
desktop-recognize-formules-manuscrites-latex-mit = Formule scritte a mano → LaTeX (MIT).
desktop-recognize-lecture-secours-alphabet-latin-sans = Lettore di riserva, alfabeto latino senza accenti (MIT / Apache-2.0).
desktop-recognize-pages-ecriture-indexees-attente = Pagine scritte a mano indicizzate: { $a }, in attesa: { $b }
desktop-recognize-page-s-document-lire = { $a } pagina/e di documento da leggere
desktop-recognize-modele-installe-2 = Modello { $a } installato
desktop-recognize-telechargement-impossible = Download non riuscito: { $a }
desktop-recognize-ecriture-convertie-texte = Scrittura a mano convertita in testo
desktop-recognize-formule-convertie-latex = Formula convertita in LaTeX
desktop-recognize-graphe-place = Grafico inserito
desktop-recognize-conversion-formules-manuscrites-latex-utilise = La conversione delle formule scritte a mano in LaTeX usa il modello Pix2Text MFR, scaricato una sola volta. La conversione prosegue non appena è installato.
desktop-sys-transcription-terminee = Trascrizione completata
desktop-sys-enregistrement-transcrit = La tua registrazione è stata trascritta.
desktop-sys-transcrite = “{ $a }” è stata trascritta.
desktop-sys-arretez-enregistrement-avant-quitter = Interrompi la registrazione prima di uscire.
desktop-sys-arretez-enregistrement-avant-redemarrer-mettre = Interrompi la registrazione prima di riavviare per aggiornare.
desktop-sys-desactivee-reglages-systeme = Disattivato in Impostazioni di Sistema.
desktop-sys-autoriser-reglages-systeme-general-ouverture = Consentilo in Impostazioni di Sistema ▸ Generali ▸ Elementi login.
desktop-sys-indisponible = Non disponibile: { $a }
desktop-sys-mises-jour-gerees-hors-encre = Gli aggiornamenti sono gestiti al di fuori di Dowze Note (build di sviluppo o pacchetto di sistema).
desktop-sys-aucun-flux-mises-jour-configure = Nessun feed di aggiornamento configurato.
desktop-sys-pas-encore-verifie = Non ancora verificato.
desktop-sys-recherche-mises-jour = Ricerca di aggiornamenti…
desktop-sys-encre-jour = Dowze Note è aggiornato.
desktop-sys-telechargement-mise-jour = Download dell'aggiornamento… { $a }%
desktop-sys-version-prete-redemarrer-installer = Versione { $a } pronta: riavvia per installarla.
desktop-sys-echec-mise-jour = Aggiornamento non riuscito: { $a }
desktop-sys-ouverture-session = Elemento login: { $a }
desktop-text-sur = { $a } di { $b }
desktop-text-resultat-s = { $a } risultato/i
desktop-transcribe-passage-trouve-enregistrement = Passaggio trovato nella registrazione a { $a }
desktop-transcribe-aucune-transcription-copier = Nessuna trascrizione da copiare
desktop-transcribe-transcription-copiee = Trascrizione copiata
desktop-app-supprimer-definitivement-notes = Eliminare definitivamente { $a } note?
desktop-app-supprimer-note = Eliminare questa nota?
desktop-app-supprimer-notes = Eliminare { $a } note?
desktop-app-notes-restent-30-jours-supprimees = Le note restano in “Eliminate di recente” per 30 giorni.
desktop-app-supprimer = Eliminare “{ $a }”?
desktop-app-dossier-ses-sous-dossiers-note = La cartella, le sue sottocartelle e { $a } nota/e andranno in “Eliminate di recente”.
desktop-app-deplacer-note-vers = Sposta la nota in…
desktop-app-deplacer-notes-vers = Sposta { $a } note in…
desktop-app-toutes-notes-supprimees-seront-effacees = Tutte le note eliminate verranno cancellate definitivamente.
desktop-app-inserer-image = Inserisci un'immagine
desktop-app-aucune-note-ouverte = Nessuna nota aperta
desktop-app-insertion-impossible = Impossibile inserire “{ $a }”
desktop-app-importer-encre = Importa in Dowze Note
desktop-app-documents-images = Documenti e immagini
desktop-app-inserer-pdf-images-pages = Inserisci un PDF o immagini come pagine
desktop-app-pdf-images = PDF e immagini
desktop-app-page-s = { $a } pagina/e
desktop-app-import-note-compiler-avec-fonction = Importazione .note: compila con la funzione legacy-note
desktop-app-conversion-office-compiler-avec-fonction = Conversione Office: compila con la funzione office (LibreOffice richiesto)
desktop-app-note-importee = Nota importata
desktop-app-disposition-paginee-appliquee = Layout a pagine applicato
desktop-app-disposition-sans-pages-appliquee = Layout senza pagine applicato
desktop-app-tableau-blanc-applique = Lavagna applicata
desktop-app-six-niveaux-dossiers-plus = Al massimo sei livelli di cartelle.
desktop-app-deplacement-impossible-boucle-plus-six = Impossibile spostare (ciclo o più di sei livelli).
desktop-app-rien-verrouille-page = Niente di bloccato in questa pagina
desktop-app-element-s-deverrouille-s = { $a } elemento/i sbloccato/i
desktop-app-verrouille-clic-droit-page-deverrouiller = Bloccato: fai clic destro sulla pagina per sbloccare
desktop-engines-exporte = Esportato: { $a }
desktop-engines-ecriture-impossible = Impossibile scrivere il file
desktop-audio-exporter-enregistrement = Esporta la registrazione
desktop-learn-conversion-office = Conversione Office
desktop-learn-documents = Documenti
desktop-phase2-autocollant-numero = Adesivo { $a }
desktop-phase2-couleur-prise = Colore prelevato: { $a }
desktop-sys-enregistrement-audio-cours = Registrazione audio in corso
desktop-sys-lien-non-reconnu = Link Dowze Note non riconosciuto.
desktop-text-formule-erreur = Formula: { $a }
desktop-app-conversion-erreur = Conversione: { $a }
desktop-calendar-kind-course = Corso
desktop-calendar-kind-deadline = Scadenza

# Compte : e-mail et mot de passe (comptes Supabase)
web-account-intro = Un solo account per il sito e tutte le app Dowze Note.
web-account-name = Nome (facoltativo)
web-account-password = Password
web-account-sign-in = Accedi
web-account-create = Crea account
web-account-switch-login = Hai già un account? Accedi
web-account-switch-register = Nessun account? Creane uno

# Étiquettes et barre latérale de la bibliothèque
desktop-library-tags = Tags
desktop-library-edit-tags = Edit tags…
desktop-library-tags-hint = Separate tags with commas.
desktop-library-collapse-sidebar = Collapse sidebar
desktop-library-expand-sidebar = Expand sidebar
desktop-library-resize-sidebar = Resize sidebar
