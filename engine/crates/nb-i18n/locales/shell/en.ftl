# Dowze Note — shell texts (nb-i18n "shell" namespace), English, fallback language.
# Keys prefixed by shell or screen (ios-*, auth-*, account-*…); no key shared with the core catalogues.
# Origin: iOS shell (apps/dowze-note-ios), moved into nb-i18n on 14 November 2026.

## Common
common-ok = OK
common-cancel = Cancel
common-close = Close
common-later = Later
settings-title = Settings

## Sign-in
auth-title = Sign In
auth-intro = Sign in to sync your notes and use Learn, chat and the calendar.
auth-server = Dowze Note server
auth-server-missing = Enter the Dowze Note server address first.
auth-email = Email address
auth-send-link = Email me a sign-in link
auth-link-sent = Link sent to { $email }: open it on this device.
auth-apple = Continue with Apple
auth-or = or
auth-signing-in = Signing in…
auth-signed-in = Signed in as { $email }.
auth-invalid-email = Invalid email address.
auth-offline = Can't reach the server. Check your connection and the server address.
auth-sso-required = Your organization requires its own sign-in (SSO).
auth-link-expired = This link has expired or was already used. Request a new one.
auth-not-supported = This server doesn't support this sign-in method yet.
auth-too-many = Too many attempts. Try again in a few minutes.
auth-failed = Sign-in failed.
auth-apple-failed = Sign in with Apple didn't complete.
auth-session-expired = Your session has expired: please sign in again.

## Account (settings)
account-header = Account
account-signed-in-as = Signed in: { $email }
account-signed-out = Not signed in
account-sign-in = Sign In…
account-sign-out = Sign Out
account-sign-out-title = Sign out?
account-sign-out-message = Your notes stay on this device; syncing stops until you sign in again.
account-delete = Delete Account…
account-delete-title = Delete your account?
account-delete-message = Your account and all your data on the server (notes, recordings, linked subscription) will be permanently erased after { $days } days. You'll be signed out on all your devices. During that time, simply sign in again to cancel. An App Store subscription is cancelled in Apple's subscription settings.
account-delete-confirm = Delete
account-delete-scheduled = Deletion scheduled for { $date }.
account-delete-cancel-hint = Sign in again before that date to cancel the deletion.
account-delete-cancel = Cancel Deletion (Sign In)…
account-delete-failed = The deletion couldn't be requested: { $reason }
account-subscriptions = Manage App Store Subscription

## AI consent
consent-title-learn = Learn uses AI
consent-title-chat = Chat uses AI
consent-title-syllabus = Syllabus analysis uses AI
consent-body = To answer, the relevant content (note text, transcripts, your question, the syllabus document) is sent to our server and then to Anthropic, which processes it to produce the answer. Anthropic doesn't use it to train its models. You can withdraw this consent at any time in Settings › Account.
consent-body-minor = AI is turned off by default on your account. If you turn it on, the relevant content will be sent to Anthropic for processing.
consent-accept = I Agree
consent-enable = Turn On AI
consent-decline = Don't Use AI
consent-blocked-minor = AI features aren't available for your age group.
consent-blocked-org = Your school has turned off AI features.
consent-settings = AI features (Learn, chat, syllabus)
consent-on = Consent given on { $date }
consent-off = No consent
consent-withdraw = Withdraw Consent
consent-withdrawn = Consent withdrawn: no content is sent to AI anymore.
consent-grant = Give Consent…

## Reporting an AI answer
report-button = Report This Answer
report-title = Why are you reporting this answer?
report-reason-inaccurate = Inaccurate or misleading
report-reason-harmful = Harmful
report-reason-offensive = Offensive
report-reason-sexual = Sexual content
report-reason-self-harm = Self-harm or suicide
report-reason-privacy = Privacy violation
report-reason-copyright = Copyright infringement
report-reason-other = Other
report-comment = Add details (optional)
report-send = Send
report-thanks = Thank you: the report was sent.
report-queued = Report saved: it will be sent as soon as possible.

## Editor and library
editor-assets-loading = { $count ->
    [one] 1 item downloading…
   *[other] { $count } items downloading…
}
library-duplicate-remote = The copy will arrive through sync.
transcribe-disk-full = Not enough space: { $needed } MB needed, { $free } MB available.
billing-restore-none = No purchases to restore.
billing-restore-failed = Couldn't restore purchases: { $reason }

## Shell interface (migrated strings, keys ios-<screen>-…)
ios-app-defaut = Default
ios-app-import-impossible = Import Failed
ios-app-ouvrir-note = Open Note
ios-app-presentation = Presentation
ios-audio-aucun-enregistrement-cette-note = No recordings in this note.
ios-audio-avancer-10-secondes = Forward 10 seconds
ios-audio-exporter-wav = Export (WAV)…
ios-audio-lire = Play
ios-audio-masquer-encre-venir = Hide upcoming ink
ios-audio-montrer-encre-venir = Show upcoming ink
ios-audio-passer-decompte = Skip countdown
ios-audio-pause = Pause
ios-audio-reculer-10-secondes = Back 10 seconds
ios-audio-renommer-enregistrement = Rename Recording
ios-audio-reprendre = Resume
ios-audio-transcriptions = Transcripts…
ios-audio-vitesse = Speed
ios-audio-vitesse-lecture = Playback speed
ios-billing-abonnement = Subscription
ios-billing-abonnement-gere-par-votre-organisation = Subscription managed by your organization: contact your administrator.
ios-billing-abonnement-indisponible = Subscription unavailable.
ios-billing-abonnement-votre-organisation-n-est = Your organization's subscription is no longer active.
ios-billing-achat-attente-autorisation = Purchase awaiting approval.
ios-billing-activation-abonnement = Activating subscription…
ios-billing-actualiser = Refresh
ios-billing-code-offre = Offer Code
ios-billing-gere-par-apple = Managed by Apple
ios-billing-gerer-abonnement = Manage Subscription
ios-billing-ne-se-reinitialise-jamais = , never resets
ios-billing-offres = Plans
ios-billing-ouverture-app-store = Opening the App Store…
ios-billing-plus-tard = Later
ios-billing-restaurer-achats = Restore Purchases
ios-billing-utiliser-code = Redeem a Code
ios-billing-valider = Redeem
ios-billing-verification-achat = Verifying purchase…
ios-billing-vie = lifetime
ios-billing-voir-offres = See Plans
ios-calendar-acces-calendrier-expire-reconnectez = Calendar access has expired: reconnect it.
ios-calendar-ajout-cours = Adding course…
ios-calendar-ajouter-cours = Add Course
ios-calendar-ajouter-url-calendrier = Add a Calendar URL…
ios-calendar-analyse-syllabus-echoue = Syllabus analysis failed.
ios-calendar-aucun-evenement-venir = No upcoming events.
ios-calendar-calendrier = Calendar
ios-calendar-calendrier-indisponible = Calendar unavailable.
ios-calendar-chargement-evenements = Loading events…
ios-calendar-compte-connecte-ne-donne-pas = The connected account doesn't give access to its calendar: reconnect it and tick the calendar box.
ios-calendar-comptes = Accounts
ios-calendar-connecte = Connected
ios-calendar-connecter-google-agenda = Connect Google Calendar
ios-calendar-connecter-outlook-microsoft = Connect Outlook (Microsoft)
ios-calendar-cours = Courses
ios-calendar-cours-2 = Happening now
ios-calendar-deconnecter = Disconnect
ios-calendar-deconnecter-ce-calendrier = Disconnect this calendar?
ios-calendar-evenements-ce-compte-ne-seront = Events from this account will no longer be shown.
ios-calendar-fermer = Close
ios-calendar-flux-ics-webcal = ICS or webcal feed
ios-calendar-ignorer = Dismiss
ios-calendar-importer-syllabus = Import a Syllabus…
ios-calendar-impossible-charger-evenements = Couldn't load events.
ios-calendar-jour-precedent = Previous Day
ios-calendar-jour-suivant = Next Day
ios-calendar-nom-cours = Course name
ios-calendar-nom-cours-toucher-modifier = Course name (tap to edit)
ios-calendar-ouvre-note-lance-enregistrement = Opens the note and starts recording
ios-calendar-pdf-plan-cours = PDF of the course outline
ios-calendar-pensez-prevenir-participants-avant-enregistrer = Remember to tell participants before recording.
ios-calendar-reconnecter = Needs reconnecting
ios-calendar-rejoindre-reunion = Join Meeting
ios-calendar-sans-acces-agenda = No calendar access
ios-calendar-synchronisation = Syncing…
ios-calendar-synchroniser = Sync
ios-calendar-termine = Ended
ios-calendar-toucher-retirer = Tap to remove
ios-calendar-toute-journee = All day
ios-calendar-url-calendrier = Calendar URL
ios-canvas-aucun-format-surface = no surface format
ios-canvas-ecrivez-avec-apple-pencil-pincez = Write with Apple Pencil. Pinch to zoom.
ios-canvas-page-note = Note page
ios-canvas-surface-non-prise-charge = surface not supported
ios-common-ajouter = Add
ios-common-ajouter-page = Add Page
ios-common-annuler = Cancel
ios-common-application-non-prete = app not ready
ios-common-arreter-enregistrement = Stop Recording
ios-common-bibliotheque = Library
ios-common-calendrier = Calendar…
ios-common-desactive = Off
ios-common-dupliquer = Duplicate
ios-common-ecriture = Writing
ios-common-enregistrer = Record
ios-common-export-impossible = Export Failed
ios-common-image = Image
ios-common-inserer = Insert
ios-common-langue = Language
ios-common-legal-us = US Legal
ios-common-lettre-us = US Letter
ios-common-ligne = Lined
ios-common-modeles = Templates
ios-common-note-fermee = note closed
ios-common-note-sans-titre = Untitled Note
ios-common-ok = OK
ios-common-ouvrir-nouvelle-fenetre = Open in New Window
ios-common-palette = Palette
ios-common-papier = Paper
ios-common-pointille = Dotted
ios-common-quadrille = Grid
ios-common-reessayer = Try Again
ios-common-reglages = Settings
ios-common-renommer = Rename
ios-common-renommer-2 = Rename…
ios-common-retirer = Remove
ios-common-supprimer = Delete
ios-common-transcriptions = Transcripts
ios-common-uni = Blank
ios-editor-arreter-presentation = Stop Presenting
ios-editor-aucun-ecran-externe = No External Display
ios-editor-audio-note = Note Audio…
ios-editor-autocollants = Stickers…
ios-editor-autorisez-encre-utiliser-micro-reglages = Allow Dowze Note to use the microphone in Settings › Privacy.
ios-editor-branchez-ecran-choisissez-recopie-ecran = Connect a display or choose “Screen Mirroring” to an AirPlay TV, then try again.
ios-editor-cartes-etude = Study Cards…
ios-editor-changer-note = Switch Note…
ios-editor-conversion-impossible = Conversion Failed
ios-editor-disposition = Layout
ios-editor-enregistrement-impossible = Can't Record
ios-editor-enregistrer-fichiers = Save to Files
ios-editor-formule = Equation
ios-editor-gestionnaire-pages = Page Manager
ios-editor-graphique = Graph…
ios-editor-image-depuis-fichiers = Image from Files…
ios-editor-image-encre-depuis-fichiers = Image → Ink from Files…
ios-editor-learn-chat = Learn and Chat…
ios-editor-micro-non-autorise = Microphone Not Allowed
ios-editor-mode-concentration = Focus Mode
ios-editor-modele = Template…
ios-editor-modeles-page = Page Templates…
ios-editor-ntb-fichiers = .ntb to Files…
ios-editor-options-note = Note Options
ios-editor-page-vierge = Blank Page
ios-editor-papier-format = Paper and Size…
ios-editor-partager-exporter = Share and Export
ios-editor-pdf-fichiers = PDF to Files…
ios-editor-photo = Photo…
ios-editor-photo-encre = Photo → Ink…
ios-editor-photos-pages = Photos as Pages…
ios-editor-presenter-ecran-externe = Present on External Display
ios-editor-quitter-mode-concentration = Exit Focus Mode
ios-editor-rechercher-note = Find in Note…
ios-editor-retablir = Redo
ios-editor-tableau = Table
ios-editor-zone-texte = Text Box
ios-features-aucun-autocollant-selectionnez-encre-puis = No stickers. Select some ink, then “Save as Sticker”.
ios-features-autocollant = Sticker
ios-features-autocollants = Stickers
ios-features-modele = Template
ios-features-nouvel-autocollant = New Sticker
ios-features-nouvelle-page = New Page
ios-features-recherche = Search
ios-features-rechercher = Find
ios-features-rechercher-note = Find in Note
ios-files-creation-impossible = couldn't create
ios-files-identifiant-invalide = invalid identifier
ios-files-note-introuvable = note not found
ios-files-notes-note-ne-sont-pas = .note files can't be imported on iPad yet (legacy-note feature).
ios-files-url-sans-chemin = URL without a path
ios-graph-active = On
ios-graph-ajouter-fonction = Add a Function
ios-graph-axes = Axes
ios-graph-bornes-x = x range
ios-graph-bornes-y = y range
ios-graph-convertir-aussi-formules = Convert equations too
ios-graph-courbes-seules = Curves only
ios-graph-ecriture-manuscrite = Handwriting
ios-graph-exemples-x-2-sin-x = Examples: x^2, sin(x), y = 2x + 1, g(x) = ln x.
ios-graph-fonction = Function
ios-graph-fonctions = Functions
ios-graph-graduations = Ticks in π
ios-graph-graphique = Graph
ios-graph-indexer-ecriture-recherche = Index handwriting for search
ios-graph-langue-ecriture = Handwriting language
ios-graph-modifier-graphique = Edit Graph
ios-graph-nouvelle-fonction = New Function
ios-graph-placer = Place
ios-graph-points-remarquables = Key points
ios-graph-quadrillage = Grid
ios-graph-reconnaissance-indisponible-cet-appareil = Recognition unavailable on this device.
ios-graph-reconnaissance-utilise-apple-vision-appareil = Recognition uses Apple Vision on the device. Indexing happens when idle, one page at a time.
ios-keys-affichage = View
ios-learn-actions-mener = Action Items
ios-learn-ajoute-note = , added to the note
ios-learn-annule = Cancelled
ios-learn-arreter = Stop
ios-learn-autoriser = Allow
ios-learn-commencer-quiz = Start Quiz
ios-learn-completer-mes-notes = Finish My Notes
ios-learn-conversations-precedentes = Previous Conversations
ios-learn-discuter-cette-note = Chat About This Note
ios-learn-discuter-toutes-mes-notes = Chat About All My Notes
ios-learn-ecrire-message = Write a Message…
ios-learn-envoyer = Send
ios-learn-etudier-cette-note = Study This Note
ios-learn-explique-moi = Explain
ios-learn-fermer-quiz = Close Quiz
ios-learn-fiches = Flashcards
ios-learn-learn-chat-utilisent-serveur-encre = Learn and Chat use the Dowze Note server: sign in under Settings › Account.
ios-learn-message = Message
ios-learn-nouvelle-conversation = New Conversation
ios-learn-passer = Skip
ios-learn-points-cles = Key Points
ios-learn-pret = Ready
ios-learn-question-precedente = Previous Question
ios-learn-question-suivante = Next Question
ios-learn-quota-ia-atteint-cette-periode = AI quota reached for this period.
ios-learn-recommencer = Start Over
ios-learn-refuser = Deny
ios-learn-synthese = Summary
ios-learn-textes-trous = Fill in the Blanks
ios-learn-vous = You
ios-library-ajouter-aux-favorites = Add to Favorites
ios-library-cette-action-est-irreversible = This can't be undone.
ios-library-corbeille = Trash
ios-library-date-creation = Date Created
ios-library-date-modification = Date Modified
ios-library-deplacer-vers = Move To
ios-library-deplier = Expand
ios-library-discuter-mes-notes = Chat About My Notes…
ios-library-dossiers = Folders
ios-library-favorite = Favorite
ios-library-favorites = Favorites
ios-library-grille = Grid
ios-library-importer = Import…
ios-library-impossible-ouvrir-note = Couldn't Open the Note
ios-library-liste = List
ios-library-mettre-corbeille = Move to Trash
ios-library-non-classees = Unfiled
ios-library-notes-seront-supprimees-definitivement = The notes will be permanently deleted.
ios-library-nouveau-dossier = New Folder
ios-library-nouveau-separateur = New Divider
ios-library-nouveau-sujet = New Subject
ios-library-nouveau-sujet-separateur = New Subject or Divider
ios-library-nouvelle-note = New Note
ios-library-ouvrir = Open
ios-library-partager-ntb = Share as .ntb…
ios-library-partager-pdf = Share as PDF…
ios-library-presentation-tri = View and Sort
ios-library-recentes = Recents
ios-library-rechercher-notes = Search Notes
ios-library-recuperer = Recover
ios-library-renommer-dossier = Rename Folder
ios-library-renommer-note = Rename Note
ios-library-replier = Collapse
ios-library-retirer-favorites = Remove from Favorites
ios-library-sujets = Subjects
ios-library-supprimees-recemment = Recently Deleted
ios-library-supprimer = Delete…
ios-library-supprimer-definitivement = Delete permanently?
ios-library-supprimer-definitivement-2 = Delete Permanently…
ios-library-supprimer-dossier = Delete the folder?
ios-library-titre = Title
ios-library-touchez-deux-fois-ouvrir-actions = Double-tap to open. Actions in the rotor.
ios-library-trier-par = Sort By
ios-library-vider = Empty
ios-library-vider-corbeille = Empty the trash?
ios-library-vider-corbeille-2 = Empty Trash…
ios-pages-pages = Pages
ios-pages-pivoter-droite = Rotate Right
ios-pages-pivoter-gauche = Rotate Left
ios-pages-signet = , bookmarked
ios-pages-signet-2 = Bookmark
ios-pages-supprimer-page = Delete Page
ios-pages-touchez-deux-fois-y-aller = Double-tap to go there.
ios-paper-cette-page = This Page
ios-paper-toutes-pages = All Pages
ios-photos-aucun-trait-insere = No strokes inserted.
ios-photos-aucun-trait-reconnu-image = No strokes found in the image.
ios-photos-image-illisible = unreadable image
ios-photos-photos-indisponibles = Photos Unavailable
ios-photos-selecteur-photos-n-est-pas = The photo picker isn't available on this device.
ios-services-achats-desactives-cet-appareil = Purchases are disabled on this device.
ios-services-calendrier-synchronise = Calendar synced.
ios-services-connexion-calendrier-impossible = Couldn't connect the calendar.
ios-services-deconnexion-impossible = Couldn't disconnect.
ios-services-lien-calendrier-illisible = Unreadable calendar link.
ios-services-produit-indisponible-app-store = Product unavailable in the App Store.
ios-services-rejoindre = Join
ios-services-retirez-aussi-acces-encre-votre = Also remove Dowze Note's access in your Microsoft account.
ios-services-synchronisation-calendrier-echoue = Calendar sync failed.
ios-settings-abonnement = Subscription…
ios-settings-apercu-pointe-survol = Tip preview when hovering
ios-settings-apparence = Appearance
ios-settings-clair = Light
ios-settings-comme-reglages-systeme = Same as System Settings
ios-settings-dessiner-doigt = Draw with finger
ios-settings-double-tap = Double-tap
ios-settings-exporter-bibliotheque = Export Library…
ios-settings-format = Size
ios-settings-formes-parfaites-tracer-puis-maintenir = Perfect shapes (draw and hold)
ios-settings-gestes = Gestures
ios-settings-gomme-temporaire = Temporary eraser
ios-settings-importer-notes-pdf-images-cartes = Import (notes, PDF, images, cards, archive)…
ios-settings-nouvelles-notes = New Notes
ios-settings-outil-actuel-gomme = Current tool ↔ eraser
ios-settings-outil-actuel-precedent = Current tool ↔ previous
ios-settings-outil-precedent = Previous tool
ios-settings-outil-precedent-temporaire = Temporary previous tool
ios-settings-palette-couleurs = Color palette
ios-settings-prediction-trait = Stroke prediction
ios-settings-pression-breve-pencil-pro = Squeeze (Pencil Pro)
ios-settings-pression-maintenue = Squeeze and hold
ios-settings-propos = About
ios-settings-reconnaissance-ecriture = Handwriting Recognition…
ios-settings-scribble-zones-texte = Scribble in text boxes
ios-settings-sombre = Dark
ios-settings-style-outil = Tool style
ios-settings-synchronisation = Sync
ios-settings-synchroniser-maintenant = Sync Now
ios-settings-systeme = System
ios-settings-theme = Theme
ios-settings-toucher-deux-doigts-annuler = Two-finger tap to undo
ios-settings-toucher-trois-doigts-retablir = Three-finger tap to redo
ios-share-export = Export
ios-share-image-non-inseree = Image Not Inserted
ios-share-import-cartes = Card Import
ios-share-import-incomplet = Import Incomplete
ios-share-lecture-impossible = Can't Read the File
ios-share-rien-exporter = Nothing to export.
ios-study-afficher-reponse = Show Answer
ios-study-ajouter-carte = Add a Card…
ios-study-aucun-paquet-cette-note = No decks in this note.
ios-study-cartes-etude = Study Cards
ios-study-creer = Create
ios-study-exporter-csv = Export as CSV…
ios-study-importer-cartes = Import Cards…
ios-study-nouveau-paquet = New Deck
ios-study-nouveau-paquet-2 = New Deck…
ios-study-recto = Front
ios-study-renommer-paquet = Rename Deck
ios-study-reviser = Review
ios-study-revision = Review
ios-study-seance-terminee = Session complete.
ios-study-suivant = Next
ios-study-supprimer-paquet = Delete Deck
ios-study-terminer = Done
ios-study-toutes-cartes-jour-sont-revues = All of today's cards are reviewed.
ios-study-txt-csv-apkg-3-000 = TXT, CSV or .apkg (up to 3,000 cards)
ios-study-verso = Back
ios-switcher-aucune-note = No notes.
ios-switcher-changer-note = Switch Note
ios-switcher-rechercher-note = Search for a note
ios-toolbox-bas = Bottom
ios-toolbox-boite-outils = Toolbox
ios-toolbox-droite = Right
ios-toolbox-gauche = Left
ios-toolbox-haut = Top
ios-toolbox-position-boite-outils = Toolbox position
ios-tools-autre-couleur = Other color
ios-tools-autre-couleur-2 = Other Color…
ios-tools-couleur = Color
ios-tools-epaisseur = Thickness
ios-tools-fixe = Fixed
ios-tools-forme = Shape
ios-tools-formes = Shapes
ios-tools-gomme = Eraser
ios-tools-lasso-libre = Freehand lasso
ios-tools-mode = Mode
ios-tools-partielle = Partial
ios-tools-plume = Nib
ios-tools-points = Dots
ios-tools-rectangle = Rectangle
ios-tools-selection = Selection
ios-tools-stabilisation = Stabilization
ios-tools-taille = Size
ios-tools-texte = Text
ios-tools-tirets = Dashes
ios-tools-touchez-page-creer-zone-texte = Tap the page to create a text box, or write in it with Pencil (Scribble).
ios-tools-trait = Stroke
ios-tools-trait-entier = Whole stroke
ios-transcript-actives-pendant-enregistrements = On during recordings
ios-transcript-aucun-enregistrement-transcrire = No recordings to transcribe.
ios-transcript-desactives = Off
ios-transcript-detection-automatique = Automatic detection
ios-transcript-direct = Live
ios-transcript-ecoute = Listening…
ios-transcript-interrompre = Pause
ios-transcript-langue-parlee = Spoken language
ios-transcript-modeles-sont-telecharges-fois-puis = Models are downloaded once, then transcription happens on the device.
ios-transcript-moteur-local-indisponible-transcription-passe = Local engine unavailable: transcription goes through the server.
ios-transcript-sous-titres-direct = Live captions
ios-transcript-telecharger = Download
ios-transcript-transcription-direct-interrompue = Live transcription interrupted.
ios-transcript-transcrire = Transcribe
ios-transcript-utiliser-ce-modele = Use This Model
ios-billing-prix-indisponible = price unavailable
ios-settings-indisponible = Unavailable
ios-learn-interrompu = (interrupted)
ios-learn-recherche-notes = (searched your notes)

