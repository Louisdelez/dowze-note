# MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.
# Dowze Note — shell texts (Swedish).

## Common
common-ok = OK
common-cancel = Avbryt
common-close = Stäng
common-later = Senare
settings-title = Inställningar

## Sign-in
auth-title = Logga in
auth-intro = Logga in för att synkronisera dina anteckningar och använda Learn, chatten och kalendern.
auth-server = Dowze Note-server
auth-server-missing = Ange först adressen till Dowze Note-servern.
auth-email = E-postadress
auth-send-link = Skicka en inloggningslänk till mig
auth-link-sent = Länken skickades till { $email }: öppna den på den här enheten.
auth-apple = Fortsätt med Apple
auth-or = eller
auth-signing-in = Loggar in…
auth-signed-in = Inloggad som { $email }.
auth-invalid-email = Ogiltig e-postadress.
auth-offline = Servern kan inte nås. Kontrollera anslutningen och serveradressen.
auth-sso-required = Din organisation kräver sin egen inloggning (SSO).
auth-link-expired = Länken har gått ut eller har redan använts. Begär en ny.
auth-not-supported = Servern har inte stöd för den här inloggningsmetoden än.
auth-too-many = För många försök. Försök igen om några minuter.
auth-failed = Inloggningen misslyckades.
auth-apple-failed = Logga in med Apple slutfördes inte.
auth-session-expired = Sessionen har gått ut: logga in igen.

## Account (settings)
account-header = Konto
account-signed-in-as = Inloggad: { $email }
account-signed-out = Inte inloggad
account-sign-in = Logga in…
account-sign-out = Logga ut
account-sign-out-title = Logga ut?
account-sign-out-message = Dina anteckningar finns kvar på den här enheten; synkroniseringen stoppas tills du loggar in igen.
account-delete = Radera konto…
account-delete-title = Radera ditt konto?
account-delete-message = Ditt konto och alla dina data på servern (anteckningar, inspelningar, kopplad prenumeration) raderas permanent efter { $days } dagar. Du loggas ut på alla dina enheter. Under den tiden räcker det att logga in igen för att avbryta. En prenumeration via App Store sägs upp i Apples prenumerationsinställningar.
account-delete-confirm = Radera
account-delete-scheduled = Raderingen är planerad till { $date }.
account-delete-cancel-hint = Logga in igen före det datumet för att avbryta raderingen.
account-delete-cancel = Avbryt raderingen (logga in)…
account-delete-failed = Raderingen kunde inte begäras: { $reason }
account-subscriptions = Hantera prenumeration i App Store

## AI consent
consent-title-learn = Learn använder AI
consent-title-chat = Chatten använder AI
consent-title-syllabus = Kursplaneanalysen använder AI
consent-body = För att kunna svara skickas relevant innehåll (anteckningstext, transkriptioner, din fråga, kursplanen) till vår server och sedan till Anthropic, som bearbetar det för att ta fram svaret. Anthropic använder det inte för att träna sina modeller. Du kan när som helst återkalla samtycket i Inställningar › Konto.
consent-body-minor = AI är avstängd som standard på ditt konto. Om du slår på den skickas relevant innehåll till Anthropic för bearbetning.
consent-accept = Jag godkänner
consent-enable = Slå på AI
consent-decline = Använd inte AI
consent-blocked-minor = AI-funktioner är inte tillgängliga för din åldersgrupp.
consent-blocked-org = Din skola har stängt av AI-funktionerna.
consent-settings = AI-funktioner (Learn, chatt, kursplan)
consent-on = Samtycke givet { $date }
consent-off = Inget samtycke
consent-withdraw = Återkalla samtycke
consent-withdrawn = Samtycket har återkallats: inget innehåll skickas längre till AI.
consent-grant = Ge samtycke…

## Reporting an AI answer
report-button = Rapportera svaret
report-title = Varför rapporterar du det här svaret?
report-reason-inaccurate = Felaktigt eller vilseledande
report-reason-harmful = Skadligt
report-reason-offensive = Stötande
report-reason-sexual = Sexuellt innehåll
report-reason-self-harm = Självskada eller självmord
report-reason-privacy = Integritetsintrång
report-reason-copyright = Upphovsrättsintrång
report-reason-other = Annat
report-comment = Lägg till detaljer (valfritt)
report-send = Skicka
report-thanks = Tack: rapporten har skickats.
report-queued = Rapporten har sparats: den skickas så snart som möjligt.

## Editor and library
editor-assets-loading = { $count ->
    [one] 1 objekt laddas ned…
   *[other] { $count } objekt laddas ned…
}
library-duplicate-remote = Kopian kommer via synkroniseringen.
transcribe-disk-full = Inte tillräckligt med utrymme: { $needed } MB krävs, { $free } MB tillgängligt.
billing-restore-none = Inga köp att återställa.
billing-restore-failed = Köpen kunde inte återställas: { $reason }

## Shell interface (migrated strings, keys ios-<screen>-…)
ios-app-defaut = Standard
ios-app-import-impossible = Importen misslyckades
ios-app-ouvrir-note = Öppna anteckning
ios-app-presentation = Presentation
ios-audio-aucun-enregistrement-cette-note = Inga inspelningar i den här anteckningen.
ios-audio-avancer-10-secondes = Framåt 10 sekunder
ios-audio-exporter-wav = Exportera (WAV)…
ios-audio-lire = Spela upp
ios-audio-masquer-encre-venir = Dölj kommande bläck
ios-audio-montrer-encre-venir = Visa kommande bläck
ios-audio-passer-decompte = Hoppa över nedräkningen
ios-audio-pause = Pausa
ios-audio-reculer-10-secondes = Bakåt 10 sekunder
ios-audio-renommer-enregistrement = Byt namn på inspelning
ios-audio-reprendre = Fortsätt
ios-audio-transcriptions = Transkriptioner…
ios-audio-vitesse = Hastighet
ios-audio-vitesse-lecture = Uppspelningshastighet
ios-billing-abonnement = Prenumeration
ios-billing-abonnement-gere-par-votre-organisation = Prenumerationen hanteras av din organisation: kontakta din administratör.
ios-billing-abonnement-indisponible = Prenumerationen är inte tillgänglig.
ios-billing-abonnement-votre-organisation-n-est = Din organisations prenumeration är inte längre aktiv.
ios-billing-achat-attente-autorisation = Köpet väntar på godkännande.
ios-billing-activation-abonnement = Aktiverar prenumerationen…
ios-billing-actualiser = Uppdatera
ios-billing-code-offre = Erbjudandekod
ios-billing-gere-par-apple = Hanteras av Apple
ios-billing-gerer-abonnement = Hantera prenumeration
ios-billing-ne-se-reinitialise-jamais = , förnyas aldrig
ios-billing-offres = Planer
ios-billing-ouverture-app-store = Öppnar App Store…
ios-billing-plus-tard = Senare
ios-billing-restaurer-achats = Återställ köp
ios-billing-utiliser-code = Lös in en kod
ios-billing-valider = Lös in
ios-billing-verification-achat = Verifierar köpet…
ios-billing-vie = livstid
ios-billing-voir-offres = Visa planer
ios-calendar-acces-calendrier-expire-reconnectez = Kalenderåtkomsten har gått ut: anslut den igen.
ios-calendar-ajout-cours = Lägger till kurs…
ios-calendar-ajouter-cours = Lägg till kurs
ios-calendar-ajouter-url-calendrier = Lägg till en kalender-URL…
ios-calendar-analyse-syllabus-echoue = Analysen av kursplanen misslyckades.
ios-calendar-aucun-evenement-venir = Inga kommande händelser.
ios-calendar-calendrier = Kalender
ios-calendar-calendrier-indisponible = Kalendern är inte tillgänglig.
ios-calendar-chargement-evenements = Läser in händelser…
ios-calendar-compte-connecte-ne-donne-pas = Det anslutna kontot ger inte åtkomst till sin kalender: anslut det igen och markera rutan för kalendern.
ios-calendar-comptes = Konton
ios-calendar-connecte = Ansluten
ios-calendar-connecter-google-agenda = Anslut Google Kalender
ios-calendar-connecter-outlook-microsoft = Anslut Outlook (Microsoft)
ios-calendar-cours = Kurser
ios-calendar-cours-2 = Pågår nu
ios-calendar-deconnecter = Koppla från
ios-calendar-deconnecter-ce-calendrier = Koppla från den här kalendern?
ios-calendar-evenements-ce-compte-ne-seront = Händelser från det här kontot visas inte längre.
ios-calendar-fermer = Stäng
ios-calendar-flux-ics-webcal = ICS- eller webcal-flöde
ios-calendar-ignorer = Ignorera
ios-calendar-importer-syllabus = Importera en kursplan…
ios-calendar-impossible-charger-evenements = Händelserna kunde inte läsas in.
ios-calendar-jour-precedent = Föregående dag
ios-calendar-jour-suivant = Nästa dag
ios-calendar-nom-cours = Kursnamn
ios-calendar-nom-cours-toucher-modifier = Kursnamn (tryck för att redigera)
ios-calendar-ouvre-note-lance-enregistrement = Öppnar anteckningen och startar inspelningen
ios-calendar-pdf-plan-cours = PDF med kursplanen
ios-calendar-pensez-prevenir-participants-avant-enregistrer = Kom ihåg att informera deltagarna innan du spelar in.
ios-calendar-reconnecter = Behöver anslutas igen
ios-calendar-rejoindre-reunion = Anslut till mötet
ios-calendar-sans-acces-agenda = Ingen kalenderåtkomst
ios-calendar-synchronisation = Synkroniserar…
ios-calendar-synchroniser = Synkronisera
ios-calendar-termine = Avslutad
ios-calendar-toucher-retirer = Tryck för att ta bort
ios-calendar-toute-journee = Heldag
ios-calendar-url-calendrier = Kalender-URL
ios-canvas-aucun-format-surface = inget ytformat
ios-canvas-ecrivez-avec-apple-pencil-pincez = Skriv med Apple Pencil. Nyp för att zooma.
ios-canvas-page-note = Anteckningssida
ios-canvas-surface-non-prise-charge = ytan stöds inte
ios-common-ajouter = Lägg till
ios-common-ajouter-page = Lägg till sida
ios-common-annuler = Avbryt
ios-common-application-non-prete = appen är inte redo
ios-common-arreter-enregistrement = Stoppa inspelningen
ios-common-bibliotheque = Bibliotek
ios-common-calendrier = Kalender…
ios-common-desactive = Av
ios-common-dupliquer = Duplicera
ios-common-ecriture = Skrivande
ios-common-enregistrer = Spela in
ios-common-export-impossible = Exporten misslyckades
ios-common-image = Bild
ios-common-inserer = Infoga
ios-common-langue = Språk
ios-common-legal-us = US Legal
ios-common-lettre-us = US Letter
ios-common-ligne = Linjerat
ios-common-modeles = Mallar
ios-common-note-fermee = anteckningen är stängd
ios-common-note-sans-titre = Namnlös anteckning
ios-common-ok = OK
ios-common-ouvrir-nouvelle-fenetre = Öppna i nytt fönster
ios-common-palette = Palett
ios-common-papier = Papper
ios-common-pointille = Prickat
ios-common-quadrille = Rutat
ios-common-reessayer = Försök igen
ios-common-reglages = Inställningar
ios-common-renommer = Byt namn
ios-common-renommer-2 = Byt namn…
ios-common-retirer = Ta bort
ios-common-supprimer = Radera
ios-common-transcriptions = Transkriptioner
ios-common-uni = Blankt
ios-editor-arreter-presentation = Avsluta presentationen
ios-editor-aucun-ecran-externe = Ingen extern skärm
ios-editor-audio-note = Anteckningens ljud…
ios-editor-autocollants = Klistermärken…
ios-editor-autorisez-encre-utiliser-micro-reglages = Tillåt Dowze Note att använda mikrofonen i Inställningar › Integritet.
ios-editor-branchez-ecran-choisissez-recopie-ecran = Anslut en skärm eller välj ”Skärmdubblering” till en AirPlay-TV och försök sedan igen.
ios-editor-cartes-etude = Studiekort…
ios-editor-changer-note = Byt anteckning…
ios-editor-conversion-impossible = Konverteringen misslyckades
ios-editor-disposition = Layout
ios-editor-enregistrement-impossible = Kan inte spela in
ios-editor-enregistrer-fichiers = Spara i Filer
ios-editor-formule = Formel
ios-editor-gestionnaire-pages = Sidhanterare
ios-editor-graphique = Graf…
ios-editor-image-depuis-fichiers = Bild från Filer…
ios-editor-image-encre-depuis-fichiers = Bild → bläck från Filer…
ios-editor-learn-chat = Learn och chatt…
ios-editor-micro-non-autorise = Mikrofonen är inte tillåten
ios-editor-mode-concentration = Fokusläge
ios-editor-modele = Mall…
ios-editor-modeles-page = Sidmallar…
ios-editor-ntb-fichiers = .ntb till Filer…
ios-editor-options-note = Anteckningsalternativ
ios-editor-page-vierge = Tom sida
ios-editor-papier-format = Papper och storlek…
ios-editor-partager-exporter = Dela och exportera
ios-editor-pdf-fichiers = PDF till Filer…
ios-editor-photo = Foto…
ios-editor-photo-encre = Foto → bläck…
ios-editor-photos-pages = Foton som sidor…
ios-editor-presenter-ecran-externe = Presentera på extern skärm
ios-editor-quitter-mode-concentration = Avsluta fokusläge
ios-editor-rechercher-note = Sök i anteckningen…
ios-editor-retablir = Gör om
ios-editor-tableau = Tabell
ios-editor-zone-texte = Textruta
ios-features-aucun-autocollant-selectionnez-encre-puis = Inga klistermärken. Markera bläck och välj sedan ”Spara som klistermärke”.
ios-features-autocollant = Klistermärke
ios-features-autocollants = Klistermärken
ios-features-modele = Mall
ios-features-nouvel-autocollant = Nytt klistermärke
ios-features-nouvelle-page = Ny sida
ios-features-recherche = Sök
ios-features-rechercher = Sök
ios-features-rechercher-note = Sök i anteckningen
ios-files-creation-impossible = kunde inte skapas
ios-files-identifiant-invalide = ogiltig identifierare
ios-files-note-introuvable = anteckningen hittades inte
ios-files-notes-note-ne-sont-pas = .note-filer kan inte importeras på iPad än (funktion för äldre anteckningar).
ios-files-url-sans-chemin = URL utan sökväg
ios-graph-active = På
ios-graph-ajouter-fonction = Lägg till en funktion
ios-graph-axes = Axlar
ios-graph-bornes-x = x-intervall
ios-graph-bornes-y = y-intervall
ios-graph-convertir-aussi-formules = Konvertera även formler
ios-graph-courbes-seules = Endast kurvor
ios-graph-ecriture-manuscrite = Handskrift
ios-graph-exemples-x-2-sin-x = Exempel: x^2, sin(x), y = 2x + 1, g(x) = ln x.
ios-graph-fonction = Funktion
ios-graph-fonctions = Funktioner
ios-graph-graduations = Skalstreck i π
ios-graph-graphique = Graf
ios-graph-indexer-ecriture-recherche = Indexera handskrift för sökning
ios-graph-langue-ecriture = Handskriftens språk
ios-graph-modifier-graphique = Redigera graf
ios-graph-nouvelle-fonction = Ny funktion
ios-graph-placer = Placera
ios-graph-points-remarquables = Viktiga punkter
ios-graph-quadrillage = Rutnät
ios-graph-reconnaissance-indisponible-cet-appareil = Igenkänning är inte tillgänglig på den här enheten.
ios-graph-reconnaissance-utilise-apple-vision-appareil = Igenkänningen använder Apple Vision på enheten. Indexeringen sker när enheten är inaktiv, en sida i taget.
ios-keys-affichage = Visa
ios-learn-actions-mener = Åtgärdspunkter
ios-learn-ajoute-note = , tillagd i anteckningen
ios-learn-annule = Avbrutet
ios-learn-arreter = Stoppa
ios-learn-autoriser = Tillåt
ios-learn-commencer-quiz = Starta quiz
ios-learn-completer-mes-notes = Komplettera mina anteckningar
ios-learn-conversations-precedentes = Tidigare konversationer
ios-learn-discuter-cette-note = Chatta om den här anteckningen
ios-learn-discuter-toutes-mes-notes = Chatta om alla mina anteckningar
ios-learn-ecrire-message = Skriv ett meddelande…
ios-learn-envoyer = Skicka
ios-learn-etudier-cette-note = Studera den här anteckningen
ios-learn-explique-moi = Förklara
ios-learn-fermer-quiz = Stäng quizet
ios-learn-fiches = Studiekort
ios-learn-learn-chat-utilisent-serveur-encre = Learn och chatten använder Dowze Note-servern: logga in under Inställningar › Konto.
ios-learn-message = Meddelande
ios-learn-nouvelle-conversation = Ny konversation
ios-learn-passer = Hoppa över
ios-learn-points-cles = Nyckelpunkter
ios-learn-pret = Klar
ios-learn-question-precedente = Föregående fråga
ios-learn-question-suivante = Nästa fråga
ios-learn-quota-ia-atteint-cette-periode = AI-kvoten har nåtts för den här perioden.
ios-learn-recommencer = Börja om
ios-learn-refuser = Neka
ios-learn-synthese = Sammanfattning
ios-learn-textes-trous = Luckövningar
ios-learn-vous = Du
ios-library-ajouter-aux-favorites = Lägg till i favoriter
ios-library-cette-action-est-irreversible = Det går inte att ångra.
ios-library-corbeille = Papperskorg
ios-library-date-creation = Skapad
ios-library-date-modification = Ändrad
ios-library-deplacer-vers = Flytta till
ios-library-deplier = Visa
ios-library-discuter-mes-notes = Chatta om mina anteckningar…
ios-library-dossiers = Mappar
ios-library-favorite = Favorit
ios-library-favorites = Favoriter
ios-library-grille = Rutnät
ios-library-importer = Importera…
ios-library-impossible-ouvrir-note = Anteckningen kunde inte öppnas
ios-library-liste = Lista
ios-library-mettre-corbeille = Flytta till papperskorgen
ios-library-non-classees = Ej sorterade
ios-library-notes-seront-supprimees-definitivement = Anteckningarna raderas permanent.
ios-library-nouveau-dossier = Ny mapp
ios-library-nouveau-separateur = Ny avdelare
ios-library-nouveau-sujet = Nytt ämne
ios-library-nouveau-sujet-separateur = Nytt ämne eller avdelare
ios-library-nouvelle-note = Ny anteckning
ios-library-ouvrir = Öppna
ios-library-partager-ntb = Dela som .ntb…
ios-library-partager-pdf = Dela som PDF…
ios-library-presentation-tri = Visning och sortering
ios-library-recentes = Senaste
ios-library-rechercher-notes = Sök i anteckningar
ios-library-recuperer = Återställ
ios-library-renommer-dossier = Byt namn på mapp
ios-library-renommer-note = Byt namn på anteckning
ios-library-replier = Dölj
ios-library-retirer-favorites = Ta bort från favoriter
ios-library-sujets = Ämnen
ios-library-supprimees-recemment = Nyligen raderade
ios-library-supprimer = Radera…
ios-library-supprimer-definitivement = Radera permanent?
ios-library-supprimer-definitivement-2 = Radera permanent…
ios-library-supprimer-dossier = Radera mappen?
ios-library-titre = Titel
ios-library-touchez-deux-fois-ouvrir-actions = Dubbeltryck för att öppna. Åtgärder finns i rotorn.
ios-library-trier-par = Sortera efter
ios-library-vider = Töm
ios-library-vider-corbeille = Tömma papperskorgen?
ios-library-vider-corbeille-2 = Töm papperskorgen…
ios-pages-pages = Sidor
ios-pages-pivoter-droite = Rotera åt höger
ios-pages-pivoter-gauche = Rotera åt vänster
ios-pages-signet = , bokmärkt
ios-pages-signet-2 = Bokmärke
ios-pages-supprimer-page = Radera sida
ios-pages-touchez-deux-fois-y-aller = Dubbeltryck för att gå dit.
ios-paper-cette-page = Den här sidan
ios-paper-toutes-pages = Alla sidor
ios-photos-aucun-trait-insere = Inga penndrag infogades.
ios-photos-aucun-trait-reconnu-image = Inga penndrag hittades i bilden.
ios-photos-image-illisible = bilden kan inte läsas
ios-photos-photos-indisponibles = Bilder är inte tillgängliga
ios-photos-selecteur-photos-n-est-pas = Bildväljaren är inte tillgänglig på den här enheten.
ios-services-achats-desactives-cet-appareil = Köp är avstängda på den här enheten.
ios-services-calendrier-synchronise = Kalendern har synkroniserats.
ios-services-connexion-calendrier-impossible = Kalendern kunde inte anslutas.
ios-services-deconnexion-impossible = Det gick inte att koppla från.
ios-services-lien-calendrier-illisible = Kalenderlänken kan inte läsas.
ios-services-produit-indisponible-app-store = Produkten är inte tillgänglig i App Store.
ios-services-rejoindre = Anslut
ios-services-retirez-aussi-acces-encre-votre = Ta även bort Dowze Notes åtkomst i ditt Microsoft-konto.
ios-services-synchronisation-calendrier-echoue = Kalendersynkroniseringen misslyckades.
ios-settings-abonnement = Prenumeration…
ios-settings-apercu-pointe-survol = Förhandsvisning av spetsen vid hovring
ios-settings-apparence = Utseende
ios-settings-clair = Ljust
ios-settings-comme-reglages-systeme = Som systeminställningarna
ios-settings-dessiner-doigt = Rita med fingret
ios-settings-double-tap = Dubbeltryck
ios-settings-exporter-bibliotheque = Exportera biblioteket…
ios-settings-format = Storlek
ios-settings-formes-parfaites-tracer-puis-maintenir = Perfekta former (rita och håll kvar)
ios-settings-gestes = Gester
ios-settings-gomme-temporaire = Tillfälligt suddgummi
ios-settings-importer-notes-pdf-images-cartes = Importera (anteckningar, PDF, bilder, kort, arkiv)…
ios-settings-nouvelles-notes = Nya anteckningar
ios-settings-outil-actuel-gomme = Aktuellt verktyg ↔ suddgummi
ios-settings-outil-actuel-precedent = Aktuellt verktyg ↔ föregående
ios-settings-outil-precedent = Föregående verktyg
ios-settings-outil-precedent-temporaire = Tillfälligt föregående verktyg
ios-settings-palette-couleurs = Färgpalett
ios-settings-prediction-trait = Förutsägelse av penndrag
ios-settings-pression-breve-pencil-pro = Kläm (Pencil Pro)
ios-settings-pression-maintenue = Kläm och håll
ios-settings-propos = Om
ios-settings-reconnaissance-ecriture = Handskriftsigenkänning…
ios-settings-scribble-zones-texte = Scribble i textrutor
ios-settings-sombre = Mörkt
ios-settings-style-outil = Verktygsstil
ios-settings-synchronisation = Synkronisering
ios-settings-synchroniser-maintenant = Synkronisera nu
ios-settings-systeme = System
ios-settings-theme = Tema
ios-settings-toucher-deux-doigts-annuler = Tryck med två fingrar för att ångra
ios-settings-toucher-trois-doigts-retablir = Tryck med tre fingrar för att göra om
ios-share-export = Exportera
ios-share-image-non-inseree = Bilden infogades inte
ios-share-import-cartes = Import av kort
ios-share-import-incomplet = Importen är ofullständig
ios-share-lecture-impossible = Filen kan inte läsas
ios-share-rien-exporter = Inget att exportera.
ios-study-afficher-reponse = Visa svaret
ios-study-ajouter-carte = Lägg till ett kort…
ios-study-aucun-paquet-cette-note = Inga kortlekar i den här anteckningen.
ios-study-cartes-etude = Studiekort
ios-study-creer = Skapa
ios-study-exporter-csv = Exportera som CSV…
ios-study-importer-cartes = Importera kort…
ios-study-nouveau-paquet = Ny kortlek
ios-study-nouveau-paquet-2 = Ny kortlek…
ios-study-recto = Framsida
ios-study-renommer-paquet = Byt namn på kortlek
ios-study-reviser = Repetera
ios-study-revision = Repetition
ios-study-seance-terminee = Passet är klart.
ios-study-suivant = Nästa
ios-study-supprimer-paquet = Radera kortlek
ios-study-terminer = Klar
ios-study-toutes-cartes-jour-sont-revues = Alla dagens kort är repeterade.
ios-study-txt-csv-apkg-3-000 = TXT, CSV eller .apkg (upp till 3 000 kort)
ios-study-verso = Baksida
ios-switcher-aucune-note = Inga anteckningar.
ios-switcher-changer-note = Byt anteckning
ios-switcher-rechercher-note = Sök efter en anteckning
ios-toolbox-bas = Nederkant
ios-toolbox-boite-outils = Verktygslåda
ios-toolbox-droite = Höger
ios-toolbox-gauche = Vänster
ios-toolbox-haut = Överkant
ios-toolbox-position-boite-outils = Verktygslådans position
ios-tools-autre-couleur = Annan färg
ios-tools-autre-couleur-2 = Annan färg…
ios-tools-couleur = Färg
ios-tools-epaisseur = Tjocklek
ios-tools-fixe = Fast
ios-tools-forme = Form
ios-tools-formes = Former
ios-tools-gomme = Suddgummi
ios-tools-lasso-libre = Frihandslasso
ios-tools-mode = Läge
ios-tools-partielle = Delvis
ios-tools-plume = Spets
ios-tools-points = Prickar
ios-tools-rectangle = Rektangel
ios-tools-selection = Markering
ios-tools-stabilisation = Stabilisering
ios-tools-taille = Storlek
ios-tools-texte = Text
ios-tools-tirets = Streck
ios-tools-touchez-page-creer-zone-texte = Tryck på sidan för att skapa en textruta, eller skriv i den med Pencil (Scribble).
ios-tools-trait = Penndrag
ios-tools-trait-entier = Hela penndraget
ios-transcript-actives-pendant-enregistrements = På under inspelningar
ios-transcript-aucun-enregistrement-transcrire = Inga inspelningar att transkribera.
ios-transcript-desactives = Av
ios-transcript-detection-automatique = Automatisk identifiering
ios-transcript-direct = Live
ios-transcript-ecoute = Lyssnar…
ios-transcript-interrompre = Pausa
ios-transcript-langue-parlee = Talat språk
ios-transcript-modeles-sont-telecharges-fois-puis = Modellerna laddas ned en gång, sedan sker transkriberingen på enheten.
ios-transcript-moteur-local-indisponible-transcription-passe = Den lokala motorn är inte tillgänglig: transkriberingen sker via servern.
ios-transcript-sous-titres-direct = Liveundertexter
ios-transcript-telecharger = Ladda ned
ios-transcript-transcription-direct-interrompue = Livetranskriberingen avbröts.
ios-transcript-transcrire = Transkribera
ios-transcript-utiliser-ce-modele = Använd den här modellen
ios-billing-prix-indisponible = pris inte tillgängligt
ios-settings-indisponible = Inte tillgänglig
ios-learn-interrompu = (avbrutet)
ios-learn-recherche-notes = (sökte i dina anteckningar)

