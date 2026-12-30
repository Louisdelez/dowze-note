# MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.
# Dowze Note — shell texts (Norwegian Bokmål).

## Felles
common-ok = OK
common-cancel = Avbryt
common-close = Lukk
common-later = Senere
settings-title = Innstillinger

## Pålogging
auth-title = Logg på
auth-intro = Logg på for å synkronisere notatene dine og bruke Learn, chat og kalenderen.
auth-server = Dowze Note-server
auth-server-missing = Skriv inn adressen til Dowze Note-serveren først.
auth-email = E-postadresse
auth-send-link = Send meg en påloggingslenke
auth-link-sent = Lenken er sendt til { $email }: åpne den på denne enheten.
auth-apple = Fortsett med Apple
auth-or = eller
auth-signing-in = Logger på …
auth-signed-in = Pålogget som { $email }.
auth-invalid-email = Ugyldig e-postadresse.
auth-offline = Får ikke kontakt med serveren. Sjekk tilkoblingen og serveradressen.
auth-sso-required = Organisasjonen din krever sin egen pålogging (SSO).
auth-link-expired = Denne lenken er utløpt eller allerede brukt. Be om en ny.
auth-not-supported = Denne serveren støtter ikke denne påloggingsmåten ennå.
auth-too-many = For mange forsøk. Prøv igjen om noen minutter.
auth-failed = Påloggingen mislyktes.
auth-apple-failed = Pålogging med Apple ble ikke fullført.
auth-session-expired = Økten din er utløpt: logg på igjen.

## Konto (innstillinger)
account-header = Konto
account-signed-in-as = Pålogget: { $email }
account-signed-out = Ikke pålogget
account-sign-in = Logg på …
account-sign-out = Logg av
account-sign-out-title = Vil du logge av?
account-sign-out-message = Notatene dine blir værende på denne enheten; synkroniseringen stopper til du logger på igjen.
account-delete = Slett kontoen …
account-delete-title = Vil du slette kontoen din?
account-delete-message = Kontoen din og alle dataene dine på serveren (notater, opptak, tilknyttet abonnement) slettes permanent etter { $days } dager. Du blir logget av på alle enhetene dine. I denne perioden kan du ganske enkelt logge på igjen for å avbryte. Et App Store-abonnement sies opp i abonnementsinnstillingene hos Apple.
account-delete-confirm = Slett
account-delete-scheduled = Sletting planlagt { $date }.
account-delete-cancel-hint = Logg på igjen før denne datoen for å avbryte slettingen.
account-delete-cancel = Avbryt slettingen (logg på) …
account-delete-failed = Slettingen kunne ikke bestilles: { $reason }
account-subscriptions = Administrer App Store-abonnementet

## Samtykke til KI
consent-title-learn = Learn bruker KI
consent-title-chat = Chat bruker KI
consent-title-syllabus = Analyse av emneplaner bruker KI
consent-body = For å svare sendes relevant innhold (notattekst, transkripsjoner, spørsmålet ditt, emneplanen) til serveren vår og deretter til Anthropic, som behandler det for å lage svaret. Anthropic bruker det ikke til å trene modellene sine. Du kan trekke tilbake dette samtykket når som helst i Innstillinger › Konto.
consent-body-minor = KI er slått av som standard for kontoen din. Hvis du slår det på, sendes relevant innhold til Anthropic for behandling.
consent-accept = Jeg godtar
consent-enable = Slå på KI
consent-decline = Ikke bruk KI
consent-blocked-minor = KI-funksjoner er ikke tilgjengelige for aldersgruppen din.
consent-blocked-org = Skolen din har slått av KI-funksjoner.
consent-settings = KI-funksjoner (Learn, chat, emneplan)
consent-on = Samtykke gitt { $date }
consent-off = Ikke samtykke
consent-withdraw = Trekk tilbake samtykket
consent-withdrawn = Samtykket er trukket tilbake: ingen innhold sendes lenger til KI.
consent-grant = Gi samtykke …

## Rapportere et KI-svar
report-button = Rapporter dette svaret
report-title = Hvorfor rapporterer du dette svaret?
report-reason-inaccurate = Unøyaktig eller villedende
report-reason-harmful = Skadelig
report-reason-offensive = Støtende
report-reason-sexual = Seksuelt innhold
report-reason-self-harm = Selvskading eller selvmord
report-reason-privacy = Brudd på personvernet
report-reason-copyright = Brudd på opphavsretten
report-reason-other = Annet
report-comment = Legg til detaljer (valgfritt)
report-send = Send
report-thanks = Takk: rapporten er sendt.
report-queued = Rapporten er lagret: den sendes så snart som mulig.

## Redigering og bibliotek
editor-assets-loading = { $count ->
    [one] 1 element lastes ned …
   *[other] { $count } elementer lastes ned …
}
library-duplicate-remote = Kopien kommer via synkroniseringen.
transcribe-disk-full = Ikke nok plass: { $needed } MB kreves, { $free } MB ledig.
billing-restore-none = Ingen kjøp å gjenopprette.
billing-restore-failed = Kunne ikke gjenopprette kjøp: { $reason }

## Skallgrensesnitt (migrerte tekster, nøkler ios-<skjerm>-…)
ios-app-defaut = Standard
ios-app-import-impossible = Importen mislyktes
ios-app-ouvrir-note = Åpne notatet
ios-app-presentation = Presentasjon
ios-audio-aucun-enregistrement-cette-note = Ingen opptak i dette notatet.
ios-audio-avancer-10-secondes = Fremover 10 sekunder
ios-audio-exporter-wav = Eksporter (WAV) …
ios-audio-lire = Spill av
ios-audio-masquer-encre-venir = Skjul kommende blekk
ios-audio-montrer-encre-venir = Vis kommende blekk
ios-audio-passer-decompte = Hopp over nedtellingen
ios-audio-pause = Pause
ios-audio-reculer-10-secondes = Tilbake 10 sekunder
ios-audio-renommer-enregistrement = Gi opptaket nytt navn
ios-audio-reprendre = Fortsett
ios-audio-transcriptions = Transkripsjoner …
ios-audio-vitesse = Hastighet
ios-audio-vitesse-lecture = Avspillingshastighet
ios-billing-abonnement = Abonnement
ios-billing-abonnement-gere-par-votre-organisation = Abonnementet administreres av organisasjonen din: kontakt administratoren.
ios-billing-abonnement-indisponible = Abonnementet er ikke tilgjengelig.
ios-billing-abonnement-votre-organisation-n-est = Organisasjonens abonnement er ikke lenger aktivt.
ios-billing-achat-attente-autorisation = Kjøpet venter på godkjenning.
ios-billing-activation-abonnement = Aktiverer abonnementet …
ios-billing-actualiser = Oppdater
ios-billing-code-offre = Tilbudskode
ios-billing-gere-par-apple = Administreres av Apple
ios-billing-gerer-abonnement = Administrer abonnementet
ios-billing-ne-se-reinitialise-jamais = , fornyes aldri
ios-billing-offres = Abonnementer
ios-billing-ouverture-app-store = Åpner App Store …
ios-billing-plus-tard = Senere
ios-billing-restaurer-achats = Gjenopprett kjøp
ios-billing-utiliser-code = Løs inn en kode
ios-billing-valider = Løs inn
ios-billing-verification-achat = Bekrefter kjøpet …
ios-billing-vie = livstid
ios-billing-voir-offres = Se abonnementer
ios-calendar-acces-calendrier-expire-reconnectez = Tilgangen til kalenderen er utløpt: koble den til på nytt.
ios-calendar-ajout-cours = Legger til kurset …
ios-calendar-ajouter-cours = Legg til kurs
ios-calendar-ajouter-url-calendrier = Legg til en kalender-URL …
ios-calendar-analyse-syllabus-echoue = Analysen av emneplanen mislyktes.
ios-calendar-aucun-evenement-venir = Ingen kommende hendelser.
ios-calendar-calendrier = Kalender
ios-calendar-calendrier-indisponible = Kalenderen er ikke tilgjengelig.
ios-calendar-chargement-evenements = Laster inn hendelser …
ios-calendar-compte-connecte-ne-donne-pas = Den tilkoblede kontoen gir ikke tilgang til kalenderen: koble den til på nytt og huk av for kalenderen.
ios-calendar-comptes = Kontoer
ios-calendar-connecte = Tilkoblet
ios-calendar-connecter-google-agenda = Koble til Google Kalender
ios-calendar-connecter-outlook-microsoft = Koble til Outlook (Microsoft)
ios-calendar-cours = Kurs
ios-calendar-cours-2 = Pågår nå
ios-calendar-deconnecter = Koble fra
ios-calendar-deconnecter-ce-calendrier = Vil du koble fra denne kalenderen?
ios-calendar-evenements-ce-compte-ne-seront = Hendelser fra denne kontoen vises ikke lenger.
ios-calendar-fermer = Lukk
ios-calendar-flux-ics-webcal = ICS- eller webcal-feed
ios-calendar-ignorer = Ignorer
ios-calendar-importer-syllabus = Importer en emneplan …
ios-calendar-impossible-charger-evenements = Kunne ikke laste inn hendelser.
ios-calendar-jour-precedent = Forrige dag
ios-calendar-jour-suivant = Neste dag
ios-calendar-nom-cours = Kursnavn
ios-calendar-nom-cours-toucher-modifier = Kursnavn (trykk for å endre)
ios-calendar-ouvre-note-lance-enregistrement = Åpner notatet og starter opptaket
ios-calendar-pdf-plan-cours = PDF av kursplanen
ios-calendar-pensez-prevenir-participants-avant-enregistrer = Husk å informere deltakerne før du tar opp.
ios-calendar-reconnecter = Må kobles til på nytt
ios-calendar-rejoindre-reunion = Bli med i møtet
ios-calendar-sans-acces-agenda = Ingen tilgang til kalenderen
ios-calendar-synchronisation = Synkroniserer …
ios-calendar-synchroniser = Synkroniser
ios-calendar-termine = Avsluttet
ios-calendar-toucher-retirer = Trykk for å fjerne
ios-calendar-toute-journee = Hele dagen
ios-calendar-url-calendrier = Kalender-URL
ios-canvas-aucun-format-surface = ingen overflateformat
ios-canvas-ecrivez-avec-apple-pencil-pincez = Skriv med Apple Pencil. Knip for å zoome.
ios-canvas-page-note = Notatside
ios-canvas-surface-non-prise-charge = overflaten støttes ikke
ios-common-ajouter = Legg til
ios-common-ajouter-page = Legg til side
ios-common-annuler = Avbryt
ios-common-application-non-prete = appen er ikke klar
ios-common-arreter-enregistrement = Stopp opptaket
ios-common-bibliotheque = Bibliotek
ios-common-calendrier = Kalender …
ios-common-desactive = Av
ios-common-dupliquer = Dupliser
ios-common-ecriture = Skriving
ios-common-enregistrer = Ta opp
ios-common-export-impossible = Eksporten mislyktes
ios-common-image = Bilde
ios-common-inserer = Sett inn
ios-common-langue = Språk
ios-common-legal-us = US Legal
ios-common-lettre-us = US Letter
ios-common-ligne = Linjert
ios-common-modeles = Maler
ios-common-note-fermee = notatet er lukket
ios-common-note-sans-titre = Notat uten navn
ios-common-ok = OK
ios-common-ouvrir-nouvelle-fenetre = Åpne i nytt vindu
ios-common-palette = Palett
ios-common-papier = Papir
ios-common-pointille = Prikket
ios-common-quadrille = Rutet
ios-common-reessayer = Prøv igjen
ios-common-reglages = Innstillinger
ios-common-renommer = Gi nytt navn
ios-common-renommer-2 = Gi nytt navn …
ios-common-retirer = Fjern
ios-common-supprimer = Slett
ios-common-transcriptions = Transkripsjoner
ios-common-uni = Blank
ios-editor-arreter-presentation = Stopp presentasjonen
ios-editor-aucun-ecran-externe = Ingen ekstern skjerm
ios-editor-audio-note = Notatlyd …
ios-editor-autocollants = Klistremerker …
ios-editor-autorisez-encre-utiliser-micro-reglages = Gi Dowze Note tilgang til mikrofonen i Innstillinger › Personvern.
ios-editor-branchez-ecran-choisissez-recopie-ecran = Koble til en skjerm eller velg «Skjermspeiling» til en AirPlay-TV, og prøv igjen.
ios-editor-cartes-etude = Studiekort …
ios-editor-changer-note = Bytt notat …
ios-editor-conversion-impossible = Konverteringen mislyktes
ios-editor-disposition = Layout
ios-editor-enregistrement-impossible = Kan ikke ta opp
ios-editor-enregistrer-fichiers = Arkiver i Filer
ios-editor-formule = Formel
ios-editor-gestionnaire-pages = Sidebehandling
ios-editor-graphique = Graf …
ios-editor-image-depuis-fichiers = Bilde fra Filer …
ios-editor-image-encre-depuis-fichiers = Bilde → blekk fra Filer …
ios-editor-learn-chat = Learn og chat …
ios-editor-micro-non-autorise = Mikrofonen er ikke tillatt
ios-editor-mode-concentration = Fokusmodus
ios-editor-modele = Mal …
ios-editor-modeles-page = Sidemaler …
ios-editor-ntb-fichiers = .ntb til Filer …
ios-editor-options-note = Notatvalg
ios-editor-page-vierge = Tom side
ios-editor-papier-format = Papir og størrelse …
ios-editor-partager-exporter = Del og eksporter
ios-editor-pdf-fichiers = PDF til Filer …
ios-editor-photo = Foto …
ios-editor-photo-encre = Foto → blekk …
ios-editor-photos-pages = Bilder som sider …
ios-editor-presenter-ecran-externe = Presenter på ekstern skjerm
ios-editor-quitter-mode-concentration = Avslutt fokusmodus
ios-editor-rechercher-note = Søk i notatet …
ios-editor-retablir = Gjør om
ios-editor-tableau = Tabell
ios-editor-zone-texte = Tekstboks
ios-features-aucun-autocollant-selectionnez-encre-puis = Ingen klistremerker. Merk litt blekk, og velg så «Arkiver som klistremerke».
ios-features-autocollant = Klistremerke
ios-features-autocollants = Klistremerker
ios-features-modele = Mal
ios-features-nouvel-autocollant = Nytt klistremerke
ios-features-nouvelle-page = Ny side
ios-features-recherche = Søk
ios-features-rechercher = Finn
ios-features-rechercher-note = Søk i notatet
ios-files-creation-impossible = kunne ikke opprettes
ios-files-identifiant-invalide = ugyldig identifikator
ios-files-note-introuvable = fant ikke notatet
ios-files-notes-note-ne-sont-pas = .note-filer kan ikke importeres på iPad ennå (funksjon for eldre notater).
ios-files-url-sans-chemin = URL uten bane
ios-graph-active = På
ios-graph-ajouter-fonction = Legg til en funksjon
ios-graph-axes = Akser
ios-graph-bornes-x = x-område
ios-graph-bornes-y = y-område
ios-graph-convertir-aussi-formules = Konverter også formler
ios-graph-courbes-seules = Bare kurver
ios-graph-ecriture-manuscrite = Håndskrift
ios-graph-exemples-x-2-sin-x = Eksempler: x^2, sin(x), y = 2x + 1, g(x) = ln x.
ios-graph-fonction = Funksjon
ios-graph-fonctions = Funksjoner
ios-graph-graduations = Inndeling i π
ios-graph-graphique = Graf
ios-graph-indexer-ecriture-recherche = Indekser håndskrift for søk
ios-graph-langue-ecriture = Håndskriftspråk
ios-graph-modifier-graphique = Rediger grafen
ios-graph-nouvelle-fonction = Ny funksjon
ios-graph-placer = Plasser
ios-graph-points-remarquables = Viktige punkter
ios-graph-quadrillage = Rutenett
ios-graph-reconnaissance-indisponible-cet-appareil = Gjenkjenning er ikke tilgjengelig på denne enheten.
ios-graph-reconnaissance-utilise-apple-vision-appareil = Gjenkjenningen bruker Apple Vision på enheten. Indekseringen skjer når enheten ikke er i bruk, én side om gangen.
ios-keys-affichage = Visning
ios-learn-actions-mener = Oppgaver
ios-learn-ajoute-note = , lagt til i notatet
ios-learn-annule = Avbrutt
ios-learn-arreter = Stopp
ios-learn-autoriser = Tillat
ios-learn-commencer-quiz = Start quizen
ios-learn-completer-mes-notes = Fullfør notatene mine
ios-learn-conversations-precedentes = Tidligere samtaler
ios-learn-discuter-cette-note = Chat om dette notatet
ios-learn-discuter-toutes-mes-notes = Chat om alle notatene mine
ios-learn-ecrire-message = Skriv en melding …
ios-learn-envoyer = Send
ios-learn-etudier-cette-note = Studer dette notatet
ios-learn-explique-moi = Forklar
ios-learn-fermer-quiz = Lukk quizen
ios-learn-fiches = Studiekort
ios-learn-learn-chat-utilisent-serveur-encre = Learn og chat bruker Dowze Note-serveren: logg på under Innstillinger › Konto.
ios-learn-message = Melding
ios-learn-nouvelle-conversation = Ny samtale
ios-learn-passer = Hopp over
ios-learn-points-cles = Hovedpunkter
ios-learn-pret = Klar
ios-learn-question-precedente = Forrige spørsmål
ios-learn-question-suivante = Neste spørsmål
ios-learn-quota-ia-atteint-cette-periode = KI-kvoten for denne perioden er nådd.
ios-learn-recommencer = Start på nytt
ios-learn-refuser = Avslå
ios-learn-synthese = Sammendrag
ios-learn-textes-trous = Fyll inn ordene
ios-learn-vous = Du
ios-library-ajouter-aux-favorites = Legg til i favoritter
ios-library-cette-action-est-irreversible = Dette kan ikke angres.
ios-library-corbeille = Papirkurv
ios-library-date-creation = Opprettelsesdato
ios-library-date-modification = Endringsdato
ios-library-deplacer-vers = Flytt til
ios-library-deplier = Utvid
ios-library-discuter-mes-notes = Chat om notatene mine …
ios-library-dossiers = Mapper
ios-library-favorite = Favoritt
ios-library-favorites = Favoritter
ios-library-grille = Rutenett
ios-library-importer = Importer …
ios-library-impossible-ouvrir-note = Kunne ikke åpne notatet
ios-library-liste = Liste
ios-library-mettre-corbeille = Flytt til papirkurven
ios-library-non-classees = Ikke sortert
ios-library-notes-seront-supprimees-definitivement = Notatene slettes permanent.
ios-library-nouveau-dossier = Ny mappe
ios-library-nouveau-separateur = Ny skillelinje
ios-library-nouveau-sujet = Nytt emne
ios-library-nouveau-sujet-separateur = Nytt emne eller ny skillelinje
ios-library-nouvelle-note = Nytt notat
ios-library-ouvrir = Åpne
ios-library-partager-ntb = Del som .ntb …
ios-library-partager-pdf = Del som PDF …
ios-library-presentation-tri = Visning og sortering
ios-library-recentes = Nylige
ios-library-rechercher-notes = Søk i notater
ios-library-recuperer = Gjenopprett
ios-library-renommer-dossier = Gi mappen nytt navn
ios-library-renommer-note = Gi notatet nytt navn
ios-library-replier = Skjul
ios-library-retirer-favorites = Fjern fra favoritter
ios-library-sujets = Emner
ios-library-supprimees-recemment = Nylig slettet
ios-library-supprimer = Slett …
ios-library-supprimer-definitivement = Vil du slette permanent?
ios-library-supprimer-definitivement-2 = Slett permanent …
ios-library-supprimer-dossier = Vil du slette mappen?
ios-library-titre = Tittel
ios-library-touchez-deux-fois-ouvrir-actions = Dobbelttrykk for å åpne. Handlinger i rotoren.
ios-library-trier-par = Sorter etter
ios-library-vider = Tøm
ios-library-vider-corbeille = Vil du tømme papirkurven?
ios-library-vider-corbeille-2 = Tøm papirkurven …
ios-pages-pages = Sider
ios-pages-pivoter-droite = Roter mot høyre
ios-pages-pivoter-gauche = Roter mot venstre
ios-pages-signet = , bokmerket
ios-pages-signet-2 = Bokmerke
ios-pages-supprimer-page = Slett siden
ios-pages-touchez-deux-fois-y-aller = Dobbelttrykk for å gå dit.
ios-paper-cette-page = Denne siden
ios-paper-toutes-pages = Alle sider
ios-photos-aucun-trait-insere = Ingen strøk satt inn.
ios-photos-aucun-trait-reconnu-image = Fant ingen strøk i bildet.
ios-photos-image-illisible = bildet kan ikke leses
ios-photos-photos-indisponibles = Bilder er ikke tilgjengelig
ios-photos-selecteur-photos-n-est-pas = Bildevelgeren er ikke tilgjengelig på denne enheten.
ios-services-achats-desactives-cet-appareil = Kjøp er slått av på denne enheten.
ios-services-calendrier-synchronise = Kalenderen er synkronisert.
ios-services-connexion-calendrier-impossible = Kunne ikke koble til kalenderen.
ios-services-deconnexion-impossible = Kunne ikke koble fra.
ios-services-lien-calendrier-illisible = Kalenderlenken kan ikke leses.
ios-services-produit-indisponible-app-store = Produktet er ikke tilgjengelig i App Store.
ios-services-rejoindre = Bli med
ios-services-retirez-aussi-acces-encre-votre = Fjern også tilgangen for Dowze Note i Microsoft-kontoen din.
ios-services-synchronisation-calendrier-echoue = Synkroniseringen av kalenderen mislyktes.
ios-settings-abonnement = Abonnement …
ios-settings-apercu-pointe-survol = Forhåndsvisning av spissen ved sveving
ios-settings-apparence = Utseende
ios-settings-clair = Lyst
ios-settings-comme-reglages-systeme = Samme som systeminnstillingene
ios-settings-dessiner-doigt = Tegn med fingeren
ios-settings-double-tap = Dobbelttrykk
ios-settings-exporter-bibliotheque = Eksporter biblioteket …
ios-settings-format = Størrelse
ios-settings-formes-parfaites-tracer-puis-maintenir = Perfekte figurer (tegn og hold)
ios-settings-gestes = Bevegelser
ios-settings-gomme-temporaire = Midlertidig viskelær
ios-settings-importer-notes-pdf-images-cartes = Importer (notater, PDF, bilder, kort, arkiv) …
ios-settings-nouvelles-notes = Nye notater
ios-settings-outil-actuel-gomme = Gjeldende verktøy ↔ viskelær
ios-settings-outil-actuel-precedent = Gjeldende verktøy ↔ forrige
ios-settings-outil-precedent = Forrige verktøy
ios-settings-outil-precedent-temporaire = Midlertidig forrige verktøy
ios-settings-palette-couleurs = Fargepalett
ios-settings-prediction-trait = Strøkforutsigelse
ios-settings-pression-breve-pencil-pro = Klem (Pencil Pro)
ios-settings-pression-maintenue = Klem og hold
ios-settings-propos = Om
ios-settings-reconnaissance-ecriture = Håndskriftgjenkjenning …
ios-settings-scribble-zones-texte = Skribling i tekstbokser
ios-settings-sombre = Mørkt
ios-settings-style-outil = Verktøystil
ios-settings-synchronisation = Synkronisering
ios-settings-synchroniser-maintenant = Synkroniser nå
ios-settings-systeme = System
ios-settings-theme = Tema
ios-settings-toucher-deux-doigts-annuler = Trykk med to fingre for å angre
ios-settings-toucher-trois-doigts-retablir = Trykk med tre fingre for å gjøre om
ios-share-export = Eksport
ios-share-image-non-inseree = Bildet ble ikke satt inn
ios-share-import-cartes = Kortimport
ios-share-import-incomplet = Ufullstendig import
ios-share-lecture-impossible = Kan ikke lese filen
ios-share-rien-exporter = Ingenting å eksportere.
ios-study-afficher-reponse = Vis svaret
ios-study-ajouter-carte = Legg til et kort …
ios-study-aucun-paquet-cette-note = Ingen kortstokker i dette notatet.
ios-study-cartes-etude = Studiekort
ios-study-creer = Opprett
ios-study-exporter-csv = Eksporter som CSV …
ios-study-importer-cartes = Importer kort …
ios-study-nouveau-paquet = Ny kortstokk
ios-study-nouveau-paquet-2 = Ny kortstokk …
ios-study-recto = Forside
ios-study-renommer-paquet = Gi kortstokken nytt navn
ios-study-reviser = Repeter
ios-study-revision = Repetisjon
ios-study-seance-terminee = Økten er fullført.
ios-study-suivant = Neste
ios-study-supprimer-paquet = Slett kortstokken
ios-study-terminer = Ferdig
ios-study-toutes-cartes-jour-sont-revues = Alle dagens kort er repetert.
ios-study-txt-csv-apkg-3-000 = TXT, CSV eller .apkg (opptil 3 000 kort)
ios-study-verso = Bakside
ios-switcher-aucune-note = Ingen notater.
ios-switcher-changer-note = Bytt notat
ios-switcher-rechercher-note = Søk etter et notat
ios-toolbox-bas = Nederst
ios-toolbox-boite-outils = Verktøykasse
ios-toolbox-droite = Høyre
ios-toolbox-gauche = Venstre
ios-toolbox-haut = Øverst
ios-toolbox-position-boite-outils = Plassering av verktøykassen
ios-tools-autre-couleur = Annen farge
ios-tools-autre-couleur-2 = Annen farge …
ios-tools-couleur = Farge
ios-tools-epaisseur = Tykkelse
ios-tools-fixe = Fast
ios-tools-forme = Figur
ios-tools-formes = Figurer
ios-tools-gomme = Viskelær
ios-tools-lasso-libre = Frihåndslasso
ios-tools-mode = Modus
ios-tools-partielle = Delvis
ios-tools-plume = Spiss
ios-tools-points = Prikker
ios-tools-rectangle = Rektangel
ios-tools-selection = Utvalg
ios-tools-stabilisation = Stabilisering
ios-tools-taille = Størrelse
ios-tools-texte = Tekst
ios-tools-tirets = Streker
ios-tools-touchez-page-creer-zone-texte = Trykk på siden for å opprette en tekstboks, eller skriv i den med Pencil (Skribling).
ios-tools-trait = Strøk
ios-tools-trait-entier = Hele strøket
ios-transcript-actives-pendant-enregistrements = På under opptak
ios-transcript-aucun-enregistrement-transcrire = Ingen opptak å transkribere.
ios-transcript-desactives = Av
ios-transcript-detection-automatique = Automatisk gjenkjenning
ios-transcript-direct = Direkte
ios-transcript-ecoute = Lytter …
ios-transcript-interrompre = Sett på pause
ios-transcript-langue-parlee = Talespråk
ios-transcript-modeles-sont-telecharges-fois-puis = Modellene lastes ned én gang, og deretter skjer transkripsjonen på enheten.
ios-transcript-moteur-local-indisponible-transcription-passe = Den lokale motoren er ikke tilgjengelig: transkripsjonen går via serveren.
ios-transcript-sous-titres-direct = Direkteteksting
ios-transcript-telecharger = Last ned
ios-transcript-transcription-direct-interrompue = Direktetranskripsjonen ble avbrutt.
ios-transcript-transcrire = Transkriber
ios-transcript-utiliser-ce-modele = Bruk denne modellen
ios-billing-prix-indisponible = pris ikke tilgjengelig
ios-settings-indisponible = Ikke tilgjengelig
ios-learn-interrompu = (avbrutt)
ios-learn-recherche-notes = (søkte i notatene dine)