## Messages with arguments
ios-learn-note-created = Note “{ $title }” created.
ios-calendar-ics-connected = Calendar { $host } added.
ios-files-unsupported = Unsupported format: { $name }
ios-files-not-a-note = { $name }: not a note
ios-features-preview = Preview: { $name }
ios-features-find-none = “{ $query }”: no matches.
ios-features-find-count = “{ $query }”: { $count ->
    [one] 1 match
   *[other] { $count } matches
}. ⌘G next, ⇧⌘G previous.
ios-billing-renews = Renews automatically on { $date }
ios-billing-expires = Expires on { $date }
ios-billing-ends = Ends on { $date }
ios-billing-trial-ends = Trial: ends on { $date } ({ $days } d)
ios-billing-payment-issue = Update your payment method before { $date }
ios-billing-failed = Purchase failed ({ $error }).
ios-billing-welcome = Welcome to the { $plan } plan!
ios-billing-plan = { $plan } plan
ios-billing-note-limit = Note limit · { $used }/{ $limit } notes
ios-billing-resets = , resets on { $date }
ios-billing-ai-usage = AI usage · { $percent }%{ $reset }
ios-billing-current = { $price } · current plan
ios-learn-quota = { $plan } plan · { $badge }
ios-learn-deck = Deck “{ $name }”: { $count } cards{ $added }
ios-learn-insert = Insert “{ $kind }” into the Note
ios-learn-quiz-progress = Quiz · { $index }/{ $total }
ios-learn-score = Score: { $percent }% ({ $correct } right, { $incorrect } wrong, { $skipped } skipped)
ios-learn-turns = { $count ->
    [one] 1 exchange
   *[other] { $count } exchanges
}
ios-library-folder-count = { $title }, { $count ->
    [one] 1 note
   *[other] { $count } notes
}
ios-library-folder-delete-notes = { $count ->
    [one] 1 note will move
   *[other] { $count } notes will move
} to “Recently Deleted”.
ios-transcript-speaker = Speaker { $n }
ios-study-deck-stats = { $cards } cards · { $new } new · { $learning } learning · { $review } to review
ios-graph-range-prompt = { $label } (empty: automatic)
ios-graph-engine = Engine: { $engine }
ios-calendar-in-minutes = In { $minutes } min
ios-calendar-upcoming = Coming up · { $day }
ios-calendar-connecting = Finish connecting { $provider } in the sign-in window.
ios-calendar-connect-error = Couldn't connect ({ $reason }).
ios-calendar-ics-link = ICS link · { $host }
ios-calendar-last-update = Last updated: { $time }
ios-calendar-parsing = Analyzing “{ $name }”…
ios-settings-about = Dowze Note { $version } — PDF engine: { $engine }
ios-pages-page = Page { $n }
ios-audio-recording-in = Recording in “{ $note }”

## Shell logic (dowze-note-ios-core)
ios-a11y-touchez-deux-fois-activer-desactiver = Double-tap to turn on or off.
ios-a11y-outil-actif-touchez-deux-fois = Active tool. Double-tap to adjust its style.
ios-a11y-outil-actif = Active tool.
ios-a11y-touchez-deux-fois-choisir-cet = Double-tap to choose this tool.
ios-a11y-note-sans-titre = Untitled Note
ios-a11y-encre-noire = Ink black
ios-a11y-ardoise = Slate
ios-a11y-sarcelle = Teal
ios-a11y-bleu = Blue
ios-a11y-violet = Purple
ios-a11y-framboise = Raspberry
ios-a11y-rouge = Red
ios-a11y-orange = Orange
ios-a11y-jaune = Yellow
ios-a11y-vert = Green
ios-a11y-brun = Brown
ios-a11y-blanc = White
ios-bar-enregistrement = Recording
ios-bar-pause = Paused
ios-bar-ecriture = Saving…
ios-menu-appliquer-rognage = Apply Crop
ios-menu-image-entiere = Whole Image
ios-menu-annuler = Cancel
ios-menu-coller = Paste
ios-menu-deverrouiller-page = Unlock Page
ios-menu-couper = Cut
ios-menu-copier = Copy
ios-menu-dupliquer = Duplicate
ios-menu-couleur = Color
ios-menu-grouper = Group
ios-menu-degrouper = Ungroup
ios-menu-ordre = Arrange
ios-menu-premier-plan = Bring to Front
ios-menu-avancer = Bring Forward
ios-menu-reculer = Send Backward
ios-menu-arriere-plan = Send to Back
ios-menu-verrouiller = Lock
ios-menu-enregistrer-comme-autocollant = Save as Sticker…
ios-menu-modifier-graphique = Edit Graph…
ios-menu-convertir = Convert
ios-menu-texte = To Text
ios-menu-formule-latex = To Equation (LaTeX)
ios-menu-graphique = To Graph
ios-menu-rogner = Crop
ios-menu-pivoter-gauche = Rotate Left
ios-menu-pivoter-droite = Rotate Right
ios-menu-miroir-horizontal = Flip Horizontal
ios-menu-miroir-vertical = Flip Vertical
ios-menu-supprimer = Delete
ios-export-note-encre-ntb = Dowze Note Note (.ntb)
ios-export-texte-enrichi-rtf = Rich Text (RTF)
ios-export-texte-brut = Plain Text
ios-export-images-png-pages = PNG Images (pages)
ios-export-images-jpeg-pages = JPEG Images (pages)
ios-graph-minimum-doit-etre-inferieur-maximum = The minimum must be less than the maximum.
ios-graph-automatique = Automatic
ios-graph-saisissez-expression-par-exemple-x = Enter an expression, for example x^2 or sin(x).
ios-graph-deux-fonctions-plus-par-graphique = Two functions at most per graph.
ios-paywall-fonction-offre-superieure = Higher Plan Feature
ios-paywall-cette-fonction-n-est-pas = This feature isn't included in your plan.
ios-paywall-quota-atteint = Quota Reached
ios-paywall-vous-avez-utilise-tout-quota = You've used all of this period's quota.
ios-paywall-contactez-administrateur-votre-organisation = Contact your organization's administrator.
ios-reminder-evenement = Event
ios-reminder-commence-maintenant-touchez-enregistrer-prendre = Starting now — tap “Record” to take notes.
ios-reminder-commence-1-minute = Starts in 1 minute.
ios-shortcut-nouvelle-note = New Note
ios-shortcut-nouvelle-note-depuis-modele = New Note from Template
ios-shortcut-nouvelle-fenetre = New Window
ios-shortcut-reglages = Settings
ios-shortcut-afficher-masquer-bibliotheque = Show or Hide Library
ios-shortcut-aide = Help
ios-shortcut-rechercher = Find
ios-shortcut-resultat-suivant = Next Result
ios-shortcut-resultat-precedent = Previous Result
ios-shortcut-dupliquer = Duplicate
ios-shortcut-mettre-corbeille = Move to Trash
ios-shortcut-annuler = Undo
ios-shortcut-retablir = Redo
ios-shortcut-imprimer = Print
ios-shortcut-partager = Share
ios-shortcut-gestionnaire-pages = Page Manager
ios-shortcut-selecteur-notes = Note Switcher
ios-shortcut-mode-concentration = Focus Mode
ios-shortcut-mode-nuit = Night Mode
ios-shortcut-zoom-100 = Zoom 100%
ios-shortcut-zoom-avant = Zoom In
ios-shortcut-zoom-arriere = Zoom Out
ios-shortcut-page-precedente = Previous Page
ios-shortcut-page-suivante = Next Page
ios-shortcut-vue-suivante = Next View
ios-shortcut-vue-precedente = Previous View
ios-shortcut-zone-texte = Text Box
ios-shortcut-photo = Photo
ios-shortcut-maths = Math
ios-shortcut-graphe = Graph
ios-shortcut-audio-10-s = Audio −10 s
ios-shortcut-audio-10-s-2 = Audio +10 s
ios-shortcut-enregistrer = Record
ios-shortcut-fermer = Close
ios-shortcut-copier = Copy
ios-shortcut-couper = Cut
ios-shortcut-coller = Paste
ios-shortcut-tout-selectionner = Select All
ios-shortcut-supprimer-selection = Delete Selection
ios-shortcut-gras = Bold
ios-shortcut-italique = Italic
ios-shortcut-souligne = Underline
ios-shortcut-augmenter-retrait = Increase Indent
ios-shortcut-diminuer-retrait = Decrease Indent
ios-shortcut-terminer-saisie = End Editing
ios-shortcut-supprimer = Delete
ios-shortcut-outil-1 = Tool 1
ios-shortcut-outil-2 = Tool 2
ios-shortcut-outil-3 = Tool 3
ios-shortcut-outil-4 = Tool 4
ios-shortcut-outil-5 = Tool 5
ios-shortcut-outil-6 = Tool 6
ios-shortcut-outil-7 = Tool 7
ios-shortcut-outil-8 = Tool 8
ios-shortcut-outil-9 = Tool 9
ios-store-transaction-sans-identifiant = transaction without an identifier
ios-store-achat-refuse-par-app-store = purchase declined by the App Store
ios-study-revoir = Again
ios-study-difficile = Hard
ios-study-bien = Good
ios-study-facile = Easy
ios-sync-adresse-doit-commencer-par-ws = The address must start with ws:// or wss://
ios-sync-adresse-incomplete = Incomplete address
ios-sync-desactivee-vos-notes-restent-cet = Off — your notes stay on this device.
ios-transcript-file-attente = Queued
ios-transcript-chargement-modele = Loading model…
ios-transcript-prete = Ready
ios-transcript-aucune-parole-detectee = No speech detected
ios-transcript-echec = Failed
ios-transcript-annulee = Cancelled
ios-transcript-pas-encore-transcrit = Not transcribed yet
ios-transcript-model-ready = ready
ios-transcript-model-failed = failed
ios-transcript-model-to-download = to download