## Messages with arguments
ios-learn-note-created = Anteckningen ”{ $title }” har skapats.
ios-calendar-ics-connected = Kalendern { $host } har lagts till.
ios-files-unsupported = Formatet stöds inte: { $name }
ios-files-not-a-note = { $name }: inte en anteckning
ios-features-preview = Förhandsvisning: { $name }
ios-features-find-none = ”{ $query }”: inga träffar.
ios-features-find-count = ”{ $query }”: { $count ->
    [one] 1 träff
   *[other] { $count } träffar
}. ⌘G nästa, ⇧⌘G föregående.
ios-billing-renews = Förnyas automatiskt { $date }
ios-billing-expires = Upphör { $date }
ios-billing-ends = Slutar { $date }
ios-billing-trial-ends = Provperiod: slutar { $date } ({ $days } d)
ios-billing-payment-issue = Uppdatera din betalningsmetod före { $date }
ios-billing-failed = Köpet misslyckades ({ $error }).
ios-billing-welcome = Välkommen till planen { $plan }!
ios-billing-plan = Planen { $plan }
ios-billing-note-limit = Anteckningsgräns · { $used }/{ $limit } anteckningar
ios-billing-resets = , förnyas { $date }
ios-billing-ai-usage = AI-användning · { $percent } %{ $reset }
ios-billing-current = { $price } · nuvarande plan
ios-learn-quota = Planen { $plan } · { $badge }
ios-learn-deck = Kortleken ”{ $name }”: { $count } kort{ $added }
ios-learn-insert = Infoga ”{ $kind }” i anteckningen
ios-learn-quiz-progress = Quiz · { $index }/{ $total }
ios-learn-score = Resultat: { $percent } % ({ $correct } rätt, { $incorrect } fel, { $skipped } överhoppade)
ios-learn-turns = { $count ->
    [one] 1 utbyte
   *[other] { $count } utbyten
}
ios-library-folder-count = { $title }, { $count ->
    [one] 1 anteckning
   *[other] { $count } anteckningar
}
ios-library-folder-delete-notes = { $count ->
    [one] 1 anteckning flyttas
   *[other] { $count } anteckningar flyttas
} till ”Nyligen raderade”.
ios-transcript-speaker = Talare { $n }
ios-study-deck-stats = { $cards } kort · { $new } nya · { $learning } lär sig · { $review } att repetera
ios-graph-range-prompt = { $label } (tomt: automatiskt)
ios-graph-engine = Motor: { $engine }
ios-calendar-in-minutes = Om { $minutes } min
ios-calendar-upcoming = Kommande · { $day }
ios-calendar-connecting = Slutför anslutningen av { $provider } i inloggningsfönstret.
ios-calendar-connect-error = Kunde inte ansluta ({ $reason }).
ios-calendar-ics-link = ICS-länk · { $host }
ios-calendar-last-update = Senast uppdaterad: { $time }
ios-calendar-parsing = Analyserar ”{ $name }”…
ios-settings-about = Dowze Note { $version } — PDF-motor: { $engine }
ios-pages-page = Sida { $n }
ios-audio-recording-in = Spelar in i ”{ $note }”

## Shell logic (dowze-note-ios-core)
ios-a11y-touchez-deux-fois-activer-desactiver = Dubbeltryck för att slå på eller av.
ios-a11y-outil-actif-touchez-deux-fois = Aktivt verktyg. Dubbeltryck för att justera stilen.
ios-a11y-outil-actif = Aktivt verktyg.
ios-a11y-touchez-deux-fois-choisir-cet = Dubbeltryck för att välja det här verktyget.
ios-a11y-note-sans-titre = Namnlös anteckning
ios-a11y-encre-noire = Bläcksvart
ios-a11y-ardoise = Skiffer
ios-a11y-sarcelle = Blågrön
ios-a11y-bleu = Blå
ios-a11y-violet = Lila
ios-a11y-framboise = Hallon
ios-a11y-rouge = Röd
ios-a11y-orange = Orange
ios-a11y-jaune = Gul
ios-a11y-vert = Grön
ios-a11y-brun = Brun
ios-a11y-blanc = Vit
ios-bar-enregistrement = Spelar in
ios-bar-pause = Pausad
ios-bar-ecriture = Sparar…
ios-menu-appliquer-rognage = Beskär
ios-menu-image-entiere = Hela bilden
ios-menu-annuler = Avbryt
ios-menu-coller = Klistra in
ios-menu-deverrouiller-page = Lås upp sidan
ios-menu-couper = Klipp ut
ios-menu-copier = Kopiera
ios-menu-dupliquer = Duplicera
ios-menu-couleur = Färg
ios-menu-grouper = Gruppera
ios-menu-degrouper = Dela upp grupp
ios-menu-ordre = Ordna
ios-menu-premier-plan = Placera längst fram
ios-menu-avancer = Flytta framåt
ios-menu-reculer = Flytta bakåt
ios-menu-arriere-plan = Placera längst bak
ios-menu-verrouiller = Lås
ios-menu-enregistrer-comme-autocollant = Spara som klistermärke…
ios-menu-modifier-graphique = Redigera graf…
ios-menu-convertir = Konvertera
ios-menu-texte = Till text
ios-menu-formule-latex = Till formel (LaTeX)
ios-menu-graphique = Till graf
ios-menu-rogner = Beskär
ios-menu-pivoter-gauche = Rotera åt vänster
ios-menu-pivoter-droite = Rotera åt höger
ios-menu-miroir-horizontal = Spegelvänd horisontellt
ios-menu-miroir-vertical = Spegelvänd vertikalt
ios-menu-supprimer = Radera
ios-export-note-encre-ntb = Dowze Note-anteckning (.ntb)
ios-export-texte-enrichi-rtf = Formaterad text (RTF)
ios-export-texte-brut = Ren text
ios-export-images-png-pages = PNG-bilder (sidor)
ios-export-images-jpeg-pages = JPEG-bilder (sidor)
ios-graph-minimum-doit-etre-inferieur-maximum = Minimum måste vara mindre än maximum.
ios-graph-automatique = Automatiskt
ios-graph-saisissez-expression-par-exemple-x = Ange ett uttryck, till exempel x^2 eller sin(x).
ios-graph-deux-fonctions-plus-par-graphique = Högst två funktioner per graf.
ios-paywall-fonction-offre-superieure = Funktion i högre plan
ios-paywall-cette-fonction-n-est-pas = Funktionen ingår inte i din plan.
ios-paywall-quota-atteint = Kvoten har nåtts
ios-paywall-vous-avez-utilise-tout-quota = Du har använt hela kvoten för den här perioden.
ios-paywall-contactez-administrateur-votre-organisation = Kontakta administratören för din organisation.
ios-reminder-evenement = Händelse
ios-reminder-commence-maintenant-touchez-enregistrer-prendre = Börjar nu — tryck på ”Spela in” för att anteckna.
ios-reminder-commence-1-minute = Börjar om 1 minut.
ios-shortcut-nouvelle-note = Ny anteckning
ios-shortcut-nouvelle-note-depuis-modele = Ny anteckning från mall
ios-shortcut-nouvelle-fenetre = Nytt fönster
ios-shortcut-reglages = Inställningar
ios-shortcut-afficher-masquer-bibliotheque = Visa eller dölj biblioteket
ios-shortcut-aide = Hjälp
ios-shortcut-rechercher = Sök
ios-shortcut-resultat-suivant = Nästa resultat
ios-shortcut-resultat-precedent = Föregående resultat
ios-shortcut-dupliquer = Duplicera
ios-shortcut-mettre-corbeille = Flytta till papperskorgen
ios-shortcut-annuler = Ångra
ios-shortcut-retablir = Gör om
ios-shortcut-imprimer = Skriv ut
ios-shortcut-partager = Dela
ios-shortcut-gestionnaire-pages = Sidhanterare
ios-shortcut-selecteur-notes = Anteckningsväljare
ios-shortcut-mode-concentration = Fokusläge
ios-shortcut-mode-nuit = Nattläge
ios-shortcut-zoom-100 = Zoom 100 %
ios-shortcut-zoom-avant = Zooma in
ios-shortcut-zoom-arriere = Zooma ut
ios-shortcut-page-precedente = Föregående sida
ios-shortcut-page-suivante = Nästa sida
ios-shortcut-vue-suivante = Nästa vy
ios-shortcut-vue-precedente = Föregående vy
ios-shortcut-zone-texte = Textruta
ios-shortcut-photo = Foto
ios-shortcut-maths = Matte
ios-shortcut-graphe = Graf
ios-shortcut-audio-10-s = Ljud −10 s
ios-shortcut-audio-10-s-2 = Ljud +10 s
ios-shortcut-enregistrer = Spela in
ios-shortcut-fermer = Stäng
ios-shortcut-copier = Kopiera
ios-shortcut-couper = Klipp ut
ios-shortcut-coller = Klistra in
ios-shortcut-tout-selectionner = Markera allt
ios-shortcut-supprimer-selection = Radera markering
ios-shortcut-gras = Fet
ios-shortcut-italique = Kursiv
ios-shortcut-souligne = Understruken
ios-shortcut-augmenter-retrait = Öka indrag
ios-shortcut-diminuer-retrait = Minska indrag
ios-shortcut-terminer-saisie = Avsluta redigering
ios-shortcut-supprimer = Radera
ios-shortcut-outil-1 = Verktyg 1
ios-shortcut-outil-2 = Verktyg 2
ios-shortcut-outil-3 = Verktyg 3
ios-shortcut-outil-4 = Verktyg 4
ios-shortcut-outil-5 = Verktyg 5
ios-shortcut-outil-6 = Verktyg 6
ios-shortcut-outil-7 = Verktyg 7
ios-shortcut-outil-8 = Verktyg 8
ios-shortcut-outil-9 = Verktyg 9
ios-store-transaction-sans-identifiant = transaktion utan identifierare
ios-store-achat-refuse-par-app-store = köpet avvisades av App Store
ios-study-revoir = Igen
ios-study-difficile = Svårt
ios-study-bien = Bra
ios-study-facile = Lätt
ios-sync-adresse-doit-commencer-par-ws = Adressen måste börja med ws:// eller wss://
ios-sync-adresse-incomplete = Ofullständig adress
ios-sync-desactivee-vos-notes-restent-cet = Av — dina anteckningar stannar på den här enheten.
ios-transcript-file-attente = I kö
ios-transcript-chargement-modele = Läser in modellen…
ios-transcript-prete = Klar
ios-transcript-aucune-parole-detectee = Inget tal upptäcktes
ios-transcript-echec = Misslyckades
ios-transcript-annulee = Avbruten
ios-transcript-pas-encore-transcrit = Inte transkriberad än
ios-transcript-model-ready = klar
ios-transcript-model-failed = misslyckades
ios-transcript-model-to-download = att ladda ned