## Meldinger med argumenter
ios-learn-note-created = Notatet «{ $title }» er opprettet.
ios-calendar-ics-connected = Kalenderen { $host } er lagt til.
ios-files-unsupported = Formatet støttes ikke: { $name }
ios-files-not-a-note = { $name }: ikke et notat
ios-features-preview = Forhåndsvisning: { $name }
ios-features-find-none = «{ $query }»: ingen treff.
ios-features-find-count = «{ $query }»: { $count ->
    [one] 1 treff
   *[other] { $count } treff
}. ⌘G neste, ⇧⌘G forrige.
ios-billing-renews = Fornyes automatisk { $date }
ios-billing-expires = Utløper { $date }
ios-billing-ends = Avsluttes { $date }
ios-billing-trial-ends = Prøveperiode: avsluttes { $date } ({ $days } d)
ios-billing-payment-issue = Oppdater betalingsmåten din før { $date }
ios-billing-failed = Kjøpet mislyktes ({ $error }).
ios-billing-welcome = Velkommen til abonnementet { $plan }!
ios-billing-plan = Abonnementet { $plan }
ios-billing-note-limit = Notatgrense · { $used }/{ $limit } notater
ios-billing-resets = , fornyes { $date }
ios-billing-ai-usage = KI-bruk · { $percent } %{ $reset }
ios-billing-current = { $price } · nåværende abonnement
ios-learn-quota = Abonnementet { $plan } · { $badge }
ios-learn-deck = Kortstokken «{ $name }»: { $count } kort{ $added }
ios-learn-insert = Sett inn «{ $kind }» i notatet
ios-learn-quiz-progress = Quiz · { $index }/{ $total }
ios-learn-score = Resultat: { $percent } % ({ $correct } riktige, { $incorrect } feil, { $skipped } hoppet over)
ios-learn-turns = { $count ->
    [one] 1 utveksling
   *[other] { $count } utvekslinger
}
ios-library-folder-count = { $title }, { $count ->
    [one] 1 notat
   *[other] { $count } notater
}
ios-library-folder-delete-notes = { $count ->
    [one] 1 notat flyttes
   *[other] { $count } notater flyttes
} til «Nylig slettet».
ios-transcript-speaker = Taler { $n }
ios-study-deck-stats = { $cards } kort · { $new } nye · { $learning } under innlæring · { $review } til repetisjon
ios-graph-range-prompt = { $label } (tomt: automatisk)
ios-graph-engine = Motor: { $engine }
ios-calendar-in-minutes = Om { $minutes } min
ios-calendar-upcoming = Kommende · { $day }
ios-calendar-connecting = Fullfør tilkoblingen til { $provider } i påloggingsvinduet.
ios-calendar-connect-error = Kunne ikke koble til ({ $reason }).
ios-calendar-ics-link = ICS-lenke · { $host }
ios-calendar-last-update = Sist oppdatert: { $time }
ios-calendar-parsing = Analyserer «{ $name }» …
ios-settings-about = Dowze Note { $version } — PDF-motor: { $engine }
ios-pages-page = Side { $n }
ios-audio-recording-in = Tar opp i «{ $note }»

## Skallogikk (dowze-note-ios-core)
ios-a11y-touchez-deux-fois-activer-desactiver = Dobbelttrykk for å slå på eller av.
ios-a11y-outil-actif-touchez-deux-fois = Aktivt verktøy. Dobbelttrykk for å justere stilen.
ios-a11y-outil-actif = Aktivt verktøy.
ios-a11y-touchez-deux-fois-choisir-cet = Dobbelttrykk for å velge dette verktøyet.
ios-a11y-note-sans-titre = Notat uten navn
ios-a11y-encre-noire = Blekksvart
ios-a11y-ardoise = Skifer
ios-a11y-sarcelle = Blågrønn
ios-a11y-bleu = Blå
ios-a11y-violet = Lilla
ios-a11y-framboise = Bringebær
ios-a11y-rouge = Rød
ios-a11y-orange = Oransje
ios-a11y-jaune = Gul
ios-a11y-vert = Grønn
ios-a11y-brun = Brun
ios-a11y-blanc = Hvit
ios-bar-enregistrement = Tar opp
ios-bar-pause = På pause
ios-bar-ecriture = Lagrer …
ios-menu-appliquer-rognage = Bruk beskjæringen
ios-menu-image-entiere = Hele bildet
ios-menu-annuler = Avbryt
ios-menu-coller = Lim inn
ios-menu-deverrouiller-page = Lås opp siden
ios-menu-couper = Klipp ut
ios-menu-copier = Kopier
ios-menu-dupliquer = Dupliser
ios-menu-couleur = Farge
ios-menu-grouper = Grupper
ios-menu-degrouper = Opphev gruppe
ios-menu-ordre = Ordne
ios-menu-premier-plan = Flytt helt fram
ios-menu-avancer = Flytt fram
ios-menu-reculer = Flytt bakover
ios-menu-arriere-plan = Flytt helt bak
ios-menu-verrouiller = Lås
ios-menu-enregistrer-comme-autocollant = Arkiver som klistremerke …
ios-menu-modifier-graphique = Rediger grafen …
ios-menu-convertir = Konverter
ios-menu-texte = Til tekst
ios-menu-formule-latex = Til formel (LaTeX)
ios-menu-graphique = Til graf
ios-menu-rogner = Beskjær
ios-menu-pivoter-gauche = Roter mot venstre
ios-menu-pivoter-droite = Roter mot høyre
ios-menu-miroir-horizontal = Speilvend vannrett
ios-menu-miroir-vertical = Speilvend loddrett
ios-menu-supprimer = Slett
ios-export-note-encre-ntb = Dowze Note-notat (.ntb)
ios-export-texte-enrichi-rtf = Formatert tekst (RTF)
ios-export-texte-brut = Ren tekst
ios-export-images-png-pages = PNG-bilder (sider)
ios-export-images-jpeg-pages = JPEG-bilder (sider)
ios-graph-minimum-doit-etre-inferieur-maximum = Minimum må være mindre enn maksimum.
ios-graph-automatique = Automatisk
ios-graph-saisissez-expression-par-exemple-x = Skriv inn et uttrykk, for eksempel x^2 eller sin(x).
ios-graph-deux-fonctions-plus-par-graphique = Høyst to funksjoner per graf.
ios-paywall-fonction-offre-superieure = Funksjon i høyere abonnement
ios-paywall-cette-fonction-n-est-pas = Denne funksjonen er ikke med i abonnementet ditt.
ios-paywall-quota-atteint = Kvoten er nådd
ios-paywall-vous-avez-utilise-tout-quota = Du har brukt hele kvoten for denne perioden.
ios-paywall-contactez-administrateur-votre-organisation = Kontakt administratoren for organisasjonen din.
ios-reminder-evenement = Hendelse
ios-reminder-commence-maintenant-touchez-enregistrer-prendre = Starter nå — trykk på «Ta opp» for å ta notater.
ios-reminder-commence-1-minute = Starter om 1 minutt.
ios-shortcut-nouvelle-note = Nytt notat
ios-shortcut-nouvelle-note-depuis-modele = Nytt notat fra mal
ios-shortcut-nouvelle-fenetre = Nytt vindu
ios-shortcut-reglages = Innstillinger
ios-shortcut-afficher-masquer-bibliotheque = Vis eller skjul biblioteket
ios-shortcut-aide = Hjelp
ios-shortcut-rechercher = Finn
ios-shortcut-resultat-suivant = Neste resultat
ios-shortcut-resultat-precedent = Forrige resultat
ios-shortcut-dupliquer = Dupliser
ios-shortcut-mettre-corbeille = Flytt til papirkurven
ios-shortcut-annuler = Angre
ios-shortcut-retablir = Gjør om
ios-shortcut-imprimer = Skriv ut
ios-shortcut-partager = Del
ios-shortcut-gestionnaire-pages = Sidebehandling
ios-shortcut-selecteur-notes = Notatvelger
ios-shortcut-mode-concentration = Fokusmodus
ios-shortcut-mode-nuit = Nattmodus
ios-shortcut-zoom-100 = Zoom 100 %
ios-shortcut-zoom-avant = Zoom inn
ios-shortcut-zoom-arriere = Zoom ut
ios-shortcut-page-precedente = Forrige side
ios-shortcut-page-suivante = Neste side
ios-shortcut-vue-suivante = Neste visning
ios-shortcut-vue-precedente = Forrige visning
ios-shortcut-zone-texte = Tekstboks
ios-shortcut-photo = Foto
ios-shortcut-maths = Matte
ios-shortcut-graphe = Graf
ios-shortcut-audio-10-s = Lyd −10 s
ios-shortcut-audio-10-s-2 = Lyd +10 s
ios-shortcut-enregistrer = Ta opp
ios-shortcut-fermer = Lukk
ios-shortcut-copier = Kopier
ios-shortcut-couper = Klipp ut
ios-shortcut-coller = Lim inn
ios-shortcut-tout-selectionner = Marker alt
ios-shortcut-supprimer-selection = Slett utvalget
ios-shortcut-gras = Fet
ios-shortcut-italique = Kursiv
ios-shortcut-souligne = Understreket
ios-shortcut-augmenter-retrait = Øk innrykk
ios-shortcut-diminuer-retrait = Reduser innrykk
ios-shortcut-terminer-saisie = Avslutt redigering
ios-shortcut-supprimer = Slett
ios-shortcut-outil-1 = Verktøy 1
ios-shortcut-outil-2 = Verktøy 2
ios-shortcut-outil-3 = Verktøy 3
ios-shortcut-outil-4 = Verktøy 4
ios-shortcut-outil-5 = Verktøy 5
ios-shortcut-outil-6 = Verktøy 6
ios-shortcut-outil-7 = Verktøy 7
ios-shortcut-outil-8 = Verktøy 8
ios-shortcut-outil-9 = Verktøy 9
ios-store-transaction-sans-identifiant = transaksjon uten identifikator
ios-store-achat-refuse-par-app-store = kjøpet ble avvist av App Store
ios-study-revoir = Igjen
ios-study-difficile = Vanskelig
ios-study-bien = Bra
ios-study-facile = Lett
ios-sync-adresse-doit-commencer-par-ws = Adressen må begynne med ws:// eller wss://
ios-sync-adresse-incomplete = Ufullstendig adresse
ios-sync-desactivee-vos-notes-restent-cet = Av — notatene dine blir værende på denne enheten.
ios-transcript-file-attente = I kø
ios-transcript-chargement-modele = Laster inn modellen …
ios-transcript-prete = Klar
ios-transcript-aucune-parole-detectee = Ingen tale oppdaget
ios-transcript-echec = Mislyktes
ios-transcript-annulee = Avbrutt
ios-transcript-pas-encore-transcrit = Ikke transkribert ennå
ios-transcript-model-ready = klar
ios-transcript-model-failed = mislyktes
ios-transcript-model-to-download = må lastes ned