## Shell logic: messages with arguments
ios-paywall-note-limit-title = Note Limit Reached
ios-paywall-note-limit = Your plan allows { $limit } notes.
ios-paywall-recover-title = Can't Recover
ios-paywall-recover = Your plan allows { $limit } notes: free up space or change plans.
ios-paywall-history-title = Limited History
ios-paywall-history = Your plan keeps { $days } days of history.
ios-paywall-cards-title = Card Limit
ios-paywall-cards = You can import { $remaining } more cards.
ios-reminder-starts-in = Starts in { $minutes } minutes.
ios-transcript-downloading-model = Downloading model… { $pct }%
ios-transcript-transcribing = Transcribing… { $pct }%
ios-transcript-failed-reason = Failed: { $error }
ios-transcript-model-paused = paused at { $pct }%
ios-transcript-model-downloading = downloading… { $pct }%
ios-transcript-model-line = { $id } — { $size } MB, { $state }
ios-a11y-page-zoom = Page { $page } of { $pages }, zoom { $zoom }%
ios-a11y-favorite = favorite
ios-a11y-color-hex = Color #{ $hex }
ios-sync-pending = { $count ->
    [one] 1 pending change
   *[other] { $count } pending changes
}
ios-sync-peers = { $count ->
    [one] 1 device connected
   *[other] { $count } devices connected
}
ios-graph-two-numbers = “{ $input }”: two numbers expected, for example −10, 10

## Coquille Web (apps/dowze-note-web), clés `web-<module>-…` ; added on 14 November 2026.

# web : account
web-account-connexion-impossible = Sign-in failed
web-account-lien-ne-correspond-demande = This link does not match a sign-in request from this browser.
web-account-connecte-bibliotheque-compte-arrive = Signed in to { $server } ({ $email }): your account library arrives through sync.
web-account-jeton-absent = missing token
web-account-appareil-non-enregistre = device not registered
web-account-deconnecte-notes-restent-cet = Signed out: your notes stay on this device.

# web : audio
web-audio-audio-non-disponible-version = Audio is not available in this version.
web-audio-enregistrement-impossible = Recording failed
web-audio-micro-indisponible = Microphone unavailable: { $e }
web-audio-audio = Audio
web-audio-enregistrement-cours-autre-note = Recording in progress in another note
web-audio-depart = Starting in { $countdown }
web-audio-reprendre-enregistrement = Resume recording
web-audio-mettre-enregistrement-pause = Pause recording
web-audio-arreter = Stop
web-audio-reculer-10-secondes = Back 10 seconds
web-audio-pause = Pause
web-audio-lire = Play
web-audio-avancer-10-secondes = Forward 10 seconds
web-audio-position-lecture = Playback position
web-audio-vitesse-lecture = Playback speed
web-audio-pendant-lecture-encre-ecrite = During playback, ink written later is dimmed or hidden
web-audio-encre-venir-masquee = Upcoming ink hidden
web-audio-encre-venir-attenuee = Upcoming ink dimmed
web-audio-enregistrements = Recordings
web-audio-nouvel-enregistrement = New recording
web-audio-lire-2 = Play { $name }
web-audio-nom-enregistrement = Recording name
web-audio-exporter-ogg = Export (Ogg)
web-audio-exporter-ogg-2 = Export { $name } as Ogg
web-audio-exporter-wav = Export (WAV)
web-audio-exporter-wav-2 = Export { $name } as WAV
web-audio-transcrire = Transcribe
web-audio-transcrire-2 = Transcribe { $name }
web-audio-supprimer = Delete { $name }

# web : billing
web-billing-contactez-administrateur-organisation = Contact your organisation's administrator.
web-billing-fonction-desactivee-organisation = Feature disabled by your organisation.
web-billing-limite-notes-atteinte = Note limit reached
web-billing-offre-permet-notes-vous =
    Your plan allows { $limit ->
        [one] { $limit } note
       *[other] { $limit } notes
    }: you can still create { $allowed }.
web-billing-offre-permet-notes-passez =
    Your plan allows { $limit ->
        [one] { $limit } note
       *[other] { $limit } notes
    }. Upgrade to create more.
web-billing-restauration-impossible = Restore failed
web-billing-offre-permet-notes =
    Your plan allows { $limit ->
        [one] { $limit } note
       *[other] { $limit } notes
    }.
web-billing-fonction-offre-superieure = Higher plan feature
web-billing-chat-avec-notes-fait = Chatting with your notes is part of the higher plan.
web-billing-syntheses-ia-font-partie = AI summaries are part of the higher plan.
web-billing-quiz-fiches-ia-font = AI quizzes and flashcards are part of the higher plan.
web-billing-transcription-fait-partie-offre = Transcription is part of the higher plan.
web-billing-conversion-maths-fait-partie = Math conversion is part of the higher plan.
web-billing-fonction-fait-partie-offre = This feature ({ $c }) is part of the higher plan.
web-billing-quota-atteint = Quota reached
web-billing-vous-avez-utilise-tout = You have used the whole free plan quota.
web-billing-quota-se-reinitialise = Your quota resets on { $v0 }.
web-billing-quota-epuise-periode = Your quota is used up for this period.
web-billing-historique-limite = Limited history
web-billing-offre-garde-jours-historique =
    Your plan keeps { $unlocked_days ->
        [one] { $unlocked_days } day of history
       *[other] { $unlocked_days } days of history
    }.
web-billing-limite-cartes = Card limit
web-billing-vous-pouvez-encore-importer =
    You can still import { $remaining ->
        [one] { $remaining } card
       *[other] { $remaining } cards
    }.
web-billing-fermer = Close
web-billing-organisation-gere-abonnement-contactez = Your organisation manages your subscription: contact its administrator.
web-billing-compris = Got it
web-billing-passer = Upgrade to { $plan }
web-billing-voir-offres = See plans
web-billing-renouvellement-automatique = Renews automatically on { $v0 }
web-billing-expire = Expires on { $v0 }
web-billing-se-termine = Ends on { $v0 }
web-billing-essai-se-termine-j = Trial: ends on { $v0 } ({ $days_left } d)
web-billing-paiement-refuse-mettez-jour = Payment declined: update your payment method before { $v0 }
web-billing-ouverture-paiement = Opening checkout…
web-billing-activation-abonnement = Activating your subscription…
web-billing-paiement-attente = Payment pending
web-billing-achat-impossible = Purchase failed ({ $error })
web-billing-abonnement-actif-merci = { $plan } subscription active. Thank you!
web-billing-abonnement = Subscription
web-billing-payant = Paid
web-billing-gerer-abonnement = Manage subscription
web-billing-utilisation-ia = AI usage · { $percent } %
web-billing-code-cadeau-ou-promotionnel = Gift or promo code
web-billing-utiliser = Redeem
web-billing-actualiser = Refresh

# web : calendar
web-calendar-calendrier-synchronise = Calendar synced.
web-calendar-synchronisation-calendrier-impossible = Calendar sync failed.
web-calendar-deconnexion-impossible-reessayez = Disconnection failed: try again.
web-calendar-lien-calendrier-refuse = Calendar link rejected ({ $v0 }).
web-calendar-calendrier-ajoute = Calendar { $v0 } added.
web-calendar-connexion-calendrier-impossible = Calendar connection failed.
web-calendar-pensez-aussi-retirer-acces = Also remember to remove Dowze Note's access in your Microsoft account.
web-calendar-min-ouvrez-encre-prendre = In { $minutes_until_start } min · open Dowze Note to take notes
web-calendar-maintenant-ouvrez-encre-prendre = Now · open Dowze Note to take notes
web-calendar-commande-illisible = unreadable command: { $e }
web-calendar-toute-journee = All day
web-calendar-cours = Now
web-calendar-bientot = Soon
web-calendar-termine = Ended
web-calendar-ouvrir-note = Open note
web-calendar-enregistrer = Record
web-calendar-prendre-notes = Take notes
web-calendar-rejoindre = Join
web-calendar-rappel-active = Reminder on
web-calendar-rappel-desactive = Reminder off
web-calendar-rappel-avant-evenement = Reminder before the event
web-calendar-venir = Coming up
web-calendar-calendrier = Calendar
web-calendar-connectez-calendrier-retrouver-cours = Connect your calendar to see your classes and meetings here, with a note ready for each.
web-calendar-connecter-calendrier = Connect a calendar
web-calendar-je-ai-calendrier = I don't have a calendar
web-calendar-ajoutez-cours-main-ou = Add your classes by hand or import a syllabus from the calendar.
web-calendar-chargement-evenements = Loading events…
web-calendar-encre-acces-agenda-reconnectez = Dowze Note cannot access your calendar: reconnect it and allow reading.
web-calendar-connexion-calendrier-expire = Your calendar connection has expired.
web-calendar-reconnecter = Reconnect
web-calendar-evenements-indisponibles = Events unavailable.
web-calendar-reessayer = Try again
web-calendar-rien-prevu-prochains-jours = Nothing planned in the next few days.
web-calendar-min = In { $minutes_until_start } min
web-calendar-maintenant = Now
web-calendar-rappel = Reminder
web-calendar-ignorer-rappel = Dismiss reminder
web-calendar-demandez-accord-participants-avant = Ask participants for consent before recording.
web-calendar-ne-plus-prevenir = Don't remind me again
web-calendar-recevoir-aussi-notification-systeme = Also get a system notification
web-calendar-synchronisation = Syncing…
web-calendar-synchroniser = Sync
web-calendar-journee = Day
web-calendar-jour-precedent = Previous day
web-calendar-jour-suivant = Next day
web-calendar-plus-evenements-aujourd-hui = No more events today.
web-calendar-aucun-evenement-jour = No events that day.
web-calendar-sources-evenements = Sources and events
web-calendar-sources = Sources
web-calendar-connectez-vous-compte-encre = Sign in to an Dowze Note account (Settings → Account) to link Google Calendar or Outlook.
web-calendar-deconnecter = Disconnect
web-calendar-connexion = Connecting…
web-calendar-acces-agenda-refuse = Calendar access denied.
web-calendar-connexion-impossible = Connection failed.
web-calendar-google-agenda = Google Calendar
web-calendar-outlook = Outlook
web-calendar-retirer = Remove
web-calendar-lien-calendrier-ics = ICS calendar link
web-calendar-ajouter = Add
web-calendar-ajouter-evenement = Add an event
web-calendar-nom-cours-reunion = Name (class, meeting…)
web-calendar-nom-evenement = Event name
web-calendar-date = Date
web-calendar-heure = Time
web-calendar-chaque-semaine = {" "}Every week
web-calendar-syllabus = Syllabus
web-calendar-analyse-syllabus = Analysing your syllabus…
web-calendar-ajout-cours = Adding the course…
web-calendar-echec-analyse-syllabus = Syllabus analysis failed
web-calendar-importez-syllabus-cours-pdf = Import a course syllabus (PDF): Dowze Note suggests the classes and exams to add.
web-calendar-importer-syllabus = Import a syllabus…
web-calendar-cours-2 = Courses
web-calendar-exporter-seances-ics = Export classes (ICS)
web-calendar-nom-cours = Course name
web-calendar-ajouter-cours = Add the course
web-calendar-annuler = Cancel

# web : canvas
web-canvas-surface-non-configurable = surface cannot be configured

# web : capture
web-capture-webaudio-indisponible = WebAudio unavailable

# web : core
web-core-identifiant-invalide = invalid identifier
web-core-ouverture-impossible = Cannot open
web-core-encre-ouverte-ecriture-autre = Dowze Note is open for editing in another tab.
web-core-creation-impossible = Cannot create
web-core-note-placee-supprimees-recemment = Note moved to Recently deleted.
web-core-notes-placees-supprimees-recemment =
    { $n ->
        [one] { $n } note moved
       *[other] { $n } notes moved
    } to Recently deleted.
web-core-suppression-impossible = Cannot delete

# web : io
web-io-import = Importing “{ $name }” ({ $v1 }/{ $n })…
web-io-import-2 = Importing “{ $name }”…
web-io-import-incomplet = Import incomplete
web-io-importe = Imported: { $v0 }
web-io-fichiers-importes =
    { $len ->
        [one] { $len } file imported
       *[other] { $len } files imported
    }.
web-io-documents-ne-peuvent-encore = documents cannot go on a whiteboard yet; import it into a new note
web-io-pages-ajoutees =
    { $name } ({ $n ->
        [one] { $n } page added
       *[other] { $n } pages added
    })
web-io-note-ios-illisible = Unreadable iOS note: { $e }
web-io-image-illisible-png-jpeg = unreadable image (PNG, JPEG, GIF or WebP)
web-io-aucune-note-ouverte = no note open
web-io-format-non-pris-charge = unsupported format (PDF, images, .ntb, .note)
web-io-files = Files
web-io-note = Note
web-io-format-non-pris-charge-2 = unsupported format
web-io-export = Exporting…
web-io-exporte = Exported: { $v0 }
web-io-fichiers-exportes =
    { $n ->
        [one] { $n } file exported
       *[other] { $n } files exported
    }
web-io-export-impossible = Export failed
web-io-note-exportee = Note exported.
web-io-notes-exportees =
    { $len ->
        [one] { $len } note exported
       *[other] { $len } notes exported
    }.
web-io-export-incomplet = Export incomplete
web-io-impression-impossible = Cannot print
web-io-archive-bibliotheque = Library archive…
web-io-archive-exportee-ko = Archive exported ({ $v0 } KB)
web-io-archive-impossible = Archive failed
web-io-restauration = Restoring…
web-io-bibliotheque-restauree-note-deja =
    Library restored: { $restored ->
        [one] { $restored } note
       *[other] { $restored } notes
    }, { $skipped } already present

# web : learn
web-learn-note-ouverte = Note opened
web-learn-note-inconnue = Unknown note
web-learn-enregistrement-demarre = Recording started
web-learn-learn-ouvert = Learn opened
web-learn-outil-indisponible-web = Tool { $other } is not available on the Web
web-learn-note-creee-elle-arrive = Note “{ $title }” created: it arrives through sync.
web-learn-aucun-resultat-inserer = No result to insert.
web-learn-note-change-depuis-demande = The note has changed since the request: run “Finish my notes” again.
web-learn-regenerer = Regenerate
web-learn-generer = Generate
web-learn-ajoute-note = Added to the note.
web-learn-inserer-note = Insert into note
web-learn-bonnes-reponses-erreurs-passees =
    { $correct } correct, { $incorrect } wrong, { $skipped } skipped.
web-learn-recommencer = Start over
web-learn-question = Question { $v0 } of { $total }
web-learn-precedente = Previous
web-learn-passer = Skip
web-learn-explication = Explaining…
web-learn-terminer = Finish
web-learn-suivante = Next
web-learn-quiz-choix-multiples-contenu = A multiple-choice quiz on the note's content.
web-learn-nouveau-quiz = New quiz
web-learn-creer-quiz = Create a quiz
web-learn-commencer-questions =
    Start ({ $n ->
        [one] { $n } question
       *[other] { $n } questions
    })
web-learn-portee-discussion = Discussion scope
web-learn-note = This note
web-learn-toutes-notes = All notes
web-learn-discussions-precedentes = Previous conversations
web-learn-discussions = Conversations…
web-learn-historique = History
web-learn-posez-question-notes-assistant = Ask a question about your notes: the assistant cites the notes it uses and asks for your approval before acting.
web-learn-recherche-notes = Searching your notes
web-learn-autoriser = Allow
web-learn-refuser = Deny
web-learn-note-citee = Cited note
web-learn-quota-messages-atteint = Message quota reached
web-learn-question-2 = Your question…
web-learn-message = Message
web-learn-envoyer = Send
web-learn-learn = Learn
web-learn-utilisation-ia = AI usage
web-learn-fermer-learn = Close Learn
web-learn-chargement-learn = Loading Learn…
web-learn-learn-chat-passent-serveur = Learn and chat go through the Dowze Note server: sign in (Settings → Account).
web-learn-se-connecter = Sign in
web-learn-synthese = Summary
web-learn-quiz = Quiz
web-learn-fiches = Flashcards
web-learn-chat = Chat
web-learn-points-cles = Key points
web-learn-actions = Action items
web-learn-completer-mes-notes = Finish my notes
web-learn-fiches-question-reponse-tirees = Question / answer flashcards drawn from the note, added to its study cards.
web-learn-fiches-2 =
    { $card_count ->
        [one] { $card_count } flashcard
       *[other] { $card_count } flashcards
    } in “{ $deck_name }”
web-learn-cours-synchronisation = {" "}(syncing)
web-learn-reviser = Review
web-learn-creer-fiches = Create flashcards

