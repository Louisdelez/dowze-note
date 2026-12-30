# MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.
# Dowze Note — shell texts (Danish).

## Common
common-ok = OK
common-cancel = Annuller
common-close = Luk
common-later = Senere
settings-title = Indstillinger

## Sign-in
auth-title = Log ind
auth-intro = Log ind for at synkronisere dine noter og bruge Learn, chat og kalenderen.
auth-server = Dowze Note-server
auth-server-missing = Angiv først adressen på Dowze Note-serveren.
auth-email = E-mailadresse
auth-send-link = Send mig et login-link på e-mail
auth-link-sent = Linket er sendt til { $email }: åbn det på denne enhed.
auth-apple = Fortsæt med Apple
auth-or = eller
auth-signing-in = Logger ind…
auth-signed-in = Logget ind som { $email }.
auth-invalid-email = Ugyldig e-mailadresse.
auth-offline = Serveren kan ikke nås. Tjek din forbindelse og serveradressen.
auth-sso-required = Din organisation kræver sit eget login (SSO).
auth-link-expired = Dette link er udløbet eller allerede brugt. Bed om et nyt.
auth-not-supported = Denne server understøtter endnu ikke denne loginmetode.
auth-too-many = For mange forsøg. Prøv igen om et par minutter.
auth-failed = Login mislykkedes.
auth-apple-failed = Log ind med Apple blev ikke gennemført.
auth-session-expired = Din session er udløbet: log ind igen.

## Account (settings)
account-header = Konto
account-signed-in-as = Logget ind: { $email }
account-signed-out = Ikke logget ind
account-sign-in = Log ind…
account-sign-out = Log ud
account-sign-out-title = Vil du logge ud?
account-sign-out-message = Dine noter bliver på denne enhed; synkroniseringen stopper, indtil du logger ind igen.
account-delete = Slet konto…
account-delete-title = Vil du slette din konto?
account-delete-message = Din konto og alle dine data på serveren (noter, optagelser, tilknyttet abonnement) slettes permanent efter { $days } dage. Du bliver logget ud på alle dine enheder. I den periode skal du blot logge ind igen for at annullere. Et App Store-abonnement opsiges i Apples abonnementsindstillinger.
account-delete-confirm = Slet
account-delete-scheduled = Sletning planlagt til { $date }.
account-delete-cancel-hint = Log ind igen før denne dato for at annullere sletningen.
account-delete-cancel = Annuller sletning (log ind)…
account-delete-failed = Sletningen kunne ikke anmodes om: { $reason }
account-subscriptions = Administrer App Store-abonnement

## AI consent
consent-title-learn = Learn bruger AI
consent-title-chat = Chat bruger AI
consent-title-syllabus = Analyse af kursusplaner bruger AI
consent-body = For at svare sendes det relevante indhold (notetekst, transskriptioner, dit spørgsmål, kursusplanen) til vores server og derefter til Anthropic, som behandler det for at lave svaret. Anthropic bruger det ikke til at træne sine modeller. Du kan til enhver tid trække dette samtykke tilbage under Indstillinger › Konto.
consent-body-minor = AI er som standard slået fra på din konto. Hvis du slår det til, sendes det relevante indhold til Anthropic til behandling.
consent-accept = Jeg accepterer
consent-enable = Slå AI til
consent-decline = Brug ikke AI
consent-blocked-minor = AI-funktioner er ikke tilgængelige for din aldersgruppe.
consent-blocked-org = Din skole har slået AI-funktioner fra.
consent-settings = AI-funktioner (Learn, chat, kursusplan)
consent-on = Samtykke givet den { $date }
consent-off = Intet samtykke
consent-withdraw = Træk samtykke tilbage
consent-withdrawn = Samtykke trukket tilbage: der sendes ikke længere indhold til AI.
consent-grant = Giv samtykke…

## Reporting an AI answer
report-button = Rapportér dette svar
report-title = Hvorfor rapporterer du dette svar?
report-reason-inaccurate = Unøjagtigt eller vildledende
report-reason-harmful = Skadeligt
report-reason-offensive = Stødende
report-reason-sexual = Seksuelt indhold
report-reason-self-harm = Selvskade eller selvmord
report-reason-privacy = Krænkelse af privatlivet
report-reason-copyright = Krænkelse af ophavsret
report-reason-other = Andet
report-comment = Tilføj detaljer (valgfrit)
report-send = Send
report-thanks = Tak: rapporten er sendt.
report-queued = Rapporten er gemt: den sendes så hurtigt som muligt.

## Editor and library
editor-assets-loading = { $count ->
    [one] 1 element downloades…
   *[other] { $count } elementer downloades…
}
library-duplicate-remote = Kopien kommer via synkronisering.
transcribe-disk-full = Ikke nok plads: { $needed } MB kræves, { $free } MB ledig.
billing-restore-none = Ingen køb at gendanne.
billing-restore-failed = Købene kunne ikke gendannes: { $reason }

## Shell interface (migrated strings, keys ios-<screen>-…)
ios-app-defaut = Standard
ios-app-import-impossible = Import mislykkedes
ios-app-ouvrir-note = Åbn note
ios-app-presentation = Præsentation
ios-audio-aucun-enregistrement-cette-note = Ingen optagelser i denne note.
ios-audio-avancer-10-secondes = 10 sekunder frem
ios-audio-exporter-wav = Eksportér (WAV)…
ios-audio-lire = Afspil
ios-audio-masquer-encre-venir = Skjul kommende blæk
ios-audio-montrer-encre-venir = Vis kommende blæk
ios-audio-passer-decompte = Spring nedtælling over
ios-audio-pause = Pause
ios-audio-reculer-10-secondes = 10 sekunder tilbage
ios-audio-renommer-enregistrement = Omdøb optagelse
ios-audio-reprendre = Genoptag
ios-audio-transcriptions = Transskriptioner…
ios-audio-vitesse = Hastighed
ios-audio-vitesse-lecture = Afspilningshastighed
ios-billing-abonnement = Abonnement
ios-billing-abonnement-gere-par-votre-organisation = Abonnementet administreres af din organisation: kontakt din administrator.
ios-billing-abonnement-indisponible = Abonnement ikke tilgængeligt.
ios-billing-abonnement-votre-organisation-n-est = Din organisations abonnement er ikke længere aktivt.
ios-billing-achat-attente-autorisation = Købet afventer godkendelse.
ios-billing-activation-abonnement = Aktiverer abonnement…
ios-billing-actualiser = Opdater
ios-billing-code-offre = Tilbudskode
ios-billing-gere-par-apple = Administreres af Apple
ios-billing-gerer-abonnement = Administrer abonnement
ios-billing-ne-se-reinitialise-jamais = , nulstilles aldrig
ios-billing-offres = Abonnementer
ios-billing-ouverture-app-store = Åbner App Store…
ios-billing-plus-tard = Senere
ios-billing-restaurer-achats = Gendan køb
ios-billing-utiliser-code = Indløs en kode
ios-billing-valider = Indløs
ios-billing-verification-achat = Bekræfter køb…
ios-billing-vie = livstid
ios-billing-voir-offres = Se abonnementer
ios-calendar-acces-calendrier-expire-reconnectez = Adgangen til kalenderen er udløbet: forbind den igen.
ios-calendar-ajout-cours = Tilføjer kursus…
ios-calendar-ajouter-cours = Tilføj kursus
ios-calendar-ajouter-url-calendrier = Tilføj en kalender-URL…
ios-calendar-analyse-syllabus-echoue = Analysen af kursusplanen mislykkedes.
ios-calendar-aucun-evenement-venir = Ingen kommende begivenheder.
ios-calendar-calendrier = Kalender
ios-calendar-calendrier-indisponible = Kalenderen er ikke tilgængelig.
ios-calendar-chargement-evenements = Indlæser begivenheder…
ios-calendar-compte-connecte-ne-donne-pas = Den forbundne konto giver ikke adgang til sin kalender: forbind den igen, og sæt flueben ved kalenderen.
ios-calendar-comptes = Konti
ios-calendar-connecte = Forbundet
ios-calendar-connecter-google-agenda = Forbind Google Kalender
ios-calendar-connecter-outlook-microsoft = Forbind Outlook (Microsoft)
ios-calendar-cours = Kurser
ios-calendar-cours-2 = I gang nu
ios-calendar-deconnecter = Afbryd forbindelse
ios-calendar-deconnecter-ce-calendrier = Vil du afbryde forbindelsen til denne kalender?
ios-calendar-evenements-ce-compte-ne-seront = Begivenheder fra denne konto vises ikke længere.
ios-calendar-fermer = Luk
ios-calendar-flux-ics-webcal = ICS- eller webcal-feed
ios-calendar-ignorer = Afvis
ios-calendar-importer-syllabus = Importér en kursusplan…
ios-calendar-impossible-charger-evenements = Begivenhederne kunne ikke indlæses.
ios-calendar-jour-precedent = Forrige dag
ios-calendar-jour-suivant = Næste dag
ios-calendar-nom-cours = Kursusnavn
ios-calendar-nom-cours-toucher-modifier = Kursusnavn (tryk for at redigere)
ios-calendar-ouvre-note-lance-enregistrement = Åbner noten og starter optagelsen
ios-calendar-pdf-plan-cours = PDF med kursusplanen
ios-calendar-pensez-prevenir-participants-avant-enregistrer = Husk at informere deltagerne, før du optager.
ios-calendar-reconnecter = Skal forbindes igen
ios-calendar-rejoindre-reunion = Deltag i møde
ios-calendar-sans-acces-agenda = Ingen adgang til kalender
ios-calendar-synchronisation = Synkroniserer…
ios-calendar-synchroniser = Synkroniser
ios-calendar-termine = Afsluttet
ios-calendar-toucher-retirer = Tryk for at fjerne
ios-calendar-toute-journee = Hele dagen
ios-calendar-url-calendrier = Kalender-URL
ios-canvas-aucun-format-surface = intet overfladeformat
ios-canvas-ecrivez-avec-apple-pencil-pincez = Skriv med Apple Pencil. Knib for at zoome.
ios-canvas-page-note = Noteside
ios-canvas-surface-non-prise-charge = overfladen understøttes ikke
ios-common-ajouter = Tilføj
ios-common-ajouter-page = Tilføj side
ios-common-annuler = Annuller
ios-common-application-non-prete = appen er ikke klar
ios-common-arreter-enregistrement = Stop optagelse
ios-common-bibliotheque = Bibliotek
ios-common-calendrier = Kalender…
ios-common-desactive = Fra
ios-common-dupliquer = Dupliker
ios-common-ecriture = Skrivning
ios-common-enregistrer = Optag
ios-common-export-impossible = Eksport mislykkedes
ios-common-image = Billede
ios-common-inserer = Indsæt
ios-common-langue = Sprog
ios-common-legal-us = US Legal
ios-common-lettre-us = US Letter
ios-common-ligne = Linjeret
ios-common-modeles = Skabeloner
ios-common-note-fermee = noten er lukket
ios-common-note-sans-titre = Unavngivet note
ios-common-ok = OK
ios-common-ouvrir-nouvelle-fenetre = Åbn i nyt vindue
ios-common-palette = Palet
ios-common-papier = Papir
ios-common-pointille = Prikket
ios-common-quadrille = Ternet
ios-common-reessayer = Prøv igen
ios-common-reglages = Indstillinger
ios-common-renommer = Omdøb
ios-common-renommer-2 = Omdøb…
ios-common-retirer = Fjern
ios-common-supprimer = Slet
ios-common-transcriptions = Transskriptioner
ios-common-uni = Blank
ios-editor-arreter-presentation = Stop præsentation
ios-editor-aucun-ecran-externe = Ingen ekstern skærm
ios-editor-audio-note = Notelyd…
ios-editor-autocollants = Mærkater…
ios-editor-autorisez-encre-utiliser-micro-reglages = Giv Dowze Note adgang til mikrofonen under Indstillinger › Anonymitet.
ios-editor-branchez-ecran-choisissez-recopie-ecran = Tilslut en skærm, eller vælg »Skærmdubling« til et AirPlay-tv, og prøv igen.
ios-editor-cartes-etude = Studiekort…
ios-editor-changer-note = Skift note…
ios-editor-conversion-impossible = Konvertering mislykkedes
ios-editor-disposition = Layout
ios-editor-enregistrement-impossible = Kan ikke optage
ios-editor-enregistrer-fichiers = Gem i Filer
ios-editor-formule = Formel
ios-editor-gestionnaire-pages = Sidehåndtering
ios-editor-graphique = Graf…
ios-editor-image-depuis-fichiers = Billede fra Filer…
ios-editor-image-encre-depuis-fichiers = Billede → blæk fra Filer…
ios-editor-learn-chat = Learn og chat…
ios-editor-micro-non-autorise = Mikrofon ikke tilladt
ios-editor-mode-concentration = Fokustilstand
ios-editor-modele = Skabelon…
ios-editor-modeles-page = Sideskabeloner…
ios-editor-ntb-fichiers = .ntb til Filer…
ios-editor-options-note = Noteindstillinger
ios-editor-page-vierge = Tom side
ios-editor-papier-format = Papir og format…
ios-editor-partager-exporter = Del og eksportér
ios-editor-pdf-fichiers = PDF til Filer…
ios-editor-photo = Foto…
ios-editor-photo-encre = Foto → blæk…
ios-editor-photos-pages = Fotos som sider…
ios-editor-presenter-ecran-externe = Præsentér på ekstern skærm
ios-editor-quitter-mode-concentration = Afslut fokustilstand
ios-editor-rechercher-note = Find i note…
ios-editor-retablir = Annuller fortryd
ios-editor-tableau = Tabel
ios-editor-zone-texte = Tekstfelt
ios-features-aucun-autocollant-selectionnez-encre-puis = Ingen mærkater. Markér noget blæk, og vælg derefter »Gem som mærkat«.
ios-features-autocollant = Mærkat
ios-features-autocollants = Mærkater
ios-features-modele = Skabelon
ios-features-nouvel-autocollant = Nyt mærkat
ios-features-nouvelle-page = Ny side
ios-features-recherche = Søgning
ios-features-rechercher = Find
ios-features-rechercher-note = Find i note
ios-files-creation-impossible = kunne ikke oprettes
ios-files-identifiant-invalide = ugyldigt id
ios-files-note-introuvable = noten blev ikke fundet
ios-files-notes-note-ne-sont-pas = .note-filer kan endnu ikke importeres på iPad (funktion til ældre noter).
ios-files-url-sans-chemin = URL uden sti
ios-graph-active = Til
ios-graph-ajouter-fonction = Tilføj en funktion
ios-graph-axes = Akser
ios-graph-bornes-x = x-interval
ios-graph-bornes-y = y-interval
ios-graph-convertir-aussi-formules = Konvertér også formler
ios-graph-courbes-seules = Kun kurver
ios-graph-ecriture-manuscrite = Håndskrift
ios-graph-exemples-x-2-sin-x = Eksempler: x^2, sin(x), y = 2x + 1, g(x) = ln x.
ios-graph-fonction = Funktion
ios-graph-fonctions = Funktioner
ios-graph-graduations = Inddeling i π
ios-graph-graphique = Graf
ios-graph-indexer-ecriture-recherche = Indeksér håndskrift til søgning
ios-graph-langue-ecriture = Håndskriftens sprog
ios-graph-modifier-graphique = Rediger graf
ios-graph-nouvelle-fonction = Ny funktion
ios-graph-placer = Placer
ios-graph-points-remarquables = Særlige punkter
ios-graph-quadrillage = Gitter
ios-graph-reconnaissance-indisponible-cet-appareil = Genkendelse er ikke tilgængelig på denne enhed.
ios-graph-reconnaissance-utilise-apple-vision-appareil = Genkendelsen bruger Apple Vision på enheden. Indekseringen sker, når enheden er inaktiv, én side ad gangen.
ios-keys-affichage = Visning
ios-learn-actions-mener = Opgaver
ios-learn-ajoute-note = , føjet til noten
ios-learn-annule = Annulleret
ios-learn-arreter = Stop
ios-learn-autoriser = Tillad
ios-learn-commencer-quiz = Start quiz
ios-learn-completer-mes-notes = Færdiggør mine noter
ios-learn-conversations-precedentes = Tidligere samtaler
ios-learn-discuter-cette-note = Chat om denne note
ios-learn-discuter-toutes-mes-notes = Chat om alle mine noter
ios-learn-ecrire-message = Skriv en besked…
ios-learn-envoyer = Send
ios-learn-etudier-cette-note = Studér denne note
ios-learn-explique-moi = Forklar
ios-learn-fermer-quiz = Luk quiz
ios-learn-fiches = Studiekort
ios-learn-learn-chat-utilisent-serveur-encre = Learn og chat bruger Dowze Note-serveren: log ind under Indstillinger › Konto.
ios-learn-message = Besked
ios-learn-nouvelle-conversation = Ny samtale
ios-learn-passer = Spring over
ios-learn-points-cles = Hovedpunkter
ios-learn-pret = Klar
ios-learn-question-precedente = Forrige spørgsmål
ios-learn-question-suivante = Næste spørgsmål
ios-learn-quota-ia-atteint-cette-periode = AI-kvoten for denne periode er nået.
ios-learn-recommencer = Start forfra
ios-learn-refuser = Afvis
ios-learn-synthese = Opsummering
ios-learn-textes-trous = Udfyld de tomme felter
ios-learn-vous = Dig
ios-library-ajouter-aux-favorites = Føj til favoritter
ios-library-cette-action-est-irreversible = Dette kan ikke fortrydes.
ios-library-corbeille = Papirkurv
ios-library-date-creation = Oprettelsesdato
ios-library-date-modification = Ændringsdato
ios-library-deplacer-vers = Flyt til
ios-library-deplier = Udvid
ios-library-discuter-mes-notes = Chat om mine noter…
ios-library-dossiers = Mapper
ios-library-favorite = Favorit
ios-library-favorites = Favoritter
ios-library-grille = Gitter
ios-library-importer = Importér…
ios-library-impossible-ouvrir-note = Noten kunne ikke åbnes
ios-library-liste = Liste
ios-library-mettre-corbeille = Flyt til papirkurven
ios-library-non-classees = Ikke arkiveret
ios-library-notes-seront-supprimees-definitivement = Noterne slettes permanent.
ios-library-nouveau-dossier = Ny mappe
ios-library-nouveau-separateur = Ny skillelinje
ios-library-nouveau-sujet = Nyt emne
ios-library-nouveau-sujet-separateur = Nyt emne eller ny skillelinje
ios-library-nouvelle-note = Ny note
ios-library-ouvrir = Åbn
ios-library-partager-ntb = Del som .ntb…
ios-library-partager-pdf = Del som PDF…
ios-library-presentation-tri = Visning og sortering
ios-library-recentes = Seneste
ios-library-rechercher-notes = Søg i noter
ios-library-recuperer = Gendan
ios-library-renommer-dossier = Omdøb mappe
ios-library-renommer-note = Omdøb note
ios-library-replier = Skjul
ios-library-retirer-favorites = Fjern fra favoritter
ios-library-sujets = Emner
ios-library-supprimees-recemment = Nyligt slettet
ios-library-supprimer = Slet…
ios-library-supprimer-definitivement = Vil du slette permanent?
ios-library-supprimer-definitivement-2 = Slet permanent…
ios-library-supprimer-dossier = Vil du slette mappen?
ios-library-titre = Titel
ios-library-touchez-deux-fois-ouvrir-actions = Dobbelttryk for at åbne. Handlinger i rotoren.
ios-library-trier-par = Sortér efter
ios-library-vider = Tøm
ios-library-vider-corbeille = Vil du tømme papirkurven?
ios-library-vider-corbeille-2 = Tøm papirkurv…
ios-pages-pages = Sider
ios-pages-pivoter-droite = Rotér til højre
ios-pages-pivoter-gauche = Rotér til venstre
ios-pages-signet = , med bogmærke
ios-pages-signet-2 = Bogmærke
ios-pages-supprimer-page = Slet side
ios-pages-touchez-deux-fois-y-aller = Dobbelttryk for at gå dertil.
ios-paper-cette-page = Denne side
ios-paper-toutes-pages = Alle sider
ios-photos-aucun-trait-insere = Ingen streger indsat.
ios-photos-aucun-trait-reconnu-image = Der blev ikke fundet nogen streger i billedet.
ios-photos-image-illisible = billedet kan ikke læses
ios-photos-photos-indisponibles = Fotos er ikke tilgængelige
ios-photos-selecteur-photos-n-est-pas = Fotovælgeren er ikke tilgængelig på denne enhed.
ios-services-achats-desactives-cet-appareil = Køb er slået fra på denne enhed.
ios-services-calendrier-synchronise = Kalenderen er synkroniseret.
ios-services-connexion-calendrier-impossible = Kalenderen kunne ikke forbindes.
ios-services-deconnexion-impossible = Forbindelsen kunne ikke afbrydes.
ios-services-lien-calendrier-illisible = Kalenderlinket kan ikke læses.
ios-services-produit-indisponible-app-store = Produktet er ikke tilgængeligt i App Store.
ios-services-rejoindre = Deltag
ios-services-retirez-aussi-acces-encre-votre = Fjern også Dowze Notes adgang i din Microsoft-konto.
ios-services-synchronisation-calendrier-echoue = Synkronisering af kalenderen mislykkedes.
ios-settings-abonnement = Abonnement…
ios-settings-apercu-pointe-survol = Vis spidsen ved svævning
ios-settings-apparence = Udseende
ios-settings-clair = Lys
ios-settings-comme-reglages-systeme = Som systemindstillingerne
ios-settings-dessiner-doigt = Tegn med fingeren
ios-settings-double-tap = Dobbelttryk
ios-settings-exporter-bibliotheque = Eksportér bibliotek…
ios-settings-format = Format
ios-settings-formes-parfaites-tracer-puis-maintenir = Perfekte figurer (tegn og hold)
ios-settings-gestes = Bevægelser
ios-settings-gomme-temporaire = Midlertidigt viskelæder
ios-settings-importer-notes-pdf-images-cartes = Importér (noter, PDF, billeder, kort, arkiv)…
ios-settings-nouvelles-notes = Nye noter
ios-settings-outil-actuel-gomme = Aktuelt værktøj ↔ viskelæder
ios-settings-outil-actuel-precedent = Aktuelt værktøj ↔ forrige
ios-settings-outil-precedent = Forrige værktøj
ios-settings-outil-precedent-temporaire = Midlertidigt forrige værktøj
ios-settings-palette-couleurs = Farvepalet
ios-settings-prediction-trait = Forudsigelse af streg
ios-settings-pression-breve-pencil-pro = Klem (Pencil Pro)
ios-settings-pression-maintenue = Klem og hold
ios-settings-propos = Om
ios-settings-reconnaissance-ecriture = Genkendelse af håndskrift…
ios-settings-scribble-zones-texte = Skrible i tekstfelter
ios-settings-sombre = Mørk
ios-settings-style-outil = Værktøjsstil
ios-settings-synchronisation = Synkronisering
ios-settings-synchroniser-maintenant = Synkroniser nu
ios-settings-systeme = System
ios-settings-theme = Tema
ios-settings-toucher-deux-doigts-annuler = Tryk med to fingre for at fortryde
ios-settings-toucher-trois-doigts-retablir = Tryk med tre fingre for at annullere fortryd
ios-share-export = Eksport
ios-share-image-non-inseree = Billedet blev ikke indsat
ios-share-import-cartes = Import af kort
ios-share-import-incomplet = Importen er ufuldstændig
ios-share-lecture-impossible = Filen kan ikke læses
ios-share-rien-exporter = Intet at eksportere.
ios-study-afficher-reponse = Vis svar
ios-study-ajouter-carte = Tilføj et kort…
ios-study-aucun-paquet-cette-note = Ingen bunker i denne note.
ios-study-cartes-etude = Studiekort
ios-study-creer = Opret
ios-study-exporter-csv = Eksportér som CSV…
ios-study-importer-cartes = Importér kort…
ios-study-nouveau-paquet = Ny bunke
ios-study-nouveau-paquet-2 = Ny bunke…
ios-study-recto = Forside
ios-study-renommer-paquet = Omdøb bunke
ios-study-reviser = Repetér
ios-study-revision = Repetition
ios-study-seance-terminee = Sessionen er færdig.
ios-study-suivant = Næste
ios-study-supprimer-paquet = Slet bunke
ios-study-terminer = Færdig
ios-study-toutes-cartes-jour-sont-revues = Alle dagens kort er repeteret.
ios-study-txt-csv-apkg-3-000 = TXT, CSV eller .apkg (op til 3.000 kort)
ios-study-verso = Bagside
ios-switcher-aucune-note = Ingen noter.
ios-switcher-changer-note = Skift note
ios-switcher-rechercher-note = Søg efter en note
ios-toolbox-bas = Nederst
ios-toolbox-boite-outils = Værktøjskasse
ios-toolbox-droite = Højre
ios-toolbox-gauche = Venstre
ios-toolbox-haut = Øverst
ios-toolbox-position-boite-outils = Værktøjskassens placering
ios-tools-autre-couleur = Anden farve
ios-tools-autre-couleur-2 = Anden farve…
ios-tools-couleur = Farve
ios-tools-epaisseur = Tykkelse
ios-tools-fixe = Fast
ios-tools-forme = Figur
ios-tools-formes = Figurer
ios-tools-gomme = Viskelæder
ios-tools-lasso-libre = Frihåndslasso
ios-tools-mode = Tilstand
ios-tools-partielle = Delvis
ios-tools-plume = Spids
ios-tools-points = Prikker
ios-tools-rectangle = Rektangel
ios-tools-selection = Markering
ios-tools-stabilisation = Stabilisering
ios-tools-taille = Størrelse
ios-tools-texte = Tekst
ios-tools-tirets = Streger
ios-tools-touchez-page-creer-zone-texte = Tryk på siden for at oprette et tekstfelt, eller skriv i det med Pencil (Skrible).
ios-tools-trait = Streg
ios-tools-trait-entier = Hel streg
ios-transcript-actives-pendant-enregistrements = Slået til under optagelser
ios-transcript-aucun-enregistrement-transcrire = Ingen optagelser at transskribere.
ios-transcript-desactives = Fra
ios-transcript-detection-automatique = Automatisk registrering
ios-transcript-direct = Live
ios-transcript-ecoute = Lytter…
ios-transcript-interrompre = Afbryd
ios-transcript-langue-parlee = Talt sprog
ios-transcript-modeles-sont-telecharges-fois-puis = Modellerne downloades én gang, derefter foregår transskriptionen på enheden.
ios-transcript-moteur-local-indisponible-transcription-passe = Lokal motor ikke tilgængelig: transskriptionen går via serveren.
ios-transcript-sous-titres-direct = Live-undertekster
ios-transcript-telecharger = Download
ios-transcript-transcription-direct-interrompue = Live-transskriptionen blev afbrudt.
ios-transcript-transcrire = Transskribér
ios-transcript-utiliser-ce-modele = Brug denne model
ios-billing-prix-indisponible = pris ikke tilgængelig
ios-settings-indisponible = Ikke tilgængelig
ios-learn-interrompu = (afbrudt)
ios-learn-recherche-notes = (søgte i dine noter)