## Skallogikk: meldinger med argumenter
ios-paywall-note-limit-title = Notatgrensen er nådd
ios-paywall-note-limit = Abonnementet ditt tillater { $limit } notater.
ios-paywall-recover-title = Kan ikke gjenopprette
ios-paywall-recover = Abonnementet ditt tillater { $limit } notater: frigjør plass eller bytt abonnement.
ios-paywall-history-title = Begrenset historikk
ios-paywall-history = Abonnementet ditt beholder { $days } dager med historikk.
ios-paywall-cards-title = Kortgrense
ios-paywall-cards = Du kan importere { $remaining } kort til.
ios-reminder-starts-in = Starter om { $minutes } minutter.
ios-transcript-downloading-model = Laster ned modellen … { $pct } %
ios-transcript-transcribing = Transkriberer … { $pct } %
ios-transcript-failed-reason = Mislyktes: { $error }
ios-transcript-model-paused = satt på pause ved { $pct } %
ios-transcript-model-downloading = laster ned … { $pct } %
ios-transcript-model-line = { $id } — { $size } MB, { $state }
ios-a11y-page-zoom = Side { $page } av { $pages }, zoom { $zoom } %
ios-a11y-favorite = favoritt
ios-a11y-color-hex = Farge #{ $hex }
ios-sync-pending = { $count ->
    [one] 1 ventende endring
   *[other] { $count } ventende endringer
}
ios-sync-peers = { $count ->
    [one] 1 enhet tilkoblet
   *[other] { $count } enheter tilkoblet
}
ios-graph-two-numbers = «{ $input }»: forventet to tall, for eksempel −10, 10

## Coquille Web (apps/dowze-note-web), clés `web-<module>-…` ; added on 14 November 2026.

# web : account
web-account-connexion-impossible = Påloggingen mislyktes
web-account-lien-ne-correspond-demande = Denne lenken samsvarer ikke med en påloggingsforespørsel fra denne nettleseren.
web-account-connecte-bibliotheque-compte-arrive = Pålogget { $server } ({ $email }): kontobiblioteket ditt kommer med synkroniseringen.
web-account-jeton-absent = token mangler
web-account-appareil-non-enregistre = enheten er ikke registrert
web-account-deconnecte-notes-restent-cet = Logget av: notatene dine blir værende på denne enheten.

# web : audio
web-audio-audio-non-disponible-version = Lyd er ikke tilgjengelig i denne versjonen.
web-audio-enregistrement-impossible = Opptaket mislyktes
web-audio-micro-indisponible = Mikrofonen er ikke tilgjengelig: { $e }
web-audio-audio = Lyd
web-audio-enregistrement-cours-autre-note = Et opptak pågår i et annet notat
web-audio-depart = Starter om { $countdown }
web-audio-reprendre-enregistrement = Fortsett opptaket
web-audio-mettre-enregistrement-pause = Sett opptaket på pause
web-audio-arreter = Stopp
web-audio-reculer-10-secondes = 10 sekunder tilbake
web-audio-pause = Pause
web-audio-lire = Spill av
web-audio-avancer-10-secondes = 10 sekunder fram
web-audio-position-lecture = Avspillingsposisjon
web-audio-vitesse-lecture = Avspillingshastighet
web-audio-pendant-lecture-encre-ecrite = Under avspilling dempes eller skjules blekk som ble skrevet senere
web-audio-encre-venir-masquee = Kommende blekk skjult
web-audio-encre-venir-attenuee = Kommende blekk dempet
web-audio-enregistrements = Opptak
web-audio-nouvel-enregistrement = Nytt opptak
web-audio-lire-2 = Spill av { $name }
web-audio-nom-enregistrement = Navn på opptaket
web-audio-exporter-ogg = Eksporter (Ogg)
web-audio-exporter-ogg-2 = Eksporter { $name } som Ogg
web-audio-exporter-wav = Eksporter (WAV)
web-audio-exporter-wav-2 = Eksporter { $name } som WAV
web-audio-transcrire = Transkriber
web-audio-transcrire-2 = Transkriber { $name }
web-audio-supprimer = Slett { $name }

# web : billing
web-billing-contactez-administrateur-organisation = Kontakt administratoren for organisasjonen din.
web-billing-fonction-desactivee-organisation = Funksjonen er slått av av organisasjonen din.
web-billing-limite-notes-atteinte = Notatgrensen er nådd
web-billing-offre-permet-notes-vous =
    Abonnementet ditt tillater { $limit ->
        [one] { $limit } notat
       *[other] { $limit } notater
    }: du kan fortsatt opprette { $allowed }.
web-billing-offre-permet-notes-passez =
    Abonnementet ditt tillater { $limit ->
        [one] { $limit } notat
       *[other] { $limit } notater
    }. Oppgrader for å opprette flere.
web-billing-restauration-impossible = Gjenopprettingen mislyktes
web-billing-offre-permet-notes =
    Abonnementet ditt tillater { $limit ->
        [one] { $limit } notat
       *[other] { $limit } notater
    }.
web-billing-fonction-offre-superieure = Funksjon i høyere abonnement
web-billing-chat-avec-notes-fait = Chat med notatene dine er en del av det høyere abonnementet.
web-billing-syntheses-ia-font-partie = KI-sammendrag er en del av det høyere abonnementet.
web-billing-quiz-fiches-ia-font = KI-quizer og studiekort er en del av det høyere abonnementet.
web-billing-transcription-fait-partie-offre = Transkripsjon er en del av det høyere abonnementet.
web-billing-conversion-maths-fait-partie = Matematikkonvertering er en del av det høyere abonnementet.
web-billing-fonction-fait-partie-offre = Denne funksjonen ({ $c }) er en del av det høyere abonnementet.
web-billing-quota-atteint = Kvoten er nådd
web-billing-vous-avez-utilise-tout = Du har brukt hele kvoten i gratisabonnementet.
web-billing-quota-se-reinitialise = Kvoten din tilbakestilles { $v0 }.
web-billing-quota-epuise-periode = Kvoten din er brukt opp for denne perioden.
web-billing-historique-limite = Begrenset historikk
web-billing-offre-garde-jours-historique =
    Abonnementet ditt beholder { $unlocked_days ->
        [one] { $unlocked_days } dag med historikk
       *[other] { $unlocked_days } dager med historikk
    }.
web-billing-limite-cartes = Kortgrense
web-billing-vous-pouvez-encore-importer =
    Du kan fortsatt importere { $remaining ->
        [one] { $remaining } kort
       *[other] { $remaining } kort
    }.
web-billing-fermer = Lukk
web-billing-organisation-gere-abonnement-contactez = Organisasjonen din administrerer abonnementet ditt: kontakt administratoren.
web-billing-compris = Skjønner
web-billing-passer = Oppgrader til { $plan }
web-billing-voir-offres = Se abonnementer
web-billing-renouvellement-automatique = Fornyes automatisk { $v0 }
web-billing-expire = Utløper { $v0 }
web-billing-se-termine = Avsluttes { $v0 }
web-billing-essai-se-termine-j = Prøveperiode: avsluttes { $v0 } ({ $days_left } d)
web-billing-paiement-refuse-mettez-jour = Betalingen ble avvist: oppdater betalingsmåten før { $v0 }
web-billing-ouverture-paiement = Åpner betalingen …
web-billing-activation-abonnement = Aktiverer abonnementet ditt …
web-billing-paiement-attente = Betaling venter
web-billing-achat-impossible = Kjøpet mislyktes ({ $error })
web-billing-abonnement-actif-merci = { $plan }-abonnementet er aktivt. Takk!
web-billing-abonnement = Abonnement
web-billing-payant = Betalt
web-billing-gerer-abonnement = Administrer abonnementet
web-billing-utilisation-ia = KI-bruk · { $percent } %
web-billing-code-cadeau-ou-promotionnel = Gave- eller kampanjekode
web-billing-utiliser = Løs inn
web-billing-actualiser = Oppdater

# web : calendar
web-calendar-calendrier-synchronise = Kalenderen er synkronisert.
web-calendar-synchronisation-calendrier-impossible = Synkroniseringen av kalenderen mislyktes.
web-calendar-deconnexion-impossible-reessayez = Frakoblingen mislyktes: prøv igjen.
web-calendar-lien-calendrier-refuse = Kalenderlenken ble avvist ({ $v0 }).
web-calendar-calendrier-ajoute = Kalenderen { $v0 } er lagt til.
web-calendar-connexion-calendrier-impossible = Tilkoblingen av kalenderen mislyktes.
web-calendar-pensez-aussi-retirer-acces = Husk også å fjerne tilgangen til Dowze Note i Microsoft-kontoen din.
web-calendar-min-ouvrez-encre-prendre = Om { $minutes_until_start } min · åpne Dowze Note for å ta notater
web-calendar-maintenant-ouvrez-encre-prendre = Nå · åpne Dowze Note for å ta notater
web-calendar-commande-illisible = uleselig kommando: { $e }
web-calendar-toute-journee = Hele dagen
web-calendar-cours = Pågår
web-calendar-bientot = Snart
web-calendar-termine = Avsluttet
web-calendar-ouvrir-note = Åpne notatet
web-calendar-enregistrer = Ta opp
web-calendar-prendre-notes = Ta notater
web-calendar-rejoindre = Bli med
web-calendar-rappel-active = Påminnelse på
web-calendar-rappel-desactive = Påminnelse av
web-calendar-rappel-avant-evenement = Påminnelse før hendelsen
web-calendar-venir = Kommende
web-calendar-calendrier = Kalender
web-calendar-connectez-calendrier-retrouver-cours = Koble til kalenderen din for å se forelesninger og møter her, med et notat klart for hver av dem.
web-calendar-connecter-calendrier = Koble til en kalender
web-calendar-je-ai-calendrier = Jeg har ingen kalender
web-calendar-ajoutez-cours-main-ou = Legg til forelesningene manuelt, eller importer en emneplan fra kalenderen.
web-calendar-chargement-evenements = Laster inn hendelser …
web-calendar-encre-acces-agenda-reconnectez = Dowze Note har ikke tilgang til kalenderen din: koble den til på nytt og tillat lesing.
web-calendar-connexion-calendrier-expire = Kalendertilkoblingen din er utløpt.
web-calendar-reconnecter = Koble til på nytt
web-calendar-evenements-indisponibles = Hendelsene er ikke tilgjengelige.
web-calendar-reessayer = Prøv igjen
web-calendar-rien-prevu-prochains-jours = Ingenting planlagt de nærmeste dagene.
web-calendar-min = Om { $minutes_until_start } min
web-calendar-maintenant = Nå
web-calendar-rappel = Påminnelse
web-calendar-ignorer-rappel = Avvis påminnelsen
web-calendar-demandez-accord-participants-avant = Be deltakerne om samtykke før du tar opp.
web-calendar-ne-plus-prevenir = Ikke minn meg på igjen
web-calendar-recevoir-aussi-notification-systeme = Få også et systemvarsel
web-calendar-synchronisation = Synkroniserer …
web-calendar-synchroniser = Synkroniser
web-calendar-journee = Dag
web-calendar-jour-precedent = Forrige dag
web-calendar-jour-suivant = Neste dag
web-calendar-plus-evenements-aujourd-hui = Ingen flere hendelser i dag.
web-calendar-aucun-evenement-jour = Ingen hendelser denne dagen.
web-calendar-sources-evenements = Kilder og hendelser
web-calendar-sources = Kilder
web-calendar-connectez-vous-compte-encre = Logg på en Dowze Note-konto (Innstillinger → Konto) for å koble til Google Kalender eller Outlook.
web-calendar-deconnecter = Koble fra
web-calendar-connexion = Kobler til …
web-calendar-acces-agenda-refuse = Tilgang til kalenderen ble avslått.
web-calendar-connexion-impossible = Tilkoblingen mislyktes.
web-calendar-google-agenda = Google Kalender
web-calendar-outlook = Outlook
web-calendar-retirer = Fjern
web-calendar-lien-calendrier-ics = ICS-kalenderlenke
web-calendar-ajouter = Legg til
web-calendar-ajouter-evenement = Legg til en hendelse
web-calendar-nom-cours-reunion = Navn (forelesning, møte …)
web-calendar-nom-evenement = Navn på hendelsen
web-calendar-date = Dato
web-calendar-heure = Klokkeslett
web-calendar-chaque-semaine = {" "}Hver uke
web-calendar-syllabus = Emneplan
web-calendar-analyse-syllabus = Analyserer emneplanen din …
web-calendar-ajout-cours = Legger til emnet …
web-calendar-echec-analyse-syllabus = Analysen av emneplanen mislyktes
web-calendar-importez-syllabus-cours-pdf = Importer en emneplan (PDF): Dowze Note foreslår forelesningene og eksamenene som skal legges til.
web-calendar-importer-syllabus = Importer en emneplan …
web-calendar-cours-2 = Emner
web-calendar-exporter-seances-ics = Eksporter forelesninger (ICS)
web-calendar-nom-cours = Navn på emnet
web-calendar-ajouter-cours = Legg til emnet
web-calendar-annuler = Avbryt

# web : canvas
web-canvas-surface-non-configurable = overflaten kan ikke konfigureres

# web : capture
web-capture-webaudio-indisponible = WebAudio er ikke tilgjengelig

# web : core
web-core-identifiant-invalide = ugyldig identifikator
web-core-ouverture-impossible = Kan ikke åpne
web-core-encre-ouverte-ecriture-autre = Dowze Note er åpen for redigering i en annen fane.
web-core-creation-impossible = Kan ikke opprette
web-core-note-placee-supprimees-recemment = Notatet ble flyttet til Nylig slettet.
web-core-notes-placees-supprimees-recemment =
    { $n ->
        [one] { $n } notat ble flyttet
       *[other] { $n } notater ble flyttet
    } til Nylig slettet.
web-core-suppression-impossible = Kan ikke slette

# web : io
web-io-import = Importerer «{ $name }» ({ $v1 }/{ $n }) …
web-io-import-2 = Importerer «{ $name }» …
web-io-import-incomplet = Importen er ufullstendig
web-io-importe = Importert: { $v0 }
web-io-fichiers-importes =
    { $len ->
        [one] { $len } fil importert
       *[other] { $len } filer importert
    }.
web-io-documents-ne-peuvent-encore = dokumenter kan ikke legges på en tavle ennå; importer det i et nytt notat
web-io-pages-ajoutees =
    { $name } ({ $n ->
        [one] { $n } side lagt til
       *[other] { $n } sider lagt til
    })
web-io-note-ios-illisible = Uleselig iOS-notat: { $e }
web-io-image-illisible-png-jpeg = uleselig bilde (PNG, JPEG, GIF eller WebP)
web-io-aucune-note-ouverte = ingen åpne notater
web-io-format-non-pris-charge = formatet støttes ikke (PDF, bilder, .ntb, .note)
web-io-files = Filer
web-io-note = Notat
web-io-format-non-pris-charge-2 = formatet støttes ikke
web-io-export = Eksporterer …
web-io-exporte = Eksportert: { $v0 }
web-io-fichiers-exportes =
    { $n ->
        [one] { $n } fil eksportert
       *[other] { $n } filer eksportert
    }
web-io-export-impossible = Eksporten mislyktes
web-io-note-exportee = Notatet er eksportert.
web-io-notes-exportees =
    { $len ->
        [one] { $len } notat eksportert
       *[other] { $len } notater eksportert
    }.
web-io-export-incomplet = Eksporten er ufullstendig
web-io-impression-impossible = Kan ikke skrive ut
web-io-archive-bibliotheque = Bibliotekarkiv …
web-io-archive-exportee-ko = Arkivet er eksportert ({ $v0 } kB)
web-io-archive-impossible = Arkiveringen mislyktes
web-io-restauration = Gjenoppretter …
web-io-bibliotheque-restauree-note-deja =
    Biblioteket er gjenopprettet: { $restored ->
        [one] { $restored } notat
       *[other] { $restored } notater
    }, { $skipped } fantes allerede

# web : learn
web-learn-note-ouverte = Notatet er åpnet
web-learn-note-inconnue = Ukjent notat
web-learn-enregistrement-demarre = Opptaket er startet
web-learn-learn-ouvert = Learn er åpnet
web-learn-outil-indisponible-web = Verktøyet { $other } er ikke tilgjengelig på nettet
web-learn-note-creee-elle-arrive = Notatet «{ $title }» er opprettet: det kommer med synkroniseringen.
web-learn-aucun-resultat-inserer = Ingen resultater å sette inn.
web-learn-note-change-depuis-demande = Notatet er endret siden forespørselen: kjør «Fullfør notatene mine» på nytt.
web-learn-regenerer = Generer på nytt
web-learn-generer = Generer
web-learn-ajoute-note = Lagt til i notatet.
web-learn-inserer-note = Sett inn i notatet
web-learn-bonnes-reponses-erreurs-passees =
    { $correct ->
        [one] { $correct } riktig
       *[other] { $correct } riktige
    }, { $incorrect } feil, { $skipped } hoppet over.
web-learn-recommencer = Begynn på nytt
web-learn-question = Spørsmål { $v0 } av { $total }
web-learn-precedente = Forrige
web-learn-passer = Hopp over
web-learn-explication = Forklarer …
web-learn-terminer = Fullfør
web-learn-suivante = Neste
web-learn-quiz-choix-multiples-contenu = En flervalgsquiz om innholdet i notatet.
web-learn-nouveau-quiz = Ny quiz
web-learn-creer-quiz = Lag en quiz
web-learn-commencer-questions =
    Start ({ $n ->
        [one] { $n } spørsmål
       *[other] { $n } spørsmål
    })
web-learn-portee-discussion = Omfang for samtalen
web-learn-note = Dette notatet
web-learn-toutes-notes = Alle notater
web-learn-discussions-precedentes = Tidligere samtaler
web-learn-discussions = Samtaler …
web-learn-historique = Historikk
web-learn-posez-question-notes-assistant = Still et spørsmål om notatene dine: assistenten viser hvilke notater den bruker, og ber om godkjenning før den handler.
web-learn-recherche-notes = Søker i notatene dine
web-learn-autoriser = Tillat
web-learn-refuser = Avslå
web-learn-note-citee = Sitert notat
web-learn-quota-messages-atteint = Meldingskvoten er nådd
web-learn-question-2 = Spørsmålet ditt …
web-learn-message = Melding
web-learn-envoyer = Send
web-learn-learn = Learn
web-learn-utilisation-ia = KI-bruk
web-learn-fermer-learn = Lukk Learn
web-learn-chargement-learn = Laster inn Learn …
web-learn-learn-chat-passent-serveur = Learn og chat går via Dowze Note-serveren: logg på (Innstillinger → Konto).
web-learn-se-connecter = Logg på
web-learn-synthese = Sammendrag
web-learn-quiz = Quiz
web-learn-fiches = Studiekort
web-learn-chat = Chat
web-learn-points-cles = Hovedpunkter
web-learn-actions = Oppgaver
web-learn-completer-mes-notes = Fullfør notatene mine
web-learn-fiches-question-reponse-tirees = Studiekort med spørsmål og svar hentet fra notatet, lagt til i kortene for notatet.
web-learn-fiches-2 =
    { $card_count ->
        [one] { $card_count } studiekort
       *[other] { $card_count } studiekort
    } i «{ $deck_name }»
web-learn-cours-synchronisation = {" "}(synkroniserer)
web-learn-reviser = Repeter
web-learn-creer-fiches = Lag studiekort

# web : pdfimport
web-pdfimport-pdf-illisible = Uleselig PDF: { $e }
web-pdfimport-pdf-illisible-aucune-page = Uleselig PDF: ingen sider
web-pdfimport-modele-inconnu = ukjent mal
web-pdfimport-modele-vide = tom mal
web-pdfimport-page-inconnue = ukjent side
web-pdfimport-pages-ajoutees =
    { $n ->
        [one] { $n } side lagt til
       *[other] { $n } sider lagt til
    } ({ $file_name }).