## Shell logic: messages with arguments
ios-paywall-note-limit-title = Anteckningsgränsen har nåtts
ios-paywall-note-limit = Din plan tillåter { $limit } anteckningar.
ios-paywall-recover-title = Kan inte återställa
ios-paywall-recover = Din plan tillåter { $limit } anteckningar: frigör utrymme eller byt plan.
ios-paywall-history-title = Begränsad historik
ios-paywall-history = Din plan sparar { $days } dagars historik.
ios-paywall-cards-title = Kortgräns
ios-paywall-cards = Du kan importera { $remaining } kort till.
ios-reminder-starts-in = Börjar om { $minutes } minuter.
ios-transcript-downloading-model = Laddar ned modellen… { $pct } %
ios-transcript-transcribing = Transkriberar… { $pct } %
ios-transcript-failed-reason = Misslyckades: { $error }
ios-transcript-model-paused = pausad vid { $pct } %
ios-transcript-model-downloading = laddas ned… { $pct } %
ios-transcript-model-line = { $id } — { $size } MB, { $state }
ios-a11y-page-zoom = Sida { $page } av { $pages }, zoom { $zoom } %
ios-a11y-favorite = favorit
ios-a11y-color-hex = Färg #{ $hex }
ios-sync-pending = { $count ->
    [one] 1 väntande ändring
   *[other] { $count } väntande ändringar
}
ios-sync-peers = { $count ->
    [one] 1 enhet ansluten
   *[other] { $count } enheter anslutna
}
ios-graph-two-numbers = ”{ $input }”: två tal förväntas, till exempel −10, 10

## Webbskal (apps/dowze-note-web), nycklar `web-<module>-…` ; tillagda 14 november 2026.

# web : account
web-account-connexion-impossible = Inloggningen misslyckades
web-account-lien-ne-correspond-demande = Länken matchar ingen inloggningsbegäran från den här webbläsaren.
web-account-connecte-bibliotheque-compte-arrive = Inloggad på { $server } ({ $email }): ditt kontobibliotek kommer via synkroniseringen.
web-account-jeton-absent = token saknas
web-account-appareil-non-enregistre = enheten är inte registrerad
web-account-deconnecte-notes-restent-cet = Utloggad: dina anteckningar finns kvar på den här enheten.

# web : audio
web-audio-audio-non-disponible-version = Ljud är inte tillgängligt i den här versionen.
web-audio-enregistrement-impossible = Inspelningen misslyckades
web-audio-micro-indisponible = Mikrofonen är inte tillgänglig: { $e }
web-audio-audio = Ljud
web-audio-enregistrement-cours-autre-note = Inspelning pågår i en annan anteckning
web-audio-depart = Startar om { $countdown }
web-audio-reprendre-enregistrement = Återuppta inspelningen
web-audio-mettre-enregistrement-pause = Pausa inspelningen
web-audio-arreter = Stoppa
web-audio-reculer-10-secondes = Bakåt 10 sekunder
web-audio-pause = Paus
web-audio-lire = Spela upp
web-audio-avancer-10-secondes = Framåt 10 sekunder
web-audio-position-lecture = Uppspelningsposition
web-audio-vitesse-lecture = Uppspelningshastighet
web-audio-pendant-lecture-encre-ecrite = Under uppspelning tonas bläck som skrivits senare ned eller döljs
web-audio-encre-venir-masquee = Kommande bläck dolt
web-audio-encre-venir-attenuee = Kommande bläck nedtonat
web-audio-enregistrements = Inspelningar
web-audio-nouvel-enregistrement = Ny inspelning
web-audio-lire-2 = Spela upp { $name }
web-audio-nom-enregistrement = Inspelningens namn
web-audio-exporter-ogg = Exportera (Ogg)
web-audio-exporter-ogg-2 = Exportera { $name } som Ogg
web-audio-exporter-wav = Exportera (WAV)
web-audio-exporter-wav-2 = Exportera { $name } som WAV
web-audio-transcrire = Transkribera
web-audio-transcrire-2 = Transkribera { $name }
web-audio-supprimer = Radera { $name }

# web : billing
web-billing-contactez-administrateur-organisation = Kontakta din organisations administratör.
web-billing-fonction-desactivee-organisation = Funktionen har inaktiverats av din organisation.
web-billing-limite-notes-atteinte = Gränsen för anteckningar har nåtts
web-billing-offre-permet-notes-vous =
    Din plan tillåter { $limit ->
        [one] { $limit } anteckning
       *[other] { $limit } anteckningar
    }: du kan skapa { $allowed } till.
web-billing-offre-permet-notes-passez =
    Din plan tillåter { $limit ->
        [one] { $limit } anteckning
       *[other] { $limit } anteckningar
    }. Uppgradera för att skapa fler.
web-billing-restauration-impossible = Återställningen misslyckades
web-billing-offre-permet-notes =
    Din plan tillåter { $limit ->
        [one] { $limit } anteckning
       *[other] { $limit } anteckningar
    }.
web-billing-fonction-offre-superieure = Funktion i högre plan
web-billing-chat-avec-notes-fait = Chatt med dina anteckningar ingår i den högre planen.
web-billing-syntheses-ia-font-partie = AI-sammanfattningar ingår i den högre planen.
web-billing-quiz-fiches-ia-font = AI-quiz och studiekort ingår i den högre planen.
web-billing-transcription-fait-partie-offre = Transkription ingår i den högre planen.
web-billing-conversion-maths-fait-partie = Matematikkonvertering ingår i den högre planen.
web-billing-fonction-fait-partie-offre = Den här funktionen ({ $c }) ingår i den högre planen.
web-billing-quota-atteint = Kvoten har nåtts
web-billing-vous-avez-utilise-tout = Du har förbrukat hela kvoten i gratisplanen.
web-billing-quota-se-reinitialise = Kvoten återställs den { $v0 }.
web-billing-quota-epuise-periode = Kvoten är förbrukad för den här perioden.
web-billing-historique-limite = Begränsad historik
web-billing-offre-garde-jours-historique =
    Din plan sparar { $unlocked_days ->
        [one] { $unlocked_days } dags historik
       *[other] { $unlocked_days } dagars historik
    }.
web-billing-limite-cartes = Kortgräns
web-billing-vous-pouvez-encore-importer =
    Du kan importera { $remaining ->
        [one] { $remaining } kort
       *[other] { $remaining } kort
    } till.
web-billing-fermer = Stäng
web-billing-organisation-gere-abonnement-contactez = Din organisation hanterar din prenumeration: kontakta dess administratör.
web-billing-compris = Uppfattat
web-billing-passer = Uppgradera till { $plan }
web-billing-voir-offres = Visa planer
web-billing-renouvellement-automatique = Förnyas automatiskt den { $v0 }
web-billing-expire = Upphör den { $v0 }
web-billing-se-termine = Slutar den { $v0 }
web-billing-essai-se-termine-j = Provperiod: slutar den { $v0 } ({ $days_left } d)
web-billing-paiement-refuse-mettez-jour = Betalningen nekades: uppdatera betalningsmetoden före { $v0 }
web-billing-ouverture-paiement = Öppnar kassan…
web-billing-activation-abonnement = Aktiverar prenumerationen…
web-billing-paiement-attente = Betalning väntar
web-billing-achat-impossible = Köpet misslyckades ({ $error })
web-billing-abonnement-actif-merci = { $plan }-prenumerationen är aktiv. Tack!
web-billing-abonnement = Prenumeration
web-billing-payant = Betald
web-billing-gerer-abonnement = Hantera prenumeration
web-billing-utilisation-ia = AI-användning · { $percent } %
web-billing-code-cadeau-ou-promotionnel = Present- eller kampanjkod
web-billing-utiliser = Lös in
web-billing-actualiser = Uppdatera

# web : calendar
web-calendar-calendrier-synchronise = Kalendern har synkroniserats.
web-calendar-synchronisation-calendrier-impossible = Kalendersynkroniseringen misslyckades.
web-calendar-deconnexion-impossible-reessayez = Frånkopplingen misslyckades: försök igen.
web-calendar-lien-calendrier-refuse = Kalenderlänken avvisades ({ $v0 }).
web-calendar-calendrier-ajoute = Kalendern { $v0 } har lagts till.
web-calendar-connexion-calendrier-impossible = Det gick inte att ansluta kalendern.
web-calendar-pensez-aussi-retirer-acces = Kom också ihåg att ta bort Dowze Notes åtkomst i ditt Microsoft-konto.
web-calendar-min-ouvrez-encre-prendre = Om { $minutes_until_start } min · öppna Dowze Note för att anteckna
web-calendar-maintenant-ouvrez-encre-prendre = Nu · öppna Dowze Note för att anteckna
web-calendar-commande-illisible = oläsligt kommando: { $e }
web-calendar-toute-journee = Hela dagen
web-calendar-cours = Pågår
web-calendar-bientot = Snart
web-calendar-termine = Avslutat
web-calendar-ouvrir-note = Öppna anteckning
web-calendar-enregistrer = Spela in
web-calendar-prendre-notes = Anteckna
web-calendar-rejoindre = Anslut
web-calendar-rappel-active = Påminnelse på
web-calendar-rappel-desactive = Påminnelse av
web-calendar-rappel-avant-evenement = Påminnelse före händelsen
web-calendar-venir = Kommande
web-calendar-calendrier = Kalender
web-calendar-connectez-calendrier-retrouver-cours = Anslut din kalender för att se dina lektioner och möten här, med en anteckning redo för var och en.
web-calendar-connecter-calendrier = Anslut en kalender
web-calendar-je-ai-calendrier = Jag har ingen kalender
web-calendar-ajoutez-cours-main-ou = Lägg till dina kurser manuellt eller importera en kursplan från kalendern.
web-calendar-chargement-evenements = Läser in händelser…
web-calendar-encre-acces-agenda-reconnectez = Dowze Note kommer inte åt din kalender: anslut den igen och tillåt läsning.
web-calendar-connexion-calendrier-expire = Kalenderanslutningen har gått ut.
web-calendar-reconnecter = Anslut igen
web-calendar-evenements-indisponibles = Händelserna är inte tillgängliga.
web-calendar-reessayer = Försök igen
web-calendar-rien-prevu-prochains-jours = Inget planerat de närmaste dagarna.
web-calendar-min = Om { $minutes_until_start } min
web-calendar-maintenant = Nu
web-calendar-rappel = Påminnelse
web-calendar-ignorer-rappel = Avvisa påminnelsen
web-calendar-demandez-accord-participants-avant = Be deltagarna om samtycke innan du spelar in.
web-calendar-ne-plus-prevenir = Påminn mig inte igen
web-calendar-recevoir-aussi-notification-systeme = Få även en systemavisering
web-calendar-synchronisation = Synkroniserar…
web-calendar-synchroniser = Synkronisera
web-calendar-journee = Dag
web-calendar-jour-precedent = Föregående dag
web-calendar-jour-suivant = Nästa dag
web-calendar-plus-evenements-aujourd-hui = Inga fler händelser i dag.
web-calendar-aucun-evenement-jour = Inga händelser den dagen.
web-calendar-sources-evenements = Källor och händelser
web-calendar-sources = Källor
web-calendar-connectez-vous-compte-encre = Logga in på ett Dowze Note-konto (Inställningar → Konto) för att länka Google Kalender eller Outlook.
web-calendar-deconnecter = Koppla från
web-calendar-connexion = Ansluter…
web-calendar-acces-agenda-refuse = Åtkomst till kalendern nekades.
web-calendar-connexion-impossible = Anslutningen misslyckades.
web-calendar-google-agenda = Google Kalender
web-calendar-outlook = Outlook
web-calendar-retirer = Ta bort
web-calendar-lien-calendrier-ics = ICS-kalenderlänk
web-calendar-ajouter = Lägg till
web-calendar-ajouter-evenement = Lägg till en händelse
web-calendar-nom-cours-reunion = Namn (lektion, möte…)
web-calendar-nom-evenement = Händelsens namn
web-calendar-date = Datum
web-calendar-heure = Tid
web-calendar-chaque-semaine = {" "}Varje vecka
web-calendar-syllabus = Kursplan
web-calendar-analyse-syllabus = Analyserar din kursplan…
web-calendar-ajout-cours = Lägger till kursen…
web-calendar-echec-analyse-syllabus = Analysen av kursplanen misslyckades
web-calendar-importez-syllabus-cours-pdf = Importera en kursplan (PDF): Dowze Note föreslår lektioner och prov att lägga till.
web-calendar-importer-syllabus = Importera en kursplan…
web-calendar-cours-2 = Kurser
web-calendar-exporter-seances-ics = Exportera lektioner (ICS)
web-calendar-nom-cours = Kursens namn
web-calendar-ajouter-cours = Lägg till kursen
web-calendar-annuler = Avbryt

# web : canvas
web-canvas-surface-non-configurable = ytan kan inte konfigureras

# web : capture
web-capture-webaudio-indisponible = WebAudio är inte tillgängligt

# web : core
web-core-identifiant-invalide = ogiltig identifierare
web-core-ouverture-impossible = Kan inte öppna
web-core-encre-ouverte-ecriture-autre = Dowze Note är öppet för redigering i en annan flik.
web-core-creation-impossible = Kan inte skapa
web-core-note-placee-supprimees-recemment = Anteckningen har flyttats till Nyligen raderade.
web-core-notes-placees-supprimees-recemment =
    { $n ->
        [one] { $n } anteckning har flyttats
       *[other] { $n } anteckningar har flyttats
    } till Nyligen raderade.
web-core-suppression-impossible = Kan inte radera

# web : io
web-io-import = Importerar ”{ $name }” ({ $v1 }/{ $n })…
web-io-import-2 = Importerar ”{ $name }”…
web-io-import-incomplet = Importen är ofullständig
web-io-importe = Importerat: { $v0 }
web-io-fichiers-importes =
    { $len ->
        [one] { $len } fil har importerats
       *[other] { $len } filer har importerats
    }.
web-io-documents-ne-peuvent-encore = dokument kan inte läggas på en whiteboard än; importera det till en ny anteckning
web-io-pages-ajoutees =
    { $name } ({ $n ->
        [one] { $n } sida tillagd
       *[other] { $n } sidor tillagda
    })
web-io-note-ios-illisible = Oläslig iOS-anteckning: { $e }
web-io-image-illisible-png-jpeg = oläslig bild (PNG, JPEG, GIF eller WebP)
web-io-aucune-note-ouverte = ingen anteckning öppen
web-io-format-non-pris-charge = formatet stöds inte (PDF, bilder, .ntb, .note)
web-io-files = Filer
web-io-note = Anteckning
web-io-format-non-pris-charge-2 = formatet stöds inte
web-io-export = Exporterar…
web-io-exporte = Exporterat: { $v0 }
web-io-fichiers-exportes =
    { $n ->
        [one] { $n } fil har exporterats
       *[other] { $n } filer har exporterats
    }
web-io-export-impossible = Exporten misslyckades
web-io-note-exportee = Anteckningen har exporterats.
web-io-notes-exportees =
    { $len ->
        [one] { $len } anteckning har exporterats
       *[other] { $len } anteckningar har exporterats
    }.
web-io-export-incomplet = Exporten är ofullständig
web-io-impression-impossible = Kan inte skriva ut
web-io-archive-bibliotheque = Biblioteksarkiv…
web-io-archive-exportee-ko = Arkivet har exporterats ({ $v0 } kB)
web-io-archive-impossible = Arkiveringen misslyckades
web-io-restauration = Återställer…
web-io-bibliotheque-restauree-note-deja =
    Biblioteket har återställts: { $restored ->
        [one] { $restored } anteckning
       *[other] { $restored } anteckningar
    }, { $skipped } fanns redan

# web : learn
web-learn-note-ouverte = Anteckningen har öppnats
web-learn-note-inconnue = Okänd anteckning
web-learn-enregistrement-demarre = Inspelningen har startat
web-learn-learn-ouvert = Learn har öppnats
web-learn-outil-indisponible-web = Verktyget { $other } är inte tillgängligt på webben
web-learn-note-creee-elle-arrive = Anteckningen ”{ $title }” har skapats: den kommer via synkroniseringen.
web-learn-aucun-resultat-inserer = Inget resultat att infoga.
web-learn-note-change-depuis-demande = Anteckningen har ändrats sedan begäran: kör ”Komplettera mina anteckningar” igen.
web-learn-regenerer = Generera igen
web-learn-generer = Generera
web-learn-ajoute-note = Tillagd i anteckningen.
web-learn-inserer-note = Infoga i anteckningen
web-learn-bonnes-reponses-erreurs-passees =
    { $correct } rätt, { $incorrect } fel, { $skipped ->
        [one] { $skipped } överhoppad
       *[other] { $skipped } överhoppade
    }.
web-learn-recommencer = Börja om
web-learn-question = Fråga { $v0 } av { $total }
web-learn-precedente = Föregående
web-learn-passer = Hoppa över
web-learn-explication = Förklarar…
web-learn-terminer = Avsluta
web-learn-suivante = Nästa
web-learn-quiz-choix-multiples-contenu = Ett flervalsquiz om anteckningens innehåll.
web-learn-nouveau-quiz = Nytt quiz
web-learn-creer-quiz = Skapa ett quiz
web-learn-commencer-questions =
    Starta ({ $n ->
        [one] { $n } fråga
       *[other] { $n } frågor
    })
web-learn-portee-discussion = Chattens omfattning
web-learn-note = Den här anteckningen
web-learn-toutes-notes = Alla anteckningar
web-learn-discussions-precedentes = Tidigare konversationer
web-learn-discussions = Konversationer…
web-learn-historique = Historik
web-learn-posez-question-notes-assistant = Ställ en fråga om dina anteckningar: assistenten hänvisar till anteckningarna den använder och ber om ditt godkännande innan den agerar.
web-learn-recherche-notes = Söker i dina anteckningar
web-learn-autoriser = Tillåt
web-learn-refuser = Neka
web-learn-note-citee = Citerad anteckning
web-learn-quota-messages-atteint = Meddelandekvoten har nåtts
web-learn-question-2 = Din fråga…
web-learn-message = Meddelande
web-learn-envoyer = Skicka
web-learn-learn = Learn
web-learn-utilisation-ia = AI-användning
web-learn-fermer-learn = Stäng Learn
web-learn-chargement-learn = Läser in Learn…
web-learn-learn-chat-passent-serveur = Learn och chatten går via Dowze Note-servern: logga in (Inställningar → Konto).
web-learn-se-connecter = Logga in
web-learn-synthese = Sammanfattning
web-learn-quiz = Quiz
web-learn-fiches = Studiekort
web-learn-chat = Chatt
web-learn-points-cles = Nyckelpunkter
web-learn-actions = Åtgärdspunkter
web-learn-completer-mes-notes = Komplettera mina anteckningar
web-learn-fiches-question-reponse-tirees = Studiekort med fråga och svar hämtade från anteckningen, tillagda bland dess studiekort.
web-learn-fiches-2 =
    { $card_count ->
        [one] { $card_count } studiekort
       *[other] { $card_count } studiekort
    } i ”{ $deck_name }”
web-learn-cours-synchronisation = {" "}(synkroniseras)
web-learn-reviser = Repetera
web-learn-creer-fiches = Skapa studiekort

# web : pdfimport
web-pdfimport-pdf-illisible = Oläslig PDF: { $e }
web-pdfimport-pdf-illisible-aucune-page = Oläslig PDF: inga sidor
web-pdfimport-modele-inconnu = okänd mall
web-pdfimport-modele-vide = tom mall
web-pdfimport-page-inconnue = okänd sida
web-pdfimport-pages-ajoutees =
    { $n ->
        [one] { $n } sida har lagts till
       *[other] { $n } sidor har lagts till
    } ({ $file_name }).
web-pdfimport-insertion-impossible = Infogningen misslyckades: { $e }

# web : pdfworker
web-pdfworker-worker-pdf-indisponible = PDF-workern är inte tillgänglig
web-pdfworker-worker-pdf-interrompu = PDF-workern avbröts
web-pdfworker-apercu-vide = tom förhandsvisning
web-pdfworker-stockage-indisponible = lagringen är inte tillgänglig
web-pdfworker-document-pdf-absent = PDF-dokumentet saknas
web-pdfworker-page-vide = tom sida