## Messages with arguments
ios-learn-note-created = Noten »{ $title }« er oprettet.
ios-calendar-ics-connected = Kalenderen { $host } er tilføjet.
ios-files-unsupported = Format understøttes ikke: { $name }
ios-files-not-a-note = { $name }: ikke en note
ios-features-preview = Eksempel: { $name }
ios-features-find-none = »{ $query }«: ingen resultater.
ios-features-find-count = »{ $query }«: { $count ->
    [one] 1 resultat
   *[other] { $count } resultater
}. ⌘G næste, ⇧⌘G forrige.
ios-billing-renews = Fornyes automatisk den { $date }
ios-billing-expires = Udløber den { $date }
ios-billing-ends = Slutter den { $date }
ios-billing-trial-ends = Prøveperiode: slutter den { $date } ({ $days } d.)
ios-billing-payment-issue = Opdater din betalingsmetode før den { $date }
ios-billing-failed = Købet mislykkedes ({ $error }).
ios-billing-welcome = Velkommen til abonnementet { $plan }!
ios-billing-plan = Abonnementet { $plan }
ios-billing-note-limit = Grænse for noter · { $used }/{ $limit } noter
ios-billing-resets = , nulstilles den { $date }
ios-billing-ai-usage = Brug af AI · { $percent } %{ $reset }
ios-billing-current = { $price } · nuværende abonnement
ios-learn-quota = Abonnementet { $plan } · { $badge }
ios-learn-deck = Bunken »{ $name }«: { $count } kort{ $added }
ios-learn-insert = Indsæt »{ $kind }« i noten
ios-learn-quiz-progress = Quiz · { $index }/{ $total }
ios-learn-score = Resultat: { $percent } % ({ $correct } rigtige, { $incorrect } forkerte, { $skipped } sprunget over)
ios-learn-turns = { $count ->
    [one] 1 udveksling
   *[other] { $count } udvekslinger
}
ios-library-folder-count = { $title }, { $count ->
    [one] 1 note
   *[other] { $count } noter
}
ios-library-folder-delete-notes = { $count ->
    [one] 1 note flyttes
   *[other] { $count } noter flyttes
} til »Nyligt slettet«.
ios-transcript-speaker = Taler { $n }
ios-study-deck-stats = { $cards } kort · { $new } nye · { $learning } under indlæring · { $review } til repetition
ios-graph-range-prompt = { $label } (tom: automatisk)
ios-graph-engine = Motor: { $engine }
ios-calendar-in-minutes = Om { $minutes } min.
ios-calendar-upcoming = Kommende · { $day }
ios-calendar-connecting = Afslut forbindelsen til { $provider } i loginvinduet.
ios-calendar-connect-error = Kunne ikke forbinde ({ $reason }).
ios-calendar-ics-link = ICS-link · { $host }
ios-calendar-last-update = Senest opdateret: { $time }
ios-calendar-parsing = Analyserer »{ $name }«…
ios-settings-about = Dowze Note { $version } — PDF-motor: { $engine }
ios-pages-page = Side { $n }
ios-audio-recording-in = Optager i »{ $note }«

## Shell logic (dowze-note-ios-core)
ios-a11y-touchez-deux-fois-activer-desactiver = Dobbelttryk for at slå til eller fra.
ios-a11y-outil-actif-touchez-deux-fois = Aktivt værktøj. Dobbelttryk for at justere stilen.
ios-a11y-outil-actif = Aktivt værktøj.
ios-a11y-touchez-deux-fois-choisir-cet = Dobbelttryk for at vælge dette værktøj.
ios-a11y-note-sans-titre = Unavngivet note
ios-a11y-encre-noire = Blæksort
ios-a11y-ardoise = Skifer
ios-a11y-sarcelle = Petrol
ios-a11y-bleu = Blå
ios-a11y-violet = Lilla
ios-a11y-framboise = Hindbær
ios-a11y-rouge = Rød
ios-a11y-orange = Orange
ios-a11y-jaune = Gul
ios-a11y-vert = Grøn
ios-a11y-brun = Brun
ios-a11y-blanc = Hvid
ios-bar-enregistrement = Optager
ios-bar-pause = Sat på pause
ios-bar-ecriture = Gemmer…
ios-menu-appliquer-rognage = Anvend beskæring
ios-menu-image-entiere = Hele billedet
ios-menu-annuler = Annuller
ios-menu-coller = Indsæt
ios-menu-deverrouiller-page = Lås side op
ios-menu-couper = Klip
ios-menu-copier = Kopiér
ios-menu-dupliquer = Dupliker
ios-menu-couleur = Farve
ios-menu-grouper = Gruppér
ios-menu-degrouper = Ophæv gruppe
ios-menu-ordre = Arrangér
ios-menu-premier-plan = Placer forrest
ios-menu-avancer = Flyt fremad
ios-menu-reculer = Flyt bagud
ios-menu-arriere-plan = Placer bagerst
ios-menu-verrouiller = Lås
ios-menu-enregistrer-comme-autocollant = Gem som mærkat…
ios-menu-modifier-graphique = Rediger graf…
ios-menu-convertir = Konvertér
ios-menu-texte = Til tekst
ios-menu-formule-latex = Til formel (LaTeX)
ios-menu-graphique = Til graf
ios-menu-rogner = Beskær
ios-menu-pivoter-gauche = Rotér til venstre
ios-menu-pivoter-droite = Rotér til højre
ios-menu-miroir-horizontal = Spejlvend vandret
ios-menu-miroir-vertical = Spejlvend lodret
ios-menu-supprimer = Slet
ios-export-note-encre-ntb = Dowze Note-note (.ntb)
ios-export-texte-enrichi-rtf = Formateret tekst (RTF)
ios-export-texte-brut = Ren tekst
ios-export-images-png-pages = PNG-billeder (sider)
ios-export-images-jpeg-pages = JPEG-billeder (sider)
ios-graph-minimum-doit-etre-inferieur-maximum = Minimum skal være mindre end maksimum.
ios-graph-automatique = Automatisk
ios-graph-saisissez-expression-par-exemple-x = Indtast et udtryk, f.eks. x^2 eller sin(x).
ios-graph-deux-fonctions-plus-par-graphique = Højst to funktioner pr. graf.
ios-paywall-fonction-offre-superieure = Funktion i et højere abonnement
ios-paywall-cette-fonction-n-est-pas = Denne funktion er ikke med i dit abonnement.
ios-paywall-quota-atteint = Kvoten er nået
ios-paywall-vous-avez-utilise-tout-quota = Du har brugt hele kvoten for denne periode.
ios-paywall-contactez-administrateur-votre-organisation = Kontakt din organisations administrator.
ios-reminder-evenement = Begivenhed
ios-reminder-commence-maintenant-touchez-enregistrer-prendre = Starter nu — tryk på »Optag« for at tage noter.
ios-reminder-commence-1-minute = Starter om 1 minut.
ios-shortcut-nouvelle-note = Ny note
ios-shortcut-nouvelle-note-depuis-modele = Ny note fra skabelon
ios-shortcut-nouvelle-fenetre = Nyt vindue
ios-shortcut-reglages = Indstillinger
ios-shortcut-afficher-masquer-bibliotheque = Vis eller skjul bibliotek
ios-shortcut-aide = Hjælp
ios-shortcut-rechercher = Find
ios-shortcut-resultat-suivant = Næste resultat
ios-shortcut-resultat-precedent = Forrige resultat
ios-shortcut-dupliquer = Dupliker
ios-shortcut-mettre-corbeille = Flyt til papirkurven
ios-shortcut-annuler = Fortryd
ios-shortcut-retablir = Annuller fortryd
ios-shortcut-imprimer = Udskriv
ios-shortcut-partager = Del
ios-shortcut-gestionnaire-pages = Sidehåndtering
ios-shortcut-selecteur-notes = Notevælger
ios-shortcut-mode-concentration = Fokustilstand
ios-shortcut-mode-nuit = Nattilstand
ios-shortcut-zoom-100 = Zoom 100 %
ios-shortcut-zoom-avant = Zoom ind
ios-shortcut-zoom-arriere = Zoom ud
ios-shortcut-page-precedente = Forrige side
ios-shortcut-page-suivante = Næste side
ios-shortcut-vue-suivante = Næste visning
ios-shortcut-vue-precedente = Forrige visning
ios-shortcut-zone-texte = Tekstfelt
ios-shortcut-photo = Foto
ios-shortcut-maths = Matematik
ios-shortcut-graphe = Graf
ios-shortcut-audio-10-s = Lyd −10 s
ios-shortcut-audio-10-s-2 = Lyd +10 s
ios-shortcut-enregistrer = Optag
ios-shortcut-fermer = Luk
ios-shortcut-copier = Kopiér
ios-shortcut-couper = Klip
ios-shortcut-coller = Indsæt
ios-shortcut-tout-selectionner = Vælg alt
ios-shortcut-supprimer-selection = Slet markering
ios-shortcut-gras = Fed
ios-shortcut-italique = Kursiv
ios-shortcut-souligne = Understreget
ios-shortcut-augmenter-retrait = Forøg indrykning
ios-shortcut-diminuer-retrait = Formindsk indrykning
ios-shortcut-terminer-saisie = Afslut redigering
ios-shortcut-supprimer = Slet
ios-shortcut-outil-1 = Værktøj 1
ios-shortcut-outil-2 = Værktøj 2
ios-shortcut-outil-3 = Værktøj 3
ios-shortcut-outil-4 = Værktøj 4
ios-shortcut-outil-5 = Værktøj 5
ios-shortcut-outil-6 = Værktøj 6
ios-shortcut-outil-7 = Værktøj 7
ios-shortcut-outil-8 = Værktøj 8
ios-shortcut-outil-9 = Værktøj 9
ios-store-transaction-sans-identifiant = transaktion uden id
ios-store-achat-refuse-par-app-store = købet blev afvist af App Store
ios-study-revoir = Igen
ios-study-difficile = Svær
ios-study-bien = God
ios-study-facile = Let
ios-sync-adresse-doit-commencer-par-ws = Adressen skal starte med ws:// eller wss://
ios-sync-adresse-incomplete = Ufuldstændig adresse
ios-sync-desactivee-vos-notes-restent-cet = Fra — dine noter bliver på denne enhed.
ios-transcript-file-attente = I kø
ios-transcript-chargement-modele = Indlæser model…
ios-transcript-prete = Klar
ios-transcript-aucune-parole-detectee = Ingen tale registreret
ios-transcript-echec = Mislykkedes
ios-transcript-annulee = Annulleret
ios-transcript-pas-encore-transcrit = Ikke transskriberet endnu
ios-transcript-model-ready = klar
ios-transcript-model-failed = mislykkedes
ios-transcript-model-to-download = skal downloades