# web : pdfimport
web-pdfimport-pdf-illisible = Unreadable PDF: { $e }
web-pdfimport-pdf-illisible-aucune-page = Unreadable PDF: no pages
web-pdfimport-modele-inconnu = unknown template
web-pdfimport-modele-vide = empty template
web-pdfimport-page-inconnue = unknown page
web-pdfimport-pages-ajoutees =
    { $n ->
        [one] { $n } page added
       *[other] { $n } pages added
    } ({ $file_name }).
web-pdfimport-insertion-impossible = Insertion failed: { $e }

# web : pdfworker
web-pdfworker-worker-pdf-indisponible = PDF worker unavailable
web-pdfworker-worker-pdf-interrompu = PDF worker interrupted
web-pdfworker-apercu-vide = empty preview
web-pdfworker-stockage-indisponible = storage unavailable
web-pdfworker-document-pdf-absent = PDF document missing
web-pdfworker-page-vide = empty page

# web : persist
web-persist-echec-requete-indexeddb = IndexedDB request failed
web-persist-transaction-indexeddb-echec = IndexedDB transaction failed
web-persist-transaction-indexeddb-annulee-quota = IndexedDB transaction aborted (quota?)
web-persist-indexeddb-indisponible = IndexedDB unavailable

# web : present
web-present-presentation-impossible = Cannot present
web-present-navigateur-bloque-fenetre-presentation = The browser blocked the presentation window (pop-ups).
web-present-presentation-deplacez-fenetre-autre = Presentation: move the window to the other screen (Esc to stop).
web-present-presentation-autre-ecran-echap = Presenting on the other screen (Esc to stop).
web-present-presentation-seul-ecran-detecte = Presentation: only one screen detected; the window stays here.
web-present-document = no document
web-present-encre-presentation = Dowze Note — presentation
web-present-body = no body

# web : recognize
web-recognize-worker-reconnaissance-indisponible = recognition worker unavailable
web-recognize-worker-interrompu = worker interrupted
web-recognize-formule-non-lue = formula not read
web-recognize-selection-ne-contient-ecriture = The selection contains no handwriting
web-recognize-conversion-maths-serveur-connectez = Math conversion by the server: sign in (Settings → Account), or turn on the local model (Settings → Handwriting & drawing).
web-recognize-conversion-impossible = conversion failed
web-recognize-rien-ete-reconnu = Nothing was recognised
web-recognize-ecriture-convertie-texte = Handwriting converted to text.
web-recognize-formule-convertie-latex-modifiable = Formula converted (editable LaTeX).
web-recognize-graphique-cree = Graph created.
web-recognize-texte-reconnu-page-il =
    Text recognised in { $n ->
        [one] { $n } page
       *[other] { $n } pages
    }: it is now searchable.
web-recognize-image-absente = missing image
web-recognize-reconnaissance-ecriture = Handwriting recognition
web-recognize-convertir-ecriture-texte-chercher = Convert handwriting to text, search handwriting and scanned PDFs. Open PP-OCRv5 models run in the browser (≈ 21 MB, downloaded once).
web-recognize-langue-ecriture = Handwriting language
web-recognize-recherche-ecriture = Handwriting search
web-recognize-pages-reconnues-repos-fois = Pages recognised when idle, one at a time.
web-recognize-modeles-presents-cet-appareil = Models present on this device.
web-recognize-modele-ecriture-present-detecteur = Handwriting model present; detector (OCR) still to download.
web-recognize-modeles-non-telecharges = Models not downloaded.
web-recognize-telechargement-mo-fichiers =
    Downloading… { $v0 } MB ({ $files ->
        [one] { $files } file
       *[other] { $files } files
    })
web-recognize-telechargement-impossible = Download failed: { $e }
web-recognize-telecharger-21-mo = Download (≈ 21 MB)
web-recognize-conversion-maths-appareil = On-device math conversion
web-recognize-modele-pix2text-120-mo = Pix2Text model (≈ 120 MB). Otherwise the formula is read by the Dowze Note server (account required).
web-recognize-modele-maths-indisponible = Math model unavailable: { $e }
web-recognize-telechargement-modele-reconnaissance-mo = Downloading the recognition model… { $v0 } MB
web-recognize-reconnaissance = Recognising…
web-recognize-bornes-ecrivez-min-max = Bounds “{ $s }”: write “min ; max”
web-recognize-ecrivez-moins-fonction-exemple = Write at least one function (for example “x^2” or “y = sin x”).
web-recognize-deux-fonctions-plus = Two functions at most.
web-recognize-modifier-graphique = Edit graph
web-recognize-graphique = Graph
web-recognize-fonction = Function
web-recognize-seconde-fonction-facultative = Second function (optional)
web-recognize-g-x-sin-x = g(x) = sin x
web-recognize-quadrillage = {" "}Grid
web-recognize-points-remarquables = {" "}Key points
web-recognize-graduations = {" "}π ticks
web-recognize-placer = Place

# web : services
web-services-services-indisponibles-module-non = Services unavailable (module not loaded).
web-services-module-services-non-charge = services module not loaded

# web : text
web-text-occupe = busy
web-text-lien-non-pris-charge = Link not supported.

# web : transcribe
web-transcribe-aucune-parole-detectee = No speech detected
web-transcribe-audio-illisible-serveur = Audio unreadable by the server
web-transcribe-quota-transcription-epuise = Transcription quota used up
web-transcribe-serveur-pu-transcrire-cet = The server could not transcribe this recording
web-transcribe-serveur-occupe-reessayez-plus = Server busy: try again later
web-transcribe-echec-transcription = Transcription failed
web-transcribe-echec-transcription-2 = Transcription failed ({ $c })
web-transcribe-serveur-injoignable = Server unreachable
web-transcribe-note-absente-serveur-attendez = Note not on the server yet: wait for sync to finish
web-transcribe-erreur-serveur = Server error ({ $status })
web-transcribe-connectez-vous-compte-encre = Sign in to an Dowze Note account (Settings → Account) to transcribe with the server.
web-transcribe-audio-enregistrement-introuvable-cet = Recording audio not found on this device.
web-transcribe-compte-deconnecte = Account signed out
web-transcribe-reponse-serveur-illisible = Unreadable server response
web-transcribe-delai-depasse = Timed out
web-transcribe-transcription-terminee-aucune-parole = Transcription finished: no speech detected.
web-transcribe-transcription-terminee-segments =
    Transcription finished ({ $n ->
        [one] { $n } segment
       *[other] { $n } segments
    }).
web-transcribe-transcription-copiee = Transcript copied.
web-transcribe-transcriptions = Transcripts
web-transcribe-transcription = Transcript
web-transcribe-langue-transcription = Transcription language
web-transcribe-copier-toute-transcription = Copy the whole transcript
web-transcribe-rechercher-transcription = Search the transcript
web-transcribe-resultats = Results
web-transcribe-aucun-passage-trouve = No passage found
web-transcribe-file-serveur = Queued on the server…
web-transcribe-transcription-cours = Transcribing…
web-transcribe-lire-partir = Play from { $time_label }

# web : dialogs
web-dialogs-supprimer-definitivement-note = Permanently delete this note?
web-dialogs-supprimer-definitivement-notes =
    Permanently delete { $len ->
        [one] { $len } note
       *[other] { $len } notes
    }?
web-dialogs-action-definitive-note-fichiers = This cannot be undone: the note and its files will be erased from this device.
web-dialogs-supprimer-definitivement = Delete permanently
web-dialogs-supprimee-definitivement = Permanently deleted.
web-dialogs-supprimer = Delete “{ $title }”?
web-dialogs-sous-dossiers-sont-supprimes =
    Its subfolders are deleted and { $n ->
        [one] { $n } note goes
       *[other] { $n } notes go
    } to Recently deleted (30 days).
web-dialogs-dossier-sous-dossiers-sont = The folder and its subfolders are deleted.
web-dialogs-supprimer-2 = Delete
web-dialogs-vider-supprimees-recemment = Empty Recently deleted?
web-dialogs-toutes-notes-corbeille-seront = All notes in the trash will be permanently erased from this device.
web-dialogs-vider = Empty
web-dialogs-corbeille-videe = Trash emptied.
web-dialogs-passer-disposition-paginee = Switch to paged layout?
web-dialogs-contenu-suit-marges-limites = Content follows page margins and edges. Anything outside is hidden, but nothing is lost.
web-dialogs-continuer-paginee = Continue in paged
web-dialogs-disposition-paginee-appliquee = Paged layout applied.
web-dialogs-passer-disposition-sans-pages = Switch to pageless layout?
web-dialogs-plus-limites-page-contenu = No more page edges: content may be slightly rearranged, with nothing lost.
web-dialogs-continuer-sans-pages = Continue pageless
web-dialogs-disposition-sans-pages-appliquee = Pageless layout applied.
web-dialogs-renommer-note = Rename note
web-dialogs-titre = Title
web-dialogs-renommer = Rename
web-dialogs-modifier-dossier = Edit folder
web-dialogs-nom = Name
web-dialogs-couleur = Colour
web-dialogs-aucune-couleur = No colour
web-dialogs-emoji-facultatif = Emoji (optional)
web-dialogs-modification-impossible = Edit failed
web-dialogs-deplacer-note = Move note
web-dialogs-deplacer-notes =
    Move { $n ->
        [one] { $n } note
       *[other] { $n } notes
    }
web-dialogs-destination = Destination
web-dialogs-deplacee-non-classees = Moved to Unfiled.
web-dialogs-non-classees = Unfiled
web-dialogs-deplacee = Moved to “{ $t }”.
web-dialogs-ouvrez-note-personnaliser-boite = Open a note to customise the toolbox.
web-dialogs-personnaliser-boite-outils = Customise toolbox
web-dialogs-position = Position
web-dialogs-position-boite-outils = Toolbox position
web-dialogs-haut = Top
web-dialogs-bas = Bottom
web-dialogs-outils-affiches = Shown tools
web-dialogs-monter = Move { $label } up
web-dialogs-descendre = Move { $label } down
web-dialogs-dupliquer = Duplicate { $label }
web-dialogs-masquer = Hide { $label }
web-dialogs-outils-masques = Hidden tools
web-dialogs-afficher = Show { $label }

# web : editor
web-editor-sans-titre = Untitled
web-editor-element-deverrouille =
    { $value ->
        [one] { $value } item unlocked
       *[other] { $value } items unlocked
    }
web-editor-canevas-ecriture = handwriting canvas
web-editor-pages-note-ecrivez-stylet = Note pages. Write with a stylus, mouse or finger; scroll wheel to scroll, ⌘ + wheel to zoom.
web-editor-saisie-texte-zone-selectionnee = Text input for the selected box
web-editor-notes-ouvertes = Open notes
web-editor-fermer-onglet = Close tab { $title }
web-editor-ouvrir-note-k = Open a note (⌘K)
web-editor-ouvrir-note = Open a note
web-editor-panneau-droite-actif = Right pane active
web-editor-panneau-gauche-actif = Left pane active
web-editor-echanger-panneaux = Swap panes
web-editor-echanger-deux-notes-vue = Swap the two notes of the split view
web-editor-echanger = Swap
web-editor-fermer-vue-partagee = Close split view
web-editor-vue-simple = Single view
web-editor-barre-note = Note bar
web-editor-bibliotheque = Library
web-editor-retour-bibliotheque = Back to library
web-editor-masquer-bibliotheque = Hide library
web-editor-afficher-bibliotheque = Show library
web-editor-titre-note = Note title
web-editor-lecture-seule = Read only
web-editor-paginee = Paged
web-editor-sans-pages = Pageless
web-editor-tableau-blanc = Whiteboard
web-editor-pages-p = Pages (⌥⌘P)
web-editor-gestionnaire-pages = Page manager
web-editor-inserer = Insert
web-editor-learn-chat = Learn and chat
web-editor-rechercher-note-f = Search in note (⌘F)
web-editor-rechercher-note = Search in note
web-editor-vue-partagee-ouvrir-autre = Split view: open another note on the right
web-editor-vue-partagee = Split view
web-editor-mode-concentration = Focus mode
web-editor-arreter-presentation = Stop presenting
web-editor-presenter-autre-ecran = Present on another screen
web-editor-presentation = Presentation
web-editor-options-note = Note options
web-editor-plus-options = More options
web-editor-affichage = View
web-editor-disposition = Layout
web-editor-tableau-blanc-infini = Infinite whiteboard
web-editor-niveaux-zoom = Zoom levels
web-editor-reinitialiser-zoom = Reset zoom
web-editor-exporter-pdf = Export as PDF
web-editor-exporter-ntb = Export as .ntb
web-editor-exporter-texte-markdown = Export text (Markdown)
web-editor-exporter-texte-rtf = Export text (RTF)
web-editor-exporter-texte-txt = Export text (TXT)
web-editor-exporter-pages-png = Export pages as PNG
web-editor-exporter-pages-jpeg = Export pages as JPEG
web-editor-impression-impossible-tableau-blanc = A whiteboard cannot be printed: export as PDF.
web-editor-imprimer = Print
web-editor-papier-page = Page paper…
web-editor-inserer-page-modele = Insert a template page…
web-editor-cartes-etude = Study cards
web-editor-personnaliser-boite-outils = Customise toolbox…
web-editor-copie-ouverte = Copy opened.
web-editor-dupliquer = Duplicate
web-editor-reglages-encre = Dowze Note settings
web-editor-canevas-ne-peut-afficher = The canvas cannot be displayed
web-editor-navigateur-ni-webgpu-ni = This browser has neither usable WebGPU nor WebGL 2 (hardware acceleration turned off?).
web-editor-recharger-note = Reload the note
web-editor-quitter-mode-concentration-echap = Leave focus mode (Esc)
web-editor-quitter-concentration = Leave focus
web-editor-telechargement-cours = { $label }: downloading
web-editor-passer-sans-pages = Switch to pageless
web-editor-navigation-pages = Page navigation
web-editor-page-courante = Current page, of { $pages }
web-editor-zoom = Zoom
web-editor-zoom-arriere = Zoom out
web-editor-zoom-reinitialiser-100 = Zoom { $zoom } %: reset to 100 %
web-editor-zoom-avant = Zoom in
web-editor-selection-objets =
    Selection: { $count ->
        [one] { $count } object
       *[other] { $count } objects
    }
web-editor-couper = Cut
web-editor-copier = Copy
web-editor-copie = Copied.
web-editor-coller = Paste
web-editor-grouper = Group
web-editor-degrouper = Ungroup
web-editor-premier-plan = Bring to front
web-editor-avancer = Bring forward
web-editor-avancer-plan = Bring forward one layer
web-editor-reculer = Send backward
web-editor-reculer-plan = Send backward one layer
web-editor-arriere-plan = Send to back
web-editor-verrouiller = Lock
web-editor-verrouiller-clic-droit-page = Lock (right-click the page to unlock)
web-editor-verrouille-clic-droit-page = Locked — right-click the page to unlock.
web-editor-epaisseur-pt = Width { $w } pt
web-editor-rogner = Crop
web-editor-rogner-image = Crop image
web-editor-pivoter = Rotate
web-editor-pivoter-quart-tour = Rotate a quarter turn
web-editor-miroir-horizontal = Flip horizontal
web-editor-miroir-vertical = Flip vertical
web-editor-convertir-encre = Convert to ink
web-editor-convertir-image-encre = Convert image to ink
web-editor-enregistrer-comme-autocollant = Save as sticker
web-editor-convertir-ecriture = Convert handwriting
web-editor-convertir-texte = Convert to text
web-editor-convertir-ecriture-texte = Convert handwriting to text
web-editor-convertir-formule-latex = Convert to formula (LaTeX)
web-editor-convertir-ecriture-formule = Convert handwriting to a formula
web-editor-convertir-graphique = Convert to graph
web-editor-convertir-fonction-ecrite-graphique = Convert the written function to a graph
web-editor-couleur-selection = Selection colour
web-editor-rognage-image = Image crop
web-editor-tirez-poignees-rogner = Drag the handles to crop
web-editor-reinitialiser = Reset

# web : extras
web-extras-ouvrir-droite-vue-partagee = Open on the right (split view)
web-extras-titre-ou-contenu = Title or content…
web-extras-rechercher-note = Search for a note
web-extras-ouvrir-ouvrir-droite-vue = ⏎ open · ⌥⏎ open on the right (split view)
web-extras-notes = Notes
web-extras-ouverte = Open
web-extras-ouvrir-droite = Open on the right
web-extras-ouvrir-droite-2 = Open { $title } on the right
web-extras-modeles-page-appliquent-notes = Page templates apply to paged notes.
web-extras-modele = Template
web-extras-modele-applique = Template “{ $name }” applied
web-extras-modele-impossible = Template failed
web-extras-nouvelle-note-partir-modele = New note from a template
web-extras-inserer-page-modele = Insert a template page
web-extras-orientation = Orientation
web-extras-portrait = Portrait
web-extras-paysage = Landscape
web-extras-modele-2 = Template { $name }
web-extras-pdf-ou-image = PDF or image…
web-extras-image-convertie-encre = Image converted to ink…
web-extras-tableau-3-3 = Table (3 × 3)
web-extras-graphique = Graph…
web-extras-page-modele = Template page…
web-extras-autocollants = Stickers
web-extras-selectionnez-traits-lasso-puis = Select strokes with the lasso, then “Save as sticker”.
web-extras-inserer-autocollant = Insert sticker { $name }
web-extras-autocollant-introuvable = Sticker not found.
web-extras-autocollant = Sticker { $v0 }
web-extras-enregistre-inserer-autocollants = “{ $name }” saved (Insert ▸ Stickers)
web-extras-selectionnez-abord-traits-ou = Select strokes or shapes first.
web-extras-image-encre = Image to ink
web-extras-image-illisible-ou-sans = Unreadable image or no usable lines.
web-extras-aucun-trace-trouve-image = No lines found in the image
web-extras-trait-cree-partir-image =
    { $n ->
        [one] { $n } stroke created
       *[other] { $n } strokes created
    } from the image