web-pdfimport-insertion-impossible = Innsettingen mislyktes: { $e }

# web : pdfworker
web-pdfworker-worker-pdf-indisponible = PDF-workeren er ikke tilgjengelig
web-pdfworker-worker-pdf-interrompu = PDF-workeren ble avbrutt
web-pdfworker-apercu-vide = tom forhåndsvisning
web-pdfworker-stockage-indisponible = lagringen er ikke tilgjengelig
web-pdfworker-document-pdf-absent = PDF-dokumentet mangler
web-pdfworker-page-vide = tom side

# web : persist
web-persist-echec-requete-indexeddb = IndexedDB-forespørselen mislyktes
web-persist-transaction-indexeddb-echec = IndexedDB-transaksjonen mislyktes
web-persist-transaction-indexeddb-annulee-quota = IndexedDB-transaksjonen ble avbrutt (kvote?)
web-persist-indexeddb-indisponible = IndexedDB er ikke tilgjengelig

# web : present
web-present-presentation-impossible = Kan ikke presentere
web-present-navigateur-bloque-fenetre-presentation = Nettleseren blokkerte presentasjonsvinduet (popup-vinduer).
web-present-presentation-deplacez-fenetre-autre = Presentasjon: flytt vinduet til den andre skjermen (Esc for å stoppe).
web-present-presentation-autre-ecran-echap = Presenterer på den andre skjermen (Esc for å stoppe).
web-present-presentation-seul-ecran-detecte = Presentasjon: bare én skjerm oppdaget; vinduet blir her.
web-present-document = ingen dokument
web-present-encre-presentation = Dowze Note — presentasjon
web-present-body = ingen body

# web : recognize
web-recognize-worker-reconnaissance-indisponible = gjenkjenningsworkeren er ikke tilgjengelig
web-recognize-worker-interrompu = workeren ble avbrutt
web-recognize-formule-non-lue = formelen ble ikke lest
web-recognize-selection-ne-contient-ecriture = Utvalget inneholder ingen håndskrift
web-recognize-conversion-maths-serveur-connectez = Matematikkonvertering på serveren: logg på (Innstillinger → Konto), eller slå på den lokale modellen (Innstillinger → Håndskrift og tegning).
web-recognize-conversion-impossible = konverteringen mislyktes
web-recognize-rien-ete-reconnu = Ingenting ble gjenkjent
web-recognize-ecriture-convertie-texte = Håndskriften er konvertert til tekst.
web-recognize-formule-convertie-latex-modifiable = Formelen er konvertert (redigerbar LaTeX).
web-recognize-graphique-cree = Grafen er opprettet.
web-recognize-texte-reconnu-page-il =
    Tekst gjenkjent på { $n ->
        [one] { $n } side
       *[other] { $n } sider
    }: den er nå søkbar.
web-recognize-image-absente = bildet mangler
web-recognize-reconnaissance-ecriture = Håndskriftgjenkjenning
web-recognize-convertir-ecriture-texte-chercher = Konverter håndskrift til tekst, søk i håndskrift og skannede PDF-er. Åpne PP-OCRv5-modeller kjøres i nettleseren (≈ 21 MB, lastes ned én gang).
web-recognize-langue-ecriture = Språk for håndskrift
web-recognize-recherche-ecriture = Søk i håndskrift
web-recognize-pages-reconnues-repos-fois = Sidene gjenkjennes når enheten er inaktiv, én om gangen.
web-recognize-modeles-presents-cet-appareil = Modellene finnes på denne enheten.
web-recognize-modele-ecriture-present-detecteur = Håndskriftmodellen finnes; detektoren (OCR) må fortsatt lastes ned.
web-recognize-modeles-non-telecharges = Modellene er ikke lastet ned.
web-recognize-telechargement-mo-fichiers =
    Laster ned … { $v0 } MB ({ $files ->
        [one] { $files } fil
       *[other] { $files } filer
    })
web-recognize-telechargement-impossible = Nedlastingen mislyktes: { $e }
web-recognize-telecharger-21-mo = Last ned (≈ 21 MB)
web-recognize-conversion-maths-appareil = Matematikkonvertering på enheten
web-recognize-modele-pix2text-120-mo = Pix2Text-modell (≈ 120 MB). Ellers leses formelen av Dowze Note-serveren (krever konto).
web-recognize-modele-maths-indisponible = Matematikkmodellen er ikke tilgjengelig: { $e }
web-recognize-telechargement-modele-reconnaissance-mo = Laster ned gjenkjenningsmodellen … { $v0 } MB
web-recognize-reconnaissance = Gjenkjenner …
web-recognize-bornes-ecrivez-min-max = Grenser «{ $s }»: skriv «min ; max»
web-recognize-ecrivez-moins-fonction-exemple = Skriv minst én funksjon (for eksempel «x^2» eller «y = sin x»).
web-recognize-deux-fonctions-plus = Høyst to funksjoner.
web-recognize-modifier-graphique = Rediger grafen
web-recognize-graphique = Graf
web-recognize-fonction = Funksjon
web-recognize-seconde-fonction-facultative = Andre funksjon (valgfritt)
web-recognize-g-x-sin-x = g(x) = sin x
web-recognize-quadrillage = {" "}Rutenett
web-recognize-points-remarquables = {" "}Viktige punkter
web-recognize-graduations = {" "}π-merker
web-recognize-placer = Plasser

# web : services
web-services-services-indisponibles-module-non = Tjenestene er ikke tilgjengelige (modulen er ikke lastet inn).
web-services-module-services-non-charge = tjenestemodulen er ikke lastet inn

# web : text
web-text-occupe = opptatt
web-text-lien-non-pris-charge = Lenken støttes ikke.

# web : transcribe
web-transcribe-aucune-parole-detectee = Ingen tale oppdaget
web-transcribe-audio-illisible-serveur = Serveren kan ikke lese lyden
web-transcribe-quota-transcription-epuise = Transkripsjonskvoten er brukt opp
web-transcribe-serveur-pu-transcrire-cet = Serveren kunne ikke transkribere dette opptaket
web-transcribe-serveur-occupe-reessayez-plus = Serveren er opptatt: prøv igjen senere
web-transcribe-echec-transcription = Transkripsjonen mislyktes
web-transcribe-echec-transcription-2 = Transkripsjonen mislyktes ({ $c })
web-transcribe-serveur-injoignable = Får ikke kontakt med serveren
web-transcribe-note-absente-serveur-attendez = Notatet er ikke på serveren ennå: vent til synkroniseringen er ferdig
web-transcribe-erreur-serveur = Serverfeil ({ $status })
web-transcribe-connectez-vous-compte-encre = Logg på en Dowze Note-konto (Innstillinger → Konto) for å transkribere med serveren.
web-transcribe-audio-enregistrement-introuvable-cet = Fant ikke lyden i opptaket på denne enheten.
web-transcribe-compte-deconnecte = Kontoen er logget av
web-transcribe-reponse-serveur-illisible = Uleselig svar fra serveren
web-transcribe-delai-depasse = Tidsavbrudd
web-transcribe-transcription-terminee-aucune-parole = Transkripsjonen er ferdig: ingen tale oppdaget.
web-transcribe-transcription-terminee-segments =
    Transkripsjonen er ferdig ({ $n ->
        [one] { $n } segment
       *[other] { $n } segmenter
    }).
web-transcribe-transcription-copiee = Transkripsjonen er kopiert.
web-transcribe-transcriptions = Transkripsjoner
web-transcribe-transcription = Transkripsjon
web-transcribe-langue-transcription = Transkripsjonsspråk
web-transcribe-copier-toute-transcription = Kopier hele transkripsjonen
web-transcribe-rechercher-transcription = Søk i transkripsjonen
web-transcribe-resultats = Resultater
web-transcribe-aucun-passage-trouve = Fant ingen avsnitt
web-transcribe-file-serveur = I kø på serveren …
web-transcribe-transcription-cours = Transkriberer …
web-transcribe-lire-partir = Spill av fra { $time_label }

# web : dialogs
web-dialogs-supprimer-definitivement-note = Vil du slette dette notatet permanent?
web-dialogs-supprimer-definitivement-notes =
    Vil du slette { $len ->
        [one] { $len } notat
       *[other] { $len } notater
    } permanent?
web-dialogs-action-definitive-note-fichiers = Dette kan ikke angres: notatet og filene i det slettes fra denne enheten.
web-dialogs-supprimer-definitivement = Slett permanent
web-dialogs-supprimee-definitivement = Slettet permanent.
web-dialogs-supprimer = Vil du slette «{ $title }»?
web-dialogs-sous-dossiers-sont-supprimes =
    Undermappene slettes, og { $n ->
        [one] { $n } notat flyttes
       *[other] { $n } notater flyttes
    } til Nylig slettet (30 dager).
web-dialogs-dossier-sous-dossiers-sont = Mappen og undermappene slettes.
web-dialogs-supprimer-2 = Slett
web-dialogs-vider-supprimees-recemment = Vil du tømme Nylig slettet?
web-dialogs-toutes-notes-corbeille-seront = Alle notatene i papirkurven slettes permanent fra denne enheten.
web-dialogs-vider = Tøm
web-dialogs-corbeille-videe = Papirkurven er tømt.
web-dialogs-passer-disposition-paginee = Vil du bytte til oppsett med sider?
web-dialogs-contenu-suit-marges-limites = Innholdet følger sidemargene og -kantene. Alt utenfor skjules, men ingenting går tapt.
web-dialogs-continuer-paginee = Fortsett med sider
web-dialogs-disposition-paginee-appliquee = Oppsett med sider er brukt.
web-dialogs-passer-disposition-sans-pages = Vil du bytte til oppsett uten sider?
web-dialogs-plus-limites-page-contenu = Ingen sidekanter lenger: innholdet kan bli litt omorganisert, uten at noe går tapt.
web-dialogs-continuer-sans-pages = Fortsett uten sider
web-dialogs-disposition-sans-pages-appliquee = Oppsett uten sider er brukt.
web-dialogs-renommer-note = Gi notatet nytt navn
web-dialogs-titre = Tittel
web-dialogs-renommer = Gi nytt navn
web-dialogs-modifier-dossier = Rediger mappen
web-dialogs-nom = Navn
web-dialogs-couleur = Farge
web-dialogs-aucune-couleur = Ingen farge
web-dialogs-emoji-facultatif = Emoji (valgfritt)
web-dialogs-modification-impossible = Endringen mislyktes
web-dialogs-deplacer-note = Flytt notatet
web-dialogs-deplacer-notes =
    Flytt { $n ->
        [one] { $n } notat
       *[other] { $n } notater
    }
web-dialogs-destination = Mål
web-dialogs-deplacee-non-classees = Flyttet til Ikke sortert.
web-dialogs-non-classees = Ikke sortert
web-dialogs-deplacee = Flyttet til «{ $t }».
web-dialogs-ouvrez-note-personnaliser-boite = Åpne et notat for å tilpasse verktøykassen.
web-dialogs-personnaliser-boite-outils = Tilpass verktøykassen
web-dialogs-position = Plassering
web-dialogs-position-boite-outils = Plassering av verktøykassen
web-dialogs-haut = Øverst
web-dialogs-bas = Nederst
web-dialogs-outils-affiches = Viste verktøy
web-dialogs-monter = Flytt { $label } opp
web-dialogs-descendre = Flytt { $label } ned
web-dialogs-dupliquer = Dupliser { $label }
web-dialogs-masquer = Skjul { $label }
web-dialogs-outils-masques = Skjulte verktøy
web-dialogs-afficher = Vis { $label }

# web : editor
web-editor-sans-titre = Uten tittel
web-editor-element-deverrouille =
    { $value ->
        [one] { $value } element låst opp
       *[other] { $value } elementer låst opp
    }
web-editor-canevas-ecriture = lerret for håndskrift
web-editor-pages-note-ecrivez-stylet = Notatsider. Skriv med pekepenn, mus eller finger; rullehjulet for å rulle, ⌘ + hjul for å zoome.
web-editor-saisie-texte-zone-selectionnee = Tekstinndata for den valgte boksen
web-editor-notes-ouvertes = Åpne notater
web-editor-fermer-onglet = Lukk fanen { $title }
web-editor-ouvrir-note-k = Åpne et notat (⌘K)
web-editor-ouvrir-note = Åpne et notat
web-editor-panneau-droite-actif = Høyre rute er aktiv
web-editor-panneau-gauche-actif = Venstre rute er aktiv
web-editor-echanger-panneaux = Bytt om rutene
web-editor-echanger-deux-notes-vue = Bytt om de to notatene i delt visning
web-editor-echanger = Bytt om
web-editor-fermer-vue-partagee = Lukk delt visning
web-editor-vue-simple = Enkel visning
web-editor-barre-note = Notatlinje
web-editor-bibliotheque = Bibliotek
web-editor-retour-bibliotheque = Tilbake til biblioteket
web-editor-masquer-bibliotheque = Skjul biblioteket
web-editor-afficher-bibliotheque = Vis biblioteket
web-editor-titre-note = Notattittel
web-editor-lecture-seule = Skrivebeskyttet
web-editor-paginee = Med sider
web-editor-sans-pages = Uten sider
web-editor-tableau-blanc = Tavle
web-editor-pages-p = Sider (⌥⌘P)
web-editor-gestionnaire-pages = Sidebehandling
web-editor-inserer = Sett inn
web-editor-learn-chat = Learn og chat
web-editor-rechercher-note-f = Søk i notatet (⌘F)
web-editor-rechercher-note = Søk i notatet
web-editor-vue-partagee-ouvrir-autre = Delt visning: åpne et annet notat til høyre
web-editor-vue-partagee = Delt visning
web-editor-mode-concentration = Fokusmodus
web-editor-arreter-presentation = Stopp presentasjonen
web-editor-presenter-autre-ecran = Presenter på en annen skjerm
web-editor-presentation = Presentasjon
web-editor-options-note = Notatvalg
web-editor-plus-options = Flere valg
web-editor-affichage = Visning
web-editor-disposition = Oppsett
web-editor-tableau-blanc-infini = Uendelig tavle
web-editor-niveaux-zoom = Zoomnivåer
web-editor-reinitialiser-zoom = Tilbakestill zoom
web-editor-exporter-pdf = Eksporter som PDF
web-editor-exporter-ntb = Eksporter som .ntb
web-editor-exporter-texte-markdown = Eksporter tekst (Markdown)
web-editor-exporter-texte-rtf = Eksporter tekst (RTF)
web-editor-exporter-texte-txt = Eksporter tekst (TXT)
web-editor-exporter-pages-png = Eksporter sider som PNG
web-editor-exporter-pages-jpeg = Eksporter sider som JPEG
web-editor-impression-impossible-tableau-blanc = En tavle kan ikke skrives ut: eksporter som PDF.
web-editor-imprimer = Skriv ut
web-editor-papier-page = Sidepapir …
web-editor-inserer-page-modele = Sett inn en malside …
web-editor-cartes-etude = Studiekort
web-editor-personnaliser-boite-outils = Tilpass verktøykassen …
web-editor-copie-ouverte = Kopien er åpnet.
web-editor-dupliquer = Dupliser
web-editor-reglages-encre = Innstillinger for Dowze Note
web-editor-canevas-ne-peut-afficher = Lerretet kan ikke vises
web-editor-navigateur-ni-webgpu-ni = Denne nettleseren har verken brukbar WebGPU eller WebGL 2 (er maskinvareakselerasjon slått av?).
web-editor-recharger-note = Last inn notatet på nytt
web-editor-quitter-mode-concentration-echap = Avslutt fokusmodus (Esc)
web-editor-quitter-concentration = Avslutt fokus
web-editor-telechargement-cours = { $label }: lastes ned
web-editor-passer-sans-pages = Bytt til uten sider
web-editor-navigation-pages = Sidenavigering
web-editor-page-courante = Gjeldende side, av { $pages }
web-editor-zoom = Zoom
web-editor-zoom-arriere = Zoom ut
web-editor-zoom-reinitialiser-100 = Zoom { $zoom } %: tilbakestill til 100 %
web-editor-zoom-avant = Zoom inn
web-editor-selection-objets =
    Utvalg: { $count ->
        [one] { $count } objekt
       *[other] { $count } objekter
    }
web-editor-couper = Klipp ut
web-editor-copier = Kopier
web-editor-copie = Kopiert.
web-editor-coller = Lim inn
web-editor-grouper = Grupper
web-editor-degrouper = Del opp gruppe
web-editor-premier-plan = Flytt helt fram
web-editor-avancer = Flytt fram
web-editor-avancer-plan = Flytt ett lag fram
web-editor-reculer = Flytt bakover
web-editor-reculer-plan = Flytt ett lag bakover
web-editor-arriere-plan = Flytt helt bak
web-editor-verrouiller = Lås
web-editor-verrouiller-clic-droit-page = Lås (høyreklikk på siden for å låse opp)
web-editor-verrouille-clic-droit-page = Låst – høyreklikk på siden for å låse opp.
web-editor-epaisseur-pt = Tykkelse { $w } pt
web-editor-rogner = Beskjær
web-editor-rogner-image = Beskjær bildet
web-editor-pivoter = Roter
web-editor-pivoter-quart-tour = Roter en kvart omdreining
web-editor-miroir-horizontal = Speilvend horisontalt
web-editor-miroir-vertical = Speilvend vertikalt
web-editor-convertir-encre = Konverter til blekk
web-editor-convertir-image-encre = Konverter bildet til blekk
web-editor-enregistrer-comme-autocollant = Arkiver som klistremerke
web-editor-convertir-ecriture = Konverter håndskrift
web-editor-convertir-texte = Konverter til tekst
web-editor-convertir-ecriture-texte = Konverter håndskrift til tekst
web-editor-convertir-formule-latex = Konverter til formel (LaTeX)
web-editor-convertir-ecriture-formule = Konverter håndskrift til en formel
web-editor-convertir-graphique = Konverter til graf
web-editor-convertir-fonction-ecrite-graphique = Konverter den skrevne funksjonen til en graf
web-editor-couleur-selection = Farge på utvalget
web-editor-rognage-image = Beskjæring av bilde
web-editor-tirez-poignees-rogner = Dra i håndtakene for å beskjære
web-editor-reinitialiser = Tilbakestill

# web : extras
web-extras-ouvrir-droite-vue-partagee = Åpne til høyre (delt visning)
web-extras-titre-ou-contenu = Tittel eller innhold …
web-extras-rechercher-note = Søk etter et notat
web-extras-ouvrir-ouvrir-droite-vue = ⏎ åpne · ⌥⏎ åpne til høyre (delt visning)
web-extras-notes = Notater
web-extras-ouverte = Åpent
web-extras-ouvrir-droite = Åpne til høyre
web-extras-ouvrir-droite-2 = Åpne { $title } til høyre
web-extras-modeles-page-appliquent-notes = Sidemaler gjelder for notater med sider.
web-extras-modele = Mal
web-extras-modele-applique = Malen «{ $name }» er brukt
web-extras-modele-impossible = Malen mislyktes
web-extras-nouvelle-note-partir-modele = Nytt notat fra en mal
web-extras-inserer-page-modele = Sett inn en malside
web-extras-orientation = Retning
web-extras-portrait = Stående
web-extras-paysage = Liggende
web-extras-modele-2 = Mal { $name }
web-extras-pdf-ou-image = PDF eller bilde …
web-extras-image-convertie-encre = Bilde konvertert til blekk …
web-extras-tableau-3-3 = Tabell (3 × 3)
web-extras-graphique = Graf …
web-extras-page-modele = Malside …
web-extras-autocollants = Klistremerker
web-extras-selectionnez-traits-lasso-puis = Merk strøk med lassoen, og velg så «Arkiver som klistremerke».
web-extras-inserer-autocollant = Sett inn klistremerket { $name }
web-extras-autocollant-introuvable = Fant ikke klistremerket.
web-extras-autocollant = Klistremerke { $v0 }
web-extras-enregistre-inserer-autocollants = «{ $name }» er arkivert (Sett inn ▸ Klistremerker)
web-extras-selectionnez-abord-traits-ou = Merk strøk eller figurer først.
web-extras-image-encre = Bilde til blekk
web-extras-image-illisible-ou-sans = Uleselig bilde eller ingen brukbare linjer.
web-extras-aucun-trace-trouve-image = Fant ingen linjer i bildet
web-extras-trait-cree-partir-image =
    { $n ->
        [one] { $n } strøk opprettet
       *[other] { $n } strøk opprettet
    } fra bildet