## Shell logic: messages with arguments
ios-paywall-note-limit-title = Grænsen for noter er nået
ios-paywall-note-limit = Dit abonnement tillader { $limit } noter.
ios-paywall-recover-title = Kan ikke gendanne
ios-paywall-recover = Dit abonnement tillader { $limit } noter: frigør plads, eller skift abonnement.
ios-paywall-history-title = Begrænset historik
ios-paywall-history = Dit abonnement gemmer { $days } dages historik.
ios-paywall-cards-title = Grænse for kort
ios-paywall-cards = Du kan importere { $remaining } kort mere.
ios-reminder-starts-in = Starter om { $minutes } minutter.
ios-transcript-downloading-model = Downloader model… { $pct } %
ios-transcript-transcribing = Transskriberer… { $pct } %
ios-transcript-failed-reason = Mislykkedes: { $error }
ios-transcript-model-paused = sat på pause ved { $pct } %
ios-transcript-model-downloading = downloader… { $pct } %
ios-transcript-model-line = { $id } — { $size } MB, { $state }
ios-a11y-page-zoom = Side { $page } af { $pages }, zoom { $zoom } %
ios-a11y-favorite = favorit
ios-a11y-color-hex = Farve #{ $hex }
ios-sync-pending = { $count ->
    [one] 1 ventende ændring
   *[other] { $count } ventende ændringer
}
ios-sync-peers = { $count ->
    [one] 1 enhed forbundet
   *[other] { $count } enheder forbundet
}
ios-graph-two-numbers = »{ $input }«: der forventes to tal, f.eks. −10, 10

## Web-skal (apps/dowze-note-web), nøgler `web-<module>-…`; tilføjet 14. november 2026.

# web : account
web-account-connexion-impossible = Login mislykkedes
web-account-lien-ne-correspond-demande = Dette link matcher ikke en loginanmodning fra denne browser.
web-account-connecte-bibliotheque-compte-arrive = Logget ind på { $server } ({ $email }): dit kontobibliotek kommer via synkronisering.
web-account-jeton-absent = token mangler
web-account-appareil-non-enregistre = enheden er ikke registreret
web-account-deconnecte-notes-restent-cet = Logget ud: dine noter bliver på denne enhed.

# web : audio
web-audio-audio-non-disponible-version = Lyd er ikke tilgængelig i denne version.
web-audio-enregistrement-impossible = Optagelse mislykkedes
web-audio-micro-indisponible = Mikrofon ikke tilgængelig: { $e }
web-audio-audio = Lyd
web-audio-enregistrement-cours-autre-note = Optagelse i gang i en anden note
web-audio-depart = Starter om { $countdown }
web-audio-reprendre-enregistrement = Genoptag optagelse
web-audio-mettre-enregistrement-pause = Sæt optagelse på pause
web-audio-arreter = Stop
web-audio-reculer-10-secondes = 10 sekunder tilbage
web-audio-pause = Pause
web-audio-lire = Afspil
web-audio-avancer-10-secondes = 10 sekunder frem
web-audio-position-lecture = Afspilningsposition
web-audio-vitesse-lecture = Afspilningshastighed
web-audio-pendant-lecture-encre-ecrite = Under afspilning nedtones eller skjules blæk, der er skrevet senere
web-audio-encre-venir-masquee = Kommende blæk skjult
web-audio-encre-venir-attenuee = Kommende blæk nedtonet
web-audio-enregistrements = Optagelser
web-audio-nouvel-enregistrement = Ny optagelse
web-audio-lire-2 = Afspil { $name }
web-audio-nom-enregistrement = Optagelsens navn
web-audio-exporter-ogg = Eksportér (Ogg)
web-audio-exporter-ogg-2 = Eksportér { $name } som Ogg
web-audio-exporter-wav = Eksportér (WAV)
web-audio-exporter-wav-2 = Eksportér { $name } som WAV
web-audio-transcrire = Transskribér
web-audio-transcrire-2 = Transskribér { $name }
web-audio-supprimer = Slet { $name }

# web : billing
web-billing-contactez-administrateur-organisation = Kontakt din organisations administrator.
web-billing-fonction-desactivee-organisation = Funktionen er slået fra af din organisation.
web-billing-limite-notes-atteinte = Grænsen for noter er nået
web-billing-offre-permet-notes-vous =
    Dit abonnement tillader { $limit ->
        [one] { $limit } note
       *[other] { $limit } noter
    }: du kan stadig oprette { $allowed }.
web-billing-offre-permet-notes-passez =
    Dit abonnement tillader { $limit ->
        [one] { $limit } note
       *[other] { $limit } noter
    }. Opgrader for at oprette flere.
web-billing-restauration-impossible = Gendannelse mislykkedes
web-billing-offre-permet-notes =
    Dit abonnement tillader { $limit ->
        [one] { $limit } note
       *[other] { $limit } noter
    }.
web-billing-fonction-offre-superieure = Funktion i højere abonnement
web-billing-chat-avec-notes-fait = Chat med dine noter er en del af det højere abonnement.
web-billing-syntheses-ia-font-partie = AI-opsummeringer er en del af det højere abonnement.
web-billing-quiz-fiches-ia-font = AI-quizzer og studiekort er en del af det højere abonnement.
web-billing-transcription-fait-partie-offre = Transskription er en del af det højere abonnement.
web-billing-conversion-maths-fait-partie = Matematikkonvertering er en del af det højere abonnement.
web-billing-fonction-fait-partie-offre = Denne funktion ({ $c }) er en del af det højere abonnement.
web-billing-quota-atteint = Kvote nået
web-billing-vous-avez-utilise-tout = Du har brugt hele kvoten i gratisabonnementet.
web-billing-quota-se-reinitialise = Din kvote nulstilles den { $v0 }.
web-billing-quota-epuise-periode = Din kvote er brugt op for denne periode.
web-billing-historique-limite = Begrænset historik
web-billing-offre-garde-jours-historique =
    Dit abonnement gemmer { $unlocked_days ->
        [one] { $unlocked_days } dags historik
       *[other] { $unlocked_days } dages historik
    }.
web-billing-limite-cartes = Grænse for kort
web-billing-vous-pouvez-encore-importer =
    Du kan stadig importere { $remaining ->
        [one] { $remaining } kort
       *[other] { $remaining } kort
    }.
web-billing-fermer = Luk
web-billing-organisation-gere-abonnement-contactez = Din organisation administrerer dit abonnement: kontakt dens administrator.
web-billing-compris = Forstået
web-billing-passer = Opgrader til { $plan }
web-billing-voir-offres = Se abonnementer
web-billing-renouvellement-automatique = Fornyes automatisk den { $v0 }
web-billing-expire = Udløber den { $v0 }
web-billing-se-termine = Slutter den { $v0 }
web-billing-essai-se-termine-j = Prøveperiode: slutter den { $v0 } ({ $days_left } d)
web-billing-paiement-refuse-mettez-jour = Betaling afvist: opdater din betalingsmetode før { $v0 }
web-billing-ouverture-paiement = Åbner betaling…
web-billing-activation-abonnement = Aktiverer dit abonnement…
web-billing-paiement-attente = Betaling afventer
web-billing-achat-impossible = Køb mislykkedes ({ $error })
web-billing-abonnement-actif-merci = { $plan }-abonnement aktivt. Tak!
web-billing-abonnement = Abonnement
web-billing-payant = Betalt
web-billing-gerer-abonnement = Administrer abonnement
web-billing-utilisation-ia = AI-forbrug · { $percent } %
web-billing-code-cadeau-ou-promotionnel = Gave- eller rabatkode
web-billing-utiliser = Indløs
web-billing-actualiser = Opdater

# web : calendar
web-calendar-calendrier-synchronise = Kalender synkroniseret.
web-calendar-synchronisation-calendrier-impossible = Synkronisering af kalender mislykkedes.
web-calendar-deconnexion-impossible-reessayez = Afbrydelse mislykkedes: prøv igen.
web-calendar-lien-calendrier-refuse = Kalenderlink afvist ({ $v0 }).
web-calendar-calendrier-ajoute = Kalenderen { $v0 } er tilføjet.
web-calendar-connexion-calendrier-impossible = Forbindelse til kalender mislykkedes.
web-calendar-pensez-aussi-retirer-acces = Husk også at fjerne Dowze Notes adgang i din Microsoft-konto.
web-calendar-min-ouvrez-encre-prendre = Om { $minutes_until_start } min · åbn Dowze Note for at tage noter
web-calendar-maintenant-ouvrez-encre-prendre = Nu · åbn Dowze Note for at tage noter
web-calendar-commande-illisible = ulæselig kommando: { $e }
web-calendar-toute-journee = Hele dagen
web-calendar-cours = Nu
web-calendar-bientot = Snart
web-calendar-termine = Afsluttet
web-calendar-ouvrir-note = Åbn note
web-calendar-enregistrer = Optag
web-calendar-prendre-notes = Tag noter
web-calendar-rejoindre = Deltag
web-calendar-rappel-active = Påmindelse til
web-calendar-rappel-desactive = Påmindelse fra
web-calendar-rappel-avant-evenement = Påmindelse før begivenheden
web-calendar-venir = Kommende
web-calendar-calendrier = Kalender
web-calendar-connectez-calendrier-retrouver-cours = Forbind din kalender for at se dine timer og møder her, med en note klar til hver.
web-calendar-connecter-calendrier = Forbind en kalender
web-calendar-je-ai-calendrier = Jeg har ingen kalender
web-calendar-ajoutez-cours-main-ou = Tilføj dine kurser manuelt, eller importér en kursusplan fra kalenderen.
web-calendar-chargement-evenements = Indlæser begivenheder…
web-calendar-encre-acces-agenda-reconnectez = Dowze Note har ikke adgang til din kalender: forbind den igen, og tillad læsning.
web-calendar-connexion-calendrier-expire = Forbindelsen til din kalender er udløbet.
web-calendar-reconnecter = Forbind igen
web-calendar-evenements-indisponibles = Begivenheder ikke tilgængelige.
web-calendar-reessayer = Prøv igen
web-calendar-rien-prevu-prochains-jours = Intet planlagt de næste par dage.
web-calendar-min = Om { $minutes_until_start } min
web-calendar-maintenant = Nu
web-calendar-rappel = Påmindelse
web-calendar-ignorer-rappel = Afvis påmindelse
web-calendar-demandez-accord-participants-avant = Bed deltagerne om samtykke, før du optager.
web-calendar-ne-plus-prevenir = Mind mig ikke om det igen
web-calendar-recevoir-aussi-notification-systeme = Få også en systemnotifikation
web-calendar-synchronisation = Synkroniserer…
web-calendar-synchroniser = Synkroniser
web-calendar-journee = Dag
web-calendar-jour-precedent = Forrige dag
web-calendar-jour-suivant = Næste dag
web-calendar-plus-evenements-aujourd-hui = Ikke flere begivenheder i dag.
web-calendar-aucun-evenement-jour = Ingen begivenheder den dag.
web-calendar-sources-evenements = Kilder og begivenheder
web-calendar-sources = Kilder
web-calendar-connectez-vous-compte-encre = Log ind på en Dowze Note-konto (Indstillinger → Konto) for at forbinde Google Kalender eller Outlook.
web-calendar-deconnecter = Afbryd forbindelse
web-calendar-connexion = Opretter forbindelse…
web-calendar-acces-agenda-refuse = Adgang til kalender nægtet.
web-calendar-connexion-impossible = Forbindelse mislykkedes.
web-calendar-google-agenda = Google Kalender
web-calendar-outlook = Outlook
web-calendar-retirer = Fjern
web-calendar-lien-calendrier-ics = ICS-kalenderlink
web-calendar-ajouter = Tilføj
web-calendar-ajouter-evenement = Tilføj en begivenhed
web-calendar-nom-cours-reunion = Navn (kursus, møde…)
web-calendar-nom-evenement = Begivenhedens navn
web-calendar-date = Dato
web-calendar-heure = Tidspunkt
web-calendar-chaque-semaine = {" "}Hver uge
web-calendar-syllabus = Kursusplan
web-calendar-analyse-syllabus = Analyserer din kursusplan…
web-calendar-ajout-cours = Tilføjer kurset…
web-calendar-echec-analyse-syllabus = Analysen af kursusplanen mislykkedes
web-calendar-importez-syllabus-cours-pdf = Importér en kursusplan (PDF): Dowze Note foreslår de timer og eksamener, der skal tilføjes.
web-calendar-importer-syllabus = Importér en kursusplan…
web-calendar-cours-2 = Kurser
web-calendar-exporter-seances-ics = Eksportér timer (ICS)
web-calendar-nom-cours = Kursusnavn
web-calendar-ajouter-cours = Tilføj kurset
web-calendar-annuler = Annuller

# web : canvas
web-canvas-surface-non-configurable = overfladen kan ikke konfigureres

# web : capture
web-capture-webaudio-indisponible = WebAudio ikke tilgængelig

# web : core
web-core-identifiant-invalide = ugyldigt id
web-core-ouverture-impossible = Kan ikke åbne
web-core-encre-ouverte-ecriture-autre = Dowze Note er åben til redigering i en anden fane.
web-core-creation-impossible = Kan ikke oprette
web-core-note-placee-supprimees-recemment = Noten er flyttet til Nyligt slettet.
web-core-notes-placees-supprimees-recemment =
    { $n ->
        [one] { $n } note er flyttet
       *[other] { $n } noter er flyttet
    } til Nyligt slettet.
web-core-suppression-impossible = Kan ikke slette

# web : io
web-io-import = Importerer »{ $name }« ({ $v1 }/{ $n })…
web-io-import-2 = Importerer »{ $name }«…
web-io-import-incomplet = Import ufuldstændig
web-io-importe = Importeret: { $v0 }
web-io-fichiers-importes =
    { $len ->
        [one] { $len } fil importeret
       *[other] { $len } filer importeret
    }.
web-io-documents-ne-peuvent-encore = dokumenter kan endnu ikke placeres på en whiteboard; importér det i en ny note
web-io-pages-ajoutees =
    { $name } ({ $n ->
        [one] { $n } side tilføjet
       *[other] { $n } sider tilføjet
    })
web-io-note-ios-illisible = Ulæselig iOS-note: { $e }
web-io-image-illisible-png-jpeg = ulæseligt billede (PNG, JPEG, GIF eller WebP)
web-io-aucune-note-ouverte = ingen note åben
web-io-format-non-pris-charge = format understøttes ikke (PDF, billeder, .ntb, .note)
web-io-files = Filer
web-io-note = Note
web-io-format-non-pris-charge-2 = format understøttes ikke
web-io-export = Eksporterer…
web-io-exporte = Eksporteret: { $v0 }
web-io-fichiers-exportes =
    { $n ->
        [one] { $n } fil eksporteret
       *[other] { $n } filer eksporteret
    }
web-io-export-impossible = Eksport mislykkedes
web-io-note-exportee = Note eksporteret.
web-io-notes-exportees =
    { $len ->
        [one] { $len } note eksporteret
       *[other] { $len } noter eksporteret
    }.
web-io-export-incomplet = Eksport ufuldstændig
web-io-impression-impossible = Kan ikke udskrive
web-io-archive-bibliotheque = Biblioteksarkiv…
web-io-archive-exportee-ko = Arkiv eksporteret ({ $v0 } KB)
web-io-archive-impossible = Arkivering mislykkedes
web-io-restauration = Gendanner…
web-io-bibliotheque-restauree-note-deja =
    Bibliotek gendannet: { $restored ->
        [one] { $restored } note
       *[other] { $restored } noter
    }, { $skipped } fandtes allerede

# web : learn
web-learn-note-ouverte = Note åbnet
web-learn-note-inconnue = Ukendt note
web-learn-enregistrement-demarre = Optagelse startet
web-learn-learn-ouvert = Learn åbnet
web-learn-outil-indisponible-web = Værktøjet { $other } er ikke tilgængeligt på nettet
web-learn-note-creee-elle-arrive = Noten »{ $title }« er oprettet: den kommer via synkronisering.
web-learn-aucun-resultat-inserer = Intet resultat at indsætte.
web-learn-note-change-depuis-demande = Noten er ændret siden anmodningen: kør »Færdiggør mine noter« igen.
web-learn-regenerer = Generér igen
web-learn-generer = Generér
web-learn-ajoute-note = Føjet til noten.
web-learn-inserer-note = Indsæt i note
web-learn-bonnes-reponses-erreurs-passees =
    { $correct ->
        [one] { $correct } rigtig
       *[other] { $correct } rigtige
    }, { $incorrect ->
        [one] { $incorrect } forkert
       *[other] { $incorrect } forkerte
    }, { $skipped } sprunget over.
web-learn-recommencer = Start forfra
web-learn-question = Spørgsmål { $v0 } af { $total }
web-learn-precedente = Forrige
web-learn-passer = Spring over
web-learn-explication = Forklarer…
web-learn-terminer = Afslut
web-learn-suivante = Næste
web-learn-quiz-choix-multiples-contenu = En multiple choice-quiz om notens indhold.
web-learn-nouveau-quiz = Ny quiz
web-learn-creer-quiz = Opret en quiz
web-learn-commencer-questions =
    Start ({ $n ->
        [one] { $n } spørgsmål
       *[other] { $n } spørgsmål
    })
web-learn-portee-discussion = Samtalens omfang
web-learn-note = Denne note
web-learn-toutes-notes = Alle noter
web-learn-discussions-precedentes = Tidligere samtaler
web-learn-discussions = Samtaler…
web-learn-historique = Historik
web-learn-posez-question-notes-assistant = Stil et spørgsmål om dine noter: assistenten henviser til de noter, den bruger, og beder om din godkendelse, før den handler.
web-learn-recherche-notes = Søger i dine noter
web-learn-autoriser = Tillad
web-learn-refuser = Afvis
web-learn-note-citee = Citeret note
web-learn-quota-messages-atteint = Beskedkvote nået
web-learn-question-2 = Dit spørgsmål…
web-learn-message = Besked
web-learn-envoyer = Send
web-learn-learn = Learn
web-learn-utilisation-ia = AI-forbrug
web-learn-fermer-learn = Luk Learn
web-learn-chargement-learn = Indlæser Learn…
web-learn-learn-chat-passent-serveur = Learn og chat går gennem Dowze Note-serveren: log ind (Indstillinger → Konto).
web-learn-se-connecter = Log ind
web-learn-synthese = Opsummering
web-learn-quiz = Quiz
web-learn-fiches = Studiekort
web-learn-chat = Chat
web-learn-points-cles = Hovedpunkter
web-learn-actions = Opgaver
web-learn-completer-mes-notes = Færdiggør mine noter
web-learn-fiches-question-reponse-tirees = Studiekort med spørgsmål og svar fra noten, føjet til dens studiekort.
web-learn-fiches-2 =
    { $card_count ->
        [one] { $card_count } studiekort
       *[other] { $card_count } studiekort
    } i »{ $deck_name }«
web-learn-cours-synchronisation = {" "}(synkroniserer)
web-learn-reviser = Repetér
web-learn-creer-fiches = Opret studiekort

# web : pdfimport
web-pdfimport-pdf-illisible = Ulæselig PDF: { $e }
web-pdfimport-pdf-illisible-aucune-page = Ulæselig PDF: ingen sider
web-pdfimport-modele-inconnu = ukendt skabelon
web-pdfimport-modele-vide = tom skabelon
web-pdfimport-page-inconnue = ukendt side
web-pdfimport-pages-ajoutees =
    { $n ->
        [one] { $n } side tilføjet
       *[other] { $n } sider tilføjet
    } ({ $file_name }).