web-extras-image-absente-stockage = Image missing from storage.

# web : find
web-find-aucun-resultat = No results
web-find-resultat =
    { $n ->
        [one] { $n } result
       *[other] { $n } results
    }
web-find-precedent = Previous (⇧⏎)
web-find-occurrence-precedente = Previous match
web-find-suivant = Next (⏎)
web-find-occurrence-suivante = Next match
web-find-respecter-casse = Match case
web-find-aa = Aa
web-find-mot-entier = Whole word
web-find-mot = Word
web-find-masquer-remplacement = Hide replace
web-find-remplacer = Replace…
web-find-remplacer-2 = Replace
web-find-fermer-recherche = Close search
web-find-remplacer-3 = Replace with
web-find-tout-remplacer = Replace all
web-find-lien = Link
web-find-adresse = Address
web-find-texte = Text
web-find-retirer-lien = Remove link
web-find-appliquer = Apply
web-find-mise-forme-texte = Text formatting
web-find-gras-b = Bold (⌘B)
web-find-gras = Bold
web-find-italique-i = Italic (⌘I)
web-find-italique = Italic
web-find-souligne-u = Underline (⌘U)
web-find-souligne = Underline
web-find-barre = Strikethrough
web-find-liste-puces = Bulleted list
web-find-liste-numerotee = Numbered list
web-find-cases-cocher = Checkboxes
web-find-taille-pt = Size { $s } pt
web-find-couleur-texte = Text colour
web-find-lien-k = Link (⌘K)
web-find-rechercher-f = Search (⌘F)
web-find-ligne-dessous = Row below
web-find-colonne-droite = Column to the right
web-find-supprimer-ligne = Delete row
web-find-supprimer-colonne = Delete column
web-find-tete = Header
web-find-commandes = Commands
web-find-emojis = Emoji

# web : library
web-library-encre = Dowze Note
web-library-theme-clair = Light theme
web-library-theme-sombre = Dark theme
web-library-passer-theme-clair = Switch to light theme
web-library-passer-theme-sombre = Switch to dark theme
web-library-reglages = Settings (⌘,)
web-library-reglages-2 = Settings
web-library-collections = Collections
web-library-dossiers = Folders
web-library-nouveau-dossier = New folder
web-library-rangez-notes-dossiers = Organise your notes in folders.
web-library-enregistre-cet-appareil = Saved on this device
web-library-hors-ligne-enregistre-cet = Offline — saved on this device
web-library-stockage-persistant = {" "}· persistent storage
web-library-rechercher-titre = Search by title
web-library-rechercher-notes-dossiers = Search notes and folders
web-library-effacer-recherche = Clear search
web-library-recherches-recentes = Recent searches
web-library-retirer = Remove “{ $r }”
web-library-note-deplacee = Note moved.
web-library-deplacement-impossible = Cannot move
web-library-separateur = Divider { $title }
web-library-options-separateur = Divider options { $title }
web-library-deplacement-refuse-profondeur-maximale = Move refused (maximum depth or parent folder).
web-library-replier = Collapse
web-library-deplier = Expand
web-library-nom-dossier = Folder name
web-library-options-dossier = Folder options { $title }
web-library-date-creation = Date created
web-library-date-modification = Date modified
web-library-actions-liste = List actions
web-library-trier-actuellement = Sort (currently: { $sort_label })
web-library-afficher-liste = Show as list
web-library-afficher-grille = Show as grid
web-library-selectionner-notes = Select notes
web-library-importer-pdf-images-ntb = Import (PDF, images, .ntb, .note)
web-library-importer-fichiers = Import files
web-library-nouvelle-note = New note
web-library-autres-creations = More options to create
web-library-dossiers-trouves = Folders found
web-library-creer-note = Create a note
web-library-importer-pdf = Import a PDF
web-library-supprimee-definitivement-j = { $folder } · permanently deleted in { $d } d
web-library-trouve = Found in: { $source }
web-library-note-recuperee-non-classees = Note recovered to Unfiled or its folder.
web-library-recuperer = Recover
web-library-options = Options for “{ $title }”
web-library-notes-selectionnees = Selected notes
web-library-1-note-selectionnee = 1 note selected
web-library-notes-selectionnees-2 =
    { $count ->
        [one] { $count } note selected
       *[other] { $count } notes selected
    }
web-library-tout-selectionner-deselectionner = Select / deselect all
web-library-favori = Favourite
web-library-deplacer = Move
web-library-exporter = Export
web-library-decroissant = descending
web-library-trier = Sort by
web-library-nouveau-tableau-blanc = New whiteboard
web-library-nouvelle-note-avec-papier = New note with paper…
web-library-importer = Import…
web-library-ouvrir = Open
web-library-retirer-favoris = Remove from favourites
web-library-ajouter-favoris = Add to favourites
web-library-deplacer-2 = Move…
web-library-creer = Create
web-library-dossier = Folder
web-library-sujet = Subject
web-library-separateur-2 = Divider
web-library-profondeur-maximale-atteinte-6 = Maximum depth reached (6 levels).
web-library-nouveau-sous-dossier = New subfolder
web-library-nouvelle-note-ici = New note here
web-library-modifier-couleur-emoji = Edit (colour, emoji)…
web-library-importer-ici = Import here…

# web : app
web-app-encre-ouverte-autre-onglet = Dowze Note is open in another tab: this tab is read-only.
web-app-utiliser-ici = Use here
web-app-enregistrement-impossible = Cannot save: { $e }
web-app-nouvelle-version-encre-prete = A new version of Dowze Note is ready.
web-app-mettre-jour = Update
web-app-bienvenue-encre = Welcome to Dowze Note
web-app-prenez-notes-manuscrites-annotez = Take handwritten notes, annotate your PDFs and find everything, even offline.
web-app-ecriture-fluide-stylet-souris = Smooth writing with a stylus, mouse or finger
web-app-import-pdf-images-notes = Import PDFs, images and .ntb / .note notes
web-app-notes-restent-cet-appareil = Your notes stay on this device (no account needed)
web-app-commencer = Get started
web-app-comptes-synchronisation-arriveront-avec = Sign in to an Dowze Note account from Settings to sync your notes.
web-app-deposez-importer-pdf-images = Drop to import (PDF, images, .ntb, .note)

# web : pages
web-pages-vierge = Blank
web-pages-lignes = Lined
web-pages-carreaux = Grid
web-pages-points = Dotted
web-pages-lettre-us = US Letter
web-pages-legal-us = US Legal
web-pages-page = Page { $v0 }
web-pages-page-pdf = , PDF page { $p }
web-pages-page-affichee = , page shown
web-pages-pages = Pages
web-pages-fermer-gestionnaire-pages = Close page manager
web-pages-pages-note-alt-fleches = Note pages (Alt + arrows to move)
web-pages-pdf-p = PDF p. { $p }
web-pages-retirer-signet-page = Remove bookmark from page { $v0 }
web-pages-ajouter-signet-page = Bookmark page { $v0 }
web-pages-faire-pivoter-page = Rotate page { $v0 }
web-pages-inserer-page-apres-page = Insert a page after page { $v0 }
web-pages-inserer-page-apres = Insert a page after
web-pages-dupliquer-page = Duplicate page { $v0 }
web-pages-supprimer-page = Delete page { $v0 }
web-pages-page-supprimee-z-annuler = Page deleted (⌘Z to undo).
web-pages-ajouter-page = Add a page
web-pages-modele = Template…
web-pages-papier = Paper…
web-pages-papier-page = Page paper
web-pages-papier-2 = Paper
web-pages-format = Size
web-pages-appliquer-toutes-pages = Apply to all pages
web-pages-utiliser-nouvelles-notes = Use for new notes
web-pages-creer-note = Create note

# web : settings
web-settings-cours-reunions-venir-note = Upcoming classes and meetings, a note ready for each, reminders, syllabus import.
web-settings-ouvrir-calendrier = Open calendar
web-settings-archive-bibliotheque = Library archive
web-settings-toutes-notes-ntb-dossiers = All notes (.ntb), folders and recordings in one zip file; restoring keeps notes already present.
web-settings-exporter-bibliotheque = Export library
web-settings-restaurer-archive = Restore an archive…
web-settings-theme = Theme
web-settings-clair = Light
web-settings-sombre = Dark
web-settings-systeme = System
web-settings-papier-nouvelles-notes = Paper for new notes
web-settings-format-pages = Page size
web-settings-titre-date = Dated title
web-settings-note-13-nov-2026 = “Note of 13 Nov 2026” instead of “Untitled note”.
web-settings-bibliotheque-cote-note = Library next to the note
web-settings-grand-ecran = On large screens.
web-settings-formes-parfaites = Perfect shapes
web-settings-tracer-puis-maintenir-forme = Draw then hold: the shape is redrawn.
web-settings-lignes-droites = Straight lines
web-settings-tracer-puis-maintenir-redresse = Draw then hold to straighten the stroke.
web-settings-prediction-trait = Stroke prediction
web-settings-reduit-retard-percu-encre = Reduces the perceived lag of ink behind the tip.
web-settings-ecrire-avec-souris-ou = Write with mouse or finger
web-settings-sinon-seul-stylet-ecrit = Otherwise only the stylus writes; mouse and finger scroll.
web-settings-stabilisation-defaut = Default stabilisation
web-settings-aucune = None
web-settings-faible = Low
web-settings-moyenne = Medium
web-settings-forte = High
web-settings-affichage-notes = Notes view
web-settings-grille = Grid
web-settings-liste = List
web-settings-effacer = Erase
web-settings-notes-supprimees-restent-30 = Deleted notes stay 30 days in Recently deleted, then are erased.
web-settings-1-note-trouve-actuellement = 1 note is there right now.
web-settings-notes-trouvent-actuellement =
    { $n ->
        [one] { $n } note is there right now.
       *[other] { $n } notes are there right now.
    }
web-settings-ouvrir-supprimees-recemment = Open Recently deleted
web-settings-sections-reglages = Settings sections
web-settings-fermer-reglages = Close settings
web-settings-stockage = Storage
web-settings-utilise-mo-go-disponibles = Used: { $v0 } MB of { $v1 } GB available.
web-settings-stockage-persistant-accorde-navigateur = Persistent storage granted: the browser will not erase it to free space.
web-settings-stockage-persistant-non-accorde = Persistent storage not granted: install Dowze Note (PWA) to ask again.
web-settings-hayro-web-worker = hayro, in a Web Worker
web-settings-encre-web = Dowze Note { $v0 } (Web)
web-settings-coquille-dioxus-web-canevas = Dioxus web shell, nb-render canvas (wgpu), nb-text text, nb-pdf PDF ({ $pdf }), nb-store storage (IndexedDB).
web-settings-mesures-session = Session measurements: { $lat }
web-settings-licences = Licences
web-settings-icones-lucide-isc-polices = Lucide icons (ISC). Inter, JetBrains Mono, Noto Sans Arabic and Hebrew fonts (SIL OFL 1.1). Engines: wgpu, lyon, parley, hayro, krilla (MIT / Apache-2.0).
web-settings-synchronisation-ne-tourne-que = Sync only runs in the tab where Dowze Note is open for editing.
web-settings-statut = Status
web-settings-op-attente-envoi =
    { $pending_ops ->
        [one] { $pending_ops } op waiting to be sent
       *[other] { $pending_ops } ops waiting to be sent
    }
web-settings-presents = Present:{" "}
web-settings-serveur = Server
web-settings-jeton-acces = Access token
web-settings-synchronisation-desactivee = Sync turned off
web-settings-synchronisation-configuree = Sync configured
web-settings-desactiver = Turn off
web-settings-compte-encre = Dowze Note account
web-settings-compte = Account
web-settings-apparence = Appearance
web-settings-editeur-notes = Note editor
web-settings-ecriture-dessin = Handwriting and drawing
web-settings-synchronisation = Sync
web-settings-supprimees-recemment = Recently deleted
web-settings-propos = About
web-settings-serveur-notes-compte-apparaissent = Server { $srv } · account notes appear in the library and sync when opened.
web-settings-mode-local = Local mode
web-settings-encre-fonctionne-sans-compte = Dowze Note works without an account: your notes are saved in this browser (IndexedDB) and stay available offline.
web-settings-lien-connexion-envoye-adresse = A sign-in link is sent to your address; open it in this browser. Sync then turns on by itself.
web-settings-envoi-lien-impossible = Cannot send the link

# web : study
web-study-cartes-importees = Cards imported
web-study-revision = Review
web-study-revision-2 = Review · { $deck_name }
web-study-terminer-seance = End session
web-study-revisee-restante =
    { $done } reviewed · { $remaining } left
web-study-seance-terminee-bravo = Session finished. Well done!
web-study-afficher-reponse-espace = Show answer (Space)
web-study-difficulte = Difficulty
web-study-revoir = Again
web-study-difficile = Hard
web-study-correct = Good
web-study-facile = Easy
web-study-fermer-cartes-etude = Close study cards
web-study-cartes-nouvelles-cours-revoir =
    { $cards ->
        [one] { $cards } card
       *[other] { $cards } cards
    } · { $new } new · { $learning } learning · { $review } to review
web-study-aucun-paquet-note = No deck in this note.
web-study-nouveau-paquet = New deck
web-study-nom-nouveau-paquet = New deck name
web-study-retour-paquets = Back to decks
web-study-reactiver = Reactivate
web-study-suspendre = Suspend
web-study-reactiver-carte = Reactivate card
web-study-suspendre-carte = Suspend card
web-study-supprimer-carte = Delete card
web-study-recto = Front
web-study-recto-nouvelle-carte = Front of the new card
web-study-verso = Back
web-study-verso-nouvelle-carte = Back of the new card
web-study-ajouter-carte = Add card
web-study-exporter-csv = Export as CSV
web-study-supprimer-paquet = Delete deck

# web : toolbox
web-toolbox-boite-outils = Toolbox
web-toolbox-annuler-z = Undo (⌘Z)
web-toolbox-retablir-z = Redo (⇧⌘Z)
web-toolbox-retablir = Redo
web-toolbox-couleur-prise = Colour picked: { $to_hex }
web-toolbox-pipette-touchez-couleur-page = Eyedropper: tap a colour on the page.
web-toolbox-touchez-page-creer-zone = Tap the page to create a text box. Tap an existing box to edit it.
web-toolbox-reglages = Settings: { $label }
web-toolbox-couleurs = Colours
web-toolbox-couleurs-recentes = Recent colours
web-toolbox-palette-compacte = Compact palette
web-toolbox-plus-couleurs = More colours
web-toolbox-palette-etendue = Extended palette
web-toolbox-palette = Palette
web-toolbox-hex = Hex
web-toolbox-code-hexadecimal-invalide-6 = Invalid hex code (6 characters).
web-toolbox-pipette = Eyedropper
web-toolbox-pipette-prendre-couleur = Eyedropper: pick a colour
web-toolbox-epaisseur = Width
web-toolbox-cran = Step { $step_label }
web-toolbox-style = Style
web-toolbox-style-trait = Stroke style
web-toolbox-pression = Pressure
web-toolbox-fixe = Fixed
web-toolbox-tirets = Dashes
web-toolbox-stabilisation = Stabilisation
web-toolbox-plateau-styles = Style tray
web-toolbox-plateau = Tray
web-toolbox-style-deja-present-ou = Style already present or tray full (8).
web-toolbox-retirer-style = Remove style { $v0 }
web-toolbox-type-gomme = Eraser type
web-toolbox-trait-entier = Whole stroke
web-toolbox-partielle = Partial
web-toolbox-taille = Size
web-toolbox-cran-12 = Step { $v0 } of 12
web-toolbox-mode-selection = Selection mode
web-toolbox-main-levee = Freehand
web-toolbox-rectangle = Rectangle
web-toolbox-entourez-objets-puis-glissez = Circle objects, then drag the inside to move them.
web-toolbox-forme = Shape
web-toolbox-remplissage = Fill
web-toolbox-astuce-avec-stylo-tracez = Tip: with the pen, draw a shape then hold to make it perfect.
web-toolbox-image-ou-pdf = Image or PDF…
web-settings-langue = Language
web-settings-langue-navigateur = Browser language