web-extras-image-absente-stockage = Bildet mangler i lagringen.

# web : find
web-find-aucun-resultat = Ingen resultater
web-find-resultat =
    { $n ->
        [one] { $n } resultat
       *[other] { $n } resultater
    }
web-find-precedent = Forrige (⇧⏎)
web-find-occurrence-precedente = Forrige treff
web-find-suivant = Neste (⏎)
web-find-occurrence-suivante = Neste treff
web-find-respecter-casse = Skill mellom store og små bokstaver
web-find-aa = Aa
web-find-mot-entier = Hele ord
web-find-mot = Ord
web-find-masquer-remplacement = Skjul erstatning
web-find-remplacer = Erstatt …
web-find-remplacer-2 = Erstatt
web-find-fermer-recherche = Lukk søket
web-find-remplacer-3 = Erstatt med
web-find-tout-remplacer = Erstatt alle
web-find-lien = Lenke
web-find-adresse = Adresse
web-find-texte = Tekst
web-find-retirer-lien = Fjern lenken
web-find-appliquer = Bruk
web-find-mise-forme-texte = Tekstformatering
web-find-gras-b = Fet (⌘B)
web-find-gras = Fet
web-find-italique-i = Kursiv (⌘I)
web-find-italique = Kursiv
web-find-souligne-u = Understreking (⌘U)
web-find-souligne = Understreking
web-find-barre = Gjennomstreking
web-find-liste-puces = Punktliste
web-find-liste-numerotee = Nummerert liste
web-find-cases-cocher = Avmerkingsbokser
web-find-taille-pt = Størrelse { $s } pt
web-find-couleur-texte = Tekstfarge
web-find-lien-k = Lenke (⌘K)
web-find-rechercher-f = Søk (⌘F)
web-find-ligne-dessous = Rad under
web-find-colonne-droite = Kolonne til høyre
web-find-supprimer-ligne = Slett raden
web-find-supprimer-colonne = Slett kolonnen
web-find-tete = Overskrift
web-find-commandes = Kommandoer
web-find-emojis = Emoji

# web : library
web-library-encre = Dowze Note
web-library-theme-clair = Lyst tema
web-library-theme-sombre = Mørkt tema
web-library-passer-theme-clair = Bytt til lyst tema
web-library-passer-theme-sombre = Bytt til mørkt tema
web-library-reglages = Innstillinger (⌘,)
web-library-reglages-2 = Innstillinger
web-library-collections = Samlinger
web-library-dossiers = Mapper
web-library-nouveau-dossier = Ny mappe
web-library-rangez-notes-dossiers = Organiser notatene dine i mapper.
web-library-enregistre-cet-appareil = Lagret på denne enheten
web-library-hors-ligne-enregistre-cet = Frakoblet – lagret på denne enheten
web-library-stockage-persistant = {" "}· vedvarende lagring
web-library-rechercher-titre = Søk etter tittel
web-library-rechercher-notes-dossiers = Søk i notater og mapper
web-library-effacer-recherche = Tøm søket
web-library-recherches-recentes = Nylige søk
web-library-retirer = Fjern «{ $r }»
web-library-note-deplacee = Notatet er flyttet.
web-library-deplacement-impossible = Kan ikke flytte
web-library-separateur = Skillelinje { $title }
web-library-options-separateur = Valg for skillelinjen { $title }
web-library-deplacement-refuse-profondeur-maximale = Flyttingen ble avvist (maksimal dybde eller overordnet mappe).
web-library-replier = Skjul
web-library-deplier = Utvid
web-library-nom-dossier = Navn på mappen
web-library-options-dossier = Valg for mappen { $title }
web-library-date-creation = Opprettet
web-library-date-modification = Endret
web-library-actions-liste = Listehandlinger
web-library-trier-actuellement = Sorter (nå: { $sort_label })
web-library-afficher-liste = Vis som liste
web-library-afficher-grille = Vis som rutenett
web-library-selectionner-notes = Merk notater
web-library-importer-pdf-images-ntb = Importer (PDF, bilder, .ntb, .note)
web-library-importer-fichiers = Importer filer
web-library-nouvelle-note = Nytt notat
web-library-autres-creations = Flere valg for å opprette
web-library-dossiers-trouves = Mapper funnet
web-library-creer-note = Opprett et notat
web-library-importer-pdf = Importer en PDF
web-library-supprimee-definitivement-j = { $folder } · slettes permanent om { $d } d
web-library-trouve = Funnet i: { $source }
web-library-note-recuperee-non-classees = Notatet er gjenopprettet til Ikke sortert eller mappen sin.
web-library-recuperer = Gjenopprett
web-library-options = Valg for «{ $title }»
web-library-notes-selectionnees = Merkede notater
web-library-1-note-selectionnee = 1 notat merket
web-library-notes-selectionnees-2 =
    { $count ->
        [one] { $count } notat merket
       *[other] { $count } notater merket
    }
web-library-tout-selectionner-deselectionner = Merk alle / fjern merking
web-library-favori = Favoritt
web-library-deplacer = Flytt
web-library-exporter = Eksporter
web-library-decroissant = synkende
web-library-trier = Sorter etter
web-library-nouveau-tableau-blanc = Ny tavle
web-library-nouvelle-note-avec-papier = Nytt notat med papir …
web-library-importer = Importer …
web-library-ouvrir = Åpne
web-library-retirer-favoris = Fjern fra favoritter
web-library-ajouter-favoris = Legg til i favoritter
web-library-deplacer-2 = Flytt …
web-library-creer = Opprett
web-library-dossier = Mappe
web-library-sujet = Emne
web-library-separateur-2 = Skillelinje
web-library-profondeur-maximale-atteinte-6 = Maksimal dybde er nådd (6 nivåer).
web-library-nouveau-sous-dossier = Ny undermappe
web-library-nouvelle-note-ici = Nytt notat her
web-library-modifier-couleur-emoji = Rediger (farge, emoji) …
web-library-importer-ici = Importer hit …

# web : app
web-app-encre-ouverte-autre-onglet = Dowze Note er åpen i en annen fane: denne fanen er skrivebeskyttet.
web-app-utiliser-ici = Bruk her
web-app-enregistrement-impossible = Kan ikke lagre: { $e }
web-app-nouvelle-version-encre-prete = En ny versjon av Dowze Note er klar.
web-app-mettre-jour = Oppdater
web-app-bienvenue-encre = Velkommen til Dowze Note
web-app-prenez-notes-manuscrites-annotez = Ta håndskrevne notater, kommenter PDF-ene dine og finn alt, også frakoblet.
web-app-ecriture-fluide-stylet-souris = Flytende skriving med pekepenn, mus eller finger
web-app-import-pdf-images-notes = Importer PDF-er, bilder og .ntb- / .note-notater
web-app-notes-restent-cet-appareil = Notatene dine blir værende på denne enheten (ingen konto nødvendig)
web-app-commencer = Kom i gang
web-app-comptes-synchronisation-arriveront-avec = Logg på en Dowze Note-konto i Innstillinger for å synkronisere notatene dine.
web-app-deposez-importer-pdf-images = Slipp for å importere (PDF, bilder, .ntb, .note)

# web : pages
web-pages-vierge = Blank
web-pages-lignes = Linjert
web-pages-carreaux = Rutet
web-pages-points = Prikket
web-pages-lettre-us = US Letter
web-pages-legal-us = US Legal
web-pages-page = Side { $v0 }
web-pages-page-pdf = , PDF-side { $p }
web-pages-page-affichee = , vist side
web-pages-pages = Sider
web-pages-fermer-gestionnaire-pages = Lukk sidebehandlingen
web-pages-pages-note-alt-fleches = Notatsider (Alt + piltaster for å flytte)
web-pages-pdf-p = PDF s. { $p }
web-pages-retirer-signet-page = Fjern bokmerket fra side { $v0 }
web-pages-ajouter-signet-page = Legg til bokmerke på side { $v0 }
web-pages-faire-pivoter-page = Roter side { $v0 }
web-pages-inserer-page-apres-page = Sett inn en side etter side { $v0 }
web-pages-inserer-page-apres = Sett inn en side etter
web-pages-dupliquer-page = Dupliser side { $v0 }
web-pages-supprimer-page = Slett side { $v0 }
web-pages-page-supprimee-z-annuler = Siden er slettet (⌘Z for å angre).
web-pages-ajouter-page = Legg til en side
web-pages-modele = Mal …
web-pages-papier = Papir …
web-pages-papier-page = Sidepapir
web-pages-papier-2 = Papir
web-pages-format = Størrelse
web-pages-appliquer-toutes-pages = Bruk på alle sider
web-pages-utiliser-nouvelles-notes = Bruk for nye notater
web-pages-creer-note = Opprett notatet

# web : settings
web-settings-cours-reunions-venir-note = Kommende forelesninger og møter, et notat klart for hver, påminnelser, import av emneplaner.
web-settings-ouvrir-calendrier = Åpne kalenderen
web-settings-archive-bibliotheque = Bibliotekarkiv
web-settings-toutes-notes-ntb-dossiers = Alle notater (.ntb), mapper og opptak i én zip-fil; gjenoppretting beholder notater som allerede finnes.
web-settings-exporter-bibliotheque = Eksporter biblioteket
web-settings-restaurer-archive = Gjenopprett et arkiv …
web-settings-theme = Tema
web-settings-clair = Lyst
web-settings-sombre = Mørkt
web-settings-systeme = System
web-settings-papier-nouvelles-notes = Papir for nye notater
web-settings-format-pages = Sidestørrelse
web-settings-titre-date = Datert tittel
web-settings-note-13-nov-2026 = «Notat fra 13. nov. 2026» i stedet for «Notat uten tittel».
web-settings-bibliotheque-cote-note = Biblioteket ved siden av notatet
web-settings-grand-ecran = På store skjermer.
web-settings-formes-parfaites = Perfekte figurer
web-settings-tracer-puis-maintenir-forme = Tegn og hold: figuren tegnes på nytt.
web-settings-lignes-droites = Rette linjer
web-settings-tracer-puis-maintenir-redresse = Tegn og hold for å rette ut strøket.
web-settings-prediction-trait = Strøkforutsigelse
web-settings-reduit-retard-percu-encre = Reduserer den opplevde forsinkelsen mellom blekket og spissen.
web-settings-ecrire-avec-souris-ou = Skriv med mus eller finger
web-settings-sinon-seul-stylet-ecrit = Ellers skriver bare pekepennen; mus og finger ruller.
web-settings-stabilisation-defaut = Standard stabilisering
web-settings-aucune = Ingen
web-settings-faible = Lav
web-settings-moyenne = Middels
web-settings-forte = Høy
web-settings-affichage-notes = Notatvisning
web-settings-grille = Rutenett
web-settings-liste = Liste
web-settings-effacer = Slett
web-settings-notes-supprimees-restent-30 = Slettede notater blir liggende i Nylig slettet i 30 dager, og slettes deretter.
web-settings-1-note-trouve-actuellement = 1 notat ligger der nå.
web-settings-notes-trouvent-actuellement =
    { $n ->
        [one] { $n } notat ligger der nå.
       *[other] { $n } notater ligger der nå.
    }
web-settings-ouvrir-supprimees-recemment = Åpne Nylig slettet
web-settings-sections-reglages = Innstillingsdeler
web-settings-fermer-reglages = Lukk innstillingene
web-settings-stockage = Lagring
web-settings-utilise-mo-go-disponibles = Brukt: { $v0 } MB av { $v1 } GB tilgjengelig.
web-settings-stockage-persistant-accorde-navigateur = Vedvarende lagring er gitt: nettleseren sletter den ikke for å frigjøre plass.
web-settings-stockage-persistant-non-accorde = Vedvarende lagring er ikke gitt: installer Dowze Note (PWA) for å be om det igjen.
web-settings-hayro-web-worker = hayro, i en Web Worker
web-settings-encre-web = Dowze Note { $v0 } (Web)
web-settings-coquille-dioxus-web-canevas = Dioxus-nettskall, nb-render-lerret (wgpu), nb-text-tekst, nb-pdf-PDF ({ $pdf }), nb-store-lagring (IndexedDB).
web-settings-mesures-session = Målinger for økten: { $lat }
web-settings-licences = Lisenser
web-settings-icones-lucide-isc-polices = Lucide-ikoner (ISC). Skriftene Inter, JetBrains Mono, Noto Sans Arabic og Hebrew (SIL OFL 1.1). Motorer: wgpu, lyon, parley, hayro, krilla (MIT / Apache-2.0).
web-settings-synchronisation-ne-tourne-que = Synkroniseringen kjører bare i fanen der Dowze Note er åpen for redigering.
web-settings-statut = Status
web-settings-op-attente-envoi =
    { $pending_ops ->
        [one] { $pending_ops } operasjon venter på å bli sendt
       *[other] { $pending_ops } operasjoner venter på å bli sendt
    }
web-settings-presents = Til stede:{" "}
web-settings-serveur = Server
web-settings-jeton-acces = Tilgangstoken
web-settings-synchronisation-desactivee = Synkronisering av
web-settings-synchronisation-configuree = Synkronisering konfigurert
web-settings-desactiver = Slå av
web-settings-compte-encre = Dowze Note-konto
web-settings-compte = Konto
web-settings-apparence = Utseende
web-settings-editeur-notes = Notatredigering
web-settings-ecriture-dessin = Håndskrift og tegning
web-settings-synchronisation = Synkronisering
web-settings-supprimees-recemment = Nylig slettet
web-settings-propos = Om
web-settings-serveur-notes-compte-apparaissent = Server { $srv } · kontonotater vises i biblioteket og synkroniseres når de åpnes.
web-settings-mode-local = Lokal modus
web-settings-encre-fonctionne-sans-compte = Dowze Note fungerer uten konto: notatene dine lagres i denne nettleseren (IndexedDB) og er tilgjengelige frakoblet.
web-settings-lien-connexion-envoye-adresse = En påloggingslenke sendes til adressen din; åpne den i denne nettleseren. Synkroniseringen slås da på av seg selv.
web-settings-envoi-lien-impossible = Kan ikke sende lenken

# web : study
web-study-cartes-importees = Kort importert
web-study-revision = Repetisjon
web-study-revision-2 = Repetisjon · { $deck_name }
web-study-terminer-seance = Avslutt økten
web-study-revisee-restante = { $done } repetert · { $remaining } igjen
web-study-seance-terminee-bravo = Økten er ferdig. Bra jobbet!
web-study-afficher-reponse-espace = Vis svaret (mellomrom)
web-study-difficulte = Vanskelighetsgrad
web-study-revoir = Igjen
web-study-difficile = Vanskelig
web-study-correct = Bra
web-study-facile = Lett
web-study-fermer-cartes-etude = Lukk studiekortene
web-study-cartes-nouvelles-cours-revoir =
    { $cards ->
        [one] { $cards } kort
       *[other] { $cards } kort
    } · { $new ->
        [one] { $new } ny
       *[other] { $new } nye
    } · { $learning } under læring · { $review } til repetisjon
web-study-aucun-paquet-note = Ingen kortstokk i dette notatet.
web-study-nouveau-paquet = Ny kortstokk
web-study-nom-nouveau-paquet = Navn på den nye kortstokken
web-study-retour-paquets = Tilbake til kortstokkene
web-study-reactiver = Aktiver igjen
web-study-suspendre = Sett på vent
web-study-reactiver-carte = Aktiver kortet igjen
web-study-suspendre-carte = Sett kortet på vent
web-study-supprimer-carte = Slett kortet
web-study-recto = Forside
web-study-recto-nouvelle-carte = Forsiden av det nye kortet
web-study-verso = Bakside
web-study-verso-nouvelle-carte = Baksiden av det nye kortet
web-study-ajouter-carte = Legg til kort
web-study-exporter-csv = Eksporter som CSV
web-study-supprimer-paquet = Slett kortstokken

# web : toolbox
web-toolbox-boite-outils = Verktøykasse
web-toolbox-annuler-z = Angre (⌘Z)
web-toolbox-retablir-z = Gjør om (⇧⌘Z)
web-toolbox-retablir = Gjør om
web-toolbox-couleur-prise = Farge hentet: { $to_hex }
web-toolbox-pipette-touchez-couleur-page = Pipette: trykk på en farge på siden.
web-toolbox-touchez-page-creer-zone = Trykk på siden for å lage en tekstboks. Trykk på en eksisterende boks for å redigere den.
web-toolbox-reglages = Innstillinger: { $label }
web-toolbox-couleurs = Farger
web-toolbox-couleurs-recentes = Nylige farger
web-toolbox-palette-compacte = Kompakt palett
web-toolbox-plus-couleurs = Flere farger
web-toolbox-palette-etendue = Utvidet palett
web-toolbox-palette = Palett
web-toolbox-hex = Hex
web-toolbox-code-hexadecimal-invalide-6 = Ugyldig hex-kode (6 tegn).
web-toolbox-pipette = Pipette
web-toolbox-pipette-prendre-couleur = Pipette: hent en farge
web-toolbox-epaisseur = Tykkelse
web-toolbox-cran = Trinn { $step_label }
web-toolbox-style = Stil
web-toolbox-style-trait = Strøkstil
web-toolbox-pression = Trykk
web-toolbox-fixe = Fast
web-toolbox-tirets = Stiplet
web-toolbox-stabilisation = Stabilisering
web-toolbox-plateau-styles = Stilbrett
web-toolbox-plateau = Brett
web-toolbox-style-deja-present-ou = Stilen finnes allerede, eller brettet er fullt (8).
web-toolbox-retirer-style = Fjern stil { $v0 }
web-toolbox-type-gomme = Viskelærtype
web-toolbox-trait-entier = Hele strøket
web-toolbox-partielle = Delvis
web-toolbox-taille = Størrelse
web-toolbox-cran-12 = Trinn { $v0 } av 12
web-toolbox-mode-selection = Merkemodus
web-toolbox-main-levee = Frihånd
web-toolbox-rectangle = Rektangel
web-toolbox-entourez-objets-puis-glissez = Ring inn objekter, og dra innsiden for å flytte dem.
web-toolbox-forme = Figur
web-toolbox-remplissage = Fyll
web-toolbox-astuce-avec-stylo-tracez = Tips: med pennen tegner du en figur og holder for å gjøre den perfekt.
web-toolbox-image-ou-pdf = Bilde eller PDF …
web-settings-langue = Språk
web-settings-langue-navigateur = Nettleserens språk