web-pdfimport-insertion-impossible = Indsættelse mislykkedes: { $e }

# web : pdfworker
web-pdfworker-worker-pdf-indisponible = PDF-worker ikke tilgængelig
web-pdfworker-worker-pdf-interrompu = PDF-worker afbrudt
web-pdfworker-apercu-vide = tom forhåndsvisning
web-pdfworker-stockage-indisponible = lager ikke tilgængeligt
web-pdfworker-document-pdf-absent = PDF-dokument mangler
web-pdfworker-page-vide = tom side

# web : persist
web-persist-echec-requete-indexeddb = IndexedDB-forespørgsel mislykkedes
web-persist-transaction-indexeddb-echec = IndexedDB-transaktion mislykkedes
web-persist-transaction-indexeddb-annulee-quota = IndexedDB-transaktion afbrudt (kvote?)
web-persist-indexeddb-indisponible = IndexedDB ikke tilgængelig

# web : present
web-present-presentation-impossible = Kan ikke præsentere
web-present-navigateur-bloque-fenetre-presentation = Browseren blokerede præsentationsvinduet (pop op-vinduer).
web-present-presentation-deplacez-fenetre-autre = Præsentation: flyt vinduet til den anden skærm (Esc for at stoppe).
web-present-presentation-autre-ecran-echap = Præsenterer på den anden skærm (Esc for at stoppe).
web-present-presentation-seul-ecran-detecte = Præsentation: kun én skærm fundet; vinduet bliver her.
web-present-document = intet dokument
web-present-encre-presentation = Dowze Note — præsentation
web-present-body = ingen body

# web : recognize
web-recognize-worker-reconnaissance-indisponible = genkendelses-worker ikke tilgængelig
web-recognize-worker-interrompu = worker afbrudt
web-recognize-formule-non-lue = formlen blev ikke læst
web-recognize-selection-ne-contient-ecriture = Markeringen indeholder ingen håndskrift
web-recognize-conversion-maths-serveur-connectez = Matematikkonvertering via serveren: log ind (Indstillinger → Konto), eller slå den lokale model til (Indstillinger → Håndskrift og tegning).
web-recognize-conversion-impossible = konvertering mislykkedes
web-recognize-rien-ete-reconnu = Intet blev genkendt
web-recognize-ecriture-convertie-texte = Håndskrift konverteret til tekst.
web-recognize-formule-convertie-latex-modifiable = Formel konverteret (redigerbar LaTeX).
web-recognize-graphique-cree = Graf oprettet.
web-recognize-texte-reconnu-page-il =
    Tekst genkendt på { $n ->
        [one] { $n } side
       *[other] { $n } sider
    }: den er nu søgbar.
web-recognize-image-absente = billede mangler
web-recognize-reconnaissance-ecriture = Håndskriftsgenkendelse
web-recognize-convertir-ecriture-texte-chercher = Konvertér håndskrift til tekst, søg i håndskrift og scannede PDF'er. Åbne PP-OCRv5-modeller kører i browseren (≈ 21 MB, hentes én gang).
web-recognize-langue-ecriture = Håndskriftens sprog
web-recognize-recherche-ecriture = Søgning i håndskrift
web-recognize-pages-reconnues-repos-fois = Sider genkendes i inaktiv tid, én ad gangen.
web-recognize-modeles-presents-cet-appareil = Modellerne findes på denne enhed.
web-recognize-modele-ecriture-present-detecteur = Håndskriftsmodel til stede; detektor (OCR) skal stadig hentes.
web-recognize-modeles-non-telecharges = Modellerne er ikke hentet.
web-recognize-telechargement-mo-fichiers =
    Henter… { $v0 } MB ({ $files ->
        [one] { $files } fil
       *[other] { $files } filer
    })
web-recognize-telechargement-impossible = Hentning mislykkedes: { $e }
web-recognize-telecharger-21-mo = Hent (≈ 21 MB)
web-recognize-conversion-maths-appareil = Matematikkonvertering på enheden
web-recognize-modele-pix2text-120-mo = Pix2Text-model (≈ 120 MB). Ellers læses formlen af Dowze Note-serveren (konto påkrævet).
web-recognize-modele-maths-indisponible = Matematikmodel ikke tilgængelig: { $e }
web-recognize-telechargement-modele-reconnaissance-mo = Henter genkendelsesmodellen… { $v0 } MB
web-recognize-reconnaissance = Genkender…
web-recognize-bornes-ecrivez-min-max = Grænser »{ $s }«: skriv »min ; max«
web-recognize-ecrivez-moins-fonction-exemple = Skriv mindst én funktion (f.eks. »x^2« eller »y = sin x«).
web-recognize-deux-fonctions-plus = Højst to funktioner.
web-recognize-modifier-graphique = Redigér graf
web-recognize-graphique = Graf
web-recognize-fonction = Funktion
web-recognize-seconde-fonction-facultative = Anden funktion (valgfri)
web-recognize-g-x-sin-x = g(x) = sin x
web-recognize-quadrillage = {" "}Gitter
web-recognize-points-remarquables = {" "}Vigtige punkter
web-recognize-graduations = {" "}π-inddeling
web-recognize-placer = Placér

# web : services
web-services-services-indisponibles-module-non = Tjenester ikke tilgængelige (modul ikke indlæst).
web-services-module-services-non-charge = tjenestemodul ikke indlæst

# web : text
web-text-occupe = optaget
web-text-lien-non-pris-charge = Linket understøttes ikke.

# web : transcribe
web-transcribe-aucune-parole-detectee = Ingen tale registreret
web-transcribe-audio-illisible-serveur = Lyden kan ikke læses af serveren
web-transcribe-quota-transcription-epuise = Transskriptionskvoten er brugt op
web-transcribe-serveur-pu-transcrire-cet = Serveren kunne ikke transskribere denne optagelse
web-transcribe-serveur-occupe-reessayez-plus = Serveren er optaget: prøv igen senere
web-transcribe-echec-transcription = Transskription mislykkedes
web-transcribe-echec-transcription-2 = Transskription mislykkedes ({ $c })
web-transcribe-serveur-injoignable = Serveren kan ikke nås
web-transcribe-note-absente-serveur-attendez = Noten er ikke på serveren endnu: vent, til synkroniseringen er færdig
web-transcribe-erreur-serveur = Serverfejl ({ $status })
web-transcribe-connectez-vous-compte-encre = Log ind på en Dowze Note-konto (Indstillinger → Konto) for at transskribere med serveren.
web-transcribe-audio-enregistrement-introuvable-cet = Optagelsens lyd blev ikke fundet på denne enhed.
web-transcribe-compte-deconnecte = Konto logget ud
web-transcribe-reponse-serveur-illisible = Ulæseligt svar fra serveren
web-transcribe-delai-depasse = Tiden udløb
web-transcribe-transcription-terminee-aucune-parole = Transskription færdig: ingen tale registreret.
web-transcribe-transcription-terminee-segments =
    Transskription færdig ({ $n ->
        [one] { $n } segment
       *[other] { $n } segmenter
    }).
web-transcribe-transcription-copiee = Transskription kopieret.
web-transcribe-transcriptions = Transskriptioner
web-transcribe-transcription = Transskription
web-transcribe-langue-transcription = Transskriptionssprog
web-transcribe-copier-toute-transcription = Kopiér hele transskriptionen
web-transcribe-rechercher-transcription = Søg i transskriptionen
web-transcribe-resultats = Resultater
web-transcribe-aucun-passage-trouve = Ingen passage fundet
web-transcribe-file-serveur = I kø på serveren…
web-transcribe-transcription-cours = Transskriberer…
web-transcribe-lire-partir = Afspil fra { $time_label }

# web : dialogs
web-dialogs-supprimer-definitivement-note = Vil du slette denne note permanent?
web-dialogs-supprimer-definitivement-notes =
    Vil du slette { $len ->
        [one] { $len } note
       *[other] { $len } noter
    } permanent?
web-dialogs-action-definitive-note-fichiers = Dette kan ikke fortrydes: noten og dens filer slettes fra denne enhed.
web-dialogs-supprimer-definitivement = Slet permanent
web-dialogs-supprimee-definitivement = Slettet permanent.
web-dialogs-supprimer = Vil du slette »{ $title }«?
web-dialogs-sous-dossiers-sont-supprimes =
    Dens undermapper slettes, og { $n ->
        [one] { $n } note flyttes
       *[other] { $n } noter flyttes
    } til Nyligt slettet (30 dage).
web-dialogs-dossier-sous-dossiers-sont = Mappen og dens undermapper slettes.
web-dialogs-supprimer-2 = Slet
web-dialogs-vider-supprimees-recemment = Vil du tømme Nyligt slettet?
web-dialogs-toutes-notes-corbeille-seront = Alle noter i papirkurven slettes permanent fra denne enhed.
web-dialogs-vider = Tøm
web-dialogs-corbeille-videe = Papirkurven er tømt.
web-dialogs-passer-disposition-paginee = Vil du skifte til layout med sider?
web-dialogs-contenu-suit-marges-limites = Indholdet følger sidens margener og kanter. Alt uden for skjules, men intet går tabt.
web-dialogs-continuer-paginee = Fortsæt med sider
web-dialogs-disposition-paginee-appliquee = Layout med sider anvendt.
web-dialogs-passer-disposition-sans-pages = Vil du skifte til layout uden sider?
web-dialogs-plus-limites-page-contenu = Ikke flere sidekanter: indholdet kan blive lidt omarrangeret, uden at noget går tabt.
web-dialogs-continuer-sans-pages = Fortsæt uden sider
web-dialogs-disposition-sans-pages-appliquee = Layout uden sider anvendt.
web-dialogs-renommer-note = Omdøb note
web-dialogs-titre = Titel
web-dialogs-renommer = Omdøb
web-dialogs-modifier-dossier = Redigér mappe
web-dialogs-nom = Navn
web-dialogs-couleur = Farve
web-dialogs-aucune-couleur = Ingen farve
web-dialogs-emoji-facultatif = Emoji (valgfri)
web-dialogs-modification-impossible = Redigering mislykkedes
web-dialogs-deplacer-note = Flyt note
web-dialogs-deplacer-notes =
    Flyt { $n ->
        [one] { $n } note
       *[other] { $n } noter
    }
web-dialogs-destination = Destination
web-dialogs-deplacee-non-classees = Flyttet til Ikke arkiveret.
web-dialogs-non-classees = Ikke arkiveret
web-dialogs-deplacee = Flyttet til »{ $t }«.
web-dialogs-ouvrez-note-personnaliser-boite = Åbn en note for at tilpasse værktøjskassen.
web-dialogs-personnaliser-boite-outils = Tilpas værktøjskasse
web-dialogs-position = Placering
web-dialogs-position-boite-outils = Værktøjskassens placering
web-dialogs-haut = Øverst
web-dialogs-bas = Nederst
web-dialogs-outils-affiches = Viste værktøjer
web-dialogs-monter = Flyt { $label } op
web-dialogs-descendre = Flyt { $label } ned
web-dialogs-dupliquer = Duplikér { $label }
web-dialogs-masquer = Skjul { $label }
web-dialogs-outils-masques = Skjulte værktøjer
web-dialogs-afficher = Vis { $label }

# web : editor
web-editor-sans-titre = Unavngivet
web-editor-element-deverrouille =
    { $value ->
        [one] { $value } element låst op
       *[other] { $value } elementer låst op
    }
web-editor-canevas-ecriture = lærred til håndskrift
web-editor-pages-note-ecrivez-stylet = Notens sider. Skriv med pen, mus eller finger; rullehjul for at rulle, ⌘ + hjul for at zoome.
web-editor-saisie-texte-zone-selectionnee = Tekstindtastning for det markerede felt
web-editor-notes-ouvertes = Åbne noter
web-editor-fermer-onglet = Luk fanen { $title }
web-editor-ouvrir-note-k = Åbn en note (⌘K)
web-editor-ouvrir-note = Åbn en note
web-editor-panneau-droite-actif = Højre panel aktivt
web-editor-panneau-gauche-actif = Venstre panel aktivt
web-editor-echanger-panneaux = Byt paneler
web-editor-echanger-deux-notes-vue = Byt de to noter i delt visning
web-editor-echanger = Byt
web-editor-fermer-vue-partagee = Luk delt visning
web-editor-vue-simple = Enkelt visning
web-editor-barre-note = Notelinje
web-editor-bibliotheque = Bibliotek
web-editor-retour-bibliotheque = Tilbage til biblioteket
web-editor-masquer-bibliotheque = Skjul bibliotek
web-editor-afficher-bibliotheque = Vis bibliotek
web-editor-titre-note = Notens titel
web-editor-lecture-seule = Skrivebeskyttet
web-editor-paginee = Med sider
web-editor-sans-pages = Uden sider
web-editor-tableau-blanc = Whiteboard
web-editor-pages-p = Sider (⌥⌘P)
web-editor-gestionnaire-pages = Sidehåndtering
web-editor-inserer = Indsæt
web-editor-learn-chat = Learn og chat
web-editor-rechercher-note-f = Find i note (⌘F)
web-editor-rechercher-note = Find i note
web-editor-vue-partagee-ouvrir-autre = Delt visning: åbn en anden note til højre
web-editor-vue-partagee = Delt visning
web-editor-mode-concentration = Fokustilstand
web-editor-arreter-presentation = Stop præsentation
web-editor-presenter-autre-ecran = Præsentér på en anden skærm
web-editor-presentation = Præsentation
web-editor-options-note = Noteindstillinger
web-editor-plus-options = Flere muligheder
web-editor-affichage = Visning
web-editor-disposition = Layout
web-editor-tableau-blanc-infini = Uendelig whiteboard
web-editor-niveaux-zoom = Zoomniveauer
web-editor-reinitialiser-zoom = Nulstil zoom
web-editor-exporter-pdf = Eksportér som PDF
web-editor-exporter-ntb = Eksportér som .ntb
web-editor-exporter-texte-markdown = Eksportér tekst (Markdown)
web-editor-exporter-texte-rtf = Eksportér tekst (RTF)
web-editor-exporter-texte-txt = Eksportér tekst (TXT)
web-editor-exporter-pages-png = Eksportér sider som PNG
web-editor-exporter-pages-jpeg = Eksportér sider som JPEG
web-editor-impression-impossible-tableau-blanc = En whiteboard kan ikke udskrives: eksportér som PDF.
web-editor-imprimer = Udskriv
web-editor-papier-page = Sidens papir…
web-editor-inserer-page-modele = Indsæt en skabelonside…
web-editor-cartes-etude = Studiekort
web-editor-personnaliser-boite-outils = Tilpas værktøjskasse…
web-editor-copie-ouverte = Kopi åbnet.
web-editor-dupliquer = Duplikér
web-editor-reglages-encre = Dowze Note-indstillinger
web-editor-canevas-ne-peut-afficher = Lærredet kan ikke vises
web-editor-navigateur-ni-webgpu-ni = Denne browser har hverken brugbar WebGPU eller WebGL 2 (hardwareacceleration slået fra?).
web-editor-recharger-note = Genindlæs noten
web-editor-quitter-mode-concentration-echap = Afslut fokustilstand (Esc)
web-editor-quitter-concentration = Afslut fokus
web-editor-telechargement-cours = { $label }: henter
web-editor-passer-sans-pages = Skift til uden sider
web-editor-navigation-pages = Sidenavigation
web-editor-page-courante = Aktuel side, af { $pages }
web-editor-zoom = Zoom
web-editor-zoom-arriere = Zoom ud
web-editor-zoom-reinitialiser-100 = Zoom { $zoom } %: nulstil til 100 %
web-editor-zoom-avant = Zoom ind
web-editor-selection-objets =
    Markering: { $count ->
        [one] { $count } objekt
       *[other] { $count } objekter
    }
web-editor-couper = Klip
web-editor-copier = Kopiér
web-editor-copie = Kopieret.
web-editor-coller = Indsæt
web-editor-grouper = Gruppér
web-editor-degrouper = Opløs gruppe
web-editor-premier-plan = Placér forrest
web-editor-avancer = Flyt fremad
web-editor-avancer-plan = Flyt ét lag frem
web-editor-reculer = Flyt bagud
web-editor-reculer-plan = Flyt ét lag tilbage
web-editor-arriere-plan = Placér bagerst
web-editor-verrouiller = Lås
web-editor-verrouiller-clic-droit-page = Lås (højreklik på siden for at låse op)
web-editor-verrouille-clic-droit-page = Låst — højreklik på siden for at låse op.
web-editor-epaisseur-pt = Tykkelse { $w } pt
web-editor-rogner = Beskær
web-editor-rogner-image = Beskær billede
web-editor-pivoter = Rotér
web-editor-pivoter-quart-tour = Rotér en kvart omgang
web-editor-miroir-horizontal = Spejlvend vandret
web-editor-miroir-vertical = Spejlvend lodret
web-editor-convertir-encre = Konvertér til blæk
web-editor-convertir-image-encre = Konvertér billede til blæk
web-editor-enregistrer-comme-autocollant = Gem som mærkat
web-editor-convertir-ecriture = Konvertér håndskrift
web-editor-convertir-texte = Konvertér til tekst
web-editor-convertir-ecriture-texte = Konvertér håndskrift til tekst
web-editor-convertir-formule-latex = Konvertér til formel (LaTeX)
web-editor-convertir-ecriture-formule = Konvertér håndskrift til en formel
web-editor-convertir-graphique = Konvertér til graf
web-editor-convertir-fonction-ecrite-graphique = Konvertér den skrevne funktion til en graf
web-editor-couleur-selection = Markeringens farve
web-editor-rognage-image = Beskæring af billede
web-editor-tirez-poignees-rogner = Træk i håndtagene for at beskære
web-editor-reinitialiser = Nulstil

# web : extras
web-extras-ouvrir-droite-vue-partagee = Åbn til højre (delt visning)
web-extras-titre-ou-contenu = Titel eller indhold…
web-extras-rechercher-note = Søg efter en note
web-extras-ouvrir-ouvrir-droite-vue = ⏎ åbn · ⌥⏎ åbn til højre (delt visning)
web-extras-notes = Noter
web-extras-ouverte = Åben
web-extras-ouvrir-droite = Åbn til højre
web-extras-ouvrir-droite-2 = Åbn { $title } til højre
web-extras-modeles-page-appliquent-notes = Sideskabeloner gælder for noter med sider.
web-extras-modele = Skabelon
web-extras-modele-applique = Skabelonen »{ $name }« er anvendt
web-extras-modele-impossible = Skabelon mislykkedes
web-extras-nouvelle-note-partir-modele = Ny note fra en skabelon
web-extras-inserer-page-modele = Indsæt en skabelonside
web-extras-orientation = Retning
web-extras-portrait = Stående
web-extras-paysage = Liggende
web-extras-modele-2 = Skabelon { $name }
web-extras-pdf-ou-image = PDF eller billede…
web-extras-image-convertie-encre = Billede konverteret til blæk…
web-extras-tableau-3-3 = Tabel (3 × 3)
web-extras-graphique = Graf…
web-extras-page-modele = Skabelonside…
web-extras-autocollants = Mærkater
web-extras-selectionnez-traits-lasso-puis = Markér streger med lassoen, og vælg derefter »Gem som mærkat«.
web-extras-inserer-autocollant = Indsæt mærkatet { $name }
web-extras-autocollant-introuvable = Mærkatet blev ikke fundet.
web-extras-autocollant = Mærkat { $v0 }
web-extras-enregistre-inserer-autocollants = »{ $name }« er gemt (Indsæt ▸ Mærkater)
web-extras-selectionnez-abord-traits-ou = Markér først streger eller figurer.
web-extras-image-encre = Billede til blæk
web-extras-image-illisible-ou-sans = Ulæseligt billede eller ingen brugbare linjer.
web-extras-aucun-trace-trouve-image = Ingen linjer fundet i billedet
web-extras-trait-cree-partir-image =
    { $n ->
        [one] { $n } streg oprettet
       *[other] { $n } streger oprettet
    } ud fra billedet