# web : persist
web-persist-echec-requete-indexeddb = IndexedDB-begäran misslyckades
web-persist-transaction-indexeddb-echec = IndexedDB-transaktionen misslyckades
web-persist-transaction-indexeddb-annulee-quota = IndexedDB-transaktionen avbröts (kvot?)
web-persist-indexeddb-indisponible = IndexedDB är inte tillgängligt

# web : present
web-present-presentation-impossible = Kan inte presentera
web-present-navigateur-bloque-fenetre-presentation = Webbläsaren blockerade presentationsfönstret (popup-fönster).
web-present-presentation-deplacez-fenetre-autre = Presentation: flytta fönstret till den andra skärmen (Esc för att avsluta).
web-present-presentation-autre-ecran-echap = Presenterar på den andra skärmen (Esc för att avsluta).
web-present-presentation-seul-ecran-detecte = Presentation: endast en skärm hittades; fönstret stannar här.
web-present-document = inget dokument
web-present-encre-presentation = Dowze Note — presentation
web-present-body = ingen body

# web : recognize
web-recognize-worker-reconnaissance-indisponible = igenkänningsworkern är inte tillgänglig
web-recognize-worker-interrompu = workern avbröts
web-recognize-formule-non-lue = formeln lästes inte
web-recognize-selection-ne-contient-ecriture = Markeringen innehåller ingen handskrift
web-recognize-conversion-maths-serveur-connectez = Matematikkonvertering via servern: logga in (Inställningar → Konto) eller aktivera den lokala modellen (Inställningar → Handskrift och ritning).
web-recognize-conversion-impossible = konverteringen misslyckades
web-recognize-rien-ete-reconnu = Inget kändes igen
web-recognize-ecriture-convertie-texte = Handskriften har konverterats till text.
web-recognize-formule-convertie-latex-modifiable = Formeln har konverterats (redigerbar LaTeX).
web-recognize-graphique-cree = Grafen har skapats.
web-recognize-texte-reconnu-page-il =
    Text igenkänd på { $n ->
        [one] { $n } sida
       *[other] { $n } sidor
    }: den är nu sökbar.
web-recognize-image-absente = bild saknas
web-recognize-reconnaissance-ecriture = Handskriftsigenkänning
web-recognize-convertir-ecriture-texte-chercher = Konvertera handskrift till text, sök i handskrift och skannade PDF:er. Öppna PP-OCRv5-modeller körs i webbläsaren (≈ 21 MB, laddas ned en gång).
web-recognize-langue-ecriture = Handskriftens språk
web-recognize-recherche-ecriture = Sökning i handskrift
web-recognize-pages-reconnues-repos-fois = Sidor känns igen vid inaktivitet, en i taget.
web-recognize-modeles-presents-cet-appareil = Modellerna finns på den här enheten.
web-recognize-modele-ecriture-present-detecteur = Handskriftsmodellen finns; detektorn (OCR) behöver fortfarande laddas ned.
web-recognize-modeles-non-telecharges = Modellerna har inte laddats ned.
web-recognize-telechargement-mo-fichiers =
    Laddar ned… { $v0 } MB ({ $files ->
        [one] { $files } fil
       *[other] { $files } filer
    })
web-recognize-telechargement-impossible = Nedladdningen misslyckades: { $e }
web-recognize-telecharger-21-mo = Ladda ned (≈ 21 MB)
web-recognize-conversion-maths-appareil = Matematikkonvertering på enheten
web-recognize-modele-pix2text-120-mo = Pix2Text-modell (≈ 120 MB). Annars läses formeln av Dowze Note-servern (konto krävs).
web-recognize-modele-maths-indisponible = Matematikmodellen är inte tillgänglig: { $e }
web-recognize-telechargement-modele-reconnaissance-mo = Laddar ned igenkänningsmodellen… { $v0 } MB
web-recognize-reconnaissance = Känner igen…
web-recognize-bornes-ecrivez-min-max = Intervall ”{ $s }”: skriv ”min ; max”
web-recognize-ecrivez-moins-fonction-exemple = Skriv minst en funktion (till exempel ”x^2” eller ”y = sin x”).
web-recognize-deux-fonctions-plus = Högst två funktioner.
web-recognize-modifier-graphique = Redigera graf
web-recognize-graphique = Graf
web-recognize-fonction = Funktion
web-recognize-seconde-fonction-facultative = Andra funktion (valfri)
web-recognize-g-x-sin-x = g(x) = sin x
web-recognize-quadrillage = {" "}Rutnät
web-recognize-points-remarquables = {" "}Viktiga punkter
web-recognize-graduations = {" "}Skalstreck i π
web-recognize-placer = Placera

# web : services
web-services-services-indisponibles-module-non = Tjänsterna är inte tillgängliga (modulen har inte lästs in).
web-services-module-services-non-charge = tjänstemodulen har inte lästs in

# web : text
web-text-occupe = upptagen
web-text-lien-non-pris-charge = Länken stöds inte.

# web : transcribe
web-transcribe-aucune-parole-detectee = Inget tal upptäcktes
web-transcribe-audio-illisible-serveur = Ljudet kan inte läsas av servern
web-transcribe-quota-transcription-epuise = Transkriptionskvoten är förbrukad
web-transcribe-serveur-pu-transcrire-cet = Servern kunde inte transkribera den här inspelningen
web-transcribe-serveur-occupe-reessayez-plus = Servern är upptagen: försök igen senare
web-transcribe-echec-transcription = Transkriptionen misslyckades
web-transcribe-echec-transcription-2 = Transkriptionen misslyckades ({ $c })
web-transcribe-serveur-injoignable = Servern kan inte nås
web-transcribe-note-absente-serveur-attendez = Anteckningen finns inte på servern än: vänta tills synkroniseringen är klar
web-transcribe-erreur-serveur = Serverfel ({ $status })
web-transcribe-connectez-vous-compte-encre = Logga in på ett Dowze Note-konto (Inställningar → Konto) för att transkribera med servern.
web-transcribe-audio-enregistrement-introuvable-cet = Inspelningens ljud hittades inte på den här enheten.
web-transcribe-compte-deconnecte = Kontot är utloggat
web-transcribe-reponse-serveur-illisible = Oläsligt svar från servern
web-transcribe-delai-depasse = Tidsgränsen överskreds
web-transcribe-transcription-terminee-aucune-parole = Transkriptionen är klar: inget tal upptäcktes.
web-transcribe-transcription-terminee-segments =
    Transkriptionen är klar ({ $n ->
        [one] { $n } segment
       *[other] { $n } segment
    }).
web-transcribe-transcription-copiee = Transkriptionen har kopierats.
web-transcribe-transcriptions = Transkriptioner
web-transcribe-transcription = Transkription
web-transcribe-langue-transcription = Transkriptionsspråk
web-transcribe-copier-toute-transcription = Kopiera hela transkriptionen
web-transcribe-rechercher-transcription = Sök i transkriptionen
web-transcribe-resultats = Resultat
web-transcribe-aucun-passage-trouve = Inget avsnitt hittades
web-transcribe-file-serveur = I kö på servern…
web-transcribe-transcription-cours = Transkriberar…
web-transcribe-lire-partir = Spela upp från { $time_label }

# web : dialogs
web-dialogs-supprimer-definitivement-note = Radera anteckningen permanent?
web-dialogs-supprimer-definitivement-notes =
    Radera { $len ->
        [one] { $len } anteckning
       *[other] { $len } anteckningar
    } permanent?
web-dialogs-action-definitive-note-fichiers = Det går inte att ångra: anteckningen och dess filer raderas från den här enheten.
web-dialogs-supprimer-definitivement = Radera permanent
web-dialogs-supprimee-definitivement = Raderad permanent.
web-dialogs-supprimer = Radera ”{ $title }”?
web-dialogs-sous-dossiers-sont-supprimes =
    Dess undermappar raderas och { $n ->
        [one] { $n } anteckning flyttas
       *[other] { $n } anteckningar flyttas
    } till Nyligen raderade (30 dagar).
web-dialogs-dossier-sous-dossiers-sont = Mappen och dess undermappar raderas.
web-dialogs-supprimer-2 = Radera
web-dialogs-vider-supprimees-recemment = Töm Nyligen raderade?
web-dialogs-toutes-notes-corbeille-seront = Alla anteckningar i papperskorgen raderas permanent från den här enheten.
web-dialogs-vider = Töm
web-dialogs-corbeille-videe = Papperskorgen har tömts.
web-dialogs-passer-disposition-paginee = Byta till sidindelad layout?
web-dialogs-contenu-suit-marges-limites = Innehållet följer sidans marginaler och kanter. Det som hamnar utanför döljs, men inget går förlorat.
web-dialogs-continuer-paginee = Fortsätt sidindelat
web-dialogs-disposition-paginee-appliquee = Sidindelad layout har tillämpats.
web-dialogs-passer-disposition-sans-pages = Byta till sidlös layout?
web-dialogs-plus-limites-page-contenu = Inga fler sidkanter: innehållet kan ordnas om något, utan att något går förlorat.
web-dialogs-continuer-sans-pages = Fortsätt sidlöst
web-dialogs-disposition-sans-pages-appliquee = Sidlös layout har tillämpats.
web-dialogs-renommer-note = Byt namn på anteckning
web-dialogs-titre = Titel
web-dialogs-renommer = Byt namn
web-dialogs-modifier-dossier = Redigera mapp
web-dialogs-nom = Namn
web-dialogs-couleur = Färg
web-dialogs-aucune-couleur = Ingen färg
web-dialogs-emoji-facultatif = Emoji (valfritt)
web-dialogs-modification-impossible = Ändringen misslyckades
web-dialogs-deplacer-note = Flytta anteckning
web-dialogs-deplacer-notes =
    Flytta { $n ->
        [one] { $n } anteckning
       *[other] { $n } anteckningar
    }
web-dialogs-destination = Mål
web-dialogs-deplacee-non-classees = Flyttad till Ej sorterade.
web-dialogs-non-classees = Ej sorterade
web-dialogs-deplacee = Flyttad till ”{ $t }”.
web-dialogs-ouvrez-note-personnaliser-boite = Öppna en anteckning för att anpassa verktygslådan.
web-dialogs-personnaliser-boite-outils = Anpassa verktygslådan
web-dialogs-position = Position
web-dialogs-position-boite-outils = Verktygslådans position
web-dialogs-haut = Överkant
web-dialogs-bas = Nederkant
web-dialogs-outils-affiches = Visade verktyg
web-dialogs-monter = Flytta upp { $label }
web-dialogs-descendre = Flytta ned { $label }
web-dialogs-dupliquer = Duplicera { $label }
web-dialogs-masquer = Dölj { $label }
web-dialogs-outils-masques = Dolda verktyg
web-dialogs-afficher = Visa { $label }

# web : editor
web-editor-sans-titre = Namnlös
web-editor-element-deverrouille =
    { $value ->
        [one] { $value } objekt upplåst
       *[other] { $value } objekt upplåsta
    }
web-editor-canevas-ecriture = skrivyta
web-editor-pages-note-ecrivez-stylet = Anteckningens sidor. Skriv med penna, mus eller finger; rullhjulet för att rulla, ⌘ + hjul för att zooma.
web-editor-saisie-texte-zone-selectionnee = Textinmatning för den markerade rutan
web-editor-notes-ouvertes = Öppna anteckningar
web-editor-fermer-onglet = Stäng fliken { $title }
web-editor-ouvrir-note-k = Öppna en anteckning (⌘K)
web-editor-ouvrir-note = Öppna en anteckning
web-editor-panneau-droite-actif = Höger panel aktiv
web-editor-panneau-gauche-actif = Vänster panel aktiv
web-editor-echanger-panneaux = Byt plats på panelerna
web-editor-echanger-deux-notes-vue = Byt plats på de två anteckningarna i delad vy
web-editor-echanger = Byt plats
web-editor-fermer-vue-partagee = Stäng delad vy
web-editor-vue-simple = Enkel vy
web-editor-barre-note = Anteckningsfält
web-editor-bibliotheque = Bibliotek
web-editor-retour-bibliotheque = Tillbaka till biblioteket
web-editor-masquer-bibliotheque = Dölj biblioteket
web-editor-afficher-bibliotheque = Visa biblioteket
web-editor-titre-note = Anteckningens titel
web-editor-lecture-seule = Skrivskyddad
web-editor-paginee = Sidindelad
web-editor-sans-pages = Sidlös
web-editor-tableau-blanc = Whiteboard
web-editor-pages-p = Sidor (⌥⌘P)
web-editor-gestionnaire-pages = Sidhanterare
web-editor-inserer = Infoga
web-editor-learn-chat = Learn och chatt
web-editor-rechercher-note-f = Sök i anteckningen (⌘F)
web-editor-rechercher-note = Sök i anteckningen
web-editor-vue-partagee-ouvrir-autre = Delad vy: öppna en annan anteckning till höger
web-editor-vue-partagee = Delad vy
web-editor-mode-concentration = Fokusläge
web-editor-arreter-presentation = Avsluta presentationen
web-editor-presenter-autre-ecran = Presentera på en annan skärm
web-editor-presentation = Presentation
web-editor-options-note = Anteckningsalternativ
web-editor-plus-options = Fler alternativ
web-editor-affichage = Visning
web-editor-disposition = Layout
web-editor-tableau-blanc-infini = Oändlig whiteboard
web-editor-niveaux-zoom = Zoomnivåer
web-editor-reinitialiser-zoom = Återställ zoom
web-editor-exporter-pdf = Exportera som PDF
web-editor-exporter-ntb = Exportera som .ntb
web-editor-exporter-texte-markdown = Exportera text (Markdown)
web-editor-exporter-texte-rtf = Exportera text (RTF)
web-editor-exporter-texte-txt = Exportera text (TXT)
web-editor-exporter-pages-png = Exportera sidor som PNG
web-editor-exporter-pages-jpeg = Exportera sidor som JPEG
web-editor-impression-impossible-tableau-blanc = En whiteboard kan inte skrivas ut: exportera som PDF.
web-editor-imprimer = Skriv ut
web-editor-papier-page = Sidans papper…
web-editor-inserer-page-modele = Infoga en mallsida…
web-editor-cartes-etude = Studiekort
web-editor-personnaliser-boite-outils = Anpassa verktygslådan…
web-editor-copie-ouverte = Kopian har öppnats.
web-editor-dupliquer = Duplicera
web-editor-reglages-encre = Dowze Note-inställningar
web-editor-canevas-ne-peut-afficher = Skrivytan kan inte visas
web-editor-navigateur-ni-webgpu-ni = Den här webbläsaren har varken användbart WebGPU eller WebGL 2 (är maskinvaruacceleration avstängd?).
web-editor-recharger-note = Läs in anteckningen igen
web-editor-quitter-mode-concentration-echap = Avsluta fokusläge (Esc)
web-editor-quitter-concentration = Avsluta fokus
web-editor-telechargement-cours = { $label }: laddas ned
web-editor-passer-sans-pages = Byt till sidlös
web-editor-navigation-pages = Sidnavigering
web-editor-page-courante = Aktuell sida, av { $pages }
web-editor-zoom = Zoom
web-editor-zoom-arriere = Zooma ut
web-editor-zoom-reinitialiser-100 = Zoom { $zoom } %: återställ till 100 %
web-editor-zoom-avant = Zooma in
web-editor-selection-objets =
    Markering: { $count ->
        [one] { $count } objekt
       *[other] { $count } objekt
    }
web-editor-couper = Klipp ut
web-editor-copier = Kopiera
web-editor-copie = Kopierat.
web-editor-coller = Klistra in
web-editor-grouper = Gruppera
web-editor-degrouper = Dela upp grupp
web-editor-premier-plan = Flytta längst fram
web-editor-avancer = Flytta framåt
web-editor-avancer-plan = Flytta framåt ett lager
web-editor-reculer = Flytta bakåt
web-editor-reculer-plan = Flytta bakåt ett lager
web-editor-arriere-plan = Flytta längst bak
web-editor-verrouiller = Lås
web-editor-verrouiller-clic-droit-page = Lås (högerklicka på sidan för att låsa upp)
web-editor-verrouille-clic-droit-page = Låst – högerklicka på sidan för att låsa upp.
web-editor-epaisseur-pt = Tjocklek { $w } pt
web-editor-rogner = Beskär
web-editor-rogner-image = Beskär bilden
web-editor-pivoter = Rotera
web-editor-pivoter-quart-tour = Rotera ett kvarts varv
web-editor-miroir-horizontal = Spegelvänd horisontellt
web-editor-miroir-vertical = Spegelvänd vertikalt
web-editor-convertir-encre = Konvertera till bläck
web-editor-convertir-image-encre = Konvertera bilden till bläck
web-editor-enregistrer-comme-autocollant = Spara som klistermärke
web-editor-convertir-ecriture = Konvertera handskrift
web-editor-convertir-texte = Konvertera till text
web-editor-convertir-ecriture-texte = Konvertera handskrift till text
web-editor-convertir-formule-latex = Konvertera till formel (LaTeX)
web-editor-convertir-ecriture-formule = Konvertera handskrift till en formel
web-editor-convertir-graphique = Konvertera till graf
web-editor-convertir-fonction-ecrite-graphique = Konvertera den skrivna funktionen till en graf
web-editor-couleur-selection = Markeringens färg
web-editor-rognage-image = Beskärning av bild
web-editor-tirez-poignees-rogner = Dra i handtagen för att beskära
web-editor-reinitialiser = Återställ

# web : extras
web-extras-ouvrir-droite-vue-partagee = Öppna till höger (delad vy)
web-extras-titre-ou-contenu = Titel eller innehåll…
web-extras-rechercher-note = Sök efter en anteckning
web-extras-ouvrir-ouvrir-droite-vue = ⏎ öppna · ⌥⏎ öppna till höger (delad vy)
web-extras-notes = Anteckningar
web-extras-ouverte = Öppen
web-extras-ouvrir-droite = Öppna till höger
web-extras-ouvrir-droite-2 = Öppna { $title } till höger
web-extras-modeles-page-appliquent-notes = Sidmallar gäller sidindelade anteckningar.
web-extras-modele = Mall
web-extras-modele-applique = Mallen ”{ $name }” har tillämpats
web-extras-modele-impossible = Mallen misslyckades
web-extras-nouvelle-note-partir-modele = Ny anteckning från en mall
web-extras-inserer-page-modele = Infoga en mallsida
web-extras-orientation = Orientering
web-extras-portrait = Stående
web-extras-paysage = Liggande
web-extras-modele-2 = Mall { $name }
web-extras-pdf-ou-image = PDF eller bild…
web-extras-image-convertie-encre = Bild konverterad till bläck…
web-extras-tableau-3-3 = Tabell (3 × 3)
web-extras-graphique = Graf…
web-extras-page-modele = Mallsida…
web-extras-autocollants = Klistermärken
web-extras-selectionnez-traits-lasso-puis = Markera penndrag med lassot och välj sedan ”Spara som klistermärke”.
web-extras-inserer-autocollant = Infoga klistermärket { $name }
web-extras-autocollant-introuvable = Klistermärket hittades inte.
web-extras-autocollant = Klistermärke { $v0 }
web-extras-enregistre-inserer-autocollants = ”{ $name }” har sparats (Infoga ▸ Klistermärken)
web-extras-selectionnez-abord-traits-ou = Markera penndrag eller former först.
web-extras-image-encre = Bild till bläck
web-extras-image-illisible-ou-sans = Oläslig bild eller inga användbara linjer.
web-extras-aucun-trace-trouve-image = Inga linjer hittades i bilden
web-extras-trait-cree-partir-image =
    { $n ->
        [one] { $n } penndrag skapat
       *[other] { $n } penndrag skapade
    } från bilden