# web : live
web-live-transcription-direct = Live transcription
web-live-en-direct = Live
web-live-connexion = Connecting to live transcription…
web-live-interrompue = Live transcription interrupted ({ $reason })
web-live-enregistree =
    Live transcript saved ({ $n ->
        [one] { $n } segment
       *[other] { $n } segments
    }).

## Desktop shell (apps/dowze-note-desktop), keys `desktop-<module>-…`; subscription (screen 43).
desktop-billing-per-month = / month
desktop-billing-per-year = / year
desktop-billing-price-at-checkout = Price shown at checkout
desktop-billing-link-unknown = Unrecognised payment link.
desktop-billing-browser-opened = Checkout opened in your browser.
desktop-billing-error-other = Purchase failed ({ $code }).
desktop-billing-hidden = This feature is turned off by your organisation.
desktop-billing-quota-title = Limit reached
desktop-billing-upgrade-body = Pick the plan that suits you: you pay in your browser and the plan is active as soon as you come back.
desktop-billing-free-desc = Basic features with { $limit } editable notes, without sync or automatic backup.
desktop-billing-free-desc-unlimited = Limited access to advanced features.
desktop-billing-opening-checkout = Opening checkout…
desktop-billing-verifying = Verifying your purchase…
desktop-billing-refreshing = Refreshing your plan…
desktop-billing-bullets-notes = Unlimited notes | Sync and backup | Handwriting search
desktop-billing-bullets-study = Everything in Notes | AI summaries, quizzes and cards | Recording transcription
desktop-billing-bullets-study-max = Everything in the recommended plan | No monthly AI cap | Live transcription | Chat with your whole library
desktop-billing-welcome-notes = Your notes are now unlimited, synced and backed up.
desktop-billing-welcome-study = Summaries, quizzes, cards and transcripts are ready: open a note to start.
desktop-billing-welcome-study-max = All of Dowze Note's AI with no monthly cap, including live transcription.
desktop-billing-welcome-generic = Your new plan is active on all your devices.
desktop-billing-cap-generic = This feature isn't included in your current plan.
desktop-billing-cap-ai-chat = Chatting with your notes is included in the Study plans.
desktop-billing-cap-ai-summaries = AI summaries are included in the Study plans.
desktop-billing-cap-ai-study = AI quizzes and cards are included in the Study plans.
desktop-billing-cap-ai-realtime-notes = "Finish my notes" is included in the Study plans.
desktop-billing-cap-live-transcription = Live transcription is included in the Study Max plan.
desktop-billing-cap-youtube-import = Learning from YouTube videos is included in the Study plans.
desktop-billing-cap-link-sharing = Link sharing needs a paid plan.
desktop-billing-cap-live-collaboration = Live collaboration needs a paid plan.

# web : a11y (accessibility, phase 7)
web-a11y-aller-contenu = Skip to content
web-a11y-editeur-note = Note editor
web-a11y-plan-note = Note outline
web-a11y-texte-note = Note text
web-a11y-page = Page { $n }
web-a11y-page-courante = (current page)
web-a11y-page-pdf = (PDF page)
web-a11y-page-signet = (bookmarked)
web-a11y-aller-page = Show this page
web-a11y-traits =
    { $n ->
        [one] { $n } handwritten stroke.
       *[other] { $n } handwritten strokes.
    }
web-a11y-ecriture-reconnue = Recognised handwriting:
web-a11y-ecriture-non-reconnue = Handwriting not recognised yet (Settings → Handwriting and drawing → Recognition).
web-a11y-ajouter-bloc-texte = Add a text block
web-a11y-bloc-texte-ajoute = Text block added: type your text, Esc to finish.
web-a11y-modifier = Edit
web-a11y-modifier-bloc = Edit — { $text }
web-a11y-objets-page = Objects on the page
web-a11y-objet-texte = Text block: { $text }
web-a11y-objet-image = Image
web-a11y-objet-forme = Shape
web-a11y-objet-formule = Formula: { $latex }
web-a11y-objet-tableau = Table
web-a11y-objet-enregistrement = Audio recording
web-a11y-objet-selectionne = Object selected on the canvas.
web-a11y-sans-titre = Untitled
web-a11y-resume-note = Note “{ $title }”, { $pages ->
        [one] { $pages } page
       *[other] { $pages } pages
    }, page { $page } shown; { $strokes ->
        [one] { $strokes } stroke
       *[other] { $strokes } strokes
    }, { $objects ->
        [one] { $objects } object
       *[other] { $objects } objects
    }. Press Tab to reach the note outline, which reads the text and lists the objects.
web-a11y-synchronisation = Sync: { $status }
web-a11y-synchronisation-erreur = Sync error: { $error }
web-a11y-enregistrement-demarre = Recording started
web-a11y-enregistrement-pause = Recording paused
web-a11y-enregistrement-arrete = Recording stopped
web-a11y-raccourcis-clavier = Keyboard shortcuts
web-a11y-raccourcis-general = General
web-a11y-raccourcis-editeur = Editor
web-a11y-raccourcis-audio = Audio
web-a11y-raccourcis-lettres-canevas = Single-letter shortcuts (tools) only work when the canvas has focus.
web-a11y-raccourci-nouvelle-note = New note
web-a11y-raccourci-ouvrir-note = Open a note
web-a11y-raccourci-rechercher = Search (library or note)
web-a11y-raccourci-reglages = Settings
web-a11y-raccourci-aide = This list of shortcuts
web-a11y-raccourci-echap = Close the dialog, menu or selection
web-a11y-raccourci-tab = Move to the next or previous control
web-a11y-raccourci-fleches-barres = Move within a toolbar or menu
web-a11y-raccourci-annuler = Undo · redo
web-a11y-raccourci-tout-selectionner = Select everything on the page
web-a11y-raccourci-copier = Copy · cut · paste
web-a11y-raccourci-dupliquer = Duplicate the selection
web-a11y-raccourci-grouper = Group · ungroup
web-a11y-raccourci-outil-numero = Pick a toolbox tool by its position
web-a11y-raccourci-zoom = Zoom in · out · 100 %
web-a11y-raccourci-imprimer = Print · present
web-a11y-raccourci-pages = Previous · next page
web-a11y-raccourci-defiler = Scroll the note (canvas)
web-a11y-raccourci-supprimer = Delete the selection
web-a11y-raccourci-espace = Hold to pan the view
web-a11y-raccourci-lettres = Tools: pen, highlighter, eraser, text…
web-a11y-raccourci-enregistrer = Start · stop recording
web-a11y-raccourci-lecture = Play · pause
web-a11y-raccourci-sauter = Back · forward 10 s
web-a11y-touche-echap = Esc
web-a11y-touche-espace = Space
web-a11y-touche-suppr = Delete
web-a11y-touches-pages = Page Up · Page Down

## Coquille de bureau : reconnaissance, étude, bibliothèque, audio
desktop-recognize-langue-globale = Global language
desktop-recognize-ecriture-reconnaissance = Handwriting and recognition
desktop-recognize-reconnaissance-ecriture-n-pas-incluse = Handwriting recognition isn't included in this version.
desktop-recognize-aucun-moteur-ecriture-telechargez-modele = No handwriting engine: download the PP-OCRv5 model below.
desktop-recognize-langue-ecriture = HANDWRITING LANGUAGE
desktop-recognize-defaut = Default
desktop-recognize-convertir-formules-latex = Convert formulas to LaTeX
desktop-recognize-indexer-ecriture-documents = Index handwriting and documents
desktop-recognize-indexation-tourne-repos-rend-ecriture = Indexing runs while the app is idle and makes handwriting, scanned PDFs and images searchable.
desktop-recognize-modeles = MODELS
desktop-recognize-telecharges-demande-cache-encre-jamais = Downloaded on demand into Dowze Note's cache; never bundled with the app.
desktop-recognize-installe = Installed
desktop-recognize-modele-installe = Model installed.
desktop-recognize-nouveau-graphe = New graph
desktop-recognize-modifier-graphe = Edit graph
desktop-recognize-fonctions = FUNCTIONS
desktop-recognize-bornes = RANGES
desktop-recognize-axe-x-automatique = Automatic x-axis
desktop-recognize-x = x from / to
desktop-recognize-axe-y-automatique = Automatic y-axis
desktop-recognize-y = y from / to
desktop-recognize-affichage = DISPLAY
desktop-recognize-courbes-seules-sans-axes = Curves only (no axes)
desktop-recognize-axe-x = x-axis
desktop-recognize-etiquette = label
desktop-recognize-axe-y = y-axis
desktop-recognize-apercu = PREVIEW
desktop-recognize-apercu-graphe = Graph preview
desktop-recognize-points-remarquables = KEY POINTS
desktop-learn-passez-offre-superieure-continuer = Upgrade your plan to continue.
desktop-learn-fonction-non-incluse-offre = Not included in your plan.
desktop-learn-fermer-etude = Close study
desktop-learn-fonctions-etude-ia-passent-serveur = AI study features go through the Dowze Note server. Enter its address in Settings › Sync.
desktop-learn-ouvrir-reglages = Open settings
desktop-learn-bonne-reponse = , correct answer
desktop-learn-reponse-incorrecte = , wrong answer
desktop-learn-explication-cours = Explaining…
desktop-learn-explication = EXPLANATION
desktop-learn-precedent = Previous
desktop-learn-continuer = Continue
desktop-learn-parfait = Perfect!
desktop-learn-bien-joue = Well done!
desktop-learn-continuez-reviser = Keep studying
desktop-learn-resume-note-ses-points-cles = A summary of the note, its key points and the action items.
desktop-learn-points-cles = KEY POINTS
desktop-learn-faire = TO DO
desktop-learn-questions-choix-multiple-vous-tester = Multiple-choice questions to test yourself (at least 250 words).
desktop-learn-fiches-recto-verso-generees-depuis = Two-sided flashcards generated from the note and added to its study cards.
desktop-learn-ouvrir-cartes-etude = Open study cards
desktop-learn-reunit-notes-transcription-enregistrement-notes = Combines your notes and the recording's transcript into complete notes; your own text stays in bold.
desktop-learn-completer = Finish
desktop-learn-discuter-avec-notes = Chat with your notes
desktop-learn-posez-question-note-toute-bibliotheque = Ask a question about this note or your whole library.
desktop-learn-cours = In progress…
desktop-learn-renvoyer = Resend
desktop-learn-discussion = Chat
desktop-learn-conversations = Conversations
desktop-learn-fermer-discussion = Close chat
desktop-learn-discussion-passe-serveur-encre-indiquez = Chat goes through the Dowze Note server. Enter its address in Settings › Sync.
desktop-learn-aucune-conversation = No conversations.
desktop-learn-supprimer-conversation = Delete conversation
desktop-learn-posez-question-toute-bibliotheque = Ask a question about your whole library.
desktop-learn-posez-question-note = Ask a question about this note.
desktop-learn-assistant-repond-partir-notes-demande = The assistant answers from your notes and asks for your permission before acting.
desktop-learn-limite-usage-ia-atteinte = AI usage limit reached
desktop-learn-quota-discussions-epuise-periode = You've used up your chat quota for this period.
desktop-learn-envoi-cours = , uploading
desktop-learn-echec = , failed
desktop-learn-envoi = Sending…
desktop-learn-joindre-image-4-plus = Attach an image (up to 4)
desktop-learn-limite-usage-atteinte = Usage limit reached
desktop-learn-demandez-notes = Ask your notes…
desktop-learn-arreter-reponse = Stop the answer
desktop-library-modifier-dossier = Edit folder…
desktop-library-inserer-dossier = Insert a folder
desktop-library-inserer-sujet = Insert a subject
desktop-library-barre-laterale-bibliotheque = Library sidebar
desktop-library-favorite = , favourite
desktop-library-deplacer-vers = Move to…
desktop-library-exporter = Export…
desktop-library-terminer-selection = Done selecting
desktop-library-discuter-avec-toute-bibliotheque = Chat with your whole library
desktop-library-nouvelle-note-avec-enregistrement = New note with recording
desktop-library-nouveau = New
desktop-library-nouvelle-note-depuis-modele = New note from a template…
desktop-library-importer-fichier = Import a file
desktop-library-notes-sont-supprimees-definitivement-apres = Notes are permanently deleted after 30 days.
desktop-library-vider-corbeille = Empty trash
desktop-library-dossiers = FOLDERS
desktop-library-aucune-note-selectionnee = No notes selected
desktop-library-tout-deselectionner = Deselect all
desktop-library-ordre-croissant = Ascending
desktop-library-ordre-decroissant = Descending
desktop-audio-extra-niveau-micro = Microphone level
desktop-audio-extra-niveau-son-ordinateur = Computer audio level
desktop-audio-extra-enregistrer = RECORD
desktop-audio-extra-micro = Microphone
desktop-audio-extra-son-ordinateur = Computer audio
desktop-audio-extra-visioconference-video = Video call, video
desktop-audio-extra-micro-ordinateur = Microphone + computer
desktop-audio-extra-reunion-voix-celle-autres = Meeting: your voice and everyone else's
desktop-audio-extra-acces-son-ordinateur-refuse = Access to computer audio was denied.
desktop-audio-extra-ouvrir-reglages-systeme = Open System Settings
desktop-audio-extra-sources = SOURCES
desktop-audio-extra-ordinateur = Computer
desktop-audio-extra-gain-micro = Microphone gain
desktop-audio-extra-gain-ordinateur = Computer gain
desktop-audio-extra-gain-son-ordinateur = Computer audio gain
desktop-audio-extra-j-utilise-ecouteurs = I'm using headphones
desktop-audio-extra-voix-n-jamais-attenuee = Your voice is never lowered.
desktop-audio-extra-sans-ecouteurs-micro-attenue-quand = Without headphones, your microphone is lowered while the computer is playing sound (prevents echo).
desktop-audio-extra-pret = , ready
desktop-audio-extra-equilibre = balanced
desktop-audio-extra-precis = accurate
desktop-audio-extra-pret-utilise = Ready · in use
desktop-audio-extra-modeles-transcription = Transcription models
desktop-audio-extra-transcription-se-fait-cet-ordinateur = Transcription runs on this computer. Models are downloaded the first time they're used into Dowze Note's cache (never sent anywhere); the bigger the model, the more accurate and slower it is.
desktop-audio-extra-transcrit = Transcribed
desktop-audio-extra-transcription-indisponible-version = Transcription isn't available in this version.
desktop-audio-extra-modeles = Models…
desktop-audio-extra-pas-moteur-cet-appareil-transcription = No engine on this device: transcription goes through the server.
desktop-audio-extra-direct = LIVE
desktop-audio-extra-transcription-direct-interrompue = Live transcription stopped
desktop-audio-extra-aucun-passage-trouve = No passages found.
desktop-audio-extra-aucun-enregistrement-transcrire-note = No recordings to transcribe in this note.
desktop-audio-extra-relancer = Retry
desktop-settings-language = Language
desktop-settings-language-hint = The interface language applies right away to every window.