web-extras-image-absente-stockage = Billedet mangler på lageret.

# web : find
web-find-aucun-resultat = Ingen resultater
web-find-resultat =
    { $n ->
        [one] { $n } resultat
       *[other] { $n } resultater
    }
web-find-precedent = Forrige (⇧⏎)
web-find-occurrence-precedente = Forrige forekomst
web-find-suivant = Næste (⏎)
web-find-occurrence-suivante = Næste forekomst
web-find-respecter-casse = Forskel på store og små bogstaver
web-find-aa = Aa
web-find-mot-entier = Helt ord
web-find-mot = Ord
web-find-masquer-remplacement = Skjul erstat
web-find-remplacer = Erstat…
web-find-remplacer-2 = Erstat
web-find-fermer-recherche = Luk søgning
web-find-remplacer-3 = Erstat med
web-find-tout-remplacer = Erstat alle
web-find-lien = Link
web-find-adresse = Adresse
web-find-texte = Tekst
web-find-retirer-lien = Fjern link
web-find-appliquer = Anvend
web-find-mise-forme-texte = Tekstformatering
web-find-gras-b = Fed (⌘B)
web-find-gras = Fed
web-find-italique-i = Kursiv (⌘I)
web-find-italique = Kursiv
web-find-souligne-u = Understreget (⌘U)
web-find-souligne = Understreget
web-find-barre = Gennemstreget
web-find-liste-puces = Punktopstilling
web-find-liste-numerotee = Nummereret liste
web-find-cases-cocher = Afkrydsningsfelter
web-find-taille-pt = Størrelse { $s } pt
web-find-couleur-texte = Tekstfarve
web-find-lien-k = Link (⌘K)
web-find-rechercher-f = Søg (⌘F)
web-find-ligne-dessous = Række nedenfor
web-find-colonne-droite = Kolonne til højre
web-find-supprimer-ligne = Slet række
web-find-supprimer-colonne = Slet kolonne
web-find-tete = Overskrift
web-find-commandes = Kommandoer
web-find-emojis = Emoji

# web : library
web-library-encre = Dowze Note
web-library-theme-clair = Lyst tema
web-library-theme-sombre = Mørkt tema
web-library-passer-theme-clair = Skift til lyst tema
web-library-passer-theme-sombre = Skift til mørkt tema
web-library-reglages = Indstillinger (⌘,)
web-library-reglages-2 = Indstillinger
web-library-collections = Samlinger
web-library-dossiers = Mapper
web-library-nouveau-dossier = Ny mappe
web-library-rangez-notes-dossiers = Organisér dine noter i mapper.
web-library-enregistre-cet-appareil = Gemt på denne enhed
web-library-hors-ligne-enregistre-cet = Offline — gemt på denne enhed
web-library-stockage-persistant = {" "}· vedvarende lager
web-library-rechercher-titre = Søg efter titel
web-library-rechercher-notes-dossiers = Søg i noter og mapper
web-library-effacer-recherche = Ryd søgning
web-library-recherches-recentes = Seneste søgninger
web-library-retirer = Fjern »{ $r }«
web-library-note-deplacee = Note flyttet.
web-library-deplacement-impossible = Kan ikke flytte
web-library-separateur = Skillelinje { $title }
web-library-options-separateur = Indstillinger for skillelinje { $title }
web-library-deplacement-refuse-profondeur-maximale = Flytning afvist (maksimal dybde eller overordnet mappe).
web-library-replier = Skjul
web-library-deplier = Udvid
web-library-nom-dossier = Mappenavn
web-library-options-dossier = Mappeindstillinger { $title }
web-library-date-creation = Oprettelsesdato
web-library-date-modification = Ændringsdato
web-library-actions-liste = Listehandlinger
web-library-trier-actuellement = Sortér (aktuelt: { $sort_label })
web-library-afficher-liste = Vis som liste
web-library-afficher-grille = Vis som gitter
web-library-selectionner-notes = Vælg noter
web-library-importer-pdf-images-ntb = Importér (PDF, billeder, .ntb, .note)
web-library-importer-fichiers = Importér filer
web-library-nouvelle-note = Ny note
web-library-autres-creations = Flere muligheder for at oprette
web-library-dossiers-trouves = Fundne mapper
web-library-creer-note = Opret en note
web-library-importer-pdf = Importér en PDF
web-library-supprimee-definitivement-j = { $folder } · slettes permanent om { $d } d
web-library-trouve = Fundet i: { $source }
web-library-note-recuperee-non-classees = Noten er gendannet til Ikke arkiveret eller sin mappe.
web-library-recuperer = Gendan
web-library-options = Indstillinger for »{ $title }«
web-library-notes-selectionnees = Valgte noter
web-library-1-note-selectionnee = 1 note valgt
web-library-notes-selectionnees-2 =
    { $count ->
        [one] { $count } note valgt
       *[other] { $count } noter valgt
    }
web-library-tout-selectionner-deselectionner = Vælg / fravælg alle
web-library-favori = Favorit
web-library-deplacer = Flyt
web-library-exporter = Eksportér
web-library-decroissant = faldende
web-library-trier = Sortér efter
web-library-nouveau-tableau-blanc = Ny whiteboard
web-library-nouvelle-note-avec-papier = Ny note med papir…
web-library-importer = Importér…
web-library-ouvrir = Åbn
web-library-retirer-favoris = Fjern fra favoritter
web-library-ajouter-favoris = Føj til favoritter
web-library-deplacer-2 = Flyt…
web-library-creer = Opret
web-library-dossier = Mappe
web-library-sujet = Emne
web-library-separateur-2 = Skillelinje
web-library-profondeur-maximale-atteinte-6 = Maksimal dybde nået (6 niveauer).
web-library-nouveau-sous-dossier = Ny undermappe
web-library-nouvelle-note-ici = Ny note her
web-library-modifier-couleur-emoji = Redigér (farve, emoji)…
web-library-importer-ici = Importér her…

# web : app
web-app-encre-ouverte-autre-onglet = Dowze Note er åben i en anden fane: denne fane er skrivebeskyttet.
web-app-utiliser-ici = Brug her
web-app-enregistrement-impossible = Kan ikke gemme: { $e }
web-app-nouvelle-version-encre-prete = En ny version af Dowze Note er klar.
web-app-mettre-jour = Opdater
web-app-bienvenue-encre = Velkommen til Dowze Note
web-app-prenez-notes-manuscrites-annotez = Tag håndskrevne noter, annotér dine PDF'er, og find alt, også offline.
web-app-ecriture-fluide-stylet-souris = Flydende skrivning med pen, mus eller finger
web-app-import-pdf-images-notes = Importér PDF'er, billeder og .ntb- / .note-noter
web-app-notes-restent-cet-appareil = Dine noter bliver på denne enhed (ingen konto nødvendig)
web-app-commencer = Kom i gang
web-app-comptes-synchronisation-arriveront-avec = Log ind på en Dowze Note-konto under Indstillinger for at synkronisere dine noter.
web-app-deposez-importer-pdf-images = Slip for at importere (PDF, billeder, .ntb, .note)

# web : pages
web-pages-vierge = Tom
web-pages-lignes = Linjeret
web-pages-carreaux = Ternet
web-pages-points = Prikket
web-pages-lettre-us = US Letter
web-pages-legal-us = US Legal
web-pages-page = Side { $v0 }
web-pages-page-pdf = , PDF-side { $p }
web-pages-page-affichee = , vist side
web-pages-pages = Sider
web-pages-fermer-gestionnaire-pages = Luk sidehåndtering
web-pages-pages-note-alt-fleches = Notens sider (Alt + piletaster for at flytte)
web-pages-pdf-p = PDF s. { $p }
web-pages-retirer-signet-page = Fjern bogmærke fra side { $v0 }
web-pages-ajouter-signet-page = Sæt bogmærke på side { $v0 }
web-pages-faire-pivoter-page = Rotér side { $v0 }
web-pages-inserer-page-apres-page = Indsæt en side efter side { $v0 }
web-pages-inserer-page-apres = Indsæt en side efter
web-pages-dupliquer-page = Duplikér side { $v0 }
web-pages-supprimer-page = Slet side { $v0 }
web-pages-page-supprimee-z-annuler = Side slettet (⌘Z for at fortryde).
web-pages-ajouter-page = Tilføj en side
web-pages-modele = Skabelon…
web-pages-papier = Papir…
web-pages-papier-page = Sidens papir
web-pages-papier-2 = Papir
web-pages-format = Format
web-pages-appliquer-toutes-pages = Anvend på alle sider
web-pages-utiliser-nouvelles-notes = Brug til nye noter
web-pages-creer-note = Opret note

# web : settings
web-settings-cours-reunions-venir-note = Kommende timer og møder, en note klar til hver, påmindelser, import af kursusplaner.
web-settings-ouvrir-calendrier = Åbn kalender
web-settings-archive-bibliotheque = Biblioteksarkiv
web-settings-toutes-notes-ntb-dossiers = Alle noter (.ntb), mapper og optagelser i én zip-fil; gendannelse bevarer noter, der allerede findes.
web-settings-exporter-bibliotheque = Eksportér bibliotek
web-settings-restaurer-archive = Gendan et arkiv…
web-settings-theme = Tema
web-settings-clair = Lyst
web-settings-sombre = Mørkt
web-settings-systeme = System
web-settings-papier-nouvelles-notes = Papir til nye noter
web-settings-format-pages = Sideformat
web-settings-titre-date = Dateret titel
web-settings-note-13-nov-2026 = »Note fra 13. nov. 2026« i stedet for »Unavngivet note«.
web-settings-bibliotheque-cote-note = Bibliotek ved siden af noten
web-settings-grand-ecran = På store skærme.
web-settings-formes-parfaites = Perfekte figurer
web-settings-tracer-puis-maintenir-forme = Tegn og hold: figuren tegnes pænt.
web-settings-lignes-droites = Lige linjer
web-settings-tracer-puis-maintenir-redresse = Tegn og hold for at rette stregen ud.
web-settings-prediction-trait = Stregforudsigelse
web-settings-reduit-retard-percu-encre = Mindsker den oplevede forsinkelse af blækket bag spidsen.
web-settings-ecrire-avec-souris-ou = Skriv med mus eller finger
web-settings-sinon-seul-stylet-ecrit = Ellers skriver kun pennen; mus og finger ruller.
web-settings-stabilisation-defaut = Standardstabilisering
web-settings-aucune = Ingen
web-settings-faible = Lav
web-settings-moyenne = Middel
web-settings-forte = Høj
web-settings-affichage-notes = Visning af noter
web-settings-grille = Gitter
web-settings-liste = Liste
web-settings-effacer = Slet
web-settings-notes-supprimees-restent-30 = Slettede noter bliver i Nyligt slettet i 30 dage og slettes derefter.
web-settings-1-note-trouve-actuellement = Der er 1 note lige nu.
web-settings-notes-trouvent-actuellement =
    { $n ->
        [one] Der er { $n } note lige nu.
       *[other] Der er { $n } noter lige nu.
    }
web-settings-ouvrir-supprimees-recemment = Åbn Nyligt slettet
web-settings-sections-reglages = Indstillingssektioner
web-settings-fermer-reglages = Luk indstillinger
web-settings-stockage = Lager
web-settings-utilise-mo-go-disponibles = Brugt: { $v0 } MB af { $v1 } GB tilgængelig.
web-settings-stockage-persistant-accorde-navigateur = Vedvarende lager tildelt: browseren sletter det ikke for at frigøre plads.
web-settings-stockage-persistant-non-accorde = Vedvarende lager ikke tildelt: installer Dowze Note (PWA) for at spørge igen.
web-settings-hayro-web-worker = hayro, i en Web Worker
web-settings-encre-web = Dowze Note { $v0 } (Web)
web-settings-coquille-dioxus-web-canevas = Dioxus-webskal, nb-render-lærred (wgpu), nb-text-tekst, nb-pdf-PDF ({ $pdf }), nb-store-lager (IndexedDB).
web-settings-mesures-session = Målinger i sessionen: { $lat }
web-settings-licences = Licenser
web-settings-icones-lucide-isc-polices = Lucide-ikoner (ISC). Skrifttyperne Inter, JetBrains Mono, Noto Sans Arabic og Hebrew (SIL OFL 1.1). Motorer: wgpu, lyon, parley, hayro, krilla (MIT / Apache-2.0).
web-settings-synchronisation-ne-tourne-que = Synkronisering kører kun i den fane, hvor Dowze Note er åben til redigering.
web-settings-statut = Status
web-settings-op-attente-envoi =
    { $pending_ops ->
        [one] { $pending_ops } handling venter på at blive sendt
       *[other] { $pending_ops } handlinger venter på at blive sendt
    }
web-settings-presents = Til stede:{" "}
web-settings-serveur = Server
web-settings-jeton-acces = Adgangstoken
web-settings-synchronisation-desactivee = Synkronisering slået fra
web-settings-synchronisation-configuree = Synkronisering konfigureret
web-settings-desactiver = Slå fra
web-settings-compte-encre = Dowze Note-konto
web-settings-compte = Konto
web-settings-apparence = Udseende
web-settings-editeur-notes = Noteeditor
web-settings-ecriture-dessin = Håndskrift og tegning
web-settings-synchronisation = Synkronisering
web-settings-supprimees-recemment = Nyligt slettet
web-settings-propos = Om
web-settings-serveur-notes-compte-apparaissent = Server { $srv } · kontoens noter vises i biblioteket og synkroniseres, når de åbnes.
web-settings-mode-local = Lokal tilstand
web-settings-encre-fonctionne-sans-compte = Dowze Note fungerer uden konto: dine noter gemmes i denne browser (IndexedDB) og er tilgængelige offline.
web-settings-lien-connexion-envoye-adresse = Der sendes et loginlink til din adresse; åbn det i denne browser. Synkroniseringen slår derefter sig selv til.
web-settings-envoi-lien-impossible = Kan ikke sende linket

# web : study
web-study-cartes-importees = Kort importeret
web-study-revision = Repetition
web-study-revision-2 = Repetition · { $deck_name }
web-study-terminer-seance = Afslut session
web-study-revisee-restante = { $done } repeteret · { $remaining } tilbage
web-study-seance-terminee-bravo = Session færdig. Godt gået!
web-study-afficher-reponse-espace = Vis svar (mellemrum)
web-study-difficulte = Sværhedsgrad
web-study-revoir = Igen
web-study-difficile = Svær
web-study-correct = God
web-study-facile = Let
web-study-fermer-cartes-etude = Luk studiekort
web-study-cartes-nouvelles-cours-revoir =
    { $cards ->
        [one] { $cards } kort
       *[other] { $cards } kort
    } · { $new ->
        [one] { $new } ny
       *[other] { $new } nye
    } · { $learning } under indlæring · { $review } til repetition
web-study-aucun-paquet-note = Ingen bunke i denne note.
web-study-nouveau-paquet = Ny bunke
web-study-nom-nouveau-paquet = Navn på ny bunke
web-study-retour-paquets = Tilbage til bunker
web-study-reactiver = Genaktivér
web-study-suspendre = Suspendér
web-study-reactiver-carte = Genaktivér kort
web-study-suspendre-carte = Suspendér kort
web-study-supprimer-carte = Slet kort
web-study-recto = Forside
web-study-recto-nouvelle-carte = Forside af det nye kort
web-study-verso = Bagside
web-study-verso-nouvelle-carte = Bagside af det nye kort
web-study-ajouter-carte = Tilføj kort
web-study-exporter-csv = Eksportér som CSV
web-study-supprimer-paquet = Slet bunke

# web : toolbox
web-toolbox-boite-outils = Værktøjskasse
web-toolbox-annuler-z = Fortryd (⌘Z)
web-toolbox-retablir-z = Annuller fortryd (⇧⌘Z)
web-toolbox-retablir = Annuller fortryd
web-toolbox-couleur-prise = Farve valgt: { $to_hex }
web-toolbox-pipette-touchez-couleur-page = Pipette: tryk på en farve på siden.
web-toolbox-touchez-page-creer-zone = Tryk på siden for at oprette et tekstfelt. Tryk på et eksisterende felt for at redigere det.
web-toolbox-reglages = Indstillinger: { $label }
web-toolbox-couleurs = Farver
web-toolbox-couleurs-recentes = Seneste farver
web-toolbox-palette-compacte = Kompakt palet
web-toolbox-plus-couleurs = Flere farver
web-toolbox-palette-etendue = Udvidet palet
web-toolbox-palette = Palet
web-toolbox-hex = Hex
web-toolbox-code-hexadecimal-invalide-6 = Ugyldig hex-kode (6 tegn).
web-toolbox-pipette = Pipette
web-toolbox-pipette-prendre-couleur = Pipette: vælg en farve
web-toolbox-epaisseur = Tykkelse
web-toolbox-cran = Trin { $step_label }
web-toolbox-style = Stil
web-toolbox-style-trait = Stregstil
web-toolbox-pression = Tryk
web-toolbox-fixe = Fast
web-toolbox-tirets = Stiplet
web-toolbox-stabilisation = Stabilisering
web-toolbox-plateau-styles = Stilbakke
web-toolbox-plateau = Bakke
web-toolbox-style-deja-present-ou = Stilen findes allerede, eller bakken er fuld (8).
web-toolbox-retirer-style = Fjern stil { $v0 }
web-toolbox-type-gomme = Viskelædertype
web-toolbox-trait-entier = Hel streg
web-toolbox-partielle = Delvis
web-toolbox-taille = Størrelse
web-toolbox-cran-12 = Trin { $v0 } af 12
web-toolbox-mode-selection = Markeringstilstand
web-toolbox-main-levee = Frihånd
web-toolbox-rectangle = Rektangel
web-toolbox-entourez-objets-puis-glissez = Ring objekter ind, og træk derefter indersiden for at flytte dem.
web-toolbox-forme = Figur
web-toolbox-remplissage = Udfyldning
web-toolbox-astuce-avec-stylo-tracez = Tip: tegn en figur med pennen, og hold for at gøre den perfekt.
web-toolbox-image-ou-pdf = Billede eller PDF…
web-settings-langue = Sprog
web-settings-langue-navigateur = Browserens sprog

# web : live
web-live-transcription-direct = Live-transskription
web-live-en-direct = Live
web-live-connexion = Opretter forbindelse til live-transskription…
web-live-interrompue = Live-transskription afbrudt ({ $reason })
web-live-enregistree =
    Live-transskription gemt ({ $n ->
        [one] { $n } segment
       *[other] { $n } segmenter
    }).