# web : live
web-live-transcription-direct = Direktetranskripsjon
web-live-en-direct = Direkte
web-live-connexion = Kobler til direktetranskripsjon …
web-live-interrompue = Direktetranskripsjonen ble avbrutt ({ $reason })
web-live-enregistree =
    Direktetranskripsjonen er lagret ({ $n ->
        [one] { $n } segment
       *[other] { $n } segmenter
    }).

## Desktop shell (apps/dowze-note-desktop), keys `desktop-<module>-…`; subscription (screen 43).
desktop-billing-per-month = / måned
desktop-billing-per-year = / år
desktop-billing-price-at-checkout = Prisen vises ved betaling
desktop-billing-link-unknown = Ukjent betalingslenke.
desktop-billing-browser-opened = Betalingen er åpnet i nettleseren din.
desktop-billing-error-other = Kjøpet mislyktes ({ $code }).
desktop-billing-hidden = Denne funksjonen er slått av av organisasjonen din.
desktop-billing-quota-title = Grensen er nådd
desktop-billing-upgrade-body = Velg abonnementet som passer deg: du betaler i nettleseren, og abonnementet er aktivt så snart du kommer tilbake.
desktop-billing-free-desc = Grunnleggende funksjoner med { $limit } redigerbare notater, uten synkronisering eller automatisk sikkerhetskopi.
desktop-billing-free-desc-unlimited = Begrenset tilgang til avanserte funksjoner.
desktop-billing-opening-checkout = Åpner betalingen …
desktop-billing-verifying = Bekrefter kjøpet ditt …
desktop-billing-refreshing = Oppdaterer abonnementet ditt …
desktop-billing-bullets-notes = Ubegrenset antall notater | Synkronisering og sikkerhetskopi | Søk i håndskrift
desktop-billing-bullets-study = Alt i Notes | KI-sammendrag, quizer og kort | Transkripsjon av opptak
desktop-billing-bullets-study-max = Alt i Studie | Ingen månedlig KI-grense | Direktetranskripsjon | Chat med hele biblioteket ditt
desktop-billing-welcome-notes = Notatene dine er nå ubegrensede, synkroniserte og sikkerhetskopierte.
desktop-billing-welcome-study = Sammendrag, quizer, kort og transkripsjoner er klare: åpne et notat for å begynne.
desktop-billing-welcome-study-max = All KI i Dowze Note uten månedlig grense, inkludert direktetranskripsjon.
desktop-billing-welcome-generic = Det nye abonnementet ditt er aktivt på alle enhetene dine.
desktop-billing-cap-generic = Denne funksjonen er ikke med i ditt nåværende abonnement.
desktop-billing-cap-ai-chat = Chat med notatene dine er med i Studie-abonnementene.
desktop-billing-cap-ai-summaries = KI-sammendrag er med i Studie-abonnementene.
desktop-billing-cap-ai-study = KI-quizer og kort er med i Studie-abonnementene.
desktop-billing-cap-ai-realtime-notes = «Fullfør notatene mine» er med i Studie-abonnementene.
desktop-billing-cap-live-transcription = Direktetranskripsjon er med i Studie Max-abonnementet.
desktop-billing-cap-youtube-import = Læring fra YouTube-videoer er med i Studie-abonnementene.
desktop-billing-cap-link-sharing = Deling via lenke krever et betalt abonnement.
desktop-billing-cap-live-collaboration = Samarbeid i sanntid krever et betalt abonnement.

# web : a11y (tilgjengelighet, fase 7)
web-a11y-aller-contenu = Hopp til innholdet
web-a11y-editeur-note = Notatredigering
web-a11y-plan-note = Notatoversikt
web-a11y-texte-note = Notattekst
web-a11y-page = Side { $n }
web-a11y-page-courante = (gjeldende side)
web-a11y-page-pdf = (PDF-side)
web-a11y-page-signet = (bokmerket)
web-a11y-aller-page = Vis denne siden
web-a11y-traits =
    { $n ->
        [one] { $n } håndskrevet strøk.
       *[other] { $n } håndskrevne strøk.
    }
web-a11y-ecriture-reconnue = Gjenkjent håndskrift:
web-a11y-ecriture-non-reconnue = Håndskriften er ikke gjenkjent ennå (Innstillinger → Håndskrift og tegning → Gjenkjenning).
web-a11y-ajouter-bloc-texte = Legg til en tekstblokk
web-a11y-bloc-texte-ajoute = Tekstblokk lagt til: skriv inn teksten, Esc for å avslutte.
web-a11y-modifier = Rediger
web-a11y-modifier-bloc = Rediger – { $text }
web-a11y-objets-page = Objekter på siden
web-a11y-objet-texte = Tekstblokk: { $text }
web-a11y-objet-image = Bilde
web-a11y-objet-forme = Figur
web-a11y-objet-formule = Formel: { $latex }
web-a11y-objet-tableau = Tabell
web-a11y-objet-enregistrement = Lydopptak
web-a11y-objet-selectionne = Objekt valgt på lerretet.
web-a11y-sans-titre = Uten tittel
web-a11y-resume-note = Notatet «{ $title }», { $pages ->
        [one] { $pages } side
       *[other] { $pages } sider
    }, side { $page } vises; { $strokes ->
        [one] { $strokes } strøk
       *[other] { $strokes } strøk
    }, { $objects ->
        [one] { $objects } objekt
       *[other] { $objects } objekter
    }. Trykk Tab for å gå til notatoversikten, som leser opp teksten og viser objektene.
web-a11y-synchronisation = Synkronisering: { $status }
web-a11y-synchronisation-erreur = Synkroniseringsfeil: { $error }
web-a11y-enregistrement-demarre = Opptak startet
web-a11y-enregistrement-pause = Opptak satt på pause
web-a11y-enregistrement-arrete = Opptak stoppet
web-a11y-raccourcis-clavier = Hurtigtaster
web-a11y-raccourcis-general = Generelt
web-a11y-raccourcis-editeur = Redigering
web-a11y-raccourcis-audio = Lyd
web-a11y-raccourcis-lettres-canevas = Hurtigtaster med én bokstav (verktøy) virker bare når lerretet har fokus.
web-a11y-raccourci-nouvelle-note = Nytt notat
web-a11y-raccourci-ouvrir-note = Åpne et notat
web-a11y-raccourci-rechercher = Søk (bibliotek eller notat)
web-a11y-raccourci-reglages = Innstillinger
web-a11y-raccourci-aide = Denne listen over hurtigtaster
web-a11y-raccourci-echap = Lukk dialogen, menyen eller utvalget
web-a11y-raccourci-tab = Gå til neste eller forrige kontroll
web-a11y-raccourci-fleches-barres = Flytt deg i en verktøylinje eller meny
web-a11y-raccourci-annuler = Angre · gjør om
web-a11y-raccourci-tout-selectionner = Marker alt på siden
web-a11y-raccourci-copier = Kopier · klipp ut · lim inn
web-a11y-raccourci-dupliquer = Dupliser utvalget
web-a11y-raccourci-grouper = Grupper · opphev gruppe
web-a11y-raccourci-outil-numero = Velg et verktøy i verktøykassen etter plassering
web-a11y-raccourci-zoom = Zoom inn · ut · 100 %
web-a11y-raccourci-imprimer = Skriv ut · presenter
web-a11y-raccourci-pages = Forrige · neste side
web-a11y-raccourci-defiler = Rull i notatet (lerret)
web-a11y-raccourci-supprimer = Slett utvalget
web-a11y-raccourci-espace = Hold inne for å panorere visningen
web-a11y-raccourci-lettres = Verktøy: penn, merkepenn, viskelær, tekst …
web-a11y-raccourci-enregistrer = Start · stopp opptak
web-a11y-raccourci-lecture = Spill av · pause
web-a11y-raccourci-sauter = 10 s tilbake · fremover
web-a11y-touche-echap = Esc
web-a11y-touche-espace = Mellomrom
web-a11y-touche-suppr = Delete
web-a11y-touches-pages = Page Up · Page Down

## Coquille de bureau : reconnaissance, étude, bibliothèque, audio
desktop-recognize-langue-globale = Globalt språk
desktop-recognize-ecriture-reconnaissance = Håndskrift og gjenkjenning
desktop-recognize-reconnaissance-ecriture-n-pas-incluse = Håndskriftgjenkjenning er ikke med i denne versjonen.
desktop-recognize-aucun-moteur-ecriture-telechargez-modele = Ingen håndskriftmotor: last ned PP-OCRv5-modellen nedenfor.
desktop-recognize-langue-ecriture = HÅNDSKRIFTSPRÅK
desktop-recognize-defaut = Standard
desktop-recognize-convertir-formules-latex = Konverter formler til LaTeX
desktop-recognize-indexer-ecriture-documents = Indekser håndskrift og dokumenter
desktop-recognize-indexation-tourne-repos-rend-ecriture = Indekseringen kjører når appen er inaktiv, og gjør håndskrift, skannede PDF-er og bilder søkbare.
desktop-recognize-modeles = MODELLER
desktop-recognize-telecharges-demande-cache-encre-jamais = Lastes ned ved behov til Dowze Notes hurtigbuffer; følger aldri med appen.
desktop-recognize-installe = Installert
desktop-recognize-modele-installe = Modellen er installert.
desktop-recognize-nouveau-graphe = Ny graf
desktop-recognize-modifier-graphe = Rediger grafen
desktop-recognize-fonctions = FUNKSJONER
desktop-recognize-bornes = OMRÅDER
desktop-recognize-axe-x-automatique = Automatisk x-akse
desktop-recognize-x = x fra / til
desktop-recognize-axe-y-automatique = Automatisk y-akse
desktop-recognize-y = y fra / til
desktop-recognize-affichage = VISNING
desktop-recognize-courbes-seules-sans-axes = Bare kurver (uten akser)
desktop-recognize-axe-x = x-akse
desktop-recognize-etiquette = etikett
desktop-recognize-axe-y = y-akse
desktop-recognize-apercu = FORHÅNDSVISNING
desktop-recognize-apercu-graphe = Forhåndsvisning av grafen
desktop-recognize-points-remarquables = VIKTIGE PUNKTER
desktop-learn-passez-offre-superieure-continuer = Oppgrader abonnementet for å fortsette.
desktop-learn-fonction-non-incluse-offre = Ikke inkludert i abonnementet ditt.
desktop-learn-fermer-etude = Lukk studiet
desktop-learn-fonctions-etude-ia-passent-serveur = KI-studiefunksjoner går via Dowze Note-serveren. Angi adressen i Innstillinger › Synkronisering.
desktop-learn-ouvrir-reglages = Åpne innstillingene
desktop-learn-bonne-reponse = , riktig svar
desktop-learn-reponse-incorrecte = , feil svar
desktop-learn-explication-cours = Forklarer …
desktop-learn-explication = FORKLARING
desktop-learn-precedent = Forrige
desktop-learn-continuer = Fortsett
desktop-learn-parfait = Perfekt!
desktop-learn-bien-joue = Bra jobbet!
desktop-learn-continuez-reviser = Fortsett å studere
desktop-learn-resume-note-ses-points-cles = Et sammendrag av notatet, hovedpunktene og oppgavene.
desktop-learn-points-cles = HOVEDPUNKTER
desktop-learn-faire = Å GJØRE
desktop-learn-questions-choix-multiple-vous-tester = Flervalgsspørsmål for å teste deg selv (minst 250 ord).
desktop-learn-fiches-recto-verso-generees-depuis = Tosidige studiekort laget fra notatet og lagt til i notatets studiekort.
desktop-learn-ouvrir-cartes-etude = Åpne studiekortene
desktop-learn-reunit-notes-transcription-enregistrement-notes = Slår sammen notatene dine og transkripsjonen av opptaket til fullstendige notater; din egen tekst forblir i fet skrift.
desktop-learn-completer = Fullfør
desktop-learn-discuter-avec-notes = Chat med notatene dine
desktop-learn-posez-question-note-toute-bibliotheque = Still et spørsmål om dette notatet eller hele biblioteket ditt.
desktop-learn-cours = Pågår …
desktop-learn-renvoyer = Send på nytt
desktop-learn-discussion = Chat
desktop-learn-conversations = Samtaler
desktop-learn-fermer-discussion = Lukk chatten
desktop-learn-discussion-passe-serveur-encre-indiquez = Chatten går via Dowze Note-serveren. Angi adressen i Innstillinger › Synkronisering.
desktop-learn-aucune-conversation = Ingen samtaler.
desktop-learn-supprimer-conversation = Slett samtalen
desktop-learn-posez-question-toute-bibliotheque = Still et spørsmål om hele biblioteket ditt.
desktop-learn-posez-question-note = Still et spørsmål om dette notatet.
desktop-learn-assistant-repond-partir-notes-demande = Assistenten svarer ut fra notatene dine og ber om tillatelse før den gjør noe.
desktop-learn-limite-usage-ia-atteinte = Grensen for KI-bruk er nådd
desktop-learn-quota-discussions-epuise-periode = Du har brukt opp chatkvoten for denne perioden.
desktop-learn-envoi-cours = , lastes opp
desktop-learn-echec = , mislyktes
desktop-learn-envoi = Sender …
desktop-learn-joindre-image-4-plus = Legg ved et bilde (maks. 4)
desktop-learn-limite-usage-atteinte = Bruksgrensen er nådd
desktop-learn-demandez-notes = Spør notatene dine …
desktop-learn-arreter-reponse = Stopp svaret
desktop-library-modifier-dossier = Rediger mappen …
desktop-library-inserer-dossier = Sett inn en mappe
desktop-library-inserer-sujet = Sett inn et emne
desktop-library-barre-laterale-bibliotheque = Sidepanel for biblioteket
desktop-library-favorite = , favoritt
desktop-library-deplacer-vers = Flytt til …
desktop-library-exporter = Eksporter …
desktop-library-terminer-selection = Ferdig med å merke
desktop-library-discuter-avec-toute-bibliotheque = Chat med hele biblioteket
desktop-library-nouvelle-note-avec-enregistrement = Nytt notat med opptak
desktop-library-nouveau = Ny
desktop-library-nouvelle-note-depuis-modele = Nytt notat fra mal …
desktop-library-importer-fichier = Importer en fil
desktop-library-notes-sont-supprimees-definitivement-apres = Notatene slettes permanent etter 30 dager.
desktop-library-vider-corbeille = Tøm papirkurven
desktop-library-dossiers = MAPPER
desktop-library-aucune-note-selectionnee = Ingen notater er merket
desktop-library-tout-deselectionner = Fjern all merking
desktop-library-ordre-croissant = Stigende
desktop-library-ordre-decroissant = Synkende
desktop-audio-extra-niveau-micro = Mikrofonnivå
desktop-audio-extra-niveau-son-ordinateur = Nivå for datamaskinlyd
desktop-audio-extra-enregistrer = TA OPP
desktop-audio-extra-micro = Mikrofon
desktop-audio-extra-son-ordinateur = Datamaskinlyd
desktop-audio-extra-visioconference-video = Videosamtale, video
desktop-audio-extra-micro-ordinateur = Mikrofon + datamaskin
desktop-audio-extra-reunion-voix-celle-autres = Møte: din stemme og alle andres
desktop-audio-extra-acces-son-ordinateur-refuse = Tilgang til datamaskinlyd ble avslått.
desktop-audio-extra-ouvrir-reglages-systeme = Åpne Systeminnstillinger
desktop-audio-extra-sources = KILDER
desktop-audio-extra-ordinateur = Datamaskin
desktop-audio-extra-gain-micro = Mikrofonforsterkning
desktop-audio-extra-gain-ordinateur = Datamaskinforsterkning
desktop-audio-extra-gain-son-ordinateur = Forsterkning av datamaskinlyd
desktop-audio-extra-j-utilise-ecouteurs = Jeg bruker hodetelefoner
desktop-audio-extra-voix-n-jamais-attenuee = Stemmen din dempes aldri.
desktop-audio-extra-sans-ecouteurs-micro-attenue-quand = Uten hodetelefoner dempes mikrofonen mens datamaskinen spiller av lyd (hindrer ekko).
desktop-audio-extra-pret = , klar
desktop-audio-extra-equilibre = balansert
desktop-audio-extra-precis = nøyaktig
desktop-audio-extra-pret-utilise = Klar · i bruk
desktop-audio-extra-modeles-transcription = Transkripsjonsmodeller
desktop-audio-extra-transcription-se-fait-cet-ordinateur = Transkripsjonen skjer på denne datamaskinen. Modellene lastes ned til Dowze Notes hurtigbuffer første gang de brukes (sendes aldri noe sted); jo større modell, desto mer nøyaktig og tregere.
desktop-audio-extra-transcrit = Transkribert
desktop-audio-extra-transcription-indisponible-version = Transkripsjon er ikke tilgjengelig i denne versjonen.
desktop-audio-extra-modeles = Modeller …
desktop-audio-extra-pas-moteur-cet-appareil-transcription = Ingen motor på denne enheten: transkripsjonen går via serveren.
desktop-audio-extra-direct = DIREKTE
desktop-audio-extra-transcription-direct-interrompue = Direktetranskripsjonen stoppet
desktop-audio-extra-aucun-passage-trouve = Fant ingen avsnitt.
desktop-audio-extra-aucun-enregistrement-transcrire-note = Ingen opptak å transkribere i dette notatet.
desktop-audio-extra-relancer = Prøv igjen
desktop-settings-language = Språk
desktop-settings-language-hint = Grensesnittspråket brukes umiddelbart i alle vinduer.