web-extras-image-absente-stockage = Bilden saknas i lagringen.

# web : find
web-find-aucun-resultat = Inga resultat
web-find-resultat =
    { $n ->
        [one] { $n } resultat
       *[other] { $n } resultat
    }
web-find-precedent = Föregående (⇧⏎)
web-find-occurrence-precedente = Föregående träff
web-find-suivant = Nästa (⏎)
web-find-occurrence-suivante = Nästa träff
web-find-respecter-casse = Matcha skiftläge
web-find-aa = Aa
web-find-mot-entier = Hela ord
web-find-mot = Ord
web-find-masquer-remplacement = Dölj ersätt
web-find-remplacer = Ersätt…
web-find-remplacer-2 = Ersätt
web-find-fermer-recherche = Stäng sökningen
web-find-remplacer-3 = Ersätt med
web-find-tout-remplacer = Ersätt alla
web-find-lien = Länk
web-find-adresse = Adress
web-find-texte = Text
web-find-retirer-lien = Ta bort länk
web-find-appliquer = Tillämpa
web-find-mise-forme-texte = Textformatering
web-find-gras-b = Fet (⌘B)
web-find-gras = Fet
web-find-italique-i = Kursiv (⌘I)
web-find-italique = Kursiv
web-find-souligne-u = Understruken (⌘U)
web-find-souligne = Understruken
web-find-barre = Genomstruken
web-find-liste-puces = Punktlista
web-find-liste-numerotee = Numrerad lista
web-find-cases-cocher = Kryssrutor
web-find-taille-pt = Storlek { $s } pt
web-find-couleur-texte = Textfärg
web-find-lien-k = Länk (⌘K)
web-find-rechercher-f = Sök (⌘F)
web-find-ligne-dessous = Rad nedanför
web-find-colonne-droite = Kolumn till höger
web-find-supprimer-ligne = Radera rad
web-find-supprimer-colonne = Radera kolumn
web-find-tete = Rubrik
web-find-commandes = Kommandon
web-find-emojis = Emoji

# web : library
web-library-encre = Dowze Note
web-library-theme-clair = Ljust tema
web-library-theme-sombre = Mörkt tema
web-library-passer-theme-clair = Byt till ljust tema
web-library-passer-theme-sombre = Byt till mörkt tema
web-library-reglages = Inställningar (⌘,)
web-library-reglages-2 = Inställningar
web-library-collections = Samlingar
web-library-dossiers = Mappar
web-library-nouveau-dossier = Ny mapp
web-library-rangez-notes-dossiers = Ordna dina anteckningar i mappar.
web-library-enregistre-cet-appareil = Sparat på den här enheten
web-library-hors-ligne-enregistre-cet = Offline – sparat på den här enheten
web-library-stockage-persistant = {" "}· beständig lagring
web-library-rechercher-titre = Sök efter titel
web-library-rechercher-notes-dossiers = Sök i anteckningar och mappar
web-library-effacer-recherche = Rensa sökningen
web-library-recherches-recentes = Senaste sökningar
web-library-retirer = Ta bort ”{ $r }”
web-library-note-deplacee = Anteckningen har flyttats.
web-library-deplacement-impossible = Kan inte flytta
web-library-separateur = Avdelare { $title }
web-library-options-separateur = Alternativ för avdelaren { $title }
web-library-deplacement-refuse-profondeur-maximale = Flytten nekades (maximalt djup eller överordnad mapp).
web-library-replier = Dölj
web-library-deplier = Visa
web-library-nom-dossier = Mappnamn
web-library-options-dossier = Alternativ för mappen { $title }
web-library-date-creation = Skapad
web-library-date-modification = Ändrad
web-library-actions-liste = Liståtgärder
web-library-trier-actuellement = Sortera (nu: { $sort_label })
web-library-afficher-liste = Visa som lista
web-library-afficher-grille = Visa som rutnät
web-library-selectionner-notes = Markera anteckningar
web-library-importer-pdf-images-ntb = Importera (PDF, bilder, .ntb, .note)
web-library-importer-fichiers = Importera filer
web-library-nouvelle-note = Ny anteckning
web-library-autres-creations = Fler alternativ för att skapa
web-library-dossiers-trouves = Hittade mappar
web-library-creer-note = Skapa en anteckning
web-library-importer-pdf = Importera en PDF
web-library-supprimee-definitivement-j = { $folder } · raderas permanent om { $d } d
web-library-trouve = Hittad i: { $source }
web-library-note-recuperee-non-classees = Anteckningen har återställts till Ej sorterade eller sin mapp.
web-library-recuperer = Återställ
web-library-options = Alternativ för ”{ $title }”
web-library-notes-selectionnees = Markerade anteckningar
web-library-1-note-selectionnee = 1 anteckning markerad
web-library-notes-selectionnees-2 =
    { $count ->
        [one] { $count } anteckning markerad
       *[other] { $count } anteckningar markerade
    }
web-library-tout-selectionner-deselectionner = Markera / avmarkera alla
web-library-favori = Favorit
web-library-deplacer = Flytta
web-library-exporter = Exportera
web-library-decroissant = fallande
web-library-trier = Sortera efter
web-library-nouveau-tableau-blanc = Ny whiteboard
web-library-nouvelle-note-avec-papier = Ny anteckning med papper…
web-library-importer = Importera…
web-library-ouvrir = Öppna
web-library-retirer-favoris = Ta bort från favoriter
web-library-ajouter-favoris = Lägg till i favoriter
web-library-deplacer-2 = Flytta…
web-library-creer = Skapa
web-library-dossier = Mapp
web-library-sujet = Ämne
web-library-separateur-2 = Avdelare
web-library-profondeur-maximale-atteinte-6 = Maximalt djup har nåtts (6 nivåer).
web-library-nouveau-sous-dossier = Ny undermapp
web-library-nouvelle-note-ici = Ny anteckning här
web-library-modifier-couleur-emoji = Redigera (färg, emoji)…
web-library-importer-ici = Importera hit…

# web : app
web-app-encre-ouverte-autre-onglet = Dowze Note är öppet i en annan flik: den här fliken är skrivskyddad.
web-app-utiliser-ici = Använd här
web-app-enregistrement-impossible = Kan inte spara: { $e }
web-app-nouvelle-version-encre-prete = En ny version av Dowze Note är klar.
web-app-mettre-jour = Uppdatera
web-app-bienvenue-encre = Välkommen till Dowze Note
web-app-prenez-notes-manuscrites-annotez = Gör handskrivna anteckningar, kommentera dina PDF:er och hitta allt, även offline.
web-app-ecriture-fluide-stylet-souris = Smidigt skrivande med penna, mus eller finger
web-app-import-pdf-images-notes = Importera PDF:er, bilder och .ntb-/.note-anteckningar
web-app-notes-restent-cet-appareil = Dina anteckningar stannar på den här enheten (inget konto behövs)
web-app-commencer = Kom igång
web-app-comptes-synchronisation-arriveront-avec = Logga in på ett Dowze Note-konto under Inställningar för att synkronisera dina anteckningar.
web-app-deposez-importer-pdf-images = Släpp för att importera (PDF, bilder, .ntb, .note)

# web : pages
web-pages-vierge = Blankt
web-pages-lignes = Linjerat
web-pages-carreaux = Rutat
web-pages-points = Prickat
web-pages-lettre-us = US Letter
web-pages-legal-us = US Legal
web-pages-page = Sida { $v0 }
web-pages-page-pdf = , PDF-sida { $p }
web-pages-page-affichee = , visad sida
web-pages-pages = Sidor
web-pages-fermer-gestionnaire-pages = Stäng sidhanteraren
web-pages-pages-note-alt-fleches = Anteckningens sidor (Alt + piltangenter för att flytta)
web-pages-pdf-p = PDF s. { $p }
web-pages-retirer-signet-page = Ta bort bokmärket från sida { $v0 }
web-pages-ajouter-signet-page = Bokmärk sida { $v0 }
web-pages-faire-pivoter-page = Rotera sida { $v0 }
web-pages-inserer-page-apres-page = Infoga en sida efter sida { $v0 }
web-pages-inserer-page-apres = Infoga en sida efter
web-pages-dupliquer-page = Duplicera sida { $v0 }
web-pages-supprimer-page = Radera sida { $v0 }
web-pages-page-supprimee-z-annuler = Sidan har raderats (⌘Z för att ångra).
web-pages-ajouter-page = Lägg till en sida
web-pages-modele = Mall…
web-pages-papier = Papper…
web-pages-papier-page = Sidans papper
web-pages-papier-2 = Papper
web-pages-format = Storlek
web-pages-appliquer-toutes-pages = Tillämpa på alla sidor
web-pages-utiliser-nouvelles-notes = Använd för nya anteckningar
web-pages-creer-note = Skapa anteckning

# web : settings
web-settings-cours-reunions-venir-note = Kommande lektioner och möten, en anteckning redo för var och en, påminnelser, import av kursplan.
web-settings-ouvrir-calendrier = Öppna kalendern
web-settings-archive-bibliotheque = Biblioteksarkiv
web-settings-toutes-notes-ntb-dossiers = Alla anteckningar (.ntb), mappar och inspelningar i en zip-fil; vid återställning behålls anteckningar som redan finns.
web-settings-exporter-bibliotheque = Exportera biblioteket
web-settings-restaurer-archive = Återställ ett arkiv…
web-settings-theme = Tema
web-settings-clair = Ljust
web-settings-sombre = Mörkt
web-settings-systeme = System
web-settings-papier-nouvelles-notes = Papper för nya anteckningar
web-settings-format-pages = Sidstorlek
web-settings-titre-date = Daterad titel
web-settings-note-13-nov-2026 = ”Anteckning 13 nov. 2026” i stället för ”Namnlös anteckning”.
web-settings-bibliotheque-cote-note = Biblioteket bredvid anteckningen
web-settings-grand-ecran = På stora skärmar.
web-settings-formes-parfaites = Perfekta former
web-settings-tracer-puis-maintenir-forme = Rita och håll kvar: formen ritas om.
web-settings-lignes-droites = Raka linjer
web-settings-tracer-puis-maintenir-redresse = Rita och håll kvar för att räta ut strecket.
web-settings-prediction-trait = Förutsägelse av penndrag
web-settings-reduit-retard-percu-encre = Minskar den upplevda fördröjningen mellan bläcket och spetsen.
web-settings-ecrire-avec-souris-ou = Skriv med mus eller finger
web-settings-sinon-seul-stylet-ecrit = Annars skriver bara pennan; mus och finger rullar.
web-settings-stabilisation-defaut = Standardstabilisering
web-settings-aucune = Ingen
web-settings-faible = Låg
web-settings-moyenne = Medel
web-settings-forte = Hög
web-settings-affichage-notes = Visning av anteckningar
web-settings-grille = Rutnät
web-settings-liste = Lista
web-settings-effacer = Radera
web-settings-notes-supprimees-restent-30 = Raderade anteckningar ligger kvar i Nyligen raderade i 30 dagar och raderas sedan.
web-settings-1-note-trouve-actuellement = 1 anteckning finns där just nu.
web-settings-notes-trouvent-actuellement =
    { $n ->
        [one] { $n } anteckning finns där just nu.
       *[other] { $n } anteckningar finns där just nu.
    }
web-settings-ouvrir-supprimees-recemment = Öppna Nyligen raderade
web-settings-sections-reglages = Inställningsavsnitt
web-settings-fermer-reglages = Stäng inställningarna
web-settings-stockage = Lagring
web-settings-utilise-mo-go-disponibles = Använt: { $v0 } MB av { $v1 } GB tillgängligt.
web-settings-stockage-persistant-accorde-navigateur = Beständig lagring beviljad: webbläsaren raderar den inte för att frigöra utrymme.
web-settings-stockage-persistant-non-accorde = Beständig lagring har inte beviljats: installera Dowze Note (PWA) för att fråga igen.
web-settings-hayro-web-worker = hayro, i en Web Worker
web-settings-encre-web = Dowze Note { $v0 } (webb)
web-settings-coquille-dioxus-web-canevas = Dioxus-webbskal, nb-render-skrivyta (wgpu), nb-text-text, nb-pdf-PDF ({ $pdf }), nb-store-lagring (IndexedDB).
web-settings-mesures-session = Mätningar för sessionen: { $lat }
web-settings-licences = Licenser
web-settings-icones-lucide-isc-polices = Lucide-ikoner (ISC). Typsnitten Inter, JetBrains Mono, Noto Sans Arabic och Hebrew (SIL OFL 1.1). Motorer: wgpu, lyon, parley, hayro, krilla (MIT / Apache-2.0).
web-settings-synchronisation-ne-tourne-que = Synkroniseringen körs bara i fliken där Dowze Note är öppet för redigering.
web-settings-statut = Status
web-settings-op-attente-envoi =
    { $pending_ops ->
        [one] { $pending_ops } åtgärd väntar på att skickas
       *[other] { $pending_ops } åtgärder väntar på att skickas
    }
web-settings-presents = Närvarande:{" "}
web-settings-serveur = Server
web-settings-jeton-acces = Åtkomsttoken
web-settings-synchronisation-desactivee = Synkronisering avstängd
web-settings-synchronisation-configuree = Synkronisering konfigurerad
web-settings-desactiver = Stäng av
web-settings-compte-encre = Dowze Note-konto
web-settings-compte = Konto
web-settings-apparence = Utseende
web-settings-editeur-notes = Anteckningsredigerare
web-settings-ecriture-dessin = Handskrift och ritning
web-settings-synchronisation = Synkronisering
web-settings-supprimees-recemment = Nyligen raderade
web-settings-propos = Om
web-settings-serveur-notes-compte-apparaissent = Server { $srv } · kontots anteckningar visas i biblioteket och synkroniseras när de öppnas.
web-settings-mode-local = Lokalt läge
web-settings-encre-fonctionne-sans-compte = Dowze Note fungerar utan konto: dina anteckningar sparas i den här webbläsaren (IndexedDB) och är tillgängliga offline.
web-settings-lien-connexion-envoye-adresse = En inloggningslänk skickas till din adress; öppna den i den här webbläsaren. Synkroniseringen aktiveras sedan av sig själv.
web-settings-envoi-lien-impossible = Kan inte skicka länken

# web : study
web-study-cartes-importees = Kort har importerats
web-study-revision = Repetition
web-study-revision-2 = Repetition · { $deck_name }
web-study-terminer-seance = Avsluta passet
web-study-revisee-restante =
    { $done ->
        [one] { $done } repeterad
       *[other] { $done } repeterade
    } · { $remaining } kvar
web-study-seance-terminee-bravo = Passet är klart. Bra jobbat!
web-study-afficher-reponse-espace = Visa svaret (blanksteg)
web-study-difficulte = Svårighetsgrad
web-study-revoir = Igen
web-study-difficile = Svårt
web-study-correct = Bra
web-study-facile = Lätt
web-study-fermer-cartes-etude = Stäng studiekorten
web-study-cartes-nouvelles-cours-revoir =
    { $cards ->
        [one] { $cards } kort
       *[other] { $cards } kort
    } · { $new ->
        [one] { $new } ny
       *[other] { $new } nya
    } · { $learning } lär sig · { $review } att repetera
web-study-aucun-paquet-note = Inga kortlekar i den här anteckningen.
web-study-nouveau-paquet = Ny kortlek
web-study-nom-nouveau-paquet = Den nya kortlekens namn
web-study-retour-paquets = Tillbaka till kortlekarna
web-study-reactiver = Återaktivera
web-study-suspendre = Pausa
web-study-reactiver-carte = Återaktivera kortet
web-study-suspendre-carte = Pausa kortet
web-study-supprimer-carte = Radera kortet
web-study-recto = Framsida
web-study-recto-nouvelle-carte = Det nya kortets framsida
web-study-verso = Baksida
web-study-verso-nouvelle-carte = Det nya kortets baksida
web-study-ajouter-carte = Lägg till kort
web-study-exporter-csv = Exportera som CSV
web-study-supprimer-paquet = Radera kortlek

# web : toolbox
web-toolbox-boite-outils = Verktygslåda
web-toolbox-annuler-z = Ångra (⌘Z)
web-toolbox-retablir-z = Gör om (⇧⌘Z)
web-toolbox-retablir = Gör om
web-toolbox-couleur-prise = Vald färg: { $to_hex }
web-toolbox-pipette-touchez-couleur-page = Pipett: tryck på en färg på sidan.
web-toolbox-touchez-page-creer-zone = Tryck på sidan för att skapa en textruta. Tryck på en befintlig ruta för att redigera den.
web-toolbox-reglages = Inställningar: { $label }
web-toolbox-couleurs = Färger
web-toolbox-couleurs-recentes = Senaste färger
web-toolbox-palette-compacte = Kompakt palett
web-toolbox-plus-couleurs = Fler färger
web-toolbox-palette-etendue = Utökad palett
web-toolbox-palette = Palett
web-toolbox-hex = Hex
web-toolbox-code-hexadecimal-invalide-6 = Ogiltig hexkod (6 tecken).
web-toolbox-pipette = Pipett
web-toolbox-pipette-prendre-couleur = Pipett: välj en färg
web-toolbox-epaisseur = Tjocklek
web-toolbox-cran = Steg { $step_label }
web-toolbox-style = Stil
web-toolbox-style-trait = Stil för penndrag
web-toolbox-pression = Tryck
web-toolbox-fixe = Fast
web-toolbox-tirets = Streck
web-toolbox-stabilisation = Stabilisering
web-toolbox-plateau-styles = Stilfack
web-toolbox-plateau = Fack
web-toolbox-style-deja-present-ou = Stilen finns redan eller facket är fullt (8).
web-toolbox-retirer-style = Ta bort stil { $v0 }
web-toolbox-type-gomme = Typ av suddgummi
web-toolbox-trait-entier = Hela penndraget
web-toolbox-partielle = Delvis
web-toolbox-taille = Storlek
web-toolbox-cran-12 = Steg { $v0 } av 12
web-toolbox-mode-selection = Markeringsläge
web-toolbox-main-levee = Frihand
web-toolbox-rectangle = Rektangel
web-toolbox-entourez-objets-puis-glissez = Ringa in objekt och dra sedan i insidan för att flytta dem.
web-toolbox-forme = Form
web-toolbox-remplissage = Fyllning
web-toolbox-astuce-avec-stylo-tracez = Tips: rita en form med pennan och håll kvar för att göra den perfekt.
web-toolbox-image-ou-pdf = Bild eller PDF…
web-settings-langue = Språk
web-settings-langue-navigateur = Webbläsarens språk

# web : live
web-live-transcription-direct = Livetranskribering
web-live-en-direct = Live
web-live-connexion = Ansluter till livetranskriberingen…
web-live-interrompue = Livetranskriberingen avbröts ({ $reason })
web-live-enregistree =
    Livetranskriptionen har sparats ({ $n ->
        [one] { $n } segment
       *[other] { $n } segment
    }).