## Skrivebordsskal (apps/dowze-note-desktop), nøgler `desktop-<module>-…`; abonnement (skærm 43).
desktop-billing-per-month = / måned
desktop-billing-per-year = / år
desktop-billing-price-at-checkout = Prisen vises ved betaling
desktop-billing-link-unknown = Ukendt betalingslink.
desktop-billing-browser-opened = Betalingen er åbnet i din browser.
desktop-billing-error-other = Køb mislykkedes ({ $code }).
desktop-billing-hidden = Denne funktion er slået fra af din organisation.
desktop-billing-quota-title = Grænse nået
desktop-billing-upgrade-body = Vælg det abonnement, der passer dig: du betaler i din browser, og abonnementet er aktivt, så snart du vender tilbage.
desktop-billing-free-desc = Grundlæggende funktioner med { $limit } redigerbare noter, uden synkronisering eller automatisk backup.
desktop-billing-free-desc-unlimited = Begrænset adgang til avancerede funktioner.
desktop-billing-opening-checkout = Åbner betaling…
desktop-billing-verifying = Bekræfter dit køb…
desktop-billing-refreshing = Opdaterer dit abonnement…
desktop-billing-bullets-notes = Ubegrænsede noter | Synkronisering og backup | Søgning i håndskrift
desktop-billing-bullets-study = Alt i Noter | AI-opsummeringer, quizzer og kort | Transskription af optagelser
desktop-billing-bullets-study-max = Alt i Studie | Intet månedligt AI-loft | Live-transskription | Chat med hele dit bibliotek
desktop-billing-welcome-notes = Dine noter er nu ubegrænsede, synkroniserede og sikkerhedskopierede.
desktop-billing-welcome-study = Opsummeringer, quizzer, kort og transskriptioner er klar: åbn en note for at komme i gang.
desktop-billing-welcome-study-max = Al Dowze Notes AI uden månedligt loft, inklusive live-transskription.
desktop-billing-welcome-generic = Dit nye abonnement er aktivt på alle dine enheder.
desktop-billing-cap-generic = Denne funktion er ikke med i dit nuværende abonnement.
desktop-billing-cap-ai-chat = Chat med dine noter er med i Studie-abonnementerne.
desktop-billing-cap-ai-summaries = AI-opsummeringer er med i Studie-abonnementerne.
desktop-billing-cap-ai-study = AI-quizzer og -kort er med i Studie-abonnementerne.
desktop-billing-cap-ai-realtime-notes = »Færdiggør mine noter« er med i Studie-abonnementerne.
desktop-billing-cap-live-transcription = Live-transskription er med i Studie Max-abonnementet.
desktop-billing-cap-youtube-import = Læring fra YouTube-videoer er med i Studie-abonnementerne.
desktop-billing-cap-link-sharing = Deling via link kræver et betalt abonnement.
desktop-billing-cap-live-collaboration = Live-samarbejde kræver et betalt abonnement.

# web : a11y (accessibility, phase 7)
web-a11y-aller-contenu = Gå til indhold
web-a11y-editeur-note = Noteeditor
web-a11y-plan-note = Notens disposition
web-a11y-texte-note = Notens tekst
web-a11y-page = Side { $n }
web-a11y-page-courante = (aktuel side)
web-a11y-page-pdf = (PDF-side)
web-a11y-page-signet = (med bogmærke)
web-a11y-aller-page = Vis denne side
web-a11y-traits =
    { $n ->
        [one] { $n } håndskrevet streg.
       *[other] { $n } håndskrevne streger.
    }
web-a11y-ecriture-reconnue = Genkendt håndskrift:
web-a11y-ecriture-non-reconnue = Håndskrift endnu ikke genkendt (Indstillinger → Håndskrift og tegning → Genkendelse).
web-a11y-ajouter-bloc-texte = Tilføj et tekstfelt
web-a11y-bloc-texte-ajoute = Tekstfelt tilføjet: skriv din tekst, Esc for at afslutte.
web-a11y-modifier = Rediger
web-a11y-modifier-bloc = Rediger — { $text }
web-a11y-objets-page = Objekter på siden
web-a11y-objet-texte = Tekstfelt: { $text }
web-a11y-objet-image = Billede
web-a11y-objet-forme = Figur
web-a11y-objet-formule = Formel: { $latex }
web-a11y-objet-tableau = Tabel
web-a11y-objet-enregistrement = Lydoptagelse
web-a11y-objet-selectionne = Objekt markeret på lærredet.
web-a11y-sans-titre = Unavngivet
web-a11y-resume-note = Note “{ $title }”, { $pages ->
        [one] { $pages } side
       *[other] { $pages } sider
    }, side { $page } vises; { $strokes ->
        [one] { $strokes } streg
       *[other] { $strokes } streger
    }, { $objects ->
        [one] { $objects } objekt
       *[other] { $objects } objekter
    }. Tryk på Tab for at gå til notens disposition, som læser teksten op og viser objekterne.
web-a11y-synchronisation = Synkronisering: { $status }
web-a11y-synchronisation-erreur = Synkroniseringsfejl: { $error }
web-a11y-enregistrement-demarre = Optagelse startet
web-a11y-enregistrement-pause = Optagelse sat på pause
web-a11y-enregistrement-arrete = Optagelse stoppet
web-a11y-raccourcis-clavier = Tastaturgenveje
web-a11y-raccourcis-general = Generelt
web-a11y-raccourcis-editeur = Editor
web-a11y-raccourcis-audio = Lyd
web-a11y-raccourcis-lettres-canevas = Genveje med ét bogstav (værktøjer) virker kun, når lærredet har fokus.
web-a11y-raccourci-nouvelle-note = Ny note
web-a11y-raccourci-ouvrir-note = Åbn en note
web-a11y-raccourci-rechercher = Søg (bibliotek eller note)
web-a11y-raccourci-reglages = Indstillinger
web-a11y-raccourci-aide = Denne liste over genveje
web-a11y-raccourci-echap = Luk dialogen, menuen eller markeringen
web-a11y-raccourci-tab = Gå til næste eller forrige kontrol
web-a11y-raccourci-fleches-barres = Flyt rundt i en værktøjslinje eller menu
web-a11y-raccourci-annuler = Fortryd · annuller fortryd
web-a11y-raccourci-tout-selectionner = Markér alt på siden
web-a11y-raccourci-copier = Kopiér · klip · indsæt
web-a11y-raccourci-dupliquer = Dupliker markeringen
web-a11y-raccourci-grouper = Gruppér · ophæv gruppe
web-a11y-raccourci-outil-numero = Vælg et værktøj i værktøjskassen efter dets placering
web-a11y-raccourci-zoom = Zoom ind · ud · 100 %
web-a11y-raccourci-imprimer = Udskriv · præsentér
web-a11y-raccourci-pages = Forrige · næste side
web-a11y-raccourci-defiler = Rul i noten (lærred)
web-a11y-raccourci-supprimer = Slet markeringen
web-a11y-raccourci-espace = Hold nede for at panorere visningen
web-a11y-raccourci-lettres = Værktøjer: pen, overstregningspen, viskelæder, tekst…
web-a11y-raccourci-enregistrer = Start · stop optagelse
web-a11y-raccourci-lecture = Afspil · pause
web-a11y-raccourci-sauter = 10 s tilbage · frem
web-a11y-touche-echap = Esc
web-a11y-touche-espace = Mellemrum
web-a11y-touche-suppr = Delete
web-a11y-touches-pages = Page Up · Page Down

## Desktop-skal: genkendelse, studie, bibliotek, lyd
desktop-recognize-langue-globale = Globalt sprog
desktop-recognize-ecriture-reconnaissance = Håndskrift og genkendelse
desktop-recognize-reconnaissance-ecriture-n-pas-incluse = Genkendelse af håndskrift er ikke med i denne version.
desktop-recognize-aucun-moteur-ecriture-telechargez-modele = Ingen håndskriftsmotor: download PP-OCRv5-modellen nedenfor.
desktop-recognize-langue-ecriture = HÅNDSKRIFTENS SPROG
desktop-recognize-defaut = Standard
desktop-recognize-convertir-formules-latex = Konvertér formler til LaTeX
desktop-recognize-indexer-ecriture-documents = Indeksér håndskrift og dokumenter
desktop-recognize-indexation-tourne-repos-rend-ecriture = Indekseringen kører, når appen er inaktiv, og gør håndskrift, scannede PDF'er og billeder søgbare.
desktop-recognize-modeles = MODELLER
desktop-recognize-telecharges-demande-cache-encre-jamais = Downloades efter behov til Dowze Notes cache; følger aldrig med appen.
desktop-recognize-installe = Installeret
desktop-recognize-modele-installe = Modellen er installeret.
desktop-recognize-nouveau-graphe = Ny graf
desktop-recognize-modifier-graphe = Redigér graf
desktop-recognize-fonctions = FUNKTIONER
desktop-recognize-bornes = INTERVALLER
desktop-recognize-axe-x-automatique = Automatisk x-akse
desktop-recognize-x = x fra / til
desktop-recognize-axe-y-automatique = Automatisk y-akse
desktop-recognize-y = y fra / til
desktop-recognize-affichage = VISNING
desktop-recognize-courbes-seules-sans-axes = Kun kurver (ingen akser)
desktop-recognize-axe-x = x-akse
desktop-recognize-etiquette = etiket
desktop-recognize-axe-y = y-akse
desktop-recognize-apercu = FORHÅNDSVISNING
desktop-recognize-apercu-graphe = Forhåndsvisning af graf
desktop-recognize-points-remarquables = NØGLEPUNKTER
desktop-learn-passez-offre-superieure-continuer = Opgrader dit abonnement for at fortsætte.
desktop-learn-fonction-non-incluse-offre = Ikke med i dit abonnement.
desktop-learn-fermer-etude = Luk studie
desktop-learn-fonctions-etude-ia-passent-serveur = AI-studiefunktionerne går gennem Dowze Note-serveren. Angiv dens adresse under Indstillinger › Synkronisering.
desktop-learn-ouvrir-reglages = Åbn indstillinger
desktop-learn-bonne-reponse = , rigtigt svar
desktop-learn-reponse-incorrecte = , forkert svar
desktop-learn-explication-cours = Forklarer…
desktop-learn-explication = FORKLARING
desktop-learn-precedent = Forrige
desktop-learn-continuer = Fortsæt
desktop-learn-parfait = Perfekt!
desktop-learn-bien-joue = Godt klaret!
desktop-learn-continuez-reviser = Bliv ved med at øve
desktop-learn-resume-note-ses-points-cles = En opsummering af noten, dens nøglepunkter og opgaverne.
desktop-learn-points-cles = NØGLEPUNKTER
desktop-learn-faire = OPGAVER
desktop-learn-questions-choix-multiple-vous-tester = Multiple choice-spørgsmål til at teste dig selv (mindst 250 ord).
desktop-learn-fiches-recto-verso-generees-depuis = Tosidede studiekort lavet ud fra noten og føjet til dens studiekort.
desktop-learn-ouvrir-cartes-etude = Åbn studiekort
desktop-learn-reunit-notes-transcription-enregistrement-notes = Samler dine noter og optagelsens transskription til komplette noter; din egen tekst forbliver fed.
desktop-learn-completer = Færdiggør
desktop-learn-discuter-avec-notes = Chat med dine noter
desktop-learn-posez-question-note-toute-bibliotheque = Stil et spørgsmål om denne note eller hele dit bibliotek.
desktop-learn-cours = I gang…
desktop-learn-renvoyer = Send igen
desktop-learn-discussion = Chat
desktop-learn-conversations = Samtaler
desktop-learn-fermer-discussion = Luk chat
desktop-learn-discussion-passe-serveur-encre-indiquez = Chatten går gennem Dowze Note-serveren. Angiv dens adresse under Indstillinger › Synkronisering.
desktop-learn-aucune-conversation = Ingen samtaler.
desktop-learn-supprimer-conversation = Slet samtale
desktop-learn-posez-question-toute-bibliotheque = Stil et spørgsmål om hele dit bibliotek.
desktop-learn-posez-question-note = Stil et spørgsmål om denne note.
desktop-learn-assistant-repond-partir-notes-demande = Assistenten svarer ud fra dine noter og beder om din tilladelse, før den handler.
desktop-learn-limite-usage-ia-atteinte = Grænsen for AI-brug er nået
desktop-learn-quota-discussions-epuise-periode = Du har brugt din chatkvote for denne periode.
desktop-learn-envoi-cours = , uploader
desktop-learn-echec = , mislykkedes
desktop-learn-envoi = Sender…
desktop-learn-joindre-image-4-plus = Vedhæft et billede (op til 4)
desktop-learn-limite-usage-atteinte = Brugsgrænsen er nået
desktop-learn-demandez-notes = Spørg dine noter…
desktop-learn-arreter-reponse = Stop svaret
desktop-library-modifier-dossier = Redigér mappe…
desktop-library-inserer-dossier = Indsæt en mappe
desktop-library-inserer-sujet = Indsæt et emne
desktop-library-barre-laterale-bibliotheque = Bibliotekets sidepanel
desktop-library-favorite = , favorit
desktop-library-deplacer-vers = Flyt til…
desktop-library-exporter = Eksportér…
desktop-library-terminer-selection = Afslut markering
desktop-library-discuter-avec-toute-bibliotheque = Chat med hele dit bibliotek
desktop-library-nouvelle-note-avec-enregistrement = Ny note med optagelse
desktop-library-nouveau = Ny
desktop-library-nouvelle-note-depuis-modele = Ny note fra skabelon…
desktop-library-importer-fichier = Importér en fil
desktop-library-notes-sont-supprimees-definitivement-apres = Noter slettes permanent efter 30 dage.
desktop-library-vider-corbeille = Tøm papirkurv
desktop-library-dossiers = MAPPER
desktop-library-aucune-note-selectionnee = Ingen noter markeret
desktop-library-tout-deselectionner = Fravælg alle
desktop-library-ordre-croissant = Stigende
desktop-library-ordre-decroissant = Faldende
desktop-audio-extra-niveau-micro = Mikrofonniveau
desktop-audio-extra-niveau-son-ordinateur = Niveau for computerlyd
desktop-audio-extra-enregistrer = OPTAG
desktop-audio-extra-micro = Mikrofon
desktop-audio-extra-son-ordinateur = Computerlyd
desktop-audio-extra-visioconference-video = Videoopkald, video
desktop-audio-extra-micro-ordinateur = Mikrofon + computer
desktop-audio-extra-reunion-voix-celle-autres = Møde: din stemme og alle de andres
desktop-audio-extra-acces-son-ordinateur-refuse = Adgang til computerlyd blev afvist.
desktop-audio-extra-ouvrir-reglages-systeme = Åbn Systemindstillinger
desktop-audio-extra-sources = KILDER
desktop-audio-extra-ordinateur = Computer
desktop-audio-extra-gain-micro = Mikrofonforstærkning
desktop-audio-extra-gain-ordinateur = Computerforstærkning
desktop-audio-extra-gain-son-ordinateur = Forstærkning af computerlyd
desktop-audio-extra-j-utilise-ecouteurs = Jeg bruger hovedtelefoner
desktop-audio-extra-voix-n-jamais-attenuee = Din stemme dæmpes aldrig.
desktop-audio-extra-sans-ecouteurs-micro-attenue-quand = Uden hovedtelefoner dæmpes din mikrofon, mens computeren afspiller lyd (forhindrer ekko).
desktop-audio-extra-pret = , klar
desktop-audio-extra-equilibre = afbalanceret
desktop-audio-extra-precis = præcis
desktop-audio-extra-pret-utilise = Klar · i brug
desktop-audio-extra-modeles-transcription = Transskriptionsmodeller
desktop-audio-extra-transcription-se-fait-cet-ordinateur = Transskriptionen foregår på denne computer. Modellerne downloades første gang, de bruges, til Dowze Notes cache (sendes aldrig nogen steder hen); jo større model, jo mere præcis og langsommere er den.
desktop-audio-extra-transcrit = Transskriberet
desktop-audio-extra-transcription-indisponible-version = Transskription er ikke tilgængelig i denne version.
desktop-audio-extra-modeles = Modeller…
desktop-audio-extra-pas-moteur-cet-appareil-transcription = Ingen motor på denne enhed: transskriptionen går gennem serveren.
desktop-audio-extra-direct = LIVE
desktop-audio-extra-transcription-direct-interrompue = Live-transskriptionen stoppede
desktop-audio-extra-aucun-passage-trouve = Ingen passager fundet.
desktop-audio-extra-aucun-enregistrement-transcrire-note = Ingen optagelser at transskribere i denne note.
desktop-audio-extra-relancer = Prøv igen
desktop-settings-language = Sprog
desktop-settings-language-hint = Grænsefladesproget anvendes straks i alle vinduer.