## Bureau : application, éditeur, calendrier, abonnement
desktop-app-outils-boite = Verktøy i verktøykassen
desktop-app-outils-masques = SKJULTE VERKTØY
desktop-app-titre-dossier = Mappetittel
desktop-app-emoji = Emoji
desktop-app-facultatif-remplace-couleur = (valgfritt, erstatter fargen)
desktop-app-papier-format = Papir og størrelse
desktop-app-page-courante = Gjeldende side
desktop-app-passer-tableau-blanc = Bytte til tavle?
desktop-app-contenu-suivra-marges-limites-pages = Innholdet følger sidemarger og -kanter. Det som havner utenfor, skjules, men kan gjenopprettes.
desktop-app-limites-page-disparaissent-contenu-peut = Sidekantene forsvinner. Innholdet kan bli litt omorganisert; ingenting går tapt.
desktop-app-note-devient-surface-infinie = Notatet blir et uendelig lerret.
desktop-app-glissez-poignee-reordonner-dupliquez-stylo = Dra i håndtaket for å endre rekkefølgen. Dupliser en penn for å beholde to innstillinger; skjul verktøy du sjelden bruker. ⌘1…⌘9 følger denne rekkefølgen.
desktop-app-pdf = PDF
desktop-app-note-encre-notability-ntb = Dowze Note-/Notability-notat (.ntb)
desktop-app-images-png = PNG-bilder
desktop-app-images-jpeg = JPEG-bilder
desktop-app-texte-note-zones-corps-tableaux = Notattekst (bokser, brødtekst, tabeller, formler)
desktop-app-markdown = Markdown
desktop-app-rtf = RTF
desktop-app-rechercher-note = Søk etter et notat …
desktop-app-ouvrir-ici = Åpne her
desktop-app-ajouter-page-depuis-modele = Legg til en side fra mal
desktop-app-format-celui-reglages = Størrelse: den i Innstillinger
desktop-app-connexion-reussie = Tilkoblet
desktop-app-demande-refusee = Forespørselen ble avslått
desktop-app-application-non-verifiee-n-autorisez = Ubekreftet app: gi bare tilgang hvis du stoler på den.
desktop-app-creer-notes-accorde = Opprette notater (tillatt)
desktop-app-ne-pourra-rien-creer-modifier = Kan ikke opprette, redigere eller slette noe
desktop-app-autoriser-aussi-creation-notes = Tillat også oppretting av notater
desktop-app-annuler-revenir-arriere = Avbryt og gå tilbake
desktop-app-signalement-aide-ameliorer-reponses-ia = Rapporten din bidrar til å forbedre KI-svarene. Et utdrag av svaret sendes til gjennomgang.
desktop-app-motif = ÅRSAK
desktop-app-commentaire-facultatif = Kommentar (valgfritt)
desktop-app-importer-video-youtube = Importer en YouTube-video
desktop-app-encre-cree-note-avec-transcription = Dowze Note lager et notat med videoens tidsmerkede transkripsjon (når teksting er tilgjengelig).
desktop-app-https-www-youtube-com-watch = https://www.youtube.com/watch?v=…
desktop-app-importer = Importer
desktop-app-audio-transcription = Lyd og transkripsjon
desktop-app-ia-apps-ia = KI og KI-apper
desktop-app-afficher-bibliotheque-cote-editeur = Vis biblioteket ved siden av redigeringsverktøyet
desktop-app-francais = Français
desktop-app-english = English
desktop-app-reconnaissance-formes-tracer-puis-maintenir = Formgjenkjenning (tegn, og hold)
desktop-app-ecrire-avec-souris-trackpad-sinon = Skriv med mus eller styreflate (ellers: rull)
desktop-app-titre-defaut-date = Standardtittel med dato
desktop-app-tri = Sortering
desktop-app-archive = Arkiv
desktop-app-toute-bibliotheque-fichier-zip-notes = Hele biblioteket ditt i én .zip-fil (.ntb-notater, mapper, opptak, repetisjoner), som kan gjenopprettes her eller på en annen enhet. Et notat som allerede finnes, gjenopprettes som en kopi.
desktop-app-audio-indisponible-cet-ordinateur = Lyd er ikke tilgjengelig på denne datamaskinen.
desktop-app-transcription = TRANSKRIPSJON
desktop-app-sous-titres-direct-pendant-enregistrement = Direkteteksting under opptak
desktop-app-modeles-telecharges-premier-usage-cache = Modeller (lastes ned til Dowze Notes hurtigbuffer ved første bruk)
desktop-app-desactivee-defaut-notes-restent-cet = Av som standard: notatene dine blir på denne enheten til en server er angitt.
desktop-app-adresse-serveur = Serveradresse
desktop-app-wss-serveur-exemple-v1-sync = wss://server.example/v1/sync (tom = av)
desktop-app-jeton = Token
desktop-app-presents-note = I dette notatet nå
desktop-app-demarrage = Oppstart
desktop-app-ouvrir-encre-ouverture-session = Åpne Dowze Note ved pålogging
desktop-app-icone-barre-menus-reunions-enregistrement = Symbol i menylinjen (møter, opptak)
desktop-app-sans-icone-encre-ne-s = Uten symbolet åpnes ikke Dowze Note ved pålogging, og avsluttes når det siste vinduet lukkes.
desktop-app-garder-ordinateur-eveille-pendant-enregistrement = Hold datamaskinen våken under opptak
desktop-app-mises-jour = Oppdateringer
desktop-app-canal = Kanal
desktop-app-stable = Stabil
desktop-app-beta = Beta
desktop-app-rechercher-mises-jour = Se etter oppdateringer
desktop-app-redemarrer-mettre-jour = Start på nytt for å oppdatere
desktop-app-services-systeme-inactifs-session-captures = Systemtjenestene er slått av i denne økten (skjermbilder eller tester).
desktop-app-ia = KI
desktop-app-fonctions-ia-passent-serveur-encre = KI-funksjoner går via Dowze Note-serveren: angi adressen under Synkronisering.
desktop-app-apps-ia = KI-apper
desktop-app-apps-ia-peuvent-chercher-lire = KI-apper kan søke i og lese notatene dine uten å endre dem.
desktop-app-revoquer = Tilbakekall
desktop-app-aucune-app-connectee = Ingen tilkoblede apper.
desktop-app-autoriser-app-lien-encre-mcp = Gi en app tilgang (lenke dowze-note://mcp-consent…)
desktop-app-encre-mcp-consent-request-id = dowze-note://mcp-consent?request_id=…
desktop-app-afficher-notes-supprimees = Vis slettede notater
desktop-app-prise-notes-manuscrites-icones-lucide = Håndskrevne notater. Lucide-ikoner (ISC-lisens).
desktop-app-fichier = Arkiv
desktop-app-imprimer = Skriv ut …
desktop-app-exporter-pages-images = Eksporter sider som bilder …
desktop-app-importer-video-youtube-2 = Importer en YouTube-video …
desktop-app-convertir-document-office-serveur = Konverter et Office-dokument (server) …
desktop-app-reglages = Innstillinger …
desktop-app-fermer-fenetre = Lukk vinduet
desktop-app-edition = Rediger
desktop-app-taille-reelle = Faktisk størrelse
desktop-app-etude-ia = Studie (KI)
desktop-app-basculer-clair-sombre = Bytt mellom lys / mørk
desktop-app-propos-encre = Om Dowze Note
desktop-app-retourner-note = Tilbake til notatet
desktop-app-enregistrement-cours = Et opptak pågår
desktop-app-enregistrement-sera-arrete-sauvegarde-sa = Opptaket stoppes og lagres i notatet før vinduet lukkes.
desktop-app-continuer-enregistrement = Fortsett opptaket
desktop-app-arreter-fermer = Stopp og lukk
desktop-editor-retirer-plateau = Fjern fra brettet
desktop-editor-autres-outils = Flere verktøy
desktop-editor-roue-chromatique-teinte-saturation = Fargehjul: fargetone og metning
desktop-editor-luminosite = Lysstyrke
desktop-editor-roue = Hjul
desktop-editor-pipette-prendre-couleur-page = Pipette: hent en farge fra siden
desktop-editor-palette-14-teintes-5-nuances = Palett: 14 fargetoner × 5 nyanser
desktop-editor-code-hexadecimal = Heksadesimal kode
desktop-editor-ajouter-plateau = Legg til på brettet
desktop-editor-cotes-polygone = Mangekantens sider
desktop-editor-moins-cotes = Færre sider
desktop-editor-plus-cotes = Flere sider
desktop-editor-image-cours-telechargement = Bildet lastes ned
desktop-editor-chargement-page = Laster inn siden …
desktop-editor-telechargement-image = Laster ned bildet …
desktop-editor-g = F
desktop-editor-i = K
desktop-editor-s = U
desktop-editor-b = S̶
desktop-editor-ligne = +rad
desktop-editor-ajouter-ligne-dessous = Legg til en rad under
desktop-editor-col = +kol.
desktop-editor-ajouter-colonne-droite = Legg til en kolonne til høyre
desktop-editor-ligne-2 = −rad
desktop-editor-col-2 = −kol.
desktop-editor-ligne-tete = Overskriftsrad
desktop-editor-avec-signet = , med bokmerke
desktop-editor-monter-page = Flytt siden opp
desktop-editor-descendre-page = Flytt siden ned
desktop-editor-dupliquer-page = Dupliser siden
desktop-editor-pivoter-page = Roter siden
desktop-editor-enregistrement-cours-ecriture = Opptaket lagres
desktop-editor-enregistrer-audio-r = Ta opp lyd (⌘R)
desktop-editor-mettre-pause-espace = Pause (mellomrom)
desktop-editor-lire-audio-espace = Spill av lyd (mellomrom)
desktop-editor-telechargement-enregistrement = Laster ned opptaket …
desktop-editor-mettre-pause = Pause
desktop-editor-lire-audio = Spill av lyd
desktop-editor-vitesse = HASTIGHET
desktop-editor-0-7 = 0,7×
desktop-editor-normale = Normal
desktop-editor-1-25 = 1,25×
desktop-editor-1-5 = 1,5×
desktop-editor-2 = 2×
desktop-editor-reglage-son = LYD
desktop-editor-amplification-voix = Stemmeforsterkning
desktop-editor-egaliseur-neutre = Flat equalizer
desktop-editor-microphone = MIKROFON
desktop-editor-aucun-enregistrement-bouton-enregistrer-barre = Ingen opptak. Opptaksknappen i topplinjen tar opp lyd mens du skriver; blekket ditt synkroniseres med den.
desktop-editor-monter = Flytt opp
desktop-editor-descendre = Flytt ned
desktop-editor-modifier-extrait = Rediger klippet
desktop-editor-rogner-faites-glisser-debut-fin = Beskjær: dra start og slutt.
desktop-editor-debut = Start
desktop-editor-debut-extrait = Klippets start
desktop-editor-fin = Slutt
desktop-editor-fin-extrait = Klippets slutt
desktop-editor-scinder-ici = Del her
desktop-editor-exporter-ogg = Eksporter OGG
desktop-editor-wav = WAV
desktop-editor-m4a = M4A
desktop-editor-fusionner-enregistrements = Slå sammen opptak
desktop-editor-enregistrement-commence = Opptaket starter om
desktop-editor-demarrer-maintenant = Start nå
desktop-editor-terminee = ferdig
desktop-editor-seance-terminee-cartes-reviendront-leur = Økten er fullført. Kortene kommer tilbake når de skal repeteres.
desktop-editor-arreter-seance = Avslutt økten
desktop-editor-paquets = KORTSTOKKER
desktop-editor-aucun-paquet-creez-importez-fichier = Ingen kortstokker. Lag en, eller importer en TXT-, CSV- eller Anki-fil (.apkg).
desktop-editor-exporter-csv = Eksporter CSV …
desktop-editor-reviser-paquet = Repeter denne kortstokken
desktop-editor-cartes = KORT
desktop-editor-recto-terme-question = Forside (begrep, spørsmål)
desktop-editor-verso-definition-reponse = Bakside (definisjon, svar)
desktop-editor-barre-superieure-note = Notatets topplinje
desktop-editor-local = Lokalt
desktop-editor-changer-note-k = Bytt notat (⌘K)
desktop-editor-vue-partagee-deux-notes = Delt visning (to notater)
desktop-editor-intervertir-notes = Bytt om notatene
desktop-editor-mode-concentration = Fokusmodus (⌘.)
desktop-editor-statistiques-rendu = Gjengivelsesstatistikk
desktop-editor-partager-bientot-disponible = Del (kommer snart)
desktop-editor-lecture-seule-acces-ecriture-note = Skrivebeskyttet — skrivetilgangen til dette notatet er fjernet. Du kan lese, bla i og kopiere det.
desktop-editor-separateur-vue-partagee = Skillelinje for delt visning
desktop-editor-navigateur-pages = Sidenavigator
desktop-editor-page = Side
desktop-editor-menu-selection = Utvalgsmeny
desktop-editor-convertir-latex = Konverter til LaTeX
desktop-editor-convertir-graphe = Konverter til graf
desktop-editor-recolorer = Endre farge
desktop-editor-https = https://…
desktop-editor-adresse-lien = Lenkeadresse
desktop-editor-texte-affiche = Visningstekst
desktop-editor-texte-lien = Lenketekst
desktop-editor-tout = Alle
desktop-editor-nouvelle-formule = Ny formel
desktop-editor-latex-apercu-direct-page = LaTeX (direkte forhåndsvisning på siden)
desktop-editor-source-latex-formule = Formelens LaTeX-kilde
desktop-editor-moins-lignes = Færre rader
desktop-editor-plus-lignes = Flere rader
desktop-editor-colonnes = Kolonner
desktop-editor-moins-colonnes = Færre kolonner
desktop-editor-plus-colonnes = Flere kolonner
desktop-editor-inserer-tableau = Sett inn tabell
desktop-editor-quitter-concentration-echap = Avslutt fokusmodus (Esc)
desktop-editor-pipette-cliquez-couleur-prendre-echap = Pipette: klikk på fargen du vil hente (Esc for å avbryte)
desktop-editor-document-pdf = PDF-dokument …
desktop-editor-image = Bilde …
desktop-editor-graphe = Graf …
desktop-editor-tableau = Tabell …
desktop-editor-formule = Formel …
desktop-editor-image-encre = Bilde til blekk …
desktop-editor-page-depuis-modele = Side fra mal …
desktop-editor-autocollant = Klistremerke …
desktop-editor-reinitialiser-0 = Tilbakestill (⌘0)
desktop-editor-langue-ecriture = Håndskriftspråk …
desktop-editor-disposition = OPPSETT
desktop-editor-completer-mes-notes-ia = Fullfør notatene mine (KI)
desktop-editor-imprimer-p = Skriv ut … (⌘P)
desktop-editor-recopie-note-gauche = Speiling: venstre notat
desktop-editor-recopie-note-droite = Speiling: høyre notat
desktop-editor-reglages-application = Appinnstillinger
desktop-calendar-ne-plus-me-prevenir-cet = Ikke minn meg på denne hendelsen
desktop-calendar-me-prevenir-avant-cet-evenement = Minn meg på det før denne hendelsen
desktop-calendar-options-calendrier = Kalendervalg
desktop-calendar-plus-rien-prevu-aujourd-hui = Ingenting mer planlagt i dag.
desktop-calendar-importer-syllabus = Importer en emneplan
desktop-calendar-mettre-jour-evenements = Oppdater hendelser …
desktop-calendar-cours-examens = Emner og eksamener …
desktop-calendar-ajouter-evenement = Legg til en hendelse …
desktop-calendar-connecter-calendrier = Koble til en kalender …
desktop-calendar-note-cours-reunion-rappel-moment = Ett notat per forelesning eller møte, og en påminnelse når det er tid for å ta opp.
desktop-calendar-microsoft-outlook = Microsoft Outlook
desktop-calendar-google-microsoft-passent-serveur-encre = Google og Microsoft går via Dowze Note-serveren din: angi den i Innstillinger ▸ Synkronisering.
desktop-calendar-lien-ics = ICS-LENKE
desktop-calendar-https-calendrier-ics = https://…/calendar.ics
desktop-calendar-cours-chimie-reunion-equipe = Kjemiforelesning, teammøte …
desktop-calendar-se-repete-chaque-semaine = Gjentas hver uke
desktop-calendar-date-aaaa-mm-jj = Dato (ÅÅÅÅ-MM-DD)
desktop-calendar-jours = Dager
desktop-calendar-heure-hh-mm = Klokkeslett (TT:MM)
desktop-calendar-duree-minutes = Varighet (minutter)
desktop-calendar-mettre-jour-evenements-2 = Oppdater hendelser
desktop-calendar-choisissez-evenements-qui-apparaissent-venir = Velg hvilke hendelser som vises under «Kommende», og hvilke du får påminnelse om.
desktop-calendar-aucun-evenement-instant = Ingen hendelser ennå.
desktop-calendar-prevenir = Påminn
desktop-calendar-supprimer-evenement = Slett hendelsen
desktop-calendar-enregistrer-modifications = Lagre endringene
desktop-calendar-cours-examens-2 = Emner og eksamener
desktop-calendar-aucun-cours-ajoutez-importez-syllabus = Ingen emner. Legg til et, eller importer en emneplan.
desktop-calendar-ouvrir-dossier = Åpne mappen
desktop-calendar-creer-dossier = Opprett mappe
desktop-calendar-supprimer-cours = Slett emnet
desktop-calendar-ajouter-examen = Legg til en eksamen
desktop-calendar-ajouter-seances = Legg til økter
desktop-calendar-modifier-date = Rediger datoen
desktop-calendar-ajouter-date = Legg til en dato
desktop-calendar-partiel-rendu-devoir = Midtveiseksamen, innlevering …
desktop-calendar-heure-facultative = Klokkeslett (valgfritt)
desktop-calendar-hh-mm = TT:MM
desktop-calendar-modifier-seances = Rediger øktene
desktop-calendar-cours-magistral-td = Forelesning, gruppeundervisning …
desktop-calendar-debut-hh-mm = Start (TT:MM)
desktop-calendar-fin-hh-mm = Slutt (TT:MM)
desktop-calendar-lieu-facultatif = Sted (valgfritt)
desktop-calendar-verifier-cours = Gå gjennom emnet
desktop-calendar-import-syllabus = Import av emneplan
desktop-calendar-seances = ØKTER
desktop-calendar-ajouter-seance = Legg til en økt
desktop-calendar-dates = DATOER
desktop-calendar-cours-n-pas-pu-etre = Emnet kunne ikke legges til. Prøv igjen.
desktop-calendar-ajout = Legger til …
desktop-calendar-encre-rappel = Dowze Note — påminnelse
desktop-calendar-enregistrez-sa-note = Ta det opp i notatet som hører til.
desktop-billing-conseillee = Anbefalt
desktop-billing-offre = Abonnementet ditt
desktop-billing-offre-geree-organisation-contactez-son = Abonnementet ditt administreres av organisasjonen din: kontakt administratoren for å oppgradere.
desktop-billing-paiement-s-ouvre-navigateur-paiement = Betalingen åpnes i nettleseren (sikker betaling). Deretter kommer du automatisk tilbake til Dowze Note.
desktop-billing-connectez-compte-encre-reglages-synchronisation = Koble til Dowze Note-kontoen din (Innstillinger ▸ Synkronisering) for å bytte abonnement.
desktop-billing-toujours-cours-paiement-bien-recu = Pågår fortsatt: betalingen er mottatt, aktiveringen kan ta et minutt.
desktop-billing-instant-nous-confirmons-paiement = Et øyeblikk, vi bekrefter betalingen.
desktop-billing-abonnement-lie-compte-encre-sans = Abonnementet ditt er knyttet til Dowze Note-kontoen din. Uten konto (ingen server i Innstillinger ▸ Synkronisering) fungerer Dowze Note på denne enheten uten notatgrense; KI-funksjoner og synkronisering krever en konto.
desktop-billing-offre-actuelle = GJELDENDE ABONNEMENT
desktop-billing-abonne = Abonnert
desktop-billing-allez-plus-loin-avec-notes = Få mer ut av notatene dine
desktop-billing-notes-illimitees-synchronisation-resumes-quiz = Ubegrenset med notater, synkronisering, sammendrag, quizer og transkripsjon, avhengig av abonnementet.
desktop-billing-code-essai = KODE ELLER PRØVEPERIODE
desktop-billing-actualiser-mes-droits = Oppdater abonnementet mitt
desktop-billing-questions-frequentes = OFTE STILTE SPØRSMÅL
desktop-billing-abonnement-suit-compte-encre-connectez = • Abonnementet følger Dowze Note-kontoen din: logg på med samme konto på de andre enhetene dine.
desktop-billing-vous-avez-paye-mais-offre = • Betalt, men abonnementet er ikke endret? Bruk «Oppdater abonnementet mitt»; kontakt ellers kundestøtte.

## Bureau : textes avec valeurs (Tr.t1 / t2 / t3)
desktop-app-deplacer = Flytt { $a }
desktop-app-dupliquer = Dupliser { $a }
desktop-app-masquer = Skjul { $a }
desktop-app-ajouter = Legg til { $a }
desktop-app-papier = Papir { $a }
desktop-app-exporter = Eksporter «{ $a }»
desktop-app-ouverte = { " " }· åpent
desktop-app-modele = Mal { $a }, { $b }
desktop-app-connecter-encre = Koble { $a } til Dowze Note
desktop-app-pourra = { $a } KAN:
desktop-app-autoriser = Gi { $a } tilgang
desktop-app-retournez-continuer = Gå tilbake til { $a } for å fortsette.
desktop-app-modification = Endret
desktop-app-creation = Opprettet
desktop-app-modification-s-attente-envoi = { $a } endring(er) venter på å bli sendt
desktop-app-serveur = Server: { $a }
desktop-app-usage-mois-ci = Bruk denne måneden: { $a }
desktop-app-note-s-recuperables-pendant-30 = { $a } notat(er). Kan gjenopprettes i 30 dager, og slettes deretter permanent. Et gjenopprettet notat går tilbake til mappen sin eller til «Ikke sortert».
desktop-app-enregistrement-cours-2 = Opptak pågår i { $a }
desktop-app-enregistrement-cours-3 = Opptak pågår i «{ $a }» · { $b }
desktop-audio-extra-source-enregistrement = Opptakskilde: { $a }
desktop-audio-extra-autorise = Tillatt
desktop-audio-extra-refuse-autorisez-encre-reglages-systeme = Avslått: gi Dowze Note tilgang i Systeminnstillinger
desktop-audio-extra-pas-encore-demande-systeme-demandera = Ikke spurt ennå: systemet spør ved første opptak
desktop-audio-extra-verifie-enregistrement-systeme-ne-permet = Kontrolleres ved opptak (systemet lar ikke apper lese dette)
desktop-audio-extra-indisponible-cet-ordinateur = Ikke tilgjengelig på denne datamaskinen
desktop-audio-extra-db = { $a } dB
desktop-audio-extra-telechargement = , laster ned { $a } %
desktop-audio-extra-telechargement-2 = Laster ned … { $a } %
desktop-audio-extra-telechargement-interrompu-reprise-possible = Nedlastingen er satt på pause ved { $a } % (kan gjenopptas)
desktop-audio-extra-supprimer-modele = Slett modellen { $a }
desktop-audio-extra-langue-transcription = Transkripsjonsspråk: { $a }
desktop-audio-extra-telechargement-modele = Laster ned modellen … { $a } %
desktop-audio-extra-transcription = Transkriberer … { $a } %
desktop-audio-extra-modele = Modell: { $a }
desktop-audio-extra-lire-passage = Spill av fra { $a }: { $b }
desktop-audio-extra-sous-titres-direct = Direkteteksting: { $a }
desktop-billing-mensuel = Månedlig
desktop-billing-annuel = Årlig
desktop-billing-choisir = Velg { $a }
desktop-calendar-connecte = Koblet til { $a }
desktop-calendar-ajoute-vous = { " " }· lagt til av deg
desktop-calendar-supprimer = Slett «{ $a }»
desktop-calendar-examen = Eksamen
desktop-calendar-termine = { " " }· avsluttet
desktop-calendar-modifier = Rediger «{ $a }»
desktop-calendar-retirer = Fjern «{ $a }»
desktop-editor-style-favori = Favorittstil { $a }
desktop-editor-couleur-recente = Nylig farge { $a }
desktop-editor-teinte-nuance = Fargetone { $a }, nyanse { $b }
desktop-editor-page-note = Notatside { $a }
desktop-editor-taille = Størrelse { $a }
desktop-editor-page-2 = Side { $a }
desktop-editor-arreter-enregistrement = Stopp opptaket, { $a }
desktop-editor-vitesse-2 = Hastighet { $a }
desktop-editor-pause = På pause ·{ " " }
desktop-editor-enregistrement = Opptak ·{ " " }
desktop-editor-graves = Bass
desktop-editor-bas-mediums = Lav mellomtone
desktop-editor-mediums = Mellomtone
desktop-editor-aigus = Diskant
desktop-editor-brillance = Presens
desktop-editor-microphone-2 = Mikrofon { $a }
desktop-editor-enregistrement-commence-2 = Opptaket starter om { $a }
desktop-editor-restante-s = { $a } igjen
desktop-editor-vue-s = { $a } sett
desktop-editor-cartes-2 = { $a }, { $b } kort
desktop-editor-carte-s = { $a } kort
desktop-editor-nouvelle-s = { $a } nye
desktop-editor-cours-apprentissage = { $a } under innlæring
desktop-editor-revoir = { $a } til repetisjon
desktop-editor-supprimer-carte = Slett kort { $a }
desktop-editor-modification-s-attente = , { $a } endring(er) venter
desktop-editor-synthese-quiz-fiches = Sammendrag, quiz, studiekort
desktop-editor-etude-ia-serveur-non-configure = KI-studie: serveren er ikke konfigurert
desktop-editor-discussion-serveur-non-configure = Chat: serveren er ikke konfigurert
desktop-editor-fermer-onglet = Lukk fanen { $a }
desktop-editor-zoom = Zoom { $a }
desktop-editor-convertir-texte-indisponible-version = Konverter til tekst: ikke tilgjengelig i denne versjonen
desktop-editor-convertir-latex-indisponible-version = Konverter til LaTeX: ikke tilgjengelig i denne versjonen
desktop-editor-convertir-graphe-indisponible-version = Konverter til graf: ikke tilgjengelig i denne versjonen
desktop-editor-aucun-autocollant-selectionnez-traits-lasso = Ingen klistremerker. Merk noen strøk med lassoen, og velg så «Arkiver som klistremerke».
desktop-editor-autocollant-2 = Klistremerke { $a }
desktop-learn-usage-ia = KI-bruk: { $a }
desktop-learn-question = Spørsmål { $a } av { $b }
desktop-learn-score = Poengsum: { $a } %
desktop-learn-juste-s-fausse-s-passee = { $a } riktige · { $b } feil · { $c } hoppet over
desktop-learn-courte = Kort
desktop-learn-longue = Lang
desktop-learn-synthese = Sammendrag { $a }
desktop-learn-questions-pretes = { $a } spørsmål klare
desktop-learn-paquet-fiches-ajoute-note-il = Kortstokken «{ $a }» ({ $b } kort) er lagt til i notatet: den kommer via synkroniseringen.
desktop-learn-fiches-generees-note-lecture-seule = { $a } kort laget (skrivebeskyttet notat: ikke lagt til).
desktop-learn-inserer-quand-meme = Sett inn likevel
desktop-learn-vous = Du: { $a }
desktop-learn-image-s-jointe-s = { $a } bilde(r) vedlagt
desktop-learn-interrompu = { " " }(stoppet)
desktop-learn-assistant = Assistent: { $a }
desktop-learn-sources-note-s-citee-s = Kilder: { $a } notat(er) sitert
desktop-learn-toute-bibliotheque = Hele biblioteket
desktop-learn-retirer = Fjern { $a }
desktop-library-separateur = Skillelinje { $a }
desktop-library-dossier-notes = Mappe { $a }, { $b } notater
desktop-library-note = Notat { $a }, { $b }
desktop-library-supprimee-j-restants = Slettet · { $a } dager igjen
desktop-library-pages = { $a } sider
desktop-library-page = { $a } side
desktop-library-menu-note = Notatmeny { $a }
desktop-library-notes-selectionnees = { $a } notater merket
desktop-library-trier = Sorter etter { $a }
desktop-recognize-langue-globale-2 = Globalt språk ({ $a })
desktop-recognize-non-reconnue-moteur = { " " }(støttes ikke av denne motoren)
desktop-recognize-langue-ecriture-note = Notatets håndskriftspråk: { $a }
desktop-recognize-langue-ecriture-2 = Håndskriftspråk: { $a }
desktop-recognize-moteur-ecriture = Håndskriftmotor: { $a }
desktop-recognize-mo = { $a } · { $b } MB
desktop-recognize-echec = Mislyktes: { $a }
desktop-recognize-telecharger = Last ned { $a }
desktop-recognize-taille-mo-enregistre-cache-encre = Størrelse: { $a } MB · lagres i Dowze Notes hurtigbuffer (gjenbrukes senere, kan fjernes i Innstillinger).
desktop-recognize-telechargement-mo = Laster ned … { $a } % ({ $b } / { $c } MB)
desktop-recognize-apercu-indisponible = Forhåndsvisning ikke tilgjengelig: { $a }
desktop-audio-extra-transcrit-2 = Transkribert · { $a }

## Bureau : messages produits par Rust (toasts, erreurs, dialogues)
desktop-audio-enregistrement-exporte = Opptaket er eksportert
desktop-calendar-cours = EMNER
desktop-calendar-examens-echeances = EKSAMENER OG FRISTER
desktop-calendar-autres = ANDRE
desktop-calendar-min = { $a } · om { $b } min
desktop-calendar-1-min = { $a } · om 1 min
desktop-calendar-commence-maintenant = { $a } · starter nå
desktop-calendar-cours-ajoute-calendrier = Emnet er lagt til i kalenderen.
desktop-engines-copie-arrive = Kopien er på vei …
desktop-engines-copies-creees-notes-synchronisees-arrivent = Kopier opprettet; synkroniserte notater er på vei …
desktop-engines-importer-cartes = Importer kort
desktop-engines-cartes-txt-csv-anki = Kort (TXT, CSV, Anki)
desktop-engines-exporter-texte = Eksporter tekst
desktop-engines-exporter-pages-images = Eksporter sider som bilder
desktop-engines-image-s-exportee-s = { $a } bilde(r) eksportert til { $b }
desktop-engines-images-ajoutees-pages = Bilder lagt til som sider
desktop-engines-images-importees-page-image = Bilder importert (én side per bilde)
desktop-engines-import-images-impossible = Kunne ikke importere bildene
desktop-engines-export-bibliotheque-impossible = Kunne ikke eksportere biblioteket
desktop-engines-restaurer-archive = Gjenopprett et arkiv
desktop-engines-archive-encre = Dowze Note-arkiv
desktop-engines-note-s-restauree-s = { $a } notat(er) gjenopprettet
desktop-engines-ignoree-s = , { $a } hoppet over
desktop-engines-choisissez-abord-paquet = Velg en kortstokk først
desktop-engines-exporter-cartes = Eksporter kort
desktop-learn-importee-note-arrive-synchronisation = «{ $a }» importert: notatet kommer via synkroniseringen.
desktop-learn-note-n-pas-encore-cet = dette notatet er ikke på denne enheten ennå
desktop-learn-ouverture-impossible = Kunne ikke åpne: { $a }
desktop-learn-page-s-ajoutee-s-depuis = { $a } side(r) lagt til fra «{ $b }»
desktop-learn-importe-nouvelle-note = «{ $a }» importert som nytt notat
desktop-learn-creee-serveur-elle-arrive-synchronisation = «{ $a }» opprettet på serveren: kommer via synkroniseringen
desktop-learn-ouvrez-abord-note = Åpne et notat først
desktop-learn-texte-transcriptions-reunis-notes-completes = Tekst og transkripsjoner slått sammen til fullstendige notater
desktop-learn-synthese-inseree-note-z-annuler = Sammendraget er satt inn i notatet (⌘Z for å angre)
desktop-learn-copie-presse-papiers-markdown = Kopiert til utklippstavlen (Markdown)
desktop-learn-joindre-images = Legg ved bilder
desktop-learn-images = Bilder
desktop-learn-lecture-impossible = Kunne ikke lese: { $a }
desktop-learn-ouvrez-abord-note-qui-recevra = Åpne først notatet som skal motta dokumentet
desktop-learn-convertir-document-office-serveur = Konverter et Office-dokument (server)
desktop-learn-conversion-serveur = Konverterer «{ $a }» på serveren …
desktop-phase2-presentation-note-gauche-recopiee-autre = Presentasjon: det venstre notatet speiles på den andre skjermen (Esc for å stoppe).
desktop-phase2-ouvrez-seconde-note-vue-partagee = Åpne et notat til (delt visning) for å speile det.
desktop-phase2-reponse-inattendue = uventet svar
desktop-phase2-modele-applique = Malen «{ $a }» er brukt
desktop-phase2-enregistre-inserer-autocollant = «{ $a }» arkivert (Sett inn ▸ Klistremerke)
desktop-phase2-trait-s-cree-s-partir = { $a } strøk laget fra bildet
desktop-phase2-pipette-rien-lire-ici = Pipette: ingenting å lese her.
desktop-phase2-import-impossible = Kunne ikke importere «{ $a }»
desktop-phase2-fichier-s-importe-s = { $a } fil(er) importert
desktop-phase2-aucune-note = Ingen notat
desktop-platform-pdf-illisible-impression = Denne PDF-en kan ikke leses for utskrift
desktop-platform-aucune-application-ne-sait-imprimer = Ingen app kan skrive ut PDF-er
desktop-platform-ouverture-code = åpner { $a }: kode { $b }
desktop-platform-ouverture = åpner { $a }: { $b }
desktop-platform-lien-non-ouvert-schema-non = lenken ble ikke åpnet (skjema støttes ikke): { $a }
desktop-platform-affichage = viser { $a }: { $b }
desktop-recognize-lecture-pdf-scannes-images-ecriture = Leser skannede PDF-er og bilder, håndskrift utenfor macOS (Apache-2.0).
desktop-recognize-formules-manuscrites-latex-mit = Håndskrevne formler → LaTeX (MIT).
desktop-recognize-lecture-secours-alphabet-latin-sans = Reserveleser, latinsk alfabet uten aksenter (MIT / Apache-2.0).
desktop-recognize-pages-ecriture-indexees-attente = Håndskriftsider indeksert: { $a }, venter: { $b }
desktop-recognize-page-s-document-lire = { $a } dokumentside(r) å lese
desktop-recognize-modele-installe-2 = Modellen { $a } er installert
desktop-recognize-telechargement-impossible = Nedlastingen mislyktes: { $a }
desktop-recognize-ecriture-convertie-texte = Håndskrift konvertert til tekst
desktop-recognize-formule-convertie-latex = Formel konvertert til LaTeX
desktop-recognize-graphe-place = Grafen er plassert
desktop-recognize-conversion-formules-manuscrites-latex-utilise = Konvertering av håndskrevne formler til LaTeX bruker Pix2Text MFR-modellen, som lastes ned én gang. Konverteringen fortsetter så snart den er installert.
desktop-sys-transcription-terminee = Transkripsjonen er ferdig
desktop-sys-enregistrement-transcrit = Opptaket ditt er transkribert.
desktop-sys-transcrite = «{ $a }» er transkribert.
desktop-sys-arretez-enregistrement-avant-quitter = Stopp opptaket før du avslutter.
desktop-sys-arretez-enregistrement-avant-redemarrer-mettre = Stopp opptaket før du starter på nytt for å oppdatere.
desktop-sys-desactivee-reglages-systeme = Slått av i Systeminnstillinger.
desktop-sys-autoriser-reglages-systeme-general-ouverture = Tillat det i Systeminnstillinger ▸ Generelt ▸ Påloggingsobjekter.
desktop-sys-indisponible = Ikke tilgjengelig: { $a }
desktop-sys-mises-jour-gerees-hors-encre = Oppdateringer håndteres utenfor Dowze Note (utviklingsversjon eller systempakke).
desktop-sys-aucun-flux-mises-jour-configure = Ingen oppdateringsstrøm er konfigurert.
desktop-sys-pas-encore-verifie = Ikke sjekket ennå.
desktop-sys-recherche-mises-jour = Ser etter oppdateringer …
desktop-sys-encre-jour = Dowze Note er oppdatert.
desktop-sys-telechargement-mise-jour = Laster ned oppdateringen … { $a } %
desktop-sys-version-prete-redemarrer-installer = Versjon { $a } er klar: start på nytt for å installere den.
desktop-sys-echec-mise-jour = Oppdateringen mislyktes: { $a }
desktop-sys-ouverture-session = Påloggingsobjekt: { $a }
desktop-text-sur = { $a } av { $b }
desktop-text-resultat-s = { $a } resultat(er)
desktop-transcribe-passage-trouve-enregistrement = Avsnitt funnet i opptaket ved { $a }
desktop-transcribe-aucune-transcription-copier = Ingen transkripsjon å kopiere
desktop-transcribe-transcription-copiee = Transkripsjonen er kopiert
desktop-app-supprimer-definitivement-notes = Slette { $a } notater permanent?
desktop-app-supprimer-note = Slette dette notatet?
desktop-app-supprimer-notes = Slette { $a } notater?
desktop-app-notes-restent-30-jours-supprimees = Notatene blir liggende i «Nylig slettet» i 30 dager.
desktop-app-supprimer = Slette «{ $a }»?
desktop-app-dossier-ses-sous-dossiers-note = Mappen, undermappene og { $a } notat(er) flyttes til «Nylig slettet».
desktop-app-deplacer-note-vers = Flytt notatet til …
desktop-app-deplacer-notes-vers = Flytt { $a } notater til …
desktop-app-toutes-notes-supprimees-seront-effacees = Alle slettede notater blir permanent fjernet.
desktop-app-inserer-image = Sett inn et bilde
desktop-app-aucune-note-ouverte = Ingen notat er åpent
desktop-app-insertion-impossible = Kunne ikke sette inn «{ $a }»
desktop-app-importer-encre = Importer til Dowze Note
desktop-app-documents-images = Dokumenter og bilder
desktop-app-inserer-pdf-images-pages = Sett inn en PDF eller bilder som sider
desktop-app-pdf-images = PDF og bilder
desktop-app-page-s = { $a } side(r)
desktop-app-import-note-compiler-avec-fonction = .note-import: bygg med funksjonen legacy-note
desktop-app-conversion-office-compiler-avec-fonction = Office-konvertering: bygg med funksjonen office (krever LibreOffice)
desktop-app-note-importee = Notatet er importert
desktop-app-disposition-paginee-appliquee = Sideoppsett brukt
desktop-app-disposition-sans-pages-appliquee = Oppsett uten sider brukt
desktop-app-tableau-blanc-applique = Tavle brukt
desktop-app-six-niveaux-dossiers-plus = Maks. seks mappenivåer.
desktop-app-deplacement-impossible-boucle-plus-six = Kan ikke flytte (løkke eller mer enn seks nivåer).
desktop-app-rien-verrouille-page = Ingenting er låst på denne siden
desktop-app-element-s-deverrouille-s = { $a } element(er) låst opp
desktop-app-verrouille-clic-droit-page-deverrouiller = Låst — høyreklikk på siden for å låse opp
desktop-engines-exporte = Eksportert: { $a }
desktop-engines-ecriture-impossible = Kunne ikke skrive filen
desktop-audio-exporter-enregistrement = Eksporter opptaket
desktop-learn-conversion-office = Office-konvertering
desktop-learn-documents = Dokumenter
desktop-phase2-autocollant-numero = Klistremerke { $a }
desktop-phase2-couleur-prise = Farge hentet: { $a }
desktop-sys-enregistrement-audio-cours = Lydopptak pågår
desktop-sys-lien-non-reconnu = Ukjent Dowze Note-lenke.
desktop-text-formule-erreur = Formel: { $a }
desktop-app-conversion-erreur = Konvertering: { $a }
desktop-calendar-kind-course = Emne
desktop-calendar-kind-deadline = Frist

# Compte : e-mail et mot de passe (comptes Supabase)
web-account-intro = Én konto for nettstedet og alle Dowze Note-apper.
web-account-name = Navn (valgfritt)
web-account-password = Passord
web-account-sign-in = Logg inn
web-account-create = Opprett konto
web-account-switch-login = Har du konto? Logg inn
web-account-switch-register = Ingen konto? Opprett en

# Étiquettes et barre latérale de la bibliothèque
desktop-library-tags = Tags
desktop-library-edit-tags = Edit tags…
desktop-library-tags-hint = Separate tags with commas.
desktop-library-collapse-sidebar = Collapse sidebar
desktop-library-expand-sidebar = Expand sidebar
desktop-library-resize-sidebar = Resize sidebar