## Skrivbordsskal (apps/dowze-note-desktop), nycklar `desktop-<module>-…`; prenumeration (skärm 43).
desktop-billing-per-month = / månad
desktop-billing-per-year = / år
desktop-billing-price-at-checkout = Priset visas i kassan
desktop-billing-link-unknown = Okänd betalningslänk.
desktop-billing-browser-opened = Kassan har öppnats i din webbläsare.
desktop-billing-error-other = Köpet misslyckades ({ $code }).
desktop-billing-hidden = Den här funktionen har stängts av av din organisation.
desktop-billing-quota-title = Gränsen har nåtts
desktop-billing-upgrade-body = Välj den plan som passar dig: du betalar i webbläsaren och planen är aktiv så snart du kommer tillbaka.
desktop-billing-free-desc = Grundfunktioner med { $limit } redigerbara anteckningar, utan synkronisering eller automatisk säkerhetskopiering.
desktop-billing-free-desc-unlimited = Begränsad åtkomst till avancerade funktioner.
desktop-billing-opening-checkout = Öppnar kassan…
desktop-billing-verifying = Verifierar köpet…
desktop-billing-refreshing = Uppdaterar din plan…
desktop-billing-bullets-notes = Obegränsat antal anteckningar | Synkronisering och säkerhetskopiering | Sökning i handskrift
desktop-billing-bullets-study = Allt i Anteckningar | AI-sammanfattningar, quiz och kort | Transkription av inspelningar
desktop-billing-bullets-study-max = Allt i Studier | Inget månatligt AI-tak | Livetranskribering | Chatta med hela ditt bibliotek
desktop-billing-welcome-notes = Dina anteckningar är nu obegränsade, synkroniserade och säkerhetskopierade.
desktop-billing-welcome-study = Sammanfattningar, quiz, kort och transkriptioner är redo: öppna en anteckning för att börja.
desktop-billing-welcome-study-max = All AI i Dowze Note utan månatligt tak, inklusive livetranskribering.
desktop-billing-welcome-generic = Din nya plan är aktiv på alla dina enheter.
desktop-billing-cap-generic = Den här funktionen ingår inte i din nuvarande plan.
desktop-billing-cap-ai-chat = Chatt med dina anteckningar ingår i Studier-planerna.
desktop-billing-cap-ai-summaries = AI-sammanfattningar ingår i Studier-planerna.
desktop-billing-cap-ai-study = AI-quiz och kort ingår i Studier-planerna.
desktop-billing-cap-ai-realtime-notes = ”Komplettera mina anteckningar” ingår i Studier-planerna.
desktop-billing-cap-live-transcription = Livetranskribering ingår i Studier Max-planen.
desktop-billing-cap-youtube-import = Att lära sig från YouTube-videor ingår i Studier-planerna.
desktop-billing-cap-link-sharing = Länkdelning kräver en betald plan.
desktop-billing-cap-live-collaboration = Livesamarbete kräver en betald plan.

# web : a11y (tillgänglighet, fas 7)
web-a11y-aller-contenu = Hoppa till innehållet
web-a11y-editeur-note = Anteckningsredigerare
web-a11y-plan-note = Anteckningens disposition
web-a11y-texte-note = Anteckningens text
web-a11y-page = Sida { $n }
web-a11y-page-courante = (aktuell sida)
web-a11y-page-pdf = (PDF-sida)
web-a11y-page-signet = (bokmärkt)
web-a11y-aller-page = Visa den här sidan
web-a11y-traits =
    { $n ->
        [one] { $n } handskrivet penndrag.
       *[other] { $n } handskrivna penndrag.
    }
web-a11y-ecriture-reconnue = Igenkänd handskrift:
web-a11y-ecriture-non-reconnue = Handskriften har inte känts igen än (Inställningar → Handskrift och ritning → Igenkänning).
web-a11y-ajouter-bloc-texte = Lägg till ett textblock
web-a11y-bloc-texte-ajoute = Textblock tillagt: skriv din text, Esc för att avsluta.
web-a11y-modifier = Redigera
web-a11y-modifier-bloc = Redigera – { $text }
web-a11y-objets-page = Objekt på sidan
web-a11y-objet-texte = Textblock: { $text }
web-a11y-objet-image = Bild
web-a11y-objet-forme = Form
web-a11y-objet-formule = Formel: { $latex }
web-a11y-objet-tableau = Tabell
web-a11y-objet-enregistrement = Ljudinspelning
web-a11y-objet-selectionne = Objekt markerat på skrivytan.
web-a11y-sans-titre = Namnlös
web-a11y-resume-note = Anteckningen ”{ $title }”, { $pages ->
        [one] { $pages } sida
       *[other] { $pages } sidor
    }, sida { $page } visas; { $strokes ->
        [one] { $strokes } penndrag
       *[other] { $strokes } penndrag
    }, { $objects ->
        [one] { $objects } objekt
       *[other] { $objects } objekt
    }. Tryck på Tabb för att gå till anteckningens disposition, som läser upp texten och listar objekten.
web-a11y-synchronisation = Synkronisering: { $status }
web-a11y-synchronisation-erreur = Synkroniseringsfel: { $error }
web-a11y-enregistrement-demarre = Inspelningen har startat
web-a11y-enregistrement-pause = Inspelningen har pausats
web-a11y-enregistrement-arrete = Inspelningen har stoppats
web-a11y-raccourcis-clavier = Kortkommandon
web-a11y-raccourcis-general = Allmänt
web-a11y-raccourcis-editeur = Redigerare
web-a11y-raccourcis-audio = Ljud
web-a11y-raccourcis-lettres-canevas = Kortkommandon med en bokstav (verktyg) fungerar bara när skrivytan har fokus.
web-a11y-raccourci-nouvelle-note = Ny anteckning
web-a11y-raccourci-ouvrir-note = Öppna en anteckning
web-a11y-raccourci-rechercher = Sök (bibliotek eller anteckning)
web-a11y-raccourci-reglages = Inställningar
web-a11y-raccourci-aide = Den här listan med kortkommandon
web-a11y-raccourci-echap = Stäng dialogrutan, menyn eller markeringen
web-a11y-raccourci-tab = Gå till nästa eller föregående kontroll
web-a11y-raccourci-fleches-barres = Flytta inom ett verktygsfält eller en meny
web-a11y-raccourci-annuler = Ångra · gör om
web-a11y-raccourci-tout-selectionner = Markera allt på sidan
web-a11y-raccourci-copier = Kopiera · klipp ut · klistra in
web-a11y-raccourci-dupliquer = Duplicera markeringen
web-a11y-raccourci-grouper = Gruppera · dela upp grupp
web-a11y-raccourci-outil-numero = Välj ett verktyg i verktygslådan efter dess position
web-a11y-raccourci-zoom = Zooma in · ut · 100 %
web-a11y-raccourci-imprimer = Skriv ut · presentera
web-a11y-raccourci-pages = Föregående · nästa sida
web-a11y-raccourci-defiler = Rulla anteckningen (skrivyta)
web-a11y-raccourci-supprimer = Radera markeringen
web-a11y-raccourci-espace = Håll ned för att panorera vyn
web-a11y-raccourci-lettres = Verktyg: penna, överstrykningspenna, suddgummi, text…
web-a11y-raccourci-enregistrer = Starta · stoppa inspelning
web-a11y-raccourci-lecture = Spela upp · pausa
web-a11y-raccourci-sauter = Bakåt · framåt 10 s
web-a11y-touche-echap = Esc
web-a11y-touche-espace = Blanksteg
web-a11y-touche-suppr = Delete
web-a11y-touches-pages = Page Up · Page Down
## Coquille de bureau : reconnaissance, étude, bibliothèque, audio
desktop-recognize-langue-globale = Globalt språk
desktop-recognize-ecriture-reconnaissance = Handskrift och igenkänning
desktop-recognize-reconnaissance-ecriture-n-pas-incluse = Handskriftsigenkänning ingår inte i den här versionen.
desktop-recognize-aucun-moteur-ecriture-telechargez-modele = Ingen handskriftsmotor: ladda ned PP-OCRv5-modellen nedan.
desktop-recognize-langue-ecriture = HANDSKRIFTENS SPRÅK
desktop-recognize-defaut = Standard
desktop-recognize-convertir-formules-latex = Konvertera formler till LaTeX
desktop-recognize-indexer-ecriture-documents = Indexera handskrift och dokument
desktop-recognize-indexation-tourne-repos-rend-ecriture = Indexeringen körs när appen är inaktiv och gör handskrift, skannade PDF:er och bilder sökbara.
desktop-recognize-modeles = MODELLER
desktop-recognize-telecharges-demande-cache-encre-jamais = Laddas ned vid behov till Dowze Notes cache; ingår aldrig i appen.
desktop-recognize-installe = Installerad
desktop-recognize-modele-installe = Modellen har installerats.
desktop-recognize-nouveau-graphe = Ny graf
desktop-recognize-modifier-graphe = Redigera graf
desktop-recognize-fonctions = FUNKTIONER
desktop-recognize-bornes = INTERVALL
desktop-recognize-axe-x-automatique = Automatisk x-axel
desktop-recognize-x = x från / till
desktop-recognize-axe-y-automatique = Automatisk y-axel
desktop-recognize-y = y från / till
desktop-recognize-affichage = VISNING
desktop-recognize-courbes-seules-sans-axes = Endast kurvor (inga axlar)
desktop-recognize-axe-x = x-axel
desktop-recognize-etiquette = etikett
desktop-recognize-axe-y = y-axel
desktop-recognize-apercu = FÖRHANDSVISNING
desktop-recognize-apercu-graphe = Förhandsvisning av graf
desktop-recognize-points-remarquables = VIKTIGA PUNKTER
desktop-learn-passez-offre-superieure-continuer = Uppgradera din plan för att fortsätta.
desktop-learn-fonction-non-incluse-offre = Ingår inte i din plan.
desktop-learn-fermer-etude = Stäng studier
desktop-learn-fonctions-etude-ia-passent-serveur = AI-studiefunktionerna går via Dowze Note-servern. Ange dess adress i Inställningar › Synkronisering.
desktop-learn-ouvrir-reglages = Öppna inställningar
desktop-learn-bonne-reponse = , rätt svar
desktop-learn-reponse-incorrecte = , fel svar
desktop-learn-explication-cours = Förklarar…
desktop-learn-explication = FÖRKLARING
desktop-learn-precedent = Föregående
desktop-learn-continuer = Fortsätt
desktop-learn-parfait = Perfekt!
desktop-learn-bien-joue = Bra jobbat!
desktop-learn-continuez-reviser = Fortsätt plugga
desktop-learn-resume-note-ses-points-cles = En sammanfattning av anteckningen, dess viktigaste punkter och att göra-punkterna.
desktop-learn-points-cles = VIKTIGA PUNKTER
desktop-learn-faire = ATT GÖRA
desktop-learn-questions-choix-multiple-vous-tester = Flervalsfrågor för att testa dig själv (minst 250 ord).
desktop-learn-fiches-recto-verso-generees-depuis = Dubbelsidiga studiekort som skapas från anteckningen och läggs till i dess studiekort.
desktop-learn-ouvrir-cartes-etude = Öppna studiekort
desktop-learn-reunit-notes-transcription-enregistrement-notes = Slår ihop dina anteckningar och inspelningens transkription till fullständiga anteckningar; din egen text förblir i fetstil.
desktop-learn-completer = Komplettera
desktop-learn-discuter-avec-notes = Chatta med dina anteckningar
desktop-learn-posez-question-note-toute-bibliotheque = Ställ en fråga om den här anteckningen eller hela ditt bibliotek.
desktop-learn-cours = Pågår…
desktop-learn-renvoyer = Skicka igen
desktop-learn-discussion = Chatt
desktop-learn-conversations = Konversationer
desktop-learn-fermer-discussion = Stäng chatten
desktop-learn-discussion-passe-serveur-encre-indiquez = Chatten går via Dowze Note-servern. Ange dess adress i Inställningar › Synkronisering.
desktop-learn-aucune-conversation = Inga konversationer.
desktop-learn-supprimer-conversation = Radera konversation
desktop-learn-posez-question-toute-bibliotheque = Ställ en fråga om hela ditt bibliotek.
desktop-learn-posez-question-note = Ställ en fråga om den här anteckningen.
desktop-learn-assistant-repond-partir-notes-demande = Assistenten svarar utifrån dina anteckningar och ber om ditt tillstånd innan den gör något.
desktop-learn-limite-usage-ia-atteinte = AI-gränsen har nåtts
desktop-learn-quota-discussions-epuise-periode = Du har förbrukat din chattkvot för den här perioden.
desktop-learn-envoi-cours = , laddar upp
desktop-learn-echec = , misslyckades
desktop-learn-envoi = Skickar…
desktop-learn-joindre-image-4-plus = Bifoga en bild (upp till 4)
desktop-learn-limite-usage-atteinte = Användningsgränsen har nåtts
desktop-learn-demandez-notes = Fråga dina anteckningar…
desktop-learn-arreter-reponse = Stoppa svaret
desktop-library-modifier-dossier = Redigera mapp…
desktop-library-inserer-dossier = Infoga en mapp
desktop-library-inserer-sujet = Infoga ett ämne
desktop-library-barre-laterale-bibliotheque = Bibliotekets sidofält
desktop-library-favorite = , favorit
desktop-library-deplacer-vers = Flytta till…
desktop-library-exporter = Exportera…
desktop-library-terminer-selection = Klar med markeringen
desktop-library-discuter-avec-toute-bibliotheque = Chatta med hela ditt bibliotek
desktop-library-nouvelle-note-avec-enregistrement = Ny anteckning med inspelning
desktop-library-nouveau = Ny
desktop-library-nouvelle-note-depuis-modele = Ny anteckning från en mall…
desktop-library-importer-fichier = Importera en fil
desktop-library-notes-sont-supprimees-definitivement-apres = Anteckningar raderas permanent efter 30 dagar.
desktop-library-vider-corbeille = Töm papperskorgen
desktop-library-dossiers = MAPPAR
desktop-library-aucune-note-selectionnee = Inga anteckningar markerade
desktop-library-tout-deselectionner = Avmarkera alla
desktop-library-ordre-croissant = Stigande
desktop-library-ordre-decroissant = Fallande
desktop-audio-extra-niveau-micro = Mikrofonnivå
desktop-audio-extra-niveau-son-ordinateur = Datorljudets nivå
desktop-audio-extra-enregistrer = SPELA IN
desktop-audio-extra-micro = Mikrofon
desktop-audio-extra-son-ordinateur = Datorljud
desktop-audio-extra-visioconference-video = Videosamtal, video
desktop-audio-extra-micro-ordinateur = Mikrofon + dator
desktop-audio-extra-reunion-voix-celle-autres = Möte: din röst och alla andras
desktop-audio-extra-acces-son-ordinateur-refuse = Åtkomst till datorljudet nekades.
desktop-audio-extra-ouvrir-reglages-systeme = Öppna Systeminställningar
desktop-audio-extra-sources = KÄLLOR
desktop-audio-extra-ordinateur = Dator
desktop-audio-extra-gain-micro = Mikrofonförstärkning
desktop-audio-extra-gain-ordinateur = Datorförstärkning
desktop-audio-extra-gain-son-ordinateur = Förstärkning av datorljud
desktop-audio-extra-j-utilise-ecouteurs = Jag använder hörlurar
desktop-audio-extra-voix-n-jamais-attenuee = Din röst sänks aldrig.
desktop-audio-extra-sans-ecouteurs-micro-attenue-quand = Utan hörlurar sänks mikrofonen medan datorn spelar upp ljud (förhindrar eko).
desktop-audio-extra-pret = , redo
desktop-audio-extra-equilibre = balanserad
desktop-audio-extra-precis = noggrann
desktop-audio-extra-pret-utilise = Redo · används
desktop-audio-extra-modeles-transcription = Transkriberingsmodeller
desktop-audio-extra-transcription-se-fait-cet-ordinateur = Transkriberingen sker på den här datorn. Modellerna laddas ned till Dowze Notes cache första gången de används (skickas aldrig någonstans); ju större modell, desto noggrannare och långsammare.
desktop-audio-extra-transcrit = Transkriberad
desktop-audio-extra-transcription-indisponible-version = Transkribering är inte tillgänglig i den här versionen.
desktop-audio-extra-modeles = Modeller…
desktop-audio-extra-pas-moteur-cet-appareil-transcription = Ingen motor på den här enheten: transkriberingen sker via servern.
desktop-audio-extra-direct = LIVE
desktop-audio-extra-transcription-direct-interrompue = Livetranskriberingen stoppades
desktop-audio-extra-aucun-passage-trouve = Inga avsnitt hittades.
desktop-audio-extra-aucun-enregistrement-transcrire-note = Inga inspelningar att transkribera i den här anteckningen.
desktop-audio-extra-relancer = Försök igen
desktop-settings-language = Språk
desktop-settings-language-hint = Gränssnittsspråket tillämpas direkt i alla fönster.