## Desktop: app, editor, kalender, abonnement
desktop-app-outils-boite = Værktøjskassens værktøjer
desktop-app-outils-masques = SKJULTE VÆRKTØJER
desktop-app-titre-dossier = Mappens titel
desktop-app-emoji = Emoji
desktop-app-facultatif-remplace-couleur = (valgfrit, erstatter farven)
desktop-app-papier-format = Papir og størrelse
desktop-app-page-courante = Aktuel side
desktop-app-passer-tableau-blanc = Skift til whiteboard?
desktop-app-contenu-suivra-marges-limites-pages = Indholdet følger sidernes margener og kanter. Alt udenfor skjules, men kan gendannes.
desktop-app-limites-page-disparaissent-contenu-peut = Sidekanterne forsvinder. Indholdet kan blive let omarrangeret; intet går tabt.
desktop-app-note-devient-surface-infinie = Noten bliver til et uendeligt lærred.
desktop-app-glissez-poignee-reordonner-dupliquez-stylo = Træk i håndtaget for at ændre rækkefølgen. Dupliker en pen for at have to indstillinger; skjul værktøjer, du sjældent bruger. ⌘1…⌘9 følger denne rækkefølge.
desktop-app-pdf = PDF
desktop-app-note-encre-notability-ntb = Dowze Note-/Notability-note (.ntb)
desktop-app-images-png = PNG-billeder
desktop-app-images-jpeg = JPEG-billeder
desktop-app-texte-note-zones-corps-tableaux = Notens tekst (felter, brødtekst, tabeller, formler)
desktop-app-markdown = Markdown
desktop-app-rtf = RTF
desktop-app-rechercher-note = Søg efter en note…
desktop-app-ouvrir-ici = Åbn her
desktop-app-ajouter-page-depuis-modele = Tilføj en side fra skabelon
desktop-app-format-celui-reglages = Størrelse: den fra Indstillinger
desktop-app-connexion-reussie = Forbundet
desktop-app-demande-refusee = Anmodning afvist
desktop-app-application-non-verifiee-n-autorisez = Ikke-verificeret app: giv kun adgang, hvis du har tillid til den.
desktop-app-creer-notes-accorde = Oprette noter (tilladt)
desktop-app-ne-pourra-rien-creer-modifier = Vil ikke kunne oprette, redigere eller slette noget
desktop-app-autoriser-aussi-creation-notes = Tillad også oprettelse af noter
desktop-app-annuler-revenir-arriere = Annuller og gå tilbage
desktop-app-signalement-aide-ameliorer-reponses-ia = Din rapport hjælper med at forbedre AI-svarene. Et uddrag af svaret sendes til gennemsyn.
desktop-app-motif = ÅRSAG
desktop-app-commentaire-facultatif = Kommentar (valgfri)
desktop-app-importer-video-youtube = Importér en YouTube-video
desktop-app-encre-cree-note-avec-transcription = Dowze Note opretter en note med videoens tidsstemplede transskription (når der er undertekster).
desktop-app-https-www-youtube-com-watch = https://www.youtube.com/watch?v=…
desktop-app-importer = Importér
desktop-app-audio-transcription = Lyd og transskription
desktop-app-ia-apps-ia = AI og AI-apps
desktop-app-afficher-bibliotheque-cote-editeur = Vis biblioteket ved siden af editoren
desktop-app-francais = Français
desktop-app-english = English
desktop-app-reconnaissance-formes-tracer-puis-maintenir = Genkendelse af former (tegn, og hold derefter)
desktop-app-ecrire-avec-souris-trackpad-sinon = Skriv med mus eller pegefelt (ellers: rul)
desktop-app-titre-defaut-date = Dateret standardtitel
desktop-app-tri = Sortering
desktop-app-archive = Arkiv
desktop-app-toute-bibliotheque-fichier-zip-notes = Hele dit bibliotek i én .zip-fil (.ntb-noter, mapper, optagelser, repetitioner), som kan gendannes her eller på en anden enhed. En note, der allerede findes, gendannes som en kopi.
desktop-app-audio-indisponible-cet-ordinateur = Lyd er ikke tilgængelig på denne computer.
desktop-app-transcription = TRANSSKRIPTION
desktop-app-sous-titres-direct-pendant-enregistrement = Live-undertekster under optagelse
desktop-app-modeles-telecharges-premier-usage-cache = Modeller (downloades ved første brug til Dowze Notes cache)
desktop-app-desactivee-defaut-notes-restent-cet = Slået fra som standard: dine noter bliver på denne enhed, indtil en server er angivet.
desktop-app-adresse-serveur = Serveradresse
desktop-app-wss-serveur-exemple-v1-sync = wss://server.example/v1/sync (tom = fra)
desktop-app-jeton = Token
desktop-app-presents-note = På denne note nu
desktop-app-demarrage = Opstart
desktop-app-ouvrir-encre-ouverture-session = Åbn Dowze Note ved login
desktop-app-icone-barre-menus-reunions-enregistrement = Ikon i menulinjen (møder, optagelse)
desktop-app-sans-icone-encre-ne-s = Uden ikonet åbner Dowze Note ikke ved login og afsluttes med sit sidste vindue.
desktop-app-garder-ordinateur-eveille-pendant-enregistrement = Hold computeren vågen under optagelse
desktop-app-mises-jour = Opdateringer
desktop-app-canal = Kanal
desktop-app-stable = Stabil
desktop-app-beta = Beta
desktop-app-rechercher-mises-jour = Søg efter opdateringer
desktop-app-redemarrer-mettre-jour = Genstart for at opdatere
desktop-app-services-systeme-inactifs-session-captures = Systemtjenesterne er slået fra i denne session (skærmbilleder eller test).
desktop-app-ia = AI
desktop-app-fonctions-ia-passent-serveur-encre = AI-funktionerne går gennem Dowze Note-serveren: angiv dens adresse under Synkronisering.
desktop-app-apps-ia = AI-apps
desktop-app-apps-ia-peuvent-chercher-lire = AI-apps kan søge i og læse dine noter uden at ændre dem.
desktop-app-revoquer = Tilbagekald
desktop-app-aucune-app-connectee = Ingen forbundne apps.
desktop-app-autoriser-app-lien-encre-mcp = Giv en app adgang (dowze-note://mcp-consent…-link)
desktop-app-encre-mcp-consent-request-id = dowze-note://mcp-consent?request_id=…
desktop-app-afficher-notes-supprimees = Vis slettede noter
desktop-app-prise-notes-manuscrites-icones-lucide = Håndskrevne noter. Lucide-ikoner (ISC-licens).
desktop-app-fichier = Arkiv
desktop-app-imprimer = Udskriv…
desktop-app-exporter-pages-images = Eksportér sider som billeder…
desktop-app-importer-video-youtube-2 = Importér en YouTube-video…
desktop-app-convertir-document-office-serveur = Konvertér et Office-dokument (server)…
desktop-app-reglages = Indstillinger…
desktop-app-fermer-fenetre = Luk vindue
desktop-app-edition = Redigér
desktop-app-taille-reelle = Faktisk størrelse
desktop-app-etude-ia = Studie (AI)
desktop-app-basculer-clair-sombre = Skift lys / mørk
desktop-app-propos-encre = Om Dowze Note
desktop-app-retourner-note = Tilbage til noten
desktop-app-enregistrement-cours = En optagelse er i gang
desktop-app-enregistrement-sera-arrete-sauvegarde-sa = Optagelsen stoppes og gemmes i sin note, før vinduet lukkes.
desktop-app-continuer-enregistrement = Fortsæt optagelsen
desktop-app-arreter-fermer = Stop og luk
desktop-editor-retirer-plateau = Fjern fra bakken
desktop-editor-autres-outils = Flere værktøjer
desktop-editor-roue-chromatique-teinte-saturation = Farvehjul: farvetone og mætning
desktop-editor-luminosite = Lysstyrke
desktop-editor-roue = Hjul
desktop-editor-pipette-prendre-couleur-page = Pipette: tag en farve fra siden
desktop-editor-palette-14-teintes-5-nuances = Palet: 14 farvetoner × 5 nuancer
desktop-editor-code-hexadecimal = Hex-kode
desktop-editor-ajouter-plateau = Føj til bakken
desktop-editor-cotes-polygone = Polygonens sider
desktop-editor-moins-cotes = Færre sider
desktop-editor-plus-cotes = Flere sider
desktop-editor-image-cours-telechargement = Billedet downloades
desktop-editor-chargement-page = Indlæser side…
desktop-editor-telechargement-image = Downloader billede…
desktop-editor-g = F
desktop-editor-i = K
desktop-editor-s = U
desktop-editor-b = S̶
desktop-editor-ligne = +række
desktop-editor-ajouter-ligne-dessous = Tilføj en række nedenunder
desktop-editor-col = +kol.
desktop-editor-ajouter-colonne-droite = Tilføj en kolonne til højre
desktop-editor-ligne-2 = −række
desktop-editor-col-2 = −kol.
desktop-editor-ligne-tete = Overskriftsrække
desktop-editor-avec-signet = , med bogmærke
desktop-editor-monter-page = Flyt siden op
desktop-editor-descendre-page = Flyt siden ned
desktop-editor-dupliquer-page = Dupliker side
desktop-editor-pivoter-page = Rotér side
desktop-editor-enregistrement-cours-ecriture = Optagelsen gemmes
desktop-editor-enregistrer-audio-r = Optag lyd (⌘R)
desktop-editor-mettre-pause-espace = Pause (mellemrum)
desktop-editor-lire-audio-espace = Afspil lyd (mellemrum)
desktop-editor-telechargement-enregistrement = Downloader optagelse…
desktop-editor-mettre-pause = Pause
desktop-editor-lire-audio = Afspil lyd
desktop-editor-vitesse = HASTIGHED
desktop-editor-0-7 = 0,7×
desktop-editor-normale = Normal
desktop-editor-1-25 = 1,25×
desktop-editor-1-5 = 1,5×
desktop-editor-2 = 2×
desktop-editor-reglage-son = LYD
desktop-editor-amplification-voix = Stemmeforstærkning
desktop-editor-egaliseur-neutre = Neutral equalizer
desktop-editor-microphone = MIKROFON
desktop-editor-aucun-enregistrement-bouton-enregistrer-barre = Ingen optagelser. Knappen Optag i topbjælken optager lyd, mens du skriver; dit blæk synkroniseres med den.
desktop-editor-monter = Flyt op
desktop-editor-descendre = Flyt ned
desktop-editor-modifier-extrait = Redigér klip
desktop-editor-rogner-faites-glisser-debut-fin = Beskær: træk i start og slut.
desktop-editor-debut = Start
desktop-editor-debut-extrait = Klippets start
desktop-editor-fin = Slut
desktop-editor-fin-extrait = Klippets slut
desktop-editor-scinder-ici = Opdel her
desktop-editor-exporter-ogg = Eksportér OGG
desktop-editor-wav = WAV
desktop-editor-m4a = M4A
desktop-editor-fusionner-enregistrements = Flet optagelser
desktop-editor-enregistrement-commence = Optagelsen starter om
desktop-editor-demarrer-maintenant = Start nu
desktop-editor-terminee = færdig
desktop-editor-seance-terminee-cartes-reviendront-leur = Sessionen er færdig. Kortene kommer igen, når det er tid.
desktop-editor-arreter-seance = Afslut session
desktop-editor-paquets = BUNKER
desktop-editor-aucun-paquet-creez-importez-fichier = Ingen bunker. Opret en, eller importér en TXT-, CSV- eller Anki-fil (.apkg).
desktop-editor-exporter-csv = Eksportér CSV…
desktop-editor-reviser-paquet = Øv denne bunke
desktop-editor-cartes = KORT
desktop-editor-recto-terme-question = Forside (begreb, spørgsmål)
desktop-editor-verso-definition-reponse = Bagside (definition, svar)
desktop-editor-barre-superieure-note = Notens topbjælke
desktop-editor-local = Lokal
desktop-editor-changer-note-k = Skift note (⌘K)
desktop-editor-vue-partagee-deux-notes = Delt visning (to noter)
desktop-editor-intervertir-notes = Byt noter
desktop-editor-mode-concentration = Fokustilstand (⌘.)
desktop-editor-statistiques-rendu = Gengivelsesstatistik
desktop-editor-partager-bientot-disponible = Del (kommer snart)
desktop-editor-lecture-seule-acces-ecriture-note = Skrivebeskyttet — skriveadgangen til denne note er fjernet. Du kan læse, gennemse og kopiere den.
desktop-editor-separateur-vue-partagee = Skillelinje i delt visning
desktop-editor-navigateur-pages = Sidenavigator
desktop-editor-page = Side
desktop-editor-menu-selection = Markeringsmenu
desktop-editor-convertir-latex = Konvertér til LaTeX
desktop-editor-convertir-graphe = Konvertér til graf
desktop-editor-recolorer = Skift farve
desktop-editor-https = https://…
desktop-editor-adresse-lien = Linkadresse
desktop-editor-texte-affiche = Vist tekst
desktop-editor-texte-lien = Linktekst
desktop-editor-tout = Alle
desktop-editor-nouvelle-formule = Ny formel
desktop-editor-latex-apercu-direct-page = LaTeX (live-forhåndsvisning på siden)
desktop-editor-source-latex-formule = Formlens LaTeX-kilde
desktop-editor-moins-lignes = Færre rækker
desktop-editor-plus-lignes = Flere rækker
desktop-editor-colonnes = Kolonner
desktop-editor-moins-colonnes = Færre kolonner
desktop-editor-plus-colonnes = Flere kolonner
desktop-editor-inserer-tableau = Indsæt tabel
desktop-editor-quitter-concentration-echap = Afslut fokustilstand (Esc)
desktop-editor-pipette-cliquez-couleur-prendre-echap = Pipette: klik på farven, der skal tages (Esc for at annullere)
desktop-editor-document-pdf = PDF-dokument…
desktop-editor-image = Billede…
desktop-editor-graphe = Graf…
desktop-editor-tableau = Tabel…
desktop-editor-formule = Formel…
desktop-editor-image-encre = Billede til blæk…
desktop-editor-page-depuis-modele = Side fra skabelon…
desktop-editor-autocollant = Klistermærke…
desktop-editor-reinitialiser-0 = Nulstil (⌘0)
desktop-editor-langue-ecriture = Håndskriftens sprog…
desktop-editor-disposition = LAYOUT
desktop-editor-completer-mes-notes-ia = Færdiggør mine noter (AI)
desktop-editor-imprimer-p = Udskriv… (⌘P)
desktop-editor-recopie-note-gauche = Spejling: venstre note
desktop-editor-recopie-note-droite = Spejling: højre note
desktop-editor-reglages-application = Appens indstillinger
desktop-calendar-ne-plus-me-prevenir-cet = Påmind mig ikke om denne begivenhed
desktop-calendar-me-prevenir-avant-cet-evenement = Påmind mig før denne begivenhed
desktop-calendar-options-calendrier = Kalenderindstillinger
desktop-calendar-plus-rien-prevu-aujourd-hui = Intet andet planlagt i dag.
desktop-calendar-importer-syllabus = Importér en kursusplan
desktop-calendar-mettre-jour-evenements = Opdater begivenheder…
desktop-calendar-cours-examens = Kurser og eksamener…
desktop-calendar-ajouter-evenement = Tilføj en begivenhed…
desktop-calendar-connecter-calendrier = Forbind en kalender…
desktop-calendar-note-cours-reunion-rappel-moment = Én note pr. time eller møde og en påmindelse, når det er tid til at optage.
desktop-calendar-microsoft-outlook = Microsoft Outlook
desktop-calendar-google-microsoft-passent-serveur-encre = Google og Microsoft går gennem din Dowze Note-server: angiv den under Indstillinger ▸ Synkronisering.
desktop-calendar-lien-ics = ICS-LINK
desktop-calendar-https-calendrier-ics = https://…/calendar.ics
desktop-calendar-cours-chimie-reunion-equipe = Kemitime, teammøde…
desktop-calendar-se-repete-chaque-semaine = Gentages hver uge
desktop-calendar-date-aaaa-mm-jj = Dato (ÅÅÅÅ-MM-DD)
desktop-calendar-jours = Dage
desktop-calendar-heure-hh-mm = Tidspunkt (TT:MM)
desktop-calendar-duree-minutes = Varighed (minutter)
desktop-calendar-mettre-jour-evenements-2 = Opdater begivenheder
desktop-calendar-choisissez-evenements-qui-apparaissent-venir = Vælg, hvilke begivenheder der vises under »Kommende«, og hvilke du skal påmindes om.
desktop-calendar-aucun-evenement-instant = Ingen begivenheder endnu.
desktop-calendar-prevenir = Påmind
desktop-calendar-supprimer-evenement = Slet begivenhed
desktop-calendar-enregistrer-modifications = Gem ændringer
desktop-calendar-cours-examens-2 = Kurser og eksamener
desktop-calendar-aucun-cours-ajoutez-importez-syllabus = Ingen kurser. Tilføj et, eller importér en kursusplan.
desktop-calendar-ouvrir-dossier = Åbn mappe
desktop-calendar-creer-dossier = Opret mappe
desktop-calendar-supprimer-cours = Slet kursus
desktop-calendar-ajouter-examen = Tilføj en eksamen
desktop-calendar-ajouter-seances = Tilføj lektioner
desktop-calendar-modifier-date = Redigér dato
desktop-calendar-ajouter-date = Tilføj en dato
desktop-calendar-partiel-rendu-devoir = Midtvejseksamen, afleveringsfrist…
desktop-calendar-heure-facultative = Tidspunkt (valgfrit)
desktop-calendar-hh-mm = TT:MM
desktop-calendar-modifier-seances = Redigér lektioner
desktop-calendar-cours-magistral-td = Forelæsning, øvelsestime…
desktop-calendar-debut-hh-mm = Start (TT:MM)
desktop-calendar-fin-hh-mm = Slut (TT:MM)
desktop-calendar-lieu-facultatif = Sted (valgfrit)
desktop-calendar-verifier-cours = Gennemgå kurset
desktop-calendar-import-syllabus = Import af kursusplan
desktop-calendar-seances = LEKTIONER
desktop-calendar-ajouter-seance = Tilføj en lektion
desktop-calendar-dates = DATOER
desktop-calendar-cours-n-pas-pu-etre = Kurset kunne ikke tilføjes. Prøv igen.
desktop-calendar-ajout = Tilføjer…
desktop-calendar-encre-rappel = Dowze Note — påmindelse
desktop-calendar-enregistrez-sa-note = Optag den i dens note.
desktop-billing-conseillee = Anbefalet
desktop-billing-offre = Dit abonnement
desktop-billing-offre-geree-organisation-contactez-son = Dit abonnement administreres af din organisation: kontakt dens administrator for at opgradere.
desktop-billing-paiement-s-ouvre-navigateur-paiement = Betalingen åbnes i din browser (sikker betaling). Derefter vender du automatisk tilbage til Dowze Note.
desktop-billing-connectez-compte-encre-reglages-synchronisation = Forbind din Dowze Note-konto (Indstillinger ▸ Synkronisering) for at skifte abonnement.
desktop-billing-toujours-cours-paiement-bien-recu = Stadig i gang: din betaling er modtaget, aktiveringen kan tage et minut.
desktop-billing-instant-nous-confirmons-paiement = Et øjeblik, vi bekræfter din betaling.
desktop-billing-abonnement-lie-compte-encre-sans = Dit abonnement er knyttet til din Dowze Note-konto. Uden en konto (ingen server under Indstillinger ▸ Synkronisering) fungerer Dowze Note på denne enhed uden grænse for antal noter; AI-funktioner og synkronisering kræver en konto.
desktop-billing-offre-actuelle = NUVÆRENDE ABONNEMENT
desktop-billing-abonne = Abonneret
desktop-billing-allez-plus-loin-avec-notes = Få mere ud af dine noter
desktop-billing-notes-illimitees-synchronisation-resumes-quiz = Ubegrænsede noter, synkronisering, opsummeringer, quizzer og transskription afhængigt af abonnementet.
desktop-billing-code-essai = KODE ELLER PRØVEPERIODE
desktop-billing-actualiser-mes-droits = Opdater mit abonnement
desktop-billing-questions-frequentes = OFTE STILLEDE SPØRGSMÅL
desktop-billing-abonnement-suit-compte-encre-connectez = • Dit abonnement følger din Dowze Note-konto: log ind med samme konto på dine andre enheder.
desktop-billing-vous-avez-paye-mais-offre = • Har du betalt, men er dit abonnement ikke ændret? Brug »Opdater mit abonnement«; ellers kontakt support.

## Desktop: tekster med værdier (Tr.t1 / t2 / t3)
desktop-app-deplacer = Flyt { $a }
desktop-app-dupliquer = Dupliker { $a }
desktop-app-masquer = Skjul { $a }
desktop-app-ajouter = Tilføj { $a }
desktop-app-papier = Papir { $a }
desktop-app-exporter = Eksportér »{ $a }«
desktop-app-ouverte = { " " }· åben
desktop-app-modele = Skabelon { $a }, { $b }
desktop-app-connecter-encre = Forbind { $a } med Dowze Note
desktop-app-pourra = { $a } VIL KUNNE:
desktop-app-autoriser = Giv { $a } adgang
desktop-app-retournez-continuer = Gå tilbage til { $a } for at fortsætte.
desktop-app-modification = Ændret
desktop-app-creation = Oprettet
desktop-app-modification-s-attente-envoi = { $a } ændring(er) venter på at blive sendt
desktop-app-serveur = Server: { $a }
desktop-app-usage-mois-ci = Forbrug denne måned: { $a }
desktop-app-note-s-recuperables-pendant-30 = { $a } note(r). Kan gendannes i 30 dage og slettes derefter permanent. En gendannet note vender tilbage til sin mappe eller til »Ikke arkiveret«.
desktop-app-enregistrement-cours-2 = Optagelse i gang i { $a }
desktop-app-enregistrement-cours-3 = Optagelse i gang i »{ $a }« · { $b }
desktop-audio-extra-source-enregistrement = Optagekilde: { $a }
desktop-audio-extra-autorise = Tilladt
desktop-audio-extra-refuse-autorisez-encre-reglages-systeme = Afvist: giv Dowze Note adgang i Systemindstillinger
desktop-audio-extra-pas-encore-demande-systeme-demandera = Ikke spurgt endnu: systemet spørger ved første optagelse
desktop-audio-extra-verifie-enregistrement-systeme-ne-permet = Kontrolleres ved optagelse (systemet lader ikke apps læse det)
desktop-audio-extra-indisponible-cet-ordinateur = Ikke tilgængelig på denne computer
desktop-audio-extra-db = { $a } dB
desktop-audio-extra-telechargement = , downloader { $a } %
desktop-audio-extra-telechargement-2 = Downloader… { $a } %
desktop-audio-extra-telechargement-interrompu-reprise-possible = Download sat på pause ved { $a } % (kan genoptages)
desktop-audio-extra-supprimer-modele = Slet modellen { $a }
desktop-audio-extra-langue-transcription = Transskriptionssprog: { $a }
desktop-audio-extra-telechargement-modele = Downloader model… { $a } %
desktop-audio-extra-transcription = Transskriberer… { $a } %
desktop-audio-extra-modele = Model: { $a }
desktop-audio-extra-lire-passage = Afspil fra { $a }: { $b }
desktop-audio-extra-sous-titres-direct = Live-undertekster: { $a }
desktop-billing-mensuel = Månedligt
desktop-billing-annuel = Årligt
desktop-billing-choisir = Vælg { $a }
desktop-calendar-connecte = Forbundet med { $a }
desktop-calendar-ajoute-vous = { " " }· tilføjet af dig
desktop-calendar-supprimer = Slet »{ $a }«
desktop-calendar-examen = Eksamen
desktop-calendar-termine = { " " }· afsluttet
desktop-calendar-modifier = Redigér »{ $a }«
desktop-calendar-retirer = Fjern »{ $a }«
desktop-editor-style-favori = Favoritstil { $a }
desktop-editor-couleur-recente = Nylig farve { $a }
desktop-editor-teinte-nuance = Farvetone { $a }, nuance { $b }
desktop-editor-page-note = Noteside { $a }
desktop-editor-taille = Størrelse { $a }
desktop-editor-page-2 = Side { $a }
desktop-editor-arreter-enregistrement = Stop optagelse, { $a }
desktop-editor-vitesse-2 = Hastighed { $a }
desktop-editor-pause = På pause ·{ " " }
desktop-editor-enregistrement = Optager ·{ " " }
desktop-editor-graves = Bas
desktop-editor-bas-mediums = Lav mellemtone
desktop-editor-mediums = Mellemtone
desktop-editor-aigus = Diskant
desktop-editor-brillance = Nærvær
desktop-editor-microphone-2 = Mikrofon { $a }
desktop-editor-enregistrement-commence-2 = Optagelsen starter om { $a }
desktop-editor-restante-s = { $a } tilbage
desktop-editor-vue-s = { $a } set
desktop-editor-cartes-2 = { $a }, { $b } kort
desktop-editor-carte-s = { $a } kort
desktop-editor-nouvelle-s = { $a } nye
desktop-editor-cours-apprentissage = { $a } under indlæring
desktop-editor-revoir = { $a } til repetition
desktop-editor-supprimer-carte = Slet kort { $a }
desktop-editor-modification-s-attente = , { $a } ændring(er) venter
desktop-editor-synthese-quiz-fiches = Opsummering, quiz, studiekort
desktop-editor-etude-ia-serveur-non-configure = AI-studie: server ikke konfigureret
desktop-editor-discussion-serveur-non-configure = Chat: server ikke konfigureret
desktop-editor-fermer-onglet = Luk fanen { $a }
desktop-editor-zoom = Zoom { $a }
desktop-editor-convertir-texte-indisponible-version = Konvertér til tekst: ikke tilgængelig i denne version
desktop-editor-convertir-latex-indisponible-version = Konvertér til LaTeX: ikke tilgængelig i denne version
desktop-editor-convertir-graphe-indisponible-version = Konvertér til graf: ikke tilgængelig i denne version
desktop-editor-aucun-autocollant-selectionnez-traits-lasso = Ingen klistermærker. Markér nogle streger med lassoen, og vælg derefter »Gem som klistermærke«.
desktop-editor-autocollant-2 = Klistermærke { $a }
desktop-learn-usage-ia = AI-forbrug: { $a }
desktop-learn-question = Spørgsmål { $a } af { $b }
desktop-learn-score = Score: { $a } %
desktop-learn-juste-s-fausse-s-passee = { $a } rigtige · { $b } forkerte · { $c } sprunget over
desktop-learn-courte = Kort
desktop-learn-longue = Lang
desktop-learn-synthese = Opsummering { $a }
desktop-learn-questions-pretes = { $a } spørgsmål klar
desktop-learn-paquet-fiches-ajoute-note-il = Bunken »{ $a }« ({ $b } kort) er føjet til noten: den kommer via synkronisering.
desktop-learn-fiches-generees-note-lecture-seule = { $a } kort lavet (skrivebeskyttet note: ikke tilføjet).
desktop-learn-inserer-quand-meme = Indsæt alligevel
desktop-learn-vous = Dig: { $a }
desktop-learn-image-s-jointe-s = { $a } billede(r) vedhæftet
desktop-learn-interrompu = { " " }(stoppet)
desktop-learn-assistant = Assistent: { $a }
desktop-learn-sources-note-s-citee-s = Kilder: { $a } note(r) citeret
desktop-learn-toute-bibliotheque = Hele biblioteket
desktop-learn-retirer = Fjern { $a }
desktop-library-separateur = Skillelinje { $a }
desktop-library-dossier-notes = Mappe { $a }, { $b } noter
desktop-library-note = Note { $a }, { $b }
desktop-library-supprimee-j-restants = Slettet · { $a } dage tilbage
desktop-library-pages = { $a } sider
desktop-library-page = { $a } side
desktop-library-menu-note = Notemenu { $a }
desktop-library-notes-selectionnees = { $a } noter markeret
desktop-library-trier = Sortér efter { $a }
desktop-recognize-langue-globale-2 = Globalt sprog ({ $a })
desktop-recognize-non-reconnue-moteur = { " " }(understøttes ikke af denne motor)
desktop-recognize-langue-ecriture-note = Notens håndskriftssprog: { $a }
desktop-recognize-langue-ecriture-2 = Håndskriftens sprog: { $a }
desktop-recognize-moteur-ecriture = Håndskriftsmotor: { $a }
desktop-recognize-mo = { $a } · { $b } MB
desktop-recognize-echec = Mislykkedes: { $a }
desktop-recognize-telecharger = Download { $a }
desktop-recognize-taille-mo-enregistre-cache-encre = Størrelse: { $a } MB · gemmes i Dowze Notes cache (genbruges bagefter, kan fjernes under Indstillinger).
desktop-recognize-telechargement-mo = Downloader… { $a } % ({ $b } / { $c } MB)
desktop-recognize-apercu-indisponible = Forhåndsvisning ikke tilgængelig: { $a }
desktop-audio-extra-transcrit-2 = Transskriberet · { $a }

## Desktop: beskeder fra Rust (toasts, fejl, dialoger)
desktop-audio-enregistrement-exporte = Optagelsen er eksporteret
desktop-calendar-cours = KURSER
desktop-calendar-examens-echeances = EKSAMENER OG FRISTER
desktop-calendar-autres = ANDRE
desktop-calendar-min = { $a } · om { $b } min.
desktop-calendar-1-min = { $a } · om 1 min.
desktop-calendar-commence-maintenant = { $a } · starter nu
desktop-calendar-cours-ajoute-calendrier = Kurset er føjet til kalenderen.
desktop-engines-copie-arrive = Kopien er på vej…
desktop-engines-copies-creees-notes-synchronisees-arrivent = Kopier oprettet; synkroniserede noter er på vej…
desktop-engines-importer-cartes = Importér kort
desktop-engines-cartes-txt-csv-anki = Kort (TXT, CSV, Anki)
desktop-engines-exporter-texte = Eksportér tekst
desktop-engines-exporter-pages-images = Eksportér sider som billeder
desktop-engines-image-s-exportee-s = { $a } billede(r) eksporteret til { $b }
desktop-engines-images-ajoutees-pages = Billeder tilføjet som sider
desktop-engines-images-importees-page-image = Billeder importeret (én side pr. billede)
desktop-engines-import-images-impossible = Billederne kunne ikke importeres
desktop-engines-export-bibliotheque-impossible = Biblioteket kunne ikke eksporteres
desktop-engines-restaurer-archive = Gendan et arkiv
desktop-engines-archive-encre = Dowze Note-arkiv
desktop-engines-note-s-restauree-s = { $a } note(r) gendannet
desktop-engines-ignoree-s = , { $a } sprunget over
desktop-engines-choisissez-abord-paquet = Vælg først en bunke
desktop-engines-exporter-cartes = Eksportér kort
desktop-learn-importee-note-arrive-synchronisation = »{ $a }« importeret: noten kommer via synkronisering.
desktop-learn-note-n-pas-encore-cet = denne note er ikke på denne enhed endnu
desktop-learn-ouverture-impossible = Kunne ikke åbne: { $a }
desktop-learn-page-s-ajoutee-s-depuis = { $a } side(r) tilføjet fra »{ $b }«
desktop-learn-importe-nouvelle-note = »{ $a }« importeret som en ny note
desktop-learn-creee-serveur-elle-arrive-synchronisation = »{ $a }« oprettet på serveren: den kommer via synkronisering
desktop-learn-ouvrez-abord-note = Åbn først en note
desktop-learn-texte-transcriptions-reunis-notes-completes = Tekst og transskriptioner samlet til komplette noter
desktop-learn-synthese-inseree-note-z-annuler = Opsummering indsat i noten (⌘Z for at fortryde)
desktop-learn-copie-presse-papiers-markdown = Kopieret til udklipsholderen (Markdown)
desktop-learn-joindre-images = Vedhæft billeder
desktop-learn-images = Billeder
desktop-learn-lecture-impossible = Kunne ikke læse: { $a }
desktop-learn-ouvrez-abord-note-qui-recevra = Åbn først den note, der skal modtage dokumentet
desktop-learn-convertir-document-office-serveur = Konvertér et Office-dokument (server)
desktop-learn-conversion-serveur = Konverterer »{ $a }« på serveren…
desktop-phase2-presentation-note-gauche-recopiee-autre = Præsentation: den venstre note spejles på den anden skærm (Esc for at stoppe).
desktop-phase2-ouvrez-seconde-note-vue-partagee = Åbn en anden note (delt visning) for at spejle den.
desktop-phase2-reponse-inattendue = uventet svar
desktop-phase2-modele-applique = Skabelonen »{ $a }« er anvendt
desktop-phase2-enregistre-inserer-autocollant = »{ $a }« gemt (Indsæt ▸ Klistermærke)
desktop-phase2-trait-s-cree-s-partir = { $a } streg(er) oprettet ud fra billedet
desktop-phase2-pipette-rien-lire-ici = Pipette: intet at aflæse her.
desktop-phase2-import-impossible = »{ $a }« kunne ikke importeres
desktop-phase2-fichier-s-importe-s = { $a } fil(er) importeret
desktop-phase2-aucune-note = Ingen note
desktop-platform-pdf-illisible-impression = Denne PDF kan ikke læses til udskrivning
desktop-platform-aucune-application-ne-sait-imprimer = Ingen app kan udskrive PDF'er
desktop-platform-ouverture-code = åbner { $a }: kode { $b }
desktop-platform-ouverture = åbner { $a }: { $b }
desktop-platform-lien-non-ouvert-schema-non = link ikke åbnet (skema understøttes ikke): { $a }
desktop-platform-affichage = viser { $a }: { $b }
desktop-recognize-lecture-pdf-scannes-images-ecriture = Læser scannede PDF'er og billeder, håndskrift uden for macOS (Apache-2.0).
desktop-recognize-formules-manuscrites-latex-mit = Håndskrevne formler → LaTeX (MIT).
desktop-recognize-lecture-secours-alphabet-latin-sans = Reservelæser, latinsk alfabet uden accenter (MIT / Apache-2.0).
desktop-recognize-pages-ecriture-indexees-attente = Håndskriftssider indekseret: { $a }, venter: { $b }
desktop-recognize-page-s-document-lire = { $a } dokumentside(r) at læse
desktop-recognize-modele-installe-2 = Modellen { $a } er installeret
desktop-recognize-telechargement-impossible = Download mislykkedes: { $a }
desktop-recognize-ecriture-convertie-texte = Håndskrift konverteret til tekst
desktop-recognize-formule-convertie-latex = Formel konverteret til LaTeX
desktop-recognize-graphe-place = Graf placeret
desktop-recognize-conversion-formules-manuscrites-latex-utilise = Konvertering af håndskrevne formler til LaTeX bruger Pix2Text MFR-modellen, som downloades én gang. Konverteringen fortsætter, så snart den er installeret.
desktop-sys-transcription-terminee = Transskription færdig
desktop-sys-enregistrement-transcrit = Din optagelse er transskriberet.
desktop-sys-transcrite = »{ $a }« er transskriberet.
desktop-sys-arretez-enregistrement-avant-quitter = Stop optagelsen, før du afslutter.
desktop-sys-arretez-enregistrement-avant-redemarrer-mettre = Stop optagelsen, før du genstarter for at opdatere.
desktop-sys-desactivee-reglages-systeme = Slået fra i Systemindstillinger.
desktop-sys-autoriser-reglages-systeme-general-ouverture = Tillad det under Systemindstillinger ▸ Generelt ▸ Login-emner.
desktop-sys-indisponible = Ikke tilgængelig: { $a }
desktop-sys-mises-jour-gerees-hors-encre = Opdateringer håndteres uden for Dowze Note (udviklingsbuild eller systempakke).
desktop-sys-aucun-flux-mises-jour-configure = Intet opdateringsfeed konfigureret.
desktop-sys-pas-encore-verifie = Ikke kontrolleret endnu.
desktop-sys-recherche-mises-jour = Søger efter opdateringer…
desktop-sys-encre-jour = Dowze Note er opdateret.
desktop-sys-telechargement-mise-jour = Downloader opdateringen… { $a } %
desktop-sys-version-prete-redemarrer-installer = Version { $a } er klar: genstart for at installere den.
desktop-sys-echec-mise-jour = Opdatering mislykkedes: { $a }
desktop-sys-ouverture-session = Login-emne: { $a }
desktop-text-sur = { $a } af { $b }
desktop-text-resultat-s = { $a } resultat(er)
desktop-transcribe-passage-trouve-enregistrement = Passage fundet i optagelsen ved { $a }
desktop-transcribe-aucune-transcription-copier = Ingen transskription at kopiere
desktop-transcribe-transcription-copiee = Transskription kopieret
desktop-app-supprimer-definitivement-notes = Vil du slette { $a } noter permanent?
desktop-app-supprimer-note = Vil du slette denne note?
desktop-app-supprimer-notes = Vil du slette { $a } noter?
desktop-app-notes-restent-30-jours-supprimees = Noter bliver i »Nyligt slettet« i 30 dage.
desktop-app-supprimer = Vil du slette »{ $a }«?
desktop-app-dossier-ses-sous-dossiers-note = Mappen, dens undermapper og { $a } note(r) flyttes til »Nyligt slettet«.
desktop-app-deplacer-note-vers = Flyt noten til…
desktop-app-deplacer-notes-vers = Flyt { $a } noter til…
desktop-app-toutes-notes-supprimees-seront-effacees = Alle slettede noter slettes permanent.
desktop-app-inserer-image = Indsæt et billede
desktop-app-aucune-note-ouverte = Ingen note åben
desktop-app-insertion-impossible = »{ $a }« kunne ikke indsættes
desktop-app-importer-encre = Importér i Dowze Note
desktop-app-documents-images = Dokumenter og billeder
desktop-app-inserer-pdf-images-pages = Indsæt en PDF eller billeder som sider
desktop-app-pdf-images = PDF og billeder
desktop-app-page-s = { $a } side(r)
desktop-app-import-note-compiler-avec-fonction = .note-import: byg med funktionen legacy-note
desktop-app-conversion-office-compiler-avec-fonction = Office-konvertering: byg med funktionen office (kræver LibreOffice)
desktop-app-note-importee = Note importeret
desktop-app-disposition-paginee-appliquee = Sideopdelt layout anvendt
desktop-app-disposition-sans-pages-appliquee = Layout uden sider anvendt
desktop-app-tableau-blanc-applique = Whiteboard anvendt
desktop-app-six-niveaux-dossiers-plus = Højst seks mappeniveauer.
desktop-app-deplacement-impossible-boucle-plus-six = Kan ikke flyttes (løkke eller mere end seks niveauer).
desktop-app-rien-verrouille-page = Intet låst på denne side
desktop-app-element-s-deverrouille-s = { $a } element(er) låst op
desktop-app-verrouille-clic-droit-page-deverrouiller = Låst — højreklik på siden for at låse op
desktop-engines-exporte = Eksporteret: { $a }
desktop-engines-ecriture-impossible = Filen kunne ikke skrives
desktop-audio-exporter-enregistrement = Eksportér optagelse
desktop-learn-conversion-office = Office-konvertering
desktop-learn-documents = Dokumenter
desktop-phase2-autocollant-numero = Klistermærke { $a }
desktop-phase2-couleur-prise = Farve taget: { $a }
desktop-sys-enregistrement-audio-cours = Lydoptagelse i gang
desktop-sys-lien-non-reconnu = Ukendt Dowze Note-link.
desktop-text-formule-erreur = Formel: { $a }
desktop-app-conversion-erreur = Konvertering: { $a }
desktop-calendar-kind-course = Kursus
desktop-calendar-kind-deadline = Frist

# Compte : e-mail et mot de passe (comptes Supabase)
web-account-intro = Én konto til hjemmesiden og alle Dowze Note-apps.
web-account-name = Navn (valgfrit)
web-account-password = Adgangskode
web-account-sign-in = Log ind
web-account-create = Opret konto
web-account-switch-login = Har du en konto? Log ind
web-account-switch-register = Ingen konto? Opret en

# Étiquettes et barre latérale de la bibliothèque
desktop-library-tags = Tags
desktop-library-edit-tags = Edit tags…
desktop-library-tags-hint = Separate tags with commas.
desktop-library-collapse-sidebar = Collapse sidebar
desktop-library-expand-sidebar = Expand sidebar
desktop-library-resize-sidebar = Resize sidebar