## Bureau : application, éditeur, calendrier, abonnement
desktop-app-outils-boite = Toolbox tools
desktop-app-outils-masques = HIDDEN TOOLS
desktop-app-titre-dossier = Folder title
desktop-app-emoji = Emoji
desktop-app-facultatif-remplace-couleur = (optional, replaces the colour)
desktop-app-papier-format = Paper and size
desktop-app-page-courante = Current page
desktop-app-passer-tableau-blanc = Switch to whiteboard?
desktop-app-contenu-suivra-marges-limites-pages = Content will follow page margins and edges. Anything outside will be hidden, but recoverable.
desktop-app-limites-page-disparaissent-contenu-peut = Page edges disappear. Content may be slightly rearranged; nothing is lost.
desktop-app-note-devient-surface-infinie = The note becomes an infinite canvas.
desktop-app-glissez-poignee-reordonner-dupliquez-stylo = Drag the handle to reorder. Duplicate a pen to keep two settings; hide tools you rarely use. ⌘1…⌘9 follow this order.
desktop-app-pdf = PDF
desktop-app-note-encre-notability-ntb = Dowze Note / Notability note (.ntb)
desktop-app-images-png = PNG images
desktop-app-images-jpeg = JPEG images
desktop-app-texte-note-zones-corps-tableaux = Note text (boxes, body, tables, formulas)
desktop-app-markdown = Markdown
desktop-app-rtf = RTF
desktop-app-rechercher-note = Search for a note…
desktop-app-ouvrir-ici = Open here
desktop-app-ajouter-page-depuis-modele = Add a page from a template
desktop-app-format-celui-reglages = Size: the one in Settings
desktop-app-connexion-reussie = Connected
desktop-app-demande-refusee = Request declined
desktop-app-application-non-verifiee-n-autorisez = Unverified app: only allow it if you trust it.
desktop-app-creer-notes-accorde = Create notes (granted)
desktop-app-ne-pourra-rien-creer-modifier = Won't be able to create, edit or delete anything
desktop-app-autoriser-aussi-creation-notes = Also allow creating notes
desktop-app-annuler-revenir-arriere = Cancel and go back
desktop-app-signalement-aide-ameliorer-reponses-ia = Your report helps improve AI answers. An excerpt of the answer is sent for review.
desktop-app-motif = REASON
desktop-app-commentaire-facultatif = Comment (optional)
desktop-app-importer-video-youtube = Import a YouTube video
desktop-app-encre-cree-note-avec-transcription = Dowze Note creates a note with the video's timestamped transcript (when captions are available).
desktop-app-https-www-youtube-com-watch = https://www.youtube.com/watch?v=…
desktop-app-importer = Import
desktop-app-audio-transcription = Audio and transcription
desktop-app-ia-apps-ia = AI and AI apps
desktop-app-afficher-bibliotheque-cote-editeur = Show the library next to the editor
desktop-app-francais = Français
desktop-app-english = English
desktop-app-reconnaissance-formes-tracer-puis-maintenir = Shape recognition (draw, then hold)
desktop-app-ecrire-avec-souris-trackpad-sinon = Write with the mouse or trackpad (otherwise: scroll)
desktop-app-titre-defaut-date = Dated default title
desktop-app-tri = Sort
desktop-app-archive = Archive
desktop-app-toute-bibliotheque-fichier-zip-notes = Your whole library in one .zip file (.ntb notes, folders, recordings, reviews), restorable here or on another device. A note that already exists is restored as a copy.
desktop-app-audio-indisponible-cet-ordinateur = Audio is unavailable on this computer.
desktop-app-transcription = TRANSCRIPTION
desktop-app-sous-titres-direct-pendant-enregistrement = Live captions while recording
desktop-app-modeles-telecharges-premier-usage-cache = Models (downloaded on first use into Dowze Note's cache)
desktop-app-desactivee-defaut-notes-restent-cet = Off by default: your notes stay on this device until a server is set.
desktop-app-adresse-serveur = Server address
desktop-app-wss-serveur-exemple-v1-sync = wss://server.example/v1/sync (empty = off)
desktop-app-jeton = Token
desktop-app-presents-note = On this note now
desktop-app-demarrage = Startup
desktop-app-ouvrir-encre-ouverture-session = Open Dowze Note at login
desktop-app-icone-barre-menus-reunions-enregistrement = Menu bar icon (meetings, recording)
desktop-app-sans-icone-encre-ne-s = Without the icon, Dowze Note doesn't open at login and quits with its last window.
desktop-app-garder-ordinateur-eveille-pendant-enregistrement = Keep the computer awake while recording
desktop-app-mises-jour = Updates
desktop-app-canal = Channel
desktop-app-stable = Stable
desktop-app-beta = Beta
desktop-app-rechercher-mises-jour = Check for updates
desktop-app-redemarrer-mettre-jour = Restart to update
desktop-app-services-systeme-inactifs-session-captures = System services are off in this session (captures or tests).
desktop-app-ia = AI
desktop-app-fonctions-ia-passent-serveur-encre = AI features go through the Dowze Note server: set its address in Sync.
desktop-app-apps-ia = AI apps
desktop-app-apps-ia-peuvent-chercher-lire = AI apps can search and read your notes, without changing them.
desktop-app-revoquer = Revoke
desktop-app-aucune-app-connectee = No connected apps.
desktop-app-autoriser-app-lien-encre-mcp = Allow an app (dowze-note://mcp-consent… link)
desktop-app-encre-mcp-consent-request-id = dowze-note://mcp-consent?request_id=…
desktop-app-afficher-notes-supprimees = Show deleted notes
desktop-app-prise-notes-manuscrites-icones-lucide = Handwritten note-taking. Lucide icons (ISC licence).
desktop-app-fichier = File
desktop-app-imprimer = Print…
desktop-app-exporter-pages-images = Export pages as images…
desktop-app-importer-video-youtube-2 = Import a YouTube video…
desktop-app-convertir-document-office-serveur = Convert an Office document (server)…
desktop-app-reglages = Settings…
desktop-app-fermer-fenetre = Close window
desktop-app-edition = Edit
desktop-app-taille-reelle = Actual size
desktop-app-etude-ia = Study (AI)
desktop-app-basculer-clair-sombre = Toggle light / dark
desktop-app-propos-encre = About Dowze Note
desktop-app-retourner-note = Back to the note
desktop-app-enregistrement-cours = A recording is in progress
desktop-app-enregistrement-sera-arrete-sauvegarde-sa = The recording will be stopped and saved in its note before the window closes.
desktop-app-continuer-enregistrement = Keep recording
desktop-app-arreter-fermer = Stop and close
desktop-editor-retirer-plateau = Remove from tray
desktop-editor-autres-outils = More tools
desktop-editor-roue-chromatique-teinte-saturation = Colour wheel: hue and saturation
desktop-editor-luminosite = Brightness
desktop-editor-roue = Wheel
desktop-editor-pipette-prendre-couleur-page = Eyedropper: pick a colour from the page
desktop-editor-palette-14-teintes-5-nuances = Palette: 14 hues × 5 shades
desktop-editor-code-hexadecimal = Hex code
desktop-editor-ajouter-plateau = Add to tray
desktop-editor-cotes-polygone = Polygon sides
desktop-editor-moins-cotes = Fewer sides
desktop-editor-plus-cotes = More sides
desktop-editor-image-cours-telechargement = Image downloading
desktop-editor-chargement-page = Loading page…
desktop-editor-telechargement-image = Downloading image…
desktop-editor-g = B
desktop-editor-i = I
desktop-editor-s = U
desktop-editor-b = S̶
desktop-editor-ligne = +row
desktop-editor-ajouter-ligne-dessous = Add a row below
desktop-editor-col = +col.
desktop-editor-ajouter-colonne-droite = Add a column to the right
desktop-editor-ligne-2 = −row
desktop-editor-col-2 = −col.
desktop-editor-ligne-tete = Header row
desktop-editor-avec-signet = , bookmarked
desktop-editor-monter-page = Move page up
desktop-editor-descendre-page = Move page down
desktop-editor-dupliquer-page = Duplicate page
desktop-editor-pivoter-page = Rotate page
desktop-editor-enregistrement-cours-ecriture = Recording being saved
desktop-editor-enregistrer-audio-r = Record audio (⌘R)
desktop-editor-mettre-pause-espace = Pause (Space)
desktop-editor-lire-audio-espace = Play audio (Space)
desktop-editor-telechargement-enregistrement = Downloading recording…
desktop-editor-mettre-pause = Pause
desktop-editor-lire-audio = Play audio
desktop-editor-vitesse = SPEED
desktop-editor-0-7 = 0.7×
desktop-editor-normale = Normal
desktop-editor-1-25 = 1.25×
desktop-editor-1-5 = 1.5×
desktop-editor-2 = 2×
desktop-editor-reglage-son = SOUND
desktop-editor-amplification-voix = Voice boost
desktop-editor-egaliseur-neutre = Flat equaliser
desktop-editor-microphone = MICROPHONE
desktop-editor-aucun-enregistrement-bouton-enregistrer-barre = No recordings. The Record button in the top bar captures sound while you write; your ink will be synced to it.
desktop-editor-monter = Move up
desktop-editor-descendre = Move down
desktop-editor-modifier-extrait = Edit clip
desktop-editor-rogner-faites-glisser-debut-fin = Trim: drag the start and end.
desktop-editor-debut = Start
desktop-editor-debut-extrait = Clip start
desktop-editor-fin = End
desktop-editor-fin-extrait = Clip end
desktop-editor-scinder-ici = Split here
desktop-editor-exporter-ogg = Export OGG
desktop-editor-wav = WAV
desktop-editor-m4a = M4A
desktop-editor-fusionner-enregistrements = Merge recordings
desktop-editor-enregistrement-commence = Recording starts in
desktop-editor-demarrer-maintenant = Start now
desktop-editor-terminee = done
desktop-editor-seance-terminee-cartes-reviendront-leur = Session complete. Cards will come back when due.
desktop-editor-arreter-seance = End session
desktop-editor-paquets = DECKS
desktop-editor-aucun-paquet-creez-importez-fichier = No decks. Create one or import a TXT, CSV or Anki (.apkg) file.
desktop-editor-exporter-csv = Export CSV…
desktop-editor-reviser-paquet = Review this deck
desktop-editor-cartes = CARDS
desktop-editor-recto-terme-question = Front (term, question)
desktop-editor-verso-definition-reponse = Back (definition, answer)
desktop-editor-barre-superieure-note = Note top bar
desktop-editor-local = Local
desktop-editor-changer-note-k = Switch note (⌘K)
desktop-editor-vue-partagee-deux-notes = Split view (two notes)
desktop-editor-intervertir-notes = Swap notes
desktop-editor-mode-concentration = Focus mode (⌘.)
desktop-editor-statistiques-rendu = Rendering stats
desktop-editor-partager-bientot-disponible = Share (coming soon)
desktop-editor-lecture-seule-acces-ecriture-note = Read-only — write access to this note was removed. You can read, browse and copy it.
desktop-editor-separateur-vue-partagee = Split view divider
desktop-editor-navigateur-pages = Page navigator
desktop-editor-page = Page
desktop-editor-menu-selection = Selection menu
desktop-editor-convertir-latex = Convert to LaTeX
desktop-editor-convertir-graphe = Convert to graph
desktop-editor-recolorer = Recolour
desktop-editor-https = https://…
desktop-editor-adresse-lien = Link address
desktop-editor-texte-affiche = Display text
desktop-editor-texte-lien = Link text
desktop-editor-tout = All
desktop-editor-nouvelle-formule = New formula
desktop-editor-latex-apercu-direct-page = LaTeX (live preview on the page)
desktop-editor-source-latex-formule = Formula LaTeX source
desktop-editor-moins-lignes = Fewer rows
desktop-editor-plus-lignes = More rows
desktop-editor-colonnes = Columns
desktop-editor-moins-colonnes = Fewer columns
desktop-editor-plus-colonnes = More columns
desktop-editor-inserer-tableau = Insert table
desktop-editor-quitter-concentration-echap = Leave focus mode (Esc)
desktop-editor-pipette-cliquez-couleur-prendre-echap = Eyedropper: click the colour to pick (Esc to cancel)
desktop-editor-document-pdf = PDF document…
desktop-editor-image = Image…
desktop-editor-graphe = Graph…
desktop-editor-tableau = Table…
desktop-editor-formule = Formula…
desktop-editor-image-encre = Image to ink…
desktop-editor-page-depuis-modele = Page from a template…
desktop-editor-autocollant = Sticker…
desktop-editor-reinitialiser-0 = Reset (⌘0)
desktop-editor-langue-ecriture = Handwriting language…
desktop-editor-disposition = LAYOUT
desktop-editor-completer-mes-notes-ia = Finish my notes (AI)
desktop-editor-imprimer-p = Print… (⌘P)
desktop-editor-recopie-note-gauche = Mirror: left note
desktop-editor-recopie-note-droite = Mirror: right note
desktop-editor-reglages-application = App settings
desktop-calendar-ne-plus-me-prevenir-cet = Don't remind me about this event
desktop-calendar-me-prevenir-avant-cet-evenement = Remind me before this event
desktop-calendar-options-calendrier = Calendar options
desktop-calendar-plus-rien-prevu-aujourd-hui = Nothing else planned today.
desktop-calendar-importer-syllabus = Import a syllabus
desktop-calendar-mettre-jour-evenements = Update events…
desktop-calendar-cours-examens = Courses and exams…
desktop-calendar-ajouter-evenement = Add an event…
desktop-calendar-connecter-calendrier = Connect a calendar…
desktop-calendar-note-cours-reunion-rappel-moment = One note per class or meeting, and a reminder when it is time to record.
desktop-calendar-microsoft-outlook = Microsoft Outlook
desktop-calendar-google-microsoft-passent-serveur-encre = Google and Microsoft go through your Dowze Note server: set it in Settings ▸ Sync.
desktop-calendar-lien-ics = ICS LINK
desktop-calendar-https-calendrier-ics = https://…/calendar.ics
desktop-calendar-cours-chimie-reunion-equipe = Chemistry class, team meeting…
desktop-calendar-se-repete-chaque-semaine = Repeats every week
desktop-calendar-date-aaaa-mm-jj = Date (YYYY-MM-DD)
desktop-calendar-jours = Days
desktop-calendar-heure-hh-mm = Time (HH:MM)
desktop-calendar-duree-minutes = Duration (minutes)
desktop-calendar-mettre-jour-evenements-2 = Update events
desktop-calendar-choisissez-evenements-qui-apparaissent-venir = Choose which events appear in "Coming up" and which ones remind you.
desktop-calendar-aucun-evenement-instant = No events yet.
desktop-calendar-prevenir = Remind
desktop-calendar-supprimer-evenement = Delete event
desktop-calendar-enregistrer-modifications = Save changes
desktop-calendar-cours-examens-2 = Courses and exams
desktop-calendar-aucun-cours-ajoutez-importez-syllabus = No courses. Add one or import a syllabus.
desktop-calendar-ouvrir-dossier = Open folder
desktop-calendar-creer-dossier = Create folder
desktop-calendar-supprimer-cours = Delete course
desktop-calendar-ajouter-examen = Add an exam
desktop-calendar-ajouter-seances = Add sessions
desktop-calendar-modifier-date = Edit date
desktop-calendar-ajouter-date = Add a date
desktop-calendar-partiel-rendu-devoir = Midterm, assignment due…
desktop-calendar-heure-facultative = Time (optional)
desktop-calendar-hh-mm = HH:MM
desktop-calendar-modifier-seances = Edit sessions
desktop-calendar-cours-magistral-td = Lecture, tutorial…
desktop-calendar-debut-hh-mm = Start (HH:MM)
desktop-calendar-fin-hh-mm = End (HH:MM)
desktop-calendar-lieu-facultatif = Location (optional)
desktop-calendar-verifier-cours = Review the course
desktop-calendar-import-syllabus = Syllabus import
desktop-calendar-seances = SESSIONS
desktop-calendar-ajouter-seance = Add a session
desktop-calendar-dates = DATES
desktop-calendar-cours-n-pas-pu-etre = The course couldn't be added. Try again.
desktop-calendar-ajout = Adding…
desktop-calendar-encre-rappel = Dowze Note — reminder
desktop-calendar-enregistrez-sa-note = Record it in its note.
desktop-billing-conseillee = Recommended
desktop-billing-offre = Your plan
desktop-billing-offre-geree-organisation-contactez-son = Your plan is managed by your organisation: contact its administrator to upgrade.
desktop-billing-paiement-s-ouvre-navigateur-paiement = Checkout opens in your browser (secure payment). You then come back to Dowze Note automatically.
desktop-billing-connectez-compte-encre-reglages-synchronisation = Connect your Dowze Note account (Settings ▸ Sync) to change plans.
desktop-billing-toujours-cours-paiement-bien-recu = Still in progress: your payment was received, activation can take a minute.
desktop-billing-instant-nous-confirmons-paiement = One moment, confirming your payment.
desktop-billing-abonnement-lie-compte-encre-sans = Your subscription is tied to your Dowze Note account. Without an account (no server in Settings ▸ Sync), Dowze Note works on this device with no note limit; AI features and sync need an account.
desktop-billing-offre-actuelle = CURRENT PLAN
desktop-billing-abonne = Subscribed
desktop-billing-allez-plus-loin-avec-notes = Do more with your notes
desktop-billing-notes-illimitees-synchronisation-resumes-quiz = Unlimited notes, sync, summaries, quizzes and transcription, depending on the plan.
desktop-billing-code-essai = CODE OR TRIAL
desktop-billing-actualiser-mes-droits = Refresh my plan
desktop-billing-questions-frequentes = FAQ
desktop-billing-abonnement-suit-compte-encre-connectez = • Your subscription follows your Dowze Note account: sign in with the same account on your other devices.
desktop-billing-vous-avez-paye-mais-offre = • Paid but your plan hasn't changed? Use "Refresh my plan"; otherwise contact support.

## Bureau : textes avec valeurs (Tr.t1 / t2 / t3)
desktop-app-deplacer = Move { $a }
desktop-app-dupliquer = Duplicate { $a }
desktop-app-masquer = Hide { $a }
desktop-app-ajouter = Add { $a }
desktop-app-papier = Paper { $a }
desktop-app-exporter = Export “{ $a }”
desktop-app-ouverte = { " " }· open
desktop-app-modele = Template { $a }, { $b }
desktop-app-connecter-encre = Connect { $a } to Dowze Note
desktop-app-pourra = { $a } WILL BE ABLE TO:
desktop-app-autoriser = Allow { $a }
desktop-app-retournez-continuer = Go back to { $a } to continue.
desktop-app-modification = Modified
desktop-app-creation = Created
desktop-app-modification-s-attente-envoi = { $a } change(s) waiting to be sent
desktop-app-serveur = Server: { $a }
desktop-app-usage-mois-ci = Usage this month: { $a }
desktop-app-note-s-recuperables-pendant-30 = { $a } note(s). Recoverable for 30 days, then deleted permanently. A recovered note goes back to its folder, or to “Unfiled”.
desktop-app-enregistrement-cours-2 = Recording in progress in { $a }
desktop-app-enregistrement-cours-3 = Recording in progress in “{ $a }” · { $b }
desktop-audio-extra-source-enregistrement = Recording source: { $a }
desktop-audio-extra-autorise = Allowed
desktop-audio-extra-refuse-autorisez-encre-reglages-systeme = Denied: allow Dowze Note in System Settings
desktop-audio-extra-pas-encore-demande-systeme-demandera = Not asked yet: the system will ask at the first recording
desktop-audio-extra-verifie-enregistrement-systeme-ne-permet = Checked when recording (the system doesn't let apps read it)
desktop-audio-extra-indisponible-cet-ordinateur = Unavailable on this computer
desktop-audio-extra-db = { $a } dB
desktop-audio-extra-telechargement = , downloading { $a }%
desktop-audio-extra-telechargement-2 = Downloading… { $a }%
desktop-audio-extra-telechargement-interrompu-reprise-possible = Download paused at { $a }% (can resume)
desktop-audio-extra-supprimer-modele = Delete model { $a }
desktop-audio-extra-langue-transcription = Transcription language: { $a }
desktop-audio-extra-telechargement-modele = Downloading model… { $a }%
desktop-audio-extra-transcription = Transcribing… { $a }%
desktop-audio-extra-modele = Model: { $a }
desktop-audio-extra-lire-passage = Play from { $a }: { $b }
desktop-audio-extra-sous-titres-direct = Live captions: { $a }
desktop-billing-mensuel = Monthly
desktop-billing-annuel = Yearly
desktop-billing-choisir = Choose { $a }
desktop-calendar-connecte = Connected to { $a }
desktop-calendar-ajoute-vous = { " " }· added by you
desktop-calendar-supprimer = Delete “{ $a }”
desktop-calendar-examen = Exam
desktop-calendar-termine = { " " }· ended
desktop-calendar-modifier = Edit “{ $a }”
desktop-calendar-retirer = Remove “{ $a }”
desktop-editor-style-favori = Favourite style { $a }
desktop-editor-couleur-recente = Recent colour { $a }
desktop-editor-teinte-nuance = Hue { $a }, shade { $b }
desktop-editor-page-note = Note page { $a }
desktop-editor-taille = Size { $a }
desktop-editor-page-2 = Page { $a }
desktop-editor-arreter-enregistrement = Stop recording, { $a }
desktop-editor-vitesse-2 = Speed { $a }
desktop-editor-pause = Paused ·{ " " }
desktop-editor-enregistrement = Recording ·{ " " }
desktop-editor-graves = Bass
desktop-editor-bas-mediums = Low mids
desktop-editor-mediums = Mids
desktop-editor-aigus = Treble
desktop-editor-brillance = Presence
desktop-editor-microphone-2 = Microphone { $a }
desktop-editor-enregistrement-commence-2 = Recording starts in { $a }
desktop-editor-restante-s = { $a } left
desktop-editor-vue-s = { $a } seen
desktop-editor-cartes-2 = { $a }, { $b } cards
desktop-editor-carte-s = { $a } card(s)
desktop-editor-nouvelle-s = { $a } new
desktop-editor-cours-apprentissage = { $a } learning
desktop-editor-revoir = { $a } to review
desktop-editor-supprimer-carte = Delete card { $a }
desktop-editor-modification-s-attente = , { $a } change(s) pending
desktop-editor-synthese-quiz-fiches = Summary, quiz, flashcards
desktop-editor-etude-ia-serveur-non-configure = AI study: server not set up
desktop-editor-discussion-serveur-non-configure = Chat: server not set up
desktop-editor-fermer-onglet = Close tab { $a }
desktop-editor-zoom = Zoom { $a }
desktop-editor-convertir-texte-indisponible-version = Convert to text: not available in this version
desktop-editor-convertir-latex-indisponible-version = Convert to LaTeX: not available in this version
desktop-editor-convertir-graphe-indisponible-version = Convert to graph: not available in this version
desktop-editor-aucun-autocollant-selectionnez-traits-lasso = No stickers. Lasso some strokes, then choose “Save as sticker”.
desktop-editor-autocollant-2 = Sticker { $a }
desktop-learn-usage-ia = AI usage: { $a }
desktop-learn-question = Question { $a } of { $b }
desktop-learn-score = Score: { $a }%
desktop-learn-juste-s-fausse-s-passee = { $a } right · { $b } wrong · { $c } skipped
desktop-learn-courte = Short
desktop-learn-longue = Long
desktop-learn-synthese = Summary { $a }
desktop-learn-questions-pretes = { $a } questions ready
desktop-learn-paquet-fiches-ajoute-note-il = Deck “{ $a }” ({ $b } cards) added to the note: it arrives through sync.
desktop-learn-fiches-generees-note-lecture-seule = { $a } cards generated (read-only note: not added).
desktop-learn-inserer-quand-meme = Insert anyway
desktop-learn-vous = You: { $a }
desktop-learn-image-s-jointe-s = { $a } image(s) attached
desktop-learn-interrompu = { " " }(stopped)
desktop-learn-assistant = Assistant: { $a }
desktop-learn-sources-note-s-citee-s = Sources: { $a } note(s) cited
desktop-learn-toute-bibliotheque = Whole library
desktop-learn-retirer = Remove { $a }
desktop-library-separateur = Divider { $a }
desktop-library-dossier-notes = Folder { $a }, { $b } notes
desktop-library-note = Note { $a }, { $b }
desktop-library-supprimee-j-restants = Deleted · { $a } days left
desktop-library-pages = { $a } pages
desktop-library-page = { $a } page
desktop-library-menu-note = Note menu { $a }
desktop-library-notes-selectionnees = { $a } notes selected
desktop-library-trier = Sort by { $a }
desktop-recognize-langue-globale-2 = Global language ({ $a })
desktop-recognize-non-reconnue-moteur = { " " }(not supported by this engine)
desktop-recognize-langue-ecriture-note = Note handwriting language: { $a }
desktop-recognize-langue-ecriture-2 = Handwriting language: { $a }
desktop-recognize-moteur-ecriture = Handwriting engine: { $a }
desktop-recognize-mo = { $a } · { $b } MB
desktop-recognize-echec = Failed: { $a }
desktop-recognize-telecharger = Download { $a }
desktop-recognize-taille-mo-enregistre-cache-encre = Size: { $a } MB · saved in Dowze Note's cache (reused afterwards, removable in Settings).
desktop-recognize-telechargement-mo = Downloading… { $a }% ({ $b } / { $c } MB)
desktop-recognize-apercu-indisponible = Preview unavailable: { $a }
desktop-audio-extra-transcrit-2 = Transcribed · { $a }

## Bureau : messages produits par Rust (toasts, erreurs, dialogues)
desktop-audio-enregistrement-exporte = Recording exported
desktop-calendar-cours = COURSES
desktop-calendar-examens-echeances = EXAMS AND DEADLINES
desktop-calendar-autres = OTHERS
desktop-calendar-min = { $a } · in { $b } min
desktop-calendar-1-min = { $a } · in 1 min
desktop-calendar-commence-maintenant = { $a } · starting now
desktop-calendar-cours-ajoute-calendrier = Course added to the calendar.
desktop-engines-copie-arrive = The copy is on its way…
desktop-engines-copies-creees-notes-synchronisees-arrivent = Copies created; synced notes are on their way…
desktop-engines-importer-cartes = Import cards
desktop-engines-cartes-txt-csv-anki = Cards (TXT, CSV, Anki)
desktop-engines-exporter-texte = Export text
desktop-engines-exporter-pages-images = Export pages as images
desktop-engines-image-s-exportee-s = { $a } image(s) exported to { $b }
desktop-engines-images-ajoutees-pages = Images added as pages
desktop-engines-images-importees-page-image = Images imported (one page per image)
desktop-engines-import-images-impossible = Couldn't import the images
desktop-engines-export-bibliotheque-impossible = Couldn't export the library
desktop-engines-restaurer-archive = Restore an archive
desktop-engines-archive-encre = Dowze Note archive
desktop-engines-note-s-restauree-s = { $a } note(s) restored
desktop-engines-ignoree-s = , { $a } skipped
desktop-engines-choisissez-abord-paquet = Choose a deck first
desktop-engines-exporter-cartes = Export cards
desktop-learn-importee-note-arrive-synchronisation = “{ $a }” imported: the note arrives through sync.
desktop-learn-note-n-pas-encore-cet = this note isn't on this device yet
desktop-learn-ouverture-impossible = Couldn't open: { $a }
desktop-learn-page-s-ajoutee-s-depuis = { $a } page(s) added from “{ $b }”
desktop-learn-importe-nouvelle-note = “{ $a }” imported as a new note
desktop-learn-creee-serveur-elle-arrive-synchronisation = “{ $a }” created on the server: it arrives through sync
desktop-learn-ouvrez-abord-note = Open a note first
desktop-learn-texte-transcriptions-reunis-notes-completes = Text and transcripts combined into complete notes
desktop-learn-synthese-inseree-note-z-annuler = Summary inserted into the note (⌘Z to undo)
desktop-learn-copie-presse-papiers-markdown = Copied to the clipboard (Markdown)
desktop-learn-joindre-images = Attach images
desktop-learn-images = Images
desktop-learn-lecture-impossible = Couldn't read: { $a }
desktop-learn-ouvrez-abord-note-qui-recevra = Open the note that will receive the document first
desktop-learn-convertir-document-office-serveur = Convert an Office document (server)
desktop-learn-conversion-serveur = Converting “{ $a }” on the server…
desktop-phase2-presentation-note-gauche-recopiee-autre = Presenting: the left note is mirrored on the other screen (Esc to stop).
desktop-phase2-ouvrez-seconde-note-vue-partagee = Open a second note (split view) to mirror it.
desktop-phase2-reponse-inattendue = unexpected reply
desktop-phase2-modele-applique = Template “{ $a }” applied
desktop-phase2-enregistre-inserer-autocollant = “{ $a }” saved (Insert ▸ Sticker)
desktop-phase2-trait-s-cree-s-partir = { $a } stroke(s) created from the image
desktop-phase2-pipette-rien-lire-ici = Eyedropper: nothing to read here.
desktop-phase2-import-impossible = Couldn't import “{ $a }”
desktop-phase2-fichier-s-importe-s = { $a } file(s) imported
desktop-phase2-aucune-note = No note
desktop-platform-pdf-illisible-impression = This PDF can't be read for printing
desktop-platform-aucune-application-ne-sait-imprimer = No app can print PDFs
desktop-platform-ouverture-code = opening { $a }: code { $b }
desktop-platform-ouverture = opening { $a }: { $b }
desktop-platform-lien-non-ouvert-schema-non = link not opened (unsupported scheme): { $a }
desktop-platform-affichage = showing { $a }: { $b }
desktop-recognize-lecture-pdf-scannes-images-ecriture = Reads scanned PDFs and images, handwriting outside macOS (Apache-2.0).
desktop-recognize-formules-manuscrites-latex-mit = Handwritten formulas → LaTeX (MIT).
desktop-recognize-lecture-secours-alphabet-latin-sans = Fallback reader, Latin alphabet without accents (MIT / Apache-2.0).
desktop-recognize-pages-ecriture-indexees-attente = Handwriting pages indexed: { $a }, waiting: { $b }
desktop-recognize-page-s-document-lire = { $a } document page(s) to read
desktop-recognize-modele-installe-2 = Model { $a } installed
desktop-recognize-telechargement-impossible = Download failed: { $a }
desktop-recognize-ecriture-convertie-texte = Handwriting converted to text
desktop-recognize-formule-convertie-latex = Formula converted to LaTeX
desktop-recognize-graphe-place = Graph placed
desktop-recognize-conversion-formules-manuscrites-latex-utilise = Converting handwritten formulas to LaTeX uses the Pix2Text MFR model, downloaded once. The conversion continues as soon as it's installed.
desktop-sys-transcription-terminee = Transcription finished
desktop-sys-enregistrement-transcrit = Your recording is transcribed.
desktop-sys-transcrite = “{ $a }” is transcribed.
desktop-sys-arretez-enregistrement-avant-quitter = Stop the recording before quitting.
desktop-sys-arretez-enregistrement-avant-redemarrer-mettre = Stop the recording before restarting to update.
desktop-sys-desactivee-reglages-systeme = Turned off in System Settings.
desktop-sys-autoriser-reglages-systeme-general-ouverture = Allow it in System Settings ▸ General ▸ Login Items.
desktop-sys-indisponible = Unavailable: { $a }
desktop-sys-mises-jour-gerees-hors-encre = Updates are managed outside Dowze Note (development build or system package).
desktop-sys-aucun-flux-mises-jour-configure = No update feed configured.
desktop-sys-pas-encore-verifie = Not checked yet.
desktop-sys-recherche-mises-jour = Checking for updates…
desktop-sys-encre-jour = Dowze Note is up to date.
desktop-sys-telechargement-mise-jour = Downloading the update… { $a }%
desktop-sys-version-prete-redemarrer-installer = Version { $a } ready: restart to install it.
desktop-sys-echec-mise-jour = Update failed: { $a }
desktop-sys-ouverture-session = Login item: { $a }
desktop-text-sur = { $a } of { $b }
desktop-text-resultat-s = { $a } result(s)
desktop-transcribe-passage-trouve-enregistrement = Passage found in the recording at { $a }
desktop-transcribe-aucune-transcription-copier = No transcript to copy
desktop-transcribe-transcription-copiee = Transcript copied
desktop-app-supprimer-definitivement-notes = Delete { $a } notes permanently?
desktop-app-supprimer-note = Delete this note?
desktop-app-supprimer-notes = Delete { $a } notes?
desktop-app-notes-restent-30-jours-supprimees = Notes stay in “Recently Deleted” for 30 days.
desktop-app-supprimer = Delete “{ $a }”?
desktop-app-dossier-ses-sous-dossiers-note = The folder, its subfolders and { $a } note(s) will go to “Recently Deleted”.
desktop-app-deplacer-note-vers = Move the note to…
desktop-app-deplacer-notes-vers = Move { $a } notes to…
desktop-app-toutes-notes-supprimees-seront-effacees = All deleted notes will be erased permanently.
desktop-app-inserer-image = Insert an image
desktop-app-aucune-note-ouverte = No note open
desktop-app-insertion-impossible = Couldn't insert “{ $a }”
desktop-app-importer-encre = Import into Dowze Note
desktop-app-documents-images = Documents and images
desktop-app-inserer-pdf-images-pages = Insert a PDF or images as pages
desktop-app-pdf-images = PDF and images
desktop-app-page-s = { $a } page(s)
desktop-app-import-note-compiler-avec-fonction = .note import: build with the legacy-note feature
desktop-app-conversion-office-compiler-avec-fonction = Office conversion: build with the office feature (LibreOffice required)
desktop-app-note-importee = Note imported
desktop-app-disposition-paginee-appliquee = Paged layout applied
desktop-app-disposition-sans-pages-appliquee = Pageless layout applied
desktop-app-tableau-blanc-applique = Whiteboard applied
desktop-app-six-niveaux-dossiers-plus = Six folder levels at most.
desktop-app-deplacement-impossible-boucle-plus-six = Can't move (loop or more than six levels).
desktop-app-rien-verrouille-page = Nothing locked on this page
desktop-app-element-s-deverrouille-s = { $a } item(s) unlocked
desktop-app-verrouille-clic-droit-page-deverrouiller = Locked — right-click the page to unlock
desktop-engines-exporte = Exported: { $a }
desktop-engines-ecriture-impossible = Couldn't write the file
desktop-audio-exporter-enregistrement = Export recording
desktop-learn-conversion-office = Office conversion
desktop-learn-documents = Documents
desktop-phase2-autocollant-numero = Sticker { $a }
desktop-phase2-couleur-prise = Colour picked: { $a }
desktop-sys-enregistrement-audio-cours = Audio recording in progress
desktop-sys-lien-non-reconnu = Unrecognised Dowze Note link.
desktop-text-formule-erreur = Formula: { $a }
desktop-app-conversion-erreur = Conversion: { $a }
desktop-calendar-kind-course = Course
desktop-calendar-kind-deadline = Deadline

# Compte : e-mail et mot de passe (comptes Supabase)
web-account-intro = One account for the website and every Dowze Note app.
web-account-name = Name (optional)
web-account-password = Password
web-account-sign-in = Sign in
web-account-create = Create account
web-account-switch-login = Have an account? Sign in
web-account-switch-register = No account? Create one

# Étiquettes et barre latérale de la bibliothèque
desktop-library-tags = Tags
desktop-library-edit-tags = Edit tags…
desktop-library-tags-hint = Separate tags with commas.
desktop-library-collapse-sidebar = Collapse sidebar
desktop-library-expand-sidebar = Expand sidebar
desktop-library-resize-sidebar = Resize sidebar