## Bureau : application, éditeur, calendrier, abonnement
desktop-app-outils-boite = Verktyg i verktygslådan
desktop-app-outils-masques = DOLDA VERKTYG
desktop-app-titre-dossier = Mappens namn
desktop-app-emoji = Emoji
desktop-app-facultatif-remplace-couleur = (valfritt, ersätter färgen)
desktop-app-papier-format = Papper och storlek
desktop-app-page-courante = Aktuell sida
desktop-app-passer-tableau-blanc = Byta till whiteboard?
desktop-app-contenu-suivra-marges-limites-pages = Innehållet följer sidornas marginaler och kanter. Det som hamnar utanför döljs men kan återställas.
desktop-app-limites-page-disparaissent-contenu-peut = Sidkanterna försvinner. Innehållet kan flyttas om något; inget går förlorat.
desktop-app-note-devient-surface-infinie = Anteckningen blir en oändlig yta.
desktop-app-glissez-poignee-reordonner-dupliquez-stylo = Dra i handtaget för att ändra ordning. Duplicera en penna för att behålla två inställningar; dölj verktyg du sällan använder. ⌘1…⌘9 följer den här ordningen.
desktop-app-pdf = PDF
desktop-app-note-encre-notability-ntb = Dowze Note/Notability-anteckning (.ntb)
desktop-app-images-png = PNG-bilder
desktop-app-images-jpeg = JPEG-bilder
desktop-app-texte-note-zones-corps-tableaux = Anteckningens text (rutor, brödtext, tabeller, formler)
desktop-app-markdown = Markdown
desktop-app-rtf = RTF
desktop-app-rechercher-note = Sök efter en anteckning…
desktop-app-ouvrir-ici = Öppna här
desktop-app-ajouter-page-depuis-modele = Lägg till en sida från en mall
desktop-app-format-celui-reglages = Storlek: den i Inställningar
desktop-app-connexion-reussie = Ansluten
desktop-app-demande-refusee = Begäran nekades
desktop-app-application-non-verifiee-n-autorisez = Ej verifierad app: tillåt den bara om du litar på den.
desktop-app-creer-notes-accorde = Skapa anteckningar (beviljat)
desktop-app-ne-pourra-rien-creer-modifier = Kan inte skapa, redigera eller radera något
desktop-app-autoriser-aussi-creation-notes = Tillåt även att anteckningar skapas
desktop-app-annuler-revenir-arriere = Avbryt och gå tillbaka
desktop-app-signalement-aide-ameliorer-reponses-ia = Din rapport hjälper till att förbättra AI-svaren. Ett utdrag ur svaret skickas för granskning.
desktop-app-motif = ORSAK
desktop-app-commentaire-facultatif = Kommentar (valfritt)
desktop-app-importer-video-youtube = Importera en YouTube-video
desktop-app-encre-cree-note-avec-transcription = Dowze Note skapar en anteckning med videons tidsstämplade transkription (när undertexter finns).
desktop-app-https-www-youtube-com-watch = https://www.youtube.com/watch?v=…
desktop-app-importer = Importera
desktop-app-audio-transcription = Ljud och transkribering
desktop-app-ia-apps-ia = AI och AI-appar
desktop-app-afficher-bibliotheque-cote-editeur = Visa biblioteket bredvid redigeraren
desktop-app-francais = Français
desktop-app-english = English
desktop-app-reconnaissance-formes-tracer-puis-maintenir = Formigenkänning (rita och håll kvar)
desktop-app-ecrire-avec-souris-trackpad-sinon = Skriv med musen eller styrplattan (annars: rulla)
desktop-app-titre-defaut-date = Daterad standardtitel
desktop-app-tri = Sortering
desktop-app-archive = Arkiv
desktop-app-toute-bibliotheque-fichier-zip-notes = Hela ditt bibliotek i en enda .zip-fil (.ntb-anteckningar, mappar, inspelningar, repetitioner), som kan återställas här eller på en annan enhet. En anteckning som redan finns återställs som en kopia.
desktop-app-audio-indisponible-cet-ordinateur = Ljud är inte tillgängligt på den här datorn.
desktop-app-transcription = TRANSKRIBERING
desktop-app-sous-titres-direct-pendant-enregistrement = Liveundertexter under inspelning
desktop-app-modeles-telecharges-premier-usage-cache = Modeller (laddas ned till Dowze Notes cache vid första användningen)
desktop-app-desactivee-defaut-notes-restent-cet = Av som standard: dina anteckningar stannar på den här enheten tills en server har angetts.
desktop-app-adresse-serveur = Serveradress
desktop-app-wss-serveur-exemple-v1-sync = wss://server.example/v1/sync (tomt = av)
desktop-app-jeton = Token
desktop-app-presents-note = I den här anteckningen nu
desktop-app-demarrage = Start
desktop-app-ouvrir-encre-ouverture-session = Öppna Dowze Note vid inloggning
desktop-app-icone-barre-menus-reunions-enregistrement = Symbol i menyraden (möten, inspelning)
desktop-app-sans-icone-encre-ne-s = Utan symbolen öppnas Dowze Note inte vid inloggning och avslutas när det sista fönstret stängs.
desktop-app-garder-ordinateur-eveille-pendant-enregistrement = Håll datorn vaken under inspelning
desktop-app-mises-jour = Uppdateringar
desktop-app-canal = Kanal
desktop-app-stable = Stabil
desktop-app-beta = Beta
desktop-app-rechercher-mises-jour = Sök efter uppdateringar
desktop-app-redemarrer-mettre-jour = Starta om för att uppdatera
desktop-app-services-systeme-inactifs-session-captures = Systemtjänsterna är avstängda i den här sessionen (skärmbilder eller tester).
desktop-app-ia = AI
desktop-app-fonctions-ia-passent-serveur-encre = AI-funktionerna går via Dowze Note-servern: ange dess adress under Synkronisering.
desktop-app-apps-ia = AI-appar
desktop-app-apps-ia-peuvent-chercher-lire = AI-appar kan söka i och läsa dina anteckningar, utan att ändra dem.
desktop-app-revoquer = Återkalla
desktop-app-aucune-app-connectee = Inga anslutna appar.
desktop-app-autoriser-app-lien-encre-mcp = Tillåt en app (länken dowze-note://mcp-consent…)
desktop-app-encre-mcp-consent-request-id = dowze-note://mcp-consent?request_id=…
desktop-app-afficher-notes-supprimees = Visa raderade anteckningar
desktop-app-prise-notes-manuscrites-icones-lucide = Handskrivna anteckningar. Lucide-ikoner (ISC-licens).
desktop-app-fichier = Arkiv
desktop-app-imprimer = Skriv ut…
desktop-app-exporter-pages-images = Exportera sidor som bilder…
desktop-app-importer-video-youtube-2 = Importera en YouTube-video…
desktop-app-convertir-document-office-serveur = Konvertera ett Office-dokument (server)…
desktop-app-reglages = Inställningar…
desktop-app-fermer-fenetre = Stäng fönster
desktop-app-edition = Redigera
desktop-app-taille-reelle = Verklig storlek
desktop-app-etude-ia = Studier (AI)
desktop-app-basculer-clair-sombre = Växla ljust / mörkt
desktop-app-propos-encre = Om Dowze Note
desktop-app-retourner-note = Tillbaka till anteckningen
desktop-app-enregistrement-cours = En inspelning pågår
desktop-app-enregistrement-sera-arrete-sauvegarde-sa = Inspelningen stoppas och sparas i sin anteckning innan fönstret stängs.
desktop-app-continuer-enregistrement = Fortsätt spela in
desktop-app-arreter-fermer = Stoppa och stäng
desktop-editor-retirer-plateau = Ta bort från facket
desktop-editor-autres-outils = Fler verktyg
desktop-editor-roue-chromatique-teinte-saturation = Färghjul: nyans och mättnad
desktop-editor-luminosite = Ljusstyrka
desktop-editor-roue = Hjul
desktop-editor-pipette-prendre-couleur-page = Pipett: hämta en färg från sidan
desktop-editor-palette-14-teintes-5-nuances = Palett: 14 nyanser × 5 toner
desktop-editor-code-hexadecimal = Hexkod
desktop-editor-ajouter-plateau = Lägg till i facket
desktop-editor-cotes-polygone = Polygonens sidor
desktop-editor-moins-cotes = Färre sidor
desktop-editor-plus-cotes = Fler sidor
desktop-editor-image-cours-telechargement = Bilden laddas ned
desktop-editor-chargement-page = Läser in sidan…
desktop-editor-telechargement-image = Laddar ned bilden…
desktop-editor-g = F
desktop-editor-i = K
desktop-editor-s = U
desktop-editor-b = S̶
desktop-editor-ligne = +rad
desktop-editor-ajouter-ligne-dessous = Lägg till en rad nedanför
desktop-editor-col = +kol.
desktop-editor-ajouter-colonne-droite = Lägg till en kolumn till höger
desktop-editor-ligne-2 = −rad
desktop-editor-col-2 = −kol.
desktop-editor-ligne-tete = Rubrikrad
desktop-editor-avec-signet = , bokmärkt
desktop-editor-monter-page = Flytta upp sidan
desktop-editor-descendre-page = Flytta ned sidan
desktop-editor-dupliquer-page = Duplicera sidan
desktop-editor-pivoter-page = Rotera sidan
desktop-editor-enregistrement-cours-ecriture = Inspelningen sparas
desktop-editor-enregistrer-audio-r = Spela in ljud (⌘R)
desktop-editor-mettre-pause-espace = Pausa (blanksteg)
desktop-editor-lire-audio-espace = Spela upp ljud (blanksteg)
desktop-editor-telechargement-enregistrement = Laddar ned inspelningen…
desktop-editor-mettre-pause = Pausa
desktop-editor-lire-audio = Spela upp ljud
desktop-editor-vitesse = HASTIGHET
desktop-editor-0-7 = 0,7×
desktop-editor-normale = Normal
desktop-editor-1-25 = 1,25×
desktop-editor-1-5 = 1,5×
desktop-editor-2 = 2×
desktop-editor-reglage-son = LJUD
desktop-editor-amplification-voix = Röstförstärkning
desktop-editor-egaliseur-neutre = Neutral equalizer
desktop-editor-microphone = MIKROFON
desktop-editor-aucun-enregistrement-bouton-enregistrer-barre = Inga inspelningar. Knappen Spela in i det övre fältet spelar in ljud medan du skriver; ditt bläck synkroniseras med det.
desktop-editor-monter = Flytta upp
desktop-editor-descendre = Flytta ned
desktop-editor-modifier-extrait = Redigera klipp
desktop-editor-rogner-faites-glisser-debut-fin = Beskär: dra i början och slutet.
desktop-editor-debut = Början
desktop-editor-debut-extrait = Klippets början
desktop-editor-fin = Slut
desktop-editor-fin-extrait = Klippets slut
desktop-editor-scinder-ici = Dela här
desktop-editor-exporter-ogg = Exportera OGG
desktop-editor-wav = WAV
desktop-editor-m4a = M4A
desktop-editor-fusionner-enregistrements = Slå ihop inspelningar
desktop-editor-enregistrement-commence = Inspelningen startar om
desktop-editor-demarrer-maintenant = Starta nu
desktop-editor-terminee = klar
desktop-editor-seance-terminee-cartes-reviendront-leur = Passet är klart. Korten kommer tillbaka när det är dags att repetera dem.
desktop-editor-arreter-seance = Avsluta passet
desktop-editor-paquets = KORTLEKAR
desktop-editor-aucun-paquet-creez-importez-fichier = Inga kortlekar. Skapa en eller importera en TXT-, CSV- eller Anki-fil (.apkg).
desktop-editor-exporter-csv = Exportera CSV…
desktop-editor-reviser-paquet = Repetera den här kortleken
desktop-editor-cartes = KORT
desktop-editor-recto-terme-question = Framsida (term, fråga)
desktop-editor-verso-definition-reponse = Baksida (definition, svar)
desktop-editor-barre-superieure-note = Anteckningens övre fält
desktop-editor-local = Lokal
desktop-editor-changer-note-k = Byt anteckning (⌘K)
desktop-editor-vue-partagee-deux-notes = Delad vy (två anteckningar)
desktop-editor-intervertir-notes = Byt plats på anteckningarna
desktop-editor-mode-concentration = Fokusläge (⌘.)
desktop-editor-statistiques-rendu = Renderingsstatistik
desktop-editor-partager-bientot-disponible = Dela (kommer snart)
desktop-editor-lecture-seule-acces-ecriture-note = Skrivskyddad — skrivbehörigheten till den här anteckningen har tagits bort. Du kan läsa, bläddra i och kopiera den.
desktop-editor-separateur-vue-partagee = Avdelare för delad vy
desktop-editor-navigateur-pages = Sidnavigering
desktop-editor-page = Sida
desktop-editor-menu-selection = Markeringsmeny
desktop-editor-convertir-latex = Konvertera till LaTeX
desktop-editor-convertir-graphe = Konvertera till graf
desktop-editor-recolorer = Färga om
desktop-editor-https = https://…
desktop-editor-adresse-lien = Länkadress
desktop-editor-texte-affiche = Visad text
desktop-editor-texte-lien = Länktext
desktop-editor-tout = Alla
desktop-editor-nouvelle-formule = Ny formel
desktop-editor-latex-apercu-direct-page = LaTeX (direkt förhandsvisning på sidan)
desktop-editor-source-latex-formule = Formelns LaTeX-källkod
desktop-editor-moins-lignes = Färre rader
desktop-editor-plus-lignes = Fler rader
desktop-editor-colonnes = Kolumner
desktop-editor-moins-colonnes = Färre kolumner
desktop-editor-plus-colonnes = Fler kolumner
desktop-editor-inserer-tableau = Infoga tabell
desktop-editor-quitter-concentration-echap = Avsluta fokusläge (Esc)
desktop-editor-pipette-cliquez-couleur-prendre-echap = Pipett: klicka på färgen som ska hämtas (Esc för att avbryta)
desktop-editor-document-pdf = PDF-dokument…
desktop-editor-image = Bild…
desktop-editor-graphe = Graf…
desktop-editor-tableau = Tabell…
desktop-editor-formule = Formel…
desktop-editor-image-encre = Bild till bläck…
desktop-editor-page-depuis-modele = Sida från en mall…
desktop-editor-autocollant = Klistermärke…
desktop-editor-reinitialiser-0 = Återställ (⌘0)
desktop-editor-langue-ecriture = Handskriftens språk…
desktop-editor-disposition = LAYOUT
desktop-editor-completer-mes-notes-ia = Komplettera mina anteckningar (AI)
desktop-editor-imprimer-p = Skriv ut… (⌘P)
desktop-editor-recopie-note-gauche = Spegling: vänster anteckning
desktop-editor-recopie-note-droite = Spegling: höger anteckning
desktop-editor-reglages-application = Appinställningar
desktop-calendar-ne-plus-me-prevenir-cet = Påminn mig inte om den här händelsen
desktop-calendar-me-prevenir-avant-cet-evenement = Påminn mig före den här händelsen
desktop-calendar-options-calendrier = Kalenderalternativ
desktop-calendar-plus-rien-prevu-aujourd-hui = Inget mer planerat i dag.
desktop-calendar-importer-syllabus = Importera en kursplan
desktop-calendar-mettre-jour-evenements = Uppdatera händelser…
desktop-calendar-cours-examens = Kurser och tentor…
desktop-calendar-ajouter-evenement = Lägg till en händelse…
desktop-calendar-connecter-calendrier = Anslut en kalender…
desktop-calendar-note-cours-reunion-rappel-moment = En anteckning per lektion eller möte, och en påminnelse när det är dags att spela in.
desktop-calendar-microsoft-outlook = Microsoft Outlook
desktop-calendar-google-microsoft-passent-serveur-encre = Google och Microsoft går via din Dowze Note-server: ange den i Inställningar ▸ Synkronisering.
desktop-calendar-lien-ics = ICS-LÄNK
desktop-calendar-https-calendrier-ics = https://…/calendar.ics
desktop-calendar-cours-chimie-reunion-equipe = Kemilektion, teammöte…
desktop-calendar-se-repete-chaque-semaine = Upprepas varje vecka
desktop-calendar-date-aaaa-mm-jj = Datum (ÅÅÅÅ-MM-DD)
desktop-calendar-jours = Dagar
desktop-calendar-heure-hh-mm = Tid (TT:MM)
desktop-calendar-duree-minutes = Längd (minuter)
desktop-calendar-mettre-jour-evenements-2 = Uppdatera händelser
desktop-calendar-choisissez-evenements-qui-apparaissent-venir = Välj vilka händelser som visas under ”Kommande” och vilka som ger påminnelser.
desktop-calendar-aucun-evenement-instant = Inga händelser än.
desktop-calendar-prevenir = Påminn
desktop-calendar-supprimer-evenement = Radera händelse
desktop-calendar-enregistrer-modifications = Spara ändringar
desktop-calendar-cours-examens-2 = Kurser och tentor
desktop-calendar-aucun-cours-ajoutez-importez-syllabus = Inga kurser. Lägg till en eller importera en kursplan.
desktop-calendar-ouvrir-dossier = Öppna mapp
desktop-calendar-creer-dossier = Skapa mapp
desktop-calendar-supprimer-cours = Radera kurs
desktop-calendar-ajouter-examen = Lägg till en tenta
desktop-calendar-ajouter-seances = Lägg till lektioner
desktop-calendar-modifier-date = Redigera datum
desktop-calendar-ajouter-date = Lägg till ett datum
desktop-calendar-partiel-rendu-devoir = Deltenta, inlämning…
desktop-calendar-heure-facultative = Tid (valfritt)
desktop-calendar-hh-mm = TT:MM
desktop-calendar-modifier-seances = Redigera lektioner
desktop-calendar-cours-magistral-td = Föreläsning, övning…
desktop-calendar-debut-hh-mm = Början (TT:MM)
desktop-calendar-fin-hh-mm = Slut (TT:MM)
desktop-calendar-lieu-facultatif = Plats (valfritt)
desktop-calendar-verifier-cours = Granska kursen
desktop-calendar-import-syllabus = Import av kursplan
desktop-calendar-seances = LEKTIONER
desktop-calendar-ajouter-seance = Lägg till en lektion
desktop-calendar-dates = DATUM
desktop-calendar-cours-n-pas-pu-etre = Kursen kunde inte läggas till. Försök igen.
desktop-calendar-ajout = Lägger till…
desktop-calendar-encre-rappel = Dowze Note — påminnelse
desktop-calendar-enregistrez-sa-note = Spela in den i dess anteckning.
desktop-billing-conseillee = Rekommenderas
desktop-billing-offre = Din plan
desktop-billing-offre-geree-organisation-contactez-son = Din plan hanteras av din organisation: kontakta dess administratör för att uppgradera.
desktop-billing-paiement-s-ouvre-navigateur-paiement = Kassan öppnas i din webbläsare (säker betalning). Sedan kommer du automatiskt tillbaka till Dowze Note.
desktop-billing-connectez-compte-encre-reglages-synchronisation = Anslut ditt Dowze Note-konto (Inställningar ▸ Synkronisering) för att byta plan.
desktop-billing-toujours-cours-paiement-bien-recu = Pågår fortfarande: din betalning har tagits emot, aktiveringen kan ta en minut.
desktop-billing-instant-nous-confirmons-paiement = Ett ögonblick, vi bekräftar din betalning.
desktop-billing-abonnement-lie-compte-encre-sans = Din prenumeration är kopplad till ditt Dowze Note-konto. Utan konto (ingen server i Inställningar ▸ Synkronisering) fungerar Dowze Note på den här enheten utan gräns för antal anteckningar; AI-funktioner och synkronisering kräver ett konto.
desktop-billing-offre-actuelle = NUVARANDE PLAN
desktop-billing-abonne = Prenumererar
desktop-billing-allez-plus-loin-avec-notes = Gör mer med dina anteckningar
desktop-billing-notes-illimitees-synchronisation-resumes-quiz = Obegränsat antal anteckningar, synkronisering, sammanfattningar, quiz och transkribering, beroende på plan.
desktop-billing-code-essai = KOD ELLER PROVPERIOD
desktop-billing-actualiser-mes-droits = Uppdatera min plan
desktop-billing-questions-frequentes = VANLIGA FRÅGOR
desktop-billing-abonnement-suit-compte-encre-connectez = • Din prenumeration följer ditt Dowze Note-konto: logga in med samma konto på dina andra enheter.
desktop-billing-vous-avez-paye-mais-offre = • Har du betalat men planen har inte ändrats? Använd ”Uppdatera min plan”; kontakta annars supporten.

## Bureau : textes avec valeurs (Tr.t1 / t2 / t3)
desktop-app-deplacer = Flytta { $a }
desktop-app-dupliquer = Duplicera { $a }
desktop-app-masquer = Dölj { $a }
desktop-app-ajouter = Lägg till { $a }
desktop-app-papier = Papper { $a }
desktop-app-exporter = Exportera ”{ $a }”
desktop-app-ouverte = { " " }· öppen
desktop-app-modele = Mall { $a }, { $b }
desktop-app-connecter-encre = Anslut { $a } till Dowze Note
desktop-app-pourra = { $a } KOMMER ATT KUNNA:
desktop-app-autoriser = Tillåt { $a }
desktop-app-retournez-continuer = Gå tillbaka till { $a } för att fortsätta.
desktop-app-modification = Ändrad
desktop-app-creation = Skapad
desktop-app-modification-s-attente-envoi = { $a } ändring(ar) väntar på att skickas
desktop-app-serveur = Server: { $a }
desktop-app-usage-mois-ci = Användning den här månaden: { $a }
desktop-app-note-s-recuperables-pendant-30 = { $a } anteckning(ar). Kan återställas i 30 dagar och raderas sedan permanent. En återställd anteckning hamnar i sin mapp eller i ”Ej sorterade”.
desktop-app-enregistrement-cours-2 = Inspelning pågår i { $a }
desktop-app-enregistrement-cours-3 = Inspelning pågår i ”{ $a }” · { $b }
desktop-audio-extra-source-enregistrement = Inspelningskälla: { $a }
desktop-audio-extra-autorise = Tillåten
desktop-audio-extra-refuse-autorisez-encre-reglages-systeme = Nekad: tillåt Dowze Note i Systeminställningar
desktop-audio-extra-pas-encore-demande-systeme-demandera = Inte efterfrågad än: systemet frågar vid första inspelningen
desktop-audio-extra-verifie-enregistrement-systeme-ne-permet = Kontrolleras vid inspelning (systemet låter inte appar läsa av det)
desktop-audio-extra-indisponible-cet-ordinateur = Inte tillgängligt på den här datorn
desktop-audio-extra-db = { $a } dB
desktop-audio-extra-telechargement = , laddar ned { $a } %
desktop-audio-extra-telechargement-2 = Laddar ned… { $a } %
desktop-audio-extra-telechargement-interrompu-reprise-possible = Nedladdningen pausades vid { $a } % (kan återupptas)
desktop-audio-extra-supprimer-modele = Radera modellen { $a }
desktop-audio-extra-langue-transcription = Transkriberingsspråk: { $a }
desktop-audio-extra-telechargement-modele = Laddar ned modellen… { $a } %
desktop-audio-extra-transcription = Transkriberar… { $a } %
desktop-audio-extra-modele = Modell: { $a }
desktop-audio-extra-lire-passage = Spela upp från { $a }: { $b }
desktop-audio-extra-sous-titres-direct = Liveundertexter: { $a }
desktop-billing-mensuel = Månadsvis
desktop-billing-annuel = Årsvis
desktop-billing-choisir = Välj { $a }
desktop-calendar-connecte = Ansluten till { $a }
desktop-calendar-ajoute-vous = { " " }· tillagd av dig
desktop-calendar-supprimer = Radera ”{ $a }”
desktop-calendar-examen = Tenta
desktop-calendar-termine = { " " }· avslutad
desktop-calendar-modifier = Redigera ”{ $a }”
desktop-calendar-retirer = Ta bort ”{ $a }”
desktop-editor-style-favori = Favoritstil { $a }
desktop-editor-couleur-recente = Senaste färg { $a }
desktop-editor-teinte-nuance = Nyans { $a }, ton { $b }
desktop-editor-page-note = Anteckningssida { $a }
desktop-editor-taille = Storlek { $a }
desktop-editor-page-2 = Sida { $a }
desktop-editor-arreter-enregistrement = Stoppa inspelningen, { $a }
desktop-editor-vitesse-2 = Hastighet { $a }
desktop-editor-pause = Pausad ·{ " " }
desktop-editor-enregistrement = Spelar in ·{ " " }
desktop-editor-graves = Bas
desktop-editor-bas-mediums = Lägre mellanregister
desktop-editor-mediums = Mellanregister
desktop-editor-aigus = Diskant
desktop-editor-brillance = Närvaro
desktop-editor-microphone-2 = Mikrofon { $a }
desktop-editor-enregistrement-commence-2 = Inspelningen startar om { $a }
desktop-editor-restante-s = { $a } kvar
desktop-editor-vue-s = { $a } visade
desktop-editor-cartes-2 = { $a }, { $b } kort
desktop-editor-carte-s = { $a } kort
desktop-editor-nouvelle-s = { $a } nya
desktop-editor-cours-apprentissage = { $a } under inlärning
desktop-editor-revoir = { $a } att repetera
desktop-editor-supprimer-carte = Radera kort { $a }
desktop-editor-modification-s-attente = , { $a } ändring(ar) väntar
desktop-editor-synthese-quiz-fiches = Sammanfattning, quiz, studiekort
desktop-editor-etude-ia-serveur-non-configure = AI-studier: servern är inte konfigurerad
desktop-editor-discussion-serveur-non-configure = Chatt: servern är inte konfigurerad
desktop-editor-fermer-onglet = Stäng fliken { $a }
desktop-editor-zoom = Zoom { $a }
desktop-editor-convertir-texte-indisponible-version = Konvertera till text: inte tillgängligt i den här versionen
desktop-editor-convertir-latex-indisponible-version = Konvertera till LaTeX: inte tillgängligt i den här versionen
desktop-editor-convertir-graphe-indisponible-version = Konvertera till graf: inte tillgängligt i den här versionen
desktop-editor-aucun-autocollant-selectionnez-traits-lasso = Inga klistermärken. Markera penndrag med lassot och välj sedan ”Spara som klistermärke”.
desktop-editor-autocollant-2 = Klistermärke { $a }
desktop-learn-usage-ia = AI-användning: { $a }
desktop-learn-question = Fråga { $a } av { $b }
desktop-learn-score = Resultat: { $a } %
desktop-learn-juste-s-fausse-s-passee = { $a } rätt · { $b } fel · { $c } överhoppade
desktop-learn-courte = Kort
desktop-learn-longue = Lång
desktop-learn-synthese = Sammanfattning { $a }
desktop-learn-questions-pretes = { $a } frågor klara
desktop-learn-paquet-fiches-ajoute-note-il = Kortleken ”{ $a }” ({ $b } kort) har lagts till i anteckningen: den kommer via synkroniseringen.
desktop-learn-fiches-generees-note-lecture-seule = { $a } kort skapade (skrivskyddad anteckning: inte tillagda).
desktop-learn-inserer-quand-meme = Infoga ändå
desktop-learn-vous = Du: { $a }
desktop-learn-image-s-jointe-s = { $a } bild(er) bifogade
desktop-learn-interrompu = { " " }(avbrutet)
desktop-learn-assistant = Assistent: { $a }
desktop-learn-sources-note-s-citee-s = Källor: { $a } anteckning(ar) citerade
desktop-learn-toute-bibliotheque = Hela biblioteket
desktop-learn-retirer = Ta bort { $a }
desktop-library-separateur = Avdelare { $a }
desktop-library-dossier-notes = Mapp { $a }, { $b } anteckningar
desktop-library-note = Anteckning { $a }, { $b }
desktop-library-supprimee-j-restants = Raderad · { $a } dagar kvar
desktop-library-pages = { $a } sidor
desktop-library-page = { $a } sida
desktop-library-menu-note = Anteckningsmeny { $a }
desktop-library-notes-selectionnees = { $a } anteckningar markerade
desktop-library-trier = Sortera efter { $a }
desktop-recognize-langue-globale-2 = Globalt språk ({ $a })
desktop-recognize-non-reconnue-moteur = { " " }(stöds inte av den här motorn)
desktop-recognize-langue-ecriture-note = Anteckningens handskriftsspråk: { $a }
desktop-recognize-langue-ecriture-2 = Handskriftens språk: { $a }
desktop-recognize-moteur-ecriture = Handskriftsmotor: { $a }
desktop-recognize-mo = { $a } · { $b } MB
desktop-recognize-echec = Misslyckades: { $a }
desktop-recognize-telecharger = Ladda ned { $a }
desktop-recognize-taille-mo-enregistre-cache-encre = Storlek: { $a } MB · sparas i Dowze Notes cache (återanvänds sedan, kan tas bort i Inställningar).
desktop-recognize-telechargement-mo = Laddar ned… { $a } % ({ $b } / { $c } MB)
desktop-recognize-apercu-indisponible = Förhandsvisning inte tillgänglig: { $a }
desktop-audio-extra-transcrit-2 = Transkriberad · { $a }

## Bureau : messages produits par Rust (toasts, erreurs, dialogues)
desktop-audio-enregistrement-exporte = Inspelningen har exporterats
desktop-calendar-cours = KURSER
desktop-calendar-examens-echeances = TENTOR OCH DEADLINES
desktop-calendar-autres = ÖVRIGT
desktop-calendar-min = { $a } · om { $b } min
desktop-calendar-1-min = { $a } · om 1 min
desktop-calendar-commence-maintenant = { $a } · börjar nu
desktop-calendar-cours-ajoute-calendrier = Kursen har lagts till i kalendern.
desktop-engines-copie-arrive = Kopian är på väg…
desktop-engines-copies-creees-notes-synchronisees-arrivent = Kopior skapade; synkroniserade anteckningar är på väg…
desktop-engines-importer-cartes = Importera kort
desktop-engines-cartes-txt-csv-anki = Kort (TXT, CSV, Anki)
desktop-engines-exporter-texte = Exportera text
desktop-engines-exporter-pages-images = Exportera sidor som bilder
desktop-engines-image-s-exportee-s = { $a } bild(er) exporterade till { $b }
desktop-engines-images-ajoutees-pages = Bilder tillagda som sidor
desktop-engines-images-importees-page-image = Bilder importerade (en sida per bild)
desktop-engines-import-images-impossible = Det gick inte att importera bilderna
desktop-engines-export-bibliotheque-impossible = Det gick inte att exportera biblioteket
desktop-engines-restaurer-archive = Återställ ett arkiv
desktop-engines-archive-encre = Dowze Note-arkiv
desktop-engines-note-s-restauree-s = { $a } anteckning(ar) återställda
desktop-engines-ignoree-s = , { $a } överhoppade
desktop-engines-choisissez-abord-paquet = Välj en kortlek först
desktop-engines-exporter-cartes = Exportera kort
desktop-learn-importee-note-arrive-synchronisation = ”{ $a }” har importerats: anteckningen kommer via synkroniseringen.
desktop-learn-note-n-pas-encore-cet = den här anteckningen finns inte på den här enheten än
desktop-learn-ouverture-impossible = Det gick inte att öppna: { $a }
desktop-learn-page-s-ajoutee-s-depuis = { $a } sida/sidor tillagda från ”{ $b }”
desktop-learn-importe-nouvelle-note = ”{ $a }” har importerats som en ny anteckning
desktop-learn-creee-serveur-elle-arrive-synchronisation = ”{ $a }” har skapats på servern: den kommer via synkroniseringen
desktop-learn-ouvrez-abord-note = Öppna en anteckning först
desktop-learn-texte-transcriptions-reunis-notes-completes = Text och transkriptioner sammanslagna till fullständiga anteckningar
desktop-learn-synthese-inseree-note-z-annuler = Sammanfattningen har infogats i anteckningen (⌘Z för att ångra)
desktop-learn-copie-presse-papiers-markdown = Kopierat till urklipp (Markdown)
desktop-learn-joindre-images = Bifoga bilder
desktop-learn-images = Bilder
desktop-learn-lecture-impossible = Det gick inte att läsa: { $a }
desktop-learn-ouvrez-abord-note-qui-recevra = Öppna först anteckningen som ska ta emot dokumentet
desktop-learn-convertir-document-office-serveur = Konvertera ett Office-dokument (server)
desktop-learn-conversion-serveur = Konverterar ”{ $a }” på servern…
desktop-phase2-presentation-note-gauche-recopiee-autre = Presentation: den vänstra anteckningen speglas på den andra skärmen (Esc för att avsluta).
desktop-phase2-ouvrez-seconde-note-vue-partagee = Öppna en andra anteckning (delad vy) för att spegla den.
desktop-phase2-reponse-inattendue = oväntat svar
desktop-phase2-modele-applique = Mallen ”{ $a }” har tillämpats
desktop-phase2-enregistre-inserer-autocollant = ”{ $a }” har sparats (Infoga ▸ Klistermärke)
desktop-phase2-trait-s-cree-s-partir = { $a } penndrag skapade från bilden
desktop-phase2-pipette-rien-lire-ici = Pipett: inget att läsa av här.
desktop-phase2-import-impossible = Det gick inte att importera ”{ $a }”
desktop-phase2-fichier-s-importe-s = { $a } fil(er) importerade
desktop-phase2-aucune-note = Ingen anteckning
desktop-platform-pdf-illisible-impression = Den här PDF:en kan inte läsas för utskrift
desktop-platform-aucune-application-ne-sait-imprimer = Ingen app kan skriva ut PDF:er
desktop-platform-ouverture-code = öppnar { $a }: kod { $b }
desktop-platform-ouverture = öppnar { $a }: { $b }
desktop-platform-lien-non-ouvert-schema-non = länken öppnades inte (schemat stöds inte): { $a }
desktop-platform-affichage = visar { $a }: { $b }
desktop-recognize-lecture-pdf-scannes-images-ecriture = Läser skannade PDF:er och bilder samt handskrift utanför macOS (Apache-2.0).
desktop-recognize-formules-manuscrites-latex-mit = Handskrivna formler → LaTeX (MIT).
desktop-recognize-lecture-secours-alphabet-latin-sans = Reservläsare, latinska alfabetet utan diakritiska tecken (MIT / Apache-2.0).
desktop-recognize-pages-ecriture-indexees-attente = Indexerade handskriftssidor: { $a }, väntande: { $b }
desktop-recognize-page-s-document-lire = { $a } dokumentsida/-sidor att läsa
desktop-recognize-modele-installe-2 = Modellen { $a } har installerats
desktop-recognize-telechargement-impossible = Nedladdningen misslyckades: { $a }
desktop-recognize-ecriture-convertie-texte = Handskriften har konverterats till text
desktop-recognize-formule-convertie-latex = Formeln har konverterats till LaTeX
desktop-recognize-graphe-place = Grafen har placerats
desktop-recognize-conversion-formules-manuscrites-latex-utilise = Konverteringen av handskrivna formler till LaTeX använder Pix2Text MFR-modellen, som laddas ned en gång. Konverteringen fortsätter så snart den har installerats.
desktop-sys-transcription-terminee = Transkriberingen är klar
desktop-sys-enregistrement-transcrit = Din inspelning har transkriberats.
desktop-sys-transcrite = ”{ $a }” har transkriberats.
desktop-sys-arretez-enregistrement-avant-quitter = Stoppa inspelningen innan du avslutar.
desktop-sys-arretez-enregistrement-avant-redemarrer-mettre = Stoppa inspelningen innan du startar om för att uppdatera.
desktop-sys-desactivee-reglages-systeme = Avstängt i Systeminställningar.
desktop-sys-autoriser-reglages-systeme-general-ouverture = Tillåt det i Systeminställningar ▸ Allmänt ▸ Inloggningsobjekt.
desktop-sys-indisponible = Inte tillgängligt: { $a }
desktop-sys-mises-jour-gerees-hors-encre = Uppdateringar hanteras utanför Dowze Note (utvecklingsversion eller systempaket).
desktop-sys-aucun-flux-mises-jour-configure = Inget uppdateringsflöde har konfigurerats.
desktop-sys-pas-encore-verifie = Inte kontrollerat än.
desktop-sys-recherche-mises-jour = Söker efter uppdateringar…
desktop-sys-encre-jour = Dowze Note är uppdaterat.
desktop-sys-telechargement-mise-jour = Laddar ned uppdateringen… { $a } %
desktop-sys-version-prete-redemarrer-installer = Version { $a } är redo: starta om för att installera den.
desktop-sys-echec-mise-jour = Uppdateringen misslyckades: { $a }
desktop-sys-ouverture-session = Inloggningsobjekt: { $a }
desktop-text-sur = { $a } av { $b }
desktop-text-resultat-s = { $a } resultat
desktop-transcribe-passage-trouve-enregistrement = Avsnittet hittades i inspelningen vid { $a }
desktop-transcribe-aucune-transcription-copier = Ingen transkription att kopiera
desktop-transcribe-transcription-copiee = Transkriptionen har kopierats
desktop-app-supprimer-definitivement-notes = Radera { $a } anteckningar permanent?
desktop-app-supprimer-note = Radera den här anteckningen?
desktop-app-supprimer-notes = Radera { $a } anteckningar?
desktop-app-notes-restent-30-jours-supprimees = Anteckningarna ligger kvar i ”Nyligen raderade” i 30 dagar.
desktop-app-supprimer = Radera ”{ $a }”?
desktop-app-dossier-ses-sous-dossiers-note = Mappen, dess undermappar och { $a } anteckning(ar) flyttas till ”Nyligen raderade”.
desktop-app-deplacer-note-vers = Flytta anteckningen till…
desktop-app-deplacer-notes-vers = Flytta { $a } anteckningar till…
desktop-app-toutes-notes-supprimees-seront-effacees = Alla raderade anteckningar tas bort permanent.
desktop-app-inserer-image = Infoga en bild
desktop-app-aucune-note-ouverte = Ingen anteckning är öppen
desktop-app-insertion-impossible = Det gick inte att infoga ”{ $a }”
desktop-app-importer-encre = Importera till Dowze Note
desktop-app-documents-images = Dokument och bilder
desktop-app-inserer-pdf-images-pages = Infoga en PDF eller bilder som sidor
desktop-app-pdf-images = PDF och bilder
desktop-app-page-s = { $a } sida/sidor
desktop-app-import-note-compiler-avec-fonction = Import av .note: bygg med funktionen legacy-note
desktop-app-conversion-office-compiler-avec-fonction = Office-konvertering: bygg med funktionen office (LibreOffice krävs)
desktop-app-note-importee = Anteckningen har importerats
desktop-app-disposition-paginee-appliquee = Sidindelad layout har tillämpats
desktop-app-disposition-sans-pages-appliquee = Sidlös layout har tillämpats
desktop-app-tableau-blanc-applique = Whiteboard har tillämpats
desktop-app-six-niveaux-dossiers-plus = Högst sex mappnivåer.
desktop-app-deplacement-impossible-boucle-plus-six = Det går inte att flytta (loop eller fler än sex nivåer).
desktop-app-rien-verrouille-page = Inget är låst på den här sidan
desktop-app-element-s-deverrouille-s = { $a } objekt upplåsta
desktop-app-verrouille-clic-droit-page-deverrouiller = Låst — högerklicka på sidan för att låsa upp
desktop-engines-exporte = Exporterad: { $a }
desktop-engines-ecriture-impossible = Det gick inte att skriva filen
desktop-audio-exporter-enregistrement = Exportera inspelning
desktop-learn-conversion-office = Office-konvertering
desktop-learn-documents = Dokument
desktop-phase2-autocollant-numero = Klistermärke { $a }
desktop-phase2-couleur-prise = Hämtad färg: { $a }
desktop-sys-enregistrement-audio-cours = Ljudinspelning pågår
desktop-sys-lien-non-reconnu = Okänd Dowze Note-länk.
desktop-text-formule-erreur = Formel: { $a }
desktop-app-conversion-erreur = Konvertering: { $a }
desktop-calendar-kind-course = Kurs
desktop-calendar-kind-deadline = Deadline

# Compte : e-mail et mot de passe (comptes Supabase)
web-account-intro = Ett konto för webbplatsen och alla Dowze Note-appar.
web-account-name = Namn (valfritt)
web-account-password = Lösenord
web-account-sign-in = Logga in
web-account-create = Skapa konto
web-account-switch-login = Har du ett konto? Logga in
web-account-switch-register = Inget konto? Skapa ett

# Étiquettes et barre latérale de la bibliothèque
desktop-library-tags = Tags
desktop-library-edit-tags = Edit tags…
desktop-library-tags-hint = Separate tags with commas.
desktop-library-collapse-sidebar = Collapse sidebar
desktop-library-expand-sidebar = Expand sidebar
desktop-library-resize-sidebar = Resize sidebar
