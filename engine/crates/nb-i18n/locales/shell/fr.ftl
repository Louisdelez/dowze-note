# Dowze Note — textes des coquilles (espace « shell » de nb-i18n), français, langue de référence.
# Clés préfixées par coquille ou par écran (ios-*, auth-*, account-*…) ; aucune clé commune avec les catalogues du cœur.
# Origine : coquille iOS (apps/dowze-note-ios), versée dans nb-i18n le 14 novembre 2026.

## Commun
common-ok = OK
common-cancel = Annuler
common-close = Fermer
common-later = Plus tard
settings-title = Réglages

## Connexion
auth-title = Connexion
auth-intro = Connectez-vous pour synchroniser vos notes, utiliser Learn, le chat et le calendrier.
auth-server = Serveur Dowze Note
auth-server-missing = Indiquez d'abord l'adresse du serveur Dowze Note.
auth-email = Adresse e-mail
auth-send-link = Recevoir un lien de connexion
auth-link-sent = Lien envoyé à { $email } : ouvrez-le sur cet appareil.
auth-apple = Continuer avec Apple
auth-or = ou
auth-signing-in = Connexion…
auth-signed-in = Connecté en tant que { $email }.
auth-invalid-email = Adresse e-mail invalide.
auth-offline = Serveur injoignable. Vérifiez la connexion et l'adresse du serveur.
auth-sso-required = Votre organisation impose sa propre connexion (SSO).
auth-link-expired = Ce lien a expiré ou a déjà servi. Demandez-en un nouveau.
auth-not-supported = Ce serveur ne prend pas encore en charge ce mode de connexion.
auth-too-many = Trop de tentatives. Réessayez dans quelques minutes.
auth-failed = La connexion a échoué.
auth-apple-failed = Sign in with Apple n'a pas abouti.
auth-session-expired = Votre session a expiré : reconnectez-vous.

## Compte (réglages)
account-header = Compte
account-signed-in-as = Connecté : { $email }
account-signed-out = Non connecté
account-sign-in = Se connecter…
account-sign-out = Se déconnecter
account-sign-out-title = Se déconnecter ?
account-sign-out-message = Les notes restent sur cet appareil ; la synchronisation s'arrête jusqu'à la prochaine connexion.
account-delete = Supprimer le compte…
account-delete-title = Supprimer votre compte ?
account-delete-message = Votre compte et toutes vos données sur le serveur (notes, enregistrements, abonnement associé) seront effacés définitivement après un délai de { $days } jours. Vous serez déconnecté de tous vos appareils. Pendant ce délai, il suffit de vous reconnecter pour annuler. Un abonnement App Store se résilie dans les réglages d'abonnement d'Apple.
account-delete-confirm = Supprimer
account-delete-scheduled = Suppression prévue le { $date }.
account-delete-cancel-hint = Reconnectez-vous avant cette date pour annuler la suppression.
account-delete-cancel = Annuler la suppression (se reconnecter)…
account-delete-failed = La suppression n'a pas pu être demandée : { $reason }
account-subscriptions = Gérer l'abonnement App Store

## Accord pour l'IA
consent-title-learn = Learn utilise une IA
consent-title-chat = Le chat utilise une IA
consent-title-syllabus = L'analyse du syllabus utilise une IA
consent-body = Pour répondre, le contenu concerné (texte de la note, transcriptions, question, document du syllabus) est envoyé à notre serveur puis à Anthropic, qui le traite pour produire la réponse. Anthropic ne l'utilise pas pour entraîner ses modèles. Vous pouvez retirer cet accord à tout moment dans Réglages › Compte.
consent-body-minor = L'IA est désactivée par défaut sur votre compte. Si vous l'activez, le contenu concerné sera envoyé à Anthropic pour traitement.
consent-accept = J'accepte
consent-enable = Activer l'IA
consent-decline = Ne pas utiliser l'IA
consent-blocked-minor = Les fonctions d'IA ne sont pas disponibles pour votre tranche d'âge.
consent-blocked-org = Votre établissement a désactivé les fonctions d'IA.
consent-settings = Fonctions d'IA (Learn, chat, syllabus)
consent-on = Accord donné le { $date }
consent-off = Pas d'accord
consent-withdraw = Retirer l'accord
consent-withdrawn = Accord retiré : plus aucun contenu n'est envoyé à l'IA.
consent-grant = Donner l'accord…

## Signalement d'une réponse de l'IA
report-button = Signaler cette réponse
report-title = Pourquoi signaler cette réponse ?
report-reason-inaccurate = Inexacte ou trompeuse
report-reason-harmful = Dangereuse
report-reason-offensive = Offensante
report-reason-sexual = Contenu sexuel
report-reason-self-harm = Automutilation ou suicide
report-reason-privacy = Atteinte à la vie privée
report-reason-copyright = Droits d'auteur non respectés
report-reason-other = Autre
report-comment = Précisez (facultatif)
report-send = Envoyer
report-thanks = Merci : le signalement a été envoyé.
report-queued = Signalement enregistré : il sera envoyé dès que possible.

## Éditeur et bibliothèque
editor-assets-loading = { $count ->
    [one] 1 élément en cours de téléchargement…
   *[other] { $count } éléments en cours de téléchargement…
}
library-duplicate-remote = La copie arrive par la synchronisation.
transcribe-disk-full = Espace insuffisant : il faut { $needed } Mo libres, { $free } Mo disponibles.
billing-restore-none = Aucun achat à restaurer.
billing-restore-failed = Restauration impossible : { $reason }

## Interface de la coquille (textes migrés, clés ios-<écran>-…)
ios-app-defaut = Défaut
ios-app-import-impossible = Import impossible
ios-app-ouvrir-note = Ouvrir la note
ios-app-presentation = Présentation
ios-audio-aucun-enregistrement-cette-note = Aucun enregistrement dans cette note.
ios-audio-avancer-10-secondes = Avancer de 10 secondes
ios-audio-exporter-wav = Exporter (WAV)…
ios-audio-lire = Lire
ios-audio-masquer-encre-venir = Masquer l'encre à venir
ios-audio-montrer-encre-venir = Montrer l'encre à venir
ios-audio-passer-decompte = Passer le décompte
ios-audio-pause = Pause
ios-audio-reculer-10-secondes = Reculer de 10 secondes
ios-audio-renommer-enregistrement = Renommer l'enregistrement
ios-audio-reprendre = Reprendre
ios-audio-transcriptions = Transcriptions…
ios-audio-vitesse = Vitesse
ios-audio-vitesse-lecture = Vitesse de lecture
ios-billing-abonnement = Abonnement
ios-billing-abonnement-gere-par-votre-organisation = Abonnement géré par votre organisation : contactez votre administrateur.
ios-billing-abonnement-indisponible = Abonnement indisponible.
ios-billing-abonnement-votre-organisation-n-est = L'abonnement de votre organisation n'est plus actif.
ios-billing-achat-attente-autorisation = Achat en attente d'autorisation.
ios-billing-activation-abonnement = Activation de l'abonnement…
ios-billing-actualiser = Actualiser
ios-billing-code-offre = Code d'offre
ios-billing-gere-par-apple = Géré par Apple
ios-billing-gerer-abonnement = Gérer l'abonnement
ios-billing-ne-se-reinitialise-jamais = , ne se réinitialise jamais
ios-billing-offres = Offres
ios-billing-ouverture-app-store = Ouverture de l'App Store…
ios-billing-plus-tard = Plus tard
ios-billing-restaurer-achats = Restaurer les achats
ios-billing-utiliser-code = Utiliser un code
ios-billing-valider = Valider
ios-billing-verification-achat = Vérification de l'achat…
ios-billing-vie = à vie
ios-billing-voir-offres = Voir les offres
ios-calendar-acces-calendrier-expire-reconnectez = L'accès au calendrier a expiré : reconnectez-le.
ios-calendar-ajout-cours = Ajout du cours…
ios-calendar-ajouter-cours = Ajouter le cours
ios-calendar-ajouter-url-calendrier = Ajouter l'URL d'un calendrier…
ios-calendar-analyse-syllabus-echoue = L'analyse du syllabus a échoué.
ios-calendar-aucun-evenement-venir = Aucun événement à venir.
ios-calendar-calendrier = Calendrier
ios-calendar-calendrier-indisponible = Calendrier indisponible.
ios-calendar-chargement-evenements = Chargement des événements…
ios-calendar-compte-connecte-ne-donne-pas = Le compte connecté ne donne pas accès à l'agenda : reconnectez-le en cochant l'agenda.
ios-calendar-comptes = Comptes
ios-calendar-connecte = Connecté
ios-calendar-connecter-google-agenda = Connecter Google Agenda
ios-calendar-connecter-outlook-microsoft = Connecter Outlook (Microsoft)
ios-calendar-cours = Cours
ios-calendar-cours-2 = En cours
ios-calendar-deconnecter = Déconnecter
ios-calendar-deconnecter-ce-calendrier = Déconnecter ce calendrier ?
ios-calendar-evenements-ce-compte-ne-seront = Les événements de ce compte ne seront plus affichés.
ios-calendar-fermer = Fermer
ios-calendar-flux-ics-webcal = Flux ICS ou webcal
ios-calendar-ignorer = Ignorer
ios-calendar-importer-syllabus = Importer un syllabus…
ios-calendar-impossible-charger-evenements = Impossible de charger les événements.
ios-calendar-jour-precedent = Jour précédent
ios-calendar-jour-suivant = Jour suivant
ios-calendar-nom-cours = Nom du cours
ios-calendar-nom-cours-toucher-modifier = Nom du cours (toucher pour modifier)
ios-calendar-ouvre-note-lance-enregistrement = Ouvre la note et lance l'enregistrement
ios-calendar-pdf-plan-cours = PDF du plan de cours
ios-calendar-pensez-prevenir-participants-avant-enregistrer = Pensez à prévenir les participants avant d'enregistrer.
ios-calendar-reconnecter = À reconnecter
ios-calendar-rejoindre-reunion = Rejoindre la réunion
ios-calendar-sans-acces-agenda = Sans accès à l'agenda
ios-calendar-synchronisation = Synchronisation…
ios-calendar-synchroniser = Synchroniser
ios-calendar-termine = Terminé
ios-calendar-toucher-retirer = Toucher pour retirer
ios-calendar-toute-journee = Toute la journée
ios-calendar-url-calendrier = URL du calendrier
ios-canvas-aucun-format-surface = aucun format de surface
ios-canvas-ecrivez-avec-apple-pencil-pincez = Écrivez avec l'Apple Pencil. Pincez pour zoomer.
ios-canvas-page-note = Page de la note
ios-canvas-surface-non-prise-charge = surface non prise en charge
ios-common-ajouter = Ajouter
ios-common-ajouter-page = Ajouter une page
ios-common-annuler = Annuler
ios-common-application-non-prete = application non prête
ios-common-arreter-enregistrement = Arrêter l'enregistrement
ios-common-bibliotheque = Bibliothèque
ios-common-calendrier = Calendrier…
ios-common-desactive = Désactivé
ios-common-dupliquer = Dupliquer
ios-common-ecriture = Écriture
ios-common-enregistrer = Enregistrer
ios-common-export-impossible = Export impossible
ios-common-image = Image
ios-common-inserer = Insérer
ios-common-langue = Langue
ios-common-legal-us = Légal US
ios-common-lettre-us = Lettre US
ios-common-ligne = Ligné
ios-common-modeles = Modèles
ios-common-note-fermee = note fermée
ios-common-note-sans-titre = Note sans titre
ios-common-ok = OK
ios-common-ouvrir-nouvelle-fenetre = Ouvrir dans une nouvelle fenêtre
ios-common-palette = Palette
ios-common-papier = Papier
ios-common-pointille = Pointillé
ios-common-quadrille = Quadrillé
ios-common-reessayer = Réessayer
ios-common-reglages = Réglages
ios-common-renommer = Renommer
ios-common-renommer-2 = Renommer…
ios-common-retirer = Retirer
ios-common-supprimer = Supprimer
ios-common-transcriptions = Transcriptions
ios-common-uni = Uni
ios-editor-arreter-presentation = Arrêter la présentation
ios-editor-aucun-ecran-externe = Aucun écran externe
ios-editor-audio-note = Audio de la note…
ios-editor-autocollants = Autocollants…
ios-editor-autorisez-encre-utiliser-micro-reglages = Autorisez Dowze Note à utiliser le micro dans Réglages › Confidentialité.
ios-editor-branchez-ecran-choisissez-recopie-ecran = Branchez un écran ou choisissez « Recopie de l'écran » vers un téléviseur AirPlay, puis réessayez.
ios-editor-cartes-etude = Cartes d'étude…
ios-editor-changer-note = Changer de note…
ios-editor-conversion-impossible = Conversion impossible
ios-editor-disposition = Disposition
ios-editor-enregistrement-impossible = Enregistrement impossible
ios-editor-enregistrer-fichiers = Enregistrer dans Fichiers
ios-editor-formule = Formule
ios-editor-gestionnaire-pages = Gestionnaire de pages
ios-editor-graphique = Graphique…
ios-editor-image-depuis-fichiers = Image depuis Fichiers…
ios-editor-image-encre-depuis-fichiers = Image → encre depuis Fichiers…
ios-editor-learn-chat = Learn et chat…
ios-editor-micro-non-autorise = Micro non autorisé
ios-editor-mode-concentration = Mode concentration
ios-editor-modele = Modèle…
ios-editor-modeles-page = Modèles de page…
ios-editor-ntb-fichiers = .ntb dans Fichiers…
ios-editor-options-note = Options de la note
ios-editor-page-vierge = Page vierge
ios-editor-papier-format = Papier et format…
ios-editor-partager-exporter = Partager et exporter
ios-editor-pdf-fichiers = PDF dans Fichiers…
ios-editor-photo = Photo…
ios-editor-photo-encre = Photo → encre…
ios-editor-photos-pages = Photos en pages…
ios-editor-presenter-ecran-externe = Présenter sur l'écran externe
ios-editor-quitter-mode-concentration = Quitter le mode concentration
ios-editor-rechercher-note = Rechercher dans la note…
ios-editor-retablir = Rétablir
ios-editor-tableau = Tableau
ios-editor-zone-texte = Zone de texte
ios-features-aucun-autocollant-selectionnez-encre-puis = Aucun autocollant. Sélectionnez de l'encre puis « Enregistrer comme autocollant ».
ios-features-autocollant = Autocollant
ios-features-autocollants = Autocollants
ios-features-modele = Modèle
ios-features-nouvel-autocollant = Nouvel autocollant
ios-features-nouvelle-page = Nouvelle page
ios-features-recherche = Recherche
ios-features-rechercher = Rechercher
ios-features-rechercher-note = Rechercher dans la note
ios-files-creation-impossible = création impossible
ios-files-identifiant-invalide = identifiant invalide
ios-files-note-introuvable = note introuvable
ios-files-notes-note-ne-sont-pas = Les notes .note ne sont pas encore importées sur iPad (fonction legacy-note).
ios-files-url-sans-chemin = URL sans chemin
ios-graph-active = Activé
ios-graph-ajouter-fonction = Ajouter une fonction
ios-graph-axes = Axes
ios-graph-bornes-x = Bornes de x
ios-graph-bornes-y = Bornes de y
ios-graph-convertir-aussi-formules = Convertir aussi les formules
ios-graph-courbes-seules = Courbes seules
ios-graph-ecriture-manuscrite = Écriture manuscrite
ios-graph-exemples-x-2-sin-x = Exemples : x^2, sin(x), y = 2x + 1, g(x) = ln x.
ios-graph-fonction = Fonction
ios-graph-fonctions = Fonctions
ios-graph-graduations = Graduations en π
ios-graph-graphique = Graphique
ios-graph-indexer-ecriture-recherche = Indexer l'écriture pour la recherche
ios-graph-langue-ecriture = Langue de l'écriture
ios-graph-modifier-graphique = Modifier le graphique
ios-graph-nouvelle-fonction = Nouvelle fonction
ios-graph-placer = Placer
ios-graph-points-remarquables = Points remarquables
ios-graph-quadrillage = Quadrillage
ios-graph-reconnaissance-indisponible-cet-appareil = Reconnaissance indisponible sur cet appareil.
ios-graph-reconnaissance-utilise-apple-vision-appareil = La reconnaissance utilise Apple Vision, sur l'appareil. L'indexation se fait au repos, une page à la fois.
ios-keys-affichage = Affichage
ios-learn-actions-mener = Actions à mener
ios-learn-ajoute-note = , ajouté à la note
ios-learn-annule = Annulé
ios-learn-arreter = Arrêter
ios-learn-autoriser = Autoriser
ios-learn-commencer-quiz = Commencer le quiz
ios-learn-completer-mes-notes = Compléter mes notes
ios-learn-conversations-precedentes = Conversations précédentes
ios-learn-discuter-cette-note = Discuter de cette note
ios-learn-discuter-toutes-mes-notes = Discuter de toutes mes notes
ios-learn-ecrire-message = Écrire un message…
ios-learn-envoyer = Envoyer
ios-learn-etudier-cette-note = Étudier cette note
ios-learn-explique-moi = Explique-moi
ios-learn-fermer-quiz = Fermer le quiz
ios-learn-fiches = Fiches
ios-learn-learn-chat-utilisent-serveur-encre = Learn et Chat utilisent le serveur Dowze Note : connectez-vous dans Réglages › Compte.
ios-learn-message = Message
ios-learn-nouvelle-conversation = Nouvelle conversation
ios-learn-passer = Passer
ios-learn-points-cles = Points clés
ios-learn-pret = Prêt
ios-learn-question-precedente = Question précédente
ios-learn-question-suivante = Question suivante
ios-learn-quota-ia-atteint-cette-periode = Quota de l'IA atteint pour cette période.
ios-learn-recommencer = Recommencer
ios-learn-refuser = Refuser
ios-learn-synthese = Synthèse
ios-learn-textes-trous = Textes à trous
ios-learn-vous = Vous
ios-library-ajouter-aux-favorites = Ajouter aux favorites
ios-library-cette-action-est-irreversible = Cette action est irréversible.
ios-library-corbeille = Corbeille
ios-library-date-creation = Date de création
ios-library-date-modification = Date de modification
ios-library-deplacer-vers = Déplacer vers
ios-library-deplier = Déplier
ios-library-discuter-mes-notes = Discuter de mes notes…
ios-library-dossiers = Dossiers
ios-library-favorite = Favorite
ios-library-favorites = Favorites
ios-library-grille = Grille
ios-library-importer = Importer…
ios-library-impossible-ouvrir-note = Impossible d'ouvrir la note
ios-library-liste = Liste
ios-library-mettre-corbeille = Mettre à la corbeille
ios-library-non-classees = Non classées
ios-library-notes-seront-supprimees-definitivement = Les notes seront supprimées définitivement.
ios-library-nouveau-dossier = Nouveau dossier
ios-library-nouveau-separateur = Nouveau séparateur
ios-library-nouveau-sujet = Nouveau sujet
ios-library-nouveau-sujet-separateur = Nouveau sujet ou séparateur
ios-library-nouvelle-note = Nouvelle note
ios-library-ouvrir = Ouvrir
ios-library-partager-ntb = Partager en .ntb…
ios-library-partager-pdf = Partager en PDF…
ios-library-presentation-tri = Présentation et tri
ios-library-recentes = Récentes
ios-library-rechercher-notes = Rechercher dans les notes
ios-library-recuperer = Récupérer
ios-library-renommer-dossier = Renommer le dossier
ios-library-renommer-note = Renommer la note
ios-library-replier = Replier
ios-library-retirer-favorites = Retirer des favorites
ios-library-sujets = Sujets
ios-library-supprimees-recemment = Supprimées récemment
ios-library-supprimer = Supprimer…
ios-library-supprimer-definitivement = Supprimer définitivement ?
ios-library-supprimer-definitivement-2 = Supprimer définitivement…
ios-library-supprimer-dossier = Supprimer le dossier ?
ios-library-titre = Titre
ios-library-touchez-deux-fois-ouvrir-actions = Touchez deux fois pour ouvrir. Actions dans le rotor.
ios-library-trier-par = Trier par
ios-library-vider = Vider
ios-library-vider-corbeille = Vider la corbeille ?
ios-library-vider-corbeille-2 = Vider la corbeille…
ios-pages-pages = Pages
ios-pages-pivoter-droite = Pivoter à droite
ios-pages-pivoter-gauche = Pivoter à gauche
ios-pages-signet = , signet
ios-pages-signet-2 = Signet
ios-pages-supprimer-page = Supprimer la page
ios-pages-touchez-deux-fois-y-aller = Touchez deux fois pour y aller.
ios-paper-cette-page = Cette page
ios-paper-toutes-pages = Toutes les pages
ios-photos-aucun-trait-insere = Aucun trait inséré.
ios-photos-aucun-trait-reconnu-image = Aucun trait reconnu dans l'image.
ios-photos-image-illisible = image illisible
ios-photos-photos-indisponibles = Photos indisponibles
ios-photos-selecteur-photos-n-est-pas = Le sélecteur de photos n'est pas disponible sur cet appareil.
ios-services-achats-desactives-cet-appareil = Achats désactivés sur cet appareil.
ios-services-calendrier-synchronise = Calendrier synchronisé.
ios-services-connexion-calendrier-impossible = Connexion au calendrier impossible.
ios-services-deconnexion-impossible = Déconnexion impossible.
ios-services-lien-calendrier-illisible = Lien de calendrier illisible.
ios-services-produit-indisponible-app-store = Produit indisponible dans l'App Store.
ios-services-rejoindre = Rejoindre
ios-services-retirez-aussi-acces-encre-votre = Retirez aussi l'accès de Dowze Note dans votre compte Microsoft.
ios-services-synchronisation-calendrier-echoue = La synchronisation du calendrier a échoué.
ios-settings-abonnement = Abonnement…
ios-settings-apercu-pointe-survol = Aperçu de la pointe en survol
ios-settings-apparence = Apparence
ios-settings-clair = Clair
ios-settings-comme-reglages-systeme = Comme Réglages système
ios-settings-dessiner-doigt = Dessiner au doigt
ios-settings-double-tap = Double-tap
ios-settings-exporter-bibliotheque = Exporter la bibliothèque…
ios-settings-format = Format
ios-settings-formes-parfaites-tracer-puis-maintenir = Formes parfaites (tracer puis maintenir)
ios-settings-gestes = Gestes
ios-settings-gomme-temporaire = Gomme temporaire
ios-settings-importer-notes-pdf-images-cartes = Importer (notes, PDF, images, cartes, archive)…
ios-settings-nouvelles-notes = Nouvelles notes
ios-settings-outil-actuel-gomme = Outil actuel ↔ gomme
ios-settings-outil-actuel-precedent = Outil actuel ↔ précédent
ios-settings-outil-precedent = Outil précédent
ios-settings-outil-precedent-temporaire = Outil précédent temporaire
ios-settings-palette-couleurs = Palette de couleurs
ios-settings-prediction-trait = Prédiction du trait
ios-settings-pression-breve-pencil-pro = Pression brève (Pencil Pro)
ios-settings-pression-maintenue = Pression maintenue
ios-settings-propos = À propos
ios-settings-reconnaissance-ecriture = Reconnaissance de l'écriture…
ios-settings-scribble-zones-texte = Scribble dans les zones de texte
ios-settings-sombre = Sombre
ios-settings-style-outil = Style de l'outil
ios-settings-synchronisation = Synchronisation
ios-settings-synchroniser-maintenant = Synchroniser maintenant
ios-settings-systeme = Système
ios-settings-theme = Thème
ios-settings-toucher-deux-doigts-annuler = Toucher à deux doigts pour annuler
ios-settings-toucher-trois-doigts-retablir = Toucher à trois doigts pour rétablir
ios-share-export = Export
ios-share-image-non-inseree = Image non insérée
ios-share-import-cartes = Import des cartes
ios-share-import-incomplet = Import incomplet
ios-share-lecture-impossible = Lecture impossible
ios-share-rien-exporter = Rien à exporter.
ios-study-afficher-reponse = Afficher la réponse
ios-study-ajouter-carte = Ajouter une carte…
ios-study-aucun-paquet-cette-note = Aucun paquet dans cette note.
ios-study-cartes-etude = Cartes d'étude
ios-study-creer = Créer
ios-study-exporter-csv = Exporter en CSV…
ios-study-importer-cartes = Importer des cartes…
ios-study-nouveau-paquet = Nouveau paquet
ios-study-nouveau-paquet-2 = Nouveau paquet…
ios-study-recto = Recto
ios-study-renommer-paquet = Renommer le paquet
ios-study-reviser = Réviser
ios-study-revision = Révision
ios-study-seance-terminee = Séance terminée.
ios-study-suivant = Suivant
ios-study-supprimer-paquet = Supprimer le paquet
ios-study-terminer = Terminer
ios-study-toutes-cartes-jour-sont-revues = Toutes les cartes du jour sont revues.
ios-study-txt-csv-apkg-3-000 = TXT, CSV ou .apkg (3 000 cartes au plus)
ios-study-verso = Verso
ios-switcher-aucune-note = Aucune note.
ios-switcher-changer-note = Changer de note
ios-switcher-rechercher-note = Rechercher une note
ios-toolbox-bas = En bas
ios-toolbox-boite-outils = Boîte à outils
ios-toolbox-droite = À droite
ios-toolbox-gauche = À gauche
ios-toolbox-haut = En haut
ios-toolbox-position-boite-outils = Position de la boîte à outils
ios-tools-autre-couleur = Autre couleur
ios-tools-autre-couleur-2 = Autre couleur…
ios-tools-couleur = Couleur
ios-tools-epaisseur = Épaisseur
ios-tools-fixe = Fixe
ios-tools-forme = Forme
ios-tools-formes = Formes
ios-tools-gomme = Gomme
ios-tools-lasso-libre = Lasso libre
ios-tools-mode = Mode
ios-tools-partielle = Partielle
ios-tools-plume = Plume
ios-tools-points = Points
ios-tools-rectangle = Rectangle
ios-tools-selection = Sélection
ios-tools-stabilisation = Stabilisation
ios-tools-taille = Taille
ios-tools-texte = Texte
ios-tools-tirets = Tirets
ios-tools-touchez-page-creer-zone-texte = Touchez la page pour créer une zone de texte, ou écrivez dedans au Pencil (Scribble).
ios-tools-trait = Trait
ios-tools-trait-entier = Trait entier
ios-transcript-actives-pendant-enregistrements = Activés pendant les enregistrements
ios-transcript-aucun-enregistrement-transcrire = Aucun enregistrement à transcrire.
ios-transcript-desactives = Désactivés
ios-transcript-detection-automatique = Détection automatique
ios-transcript-direct = En direct
ios-transcript-ecoute = À l'écoute…
ios-transcript-interrompre = Interrompre
ios-transcript-langue-parlee = Langue parlée
ios-transcript-modeles-sont-telecharges-fois-puis = Les modèles sont téléchargés une fois puis la transcription se fait sur l'appareil.
ios-transcript-moteur-local-indisponible-transcription-passe = Moteur local indisponible : la transcription passe par le serveur.
ios-transcript-sous-titres-direct = Sous-titres en direct
ios-transcript-telecharger = Télécharger
ios-transcript-transcription-direct-interrompue = Transcription en direct interrompue.
ios-transcript-transcrire = Transcrire
ios-transcript-utiliser-ce-modele = Utiliser ce modèle
ios-billing-prix-indisponible = prix indisponible
ios-settings-indisponible = Indisponible
ios-learn-interrompu = (interrompu)
ios-learn-recherche-notes = (recherche dans vos notes)

## Messages avec arguments
ios-learn-note-created = Note « { $title } » créée.
ios-calendar-ics-connected = Calendrier { $host } ajouté.
ios-files-unsupported = Format non pris en charge : { $name }
ios-files-not-a-note = { $name } : pas une note
ios-features-preview = Aperçu : { $name }
ios-features-find-none = « { $query } » : aucune occurrence.
ios-features-find-count = « { $query } » : { $count ->
    [one] 1 occurrence
   *[other] { $count } occurrences
}. ⌘G suivante, ⇧⌘G précédente.
ios-billing-renews = Renouvellement automatique le { $date }
ios-billing-expires = Expire le { $date }
ios-billing-ends = Se termine le { $date }
ios-billing-trial-ends = Essai : se termine le { $date } ({ $days } j)
ios-billing-payment-issue = Mettez à jour le moyen de paiement avant le { $date }
ios-billing-failed = Échec de l'achat ({ $error }).
ios-billing-welcome = Bienvenue dans l'offre { $plan } !
ios-billing-plan = Offre { $plan }
ios-billing-note-limit = Limite de notes · { $used }/{ $limit } notes
ios-billing-resets = , se réinitialise le { $date }
ios-billing-ai-usage = Utilisation de l'IA · { $percent } %{ $reset }
ios-billing-current = { $price } · offre actuelle
ios-learn-quota = Offre { $plan } · { $badge }
ios-learn-deck = Paquet « { $name } » : { $count } fiches{ $added }
ios-learn-insert = Insérer « { $kind } » dans la note
ios-learn-quiz-progress = Quiz · { $index }/{ $total }
ios-learn-score = Score : { $percent } % ({ $correct } justes, { $incorrect } fausses, { $skipped } passées)
ios-learn-turns = { $count ->
    [one] 1 échange
   *[other] { $count } échanges
}
ios-library-folder-count = { $title }, { $count ->
    [one] 1 note
   *[other] { $count } notes
}
ios-library-folder-delete-notes = { $count ->
    [one] 1 note ira
   *[other] { $count } notes iront
} dans « Supprimées récemment ».
ios-transcript-speaker = Intervenant { $n }
ios-study-deck-stats = { $cards } cartes · { $new } nouvelles · { $learning } en apprentissage · { $review } à réviser
ios-graph-range-prompt = { $label } (vide : automatique)
ios-graph-engine = Moteur : { $engine }
ios-calendar-in-minutes = Dans { $minutes } min
ios-calendar-upcoming = À venir · { $day }
ios-calendar-connecting = Terminez la connexion à { $provider } dans la fenêtre de connexion.
ios-calendar-connect-error = Connexion impossible ({ $reason }).
ios-calendar-ics-link = Lien ICS · { $host }
ios-calendar-last-update = Dernière mise à jour : { $time }
ios-calendar-parsing = Analyse de « { $name } »…
ios-settings-about = Dowze Note { $version } — moteur PDF : { $engine }
ios-pages-page = Page { $n }
ios-audio-recording-in = Enregistrement en cours dans « { $note } »

## Logique de la coquille (dowze-note-ios-core)
ios-a11y-touchez-deux-fois-activer-desactiver = Touchez deux fois pour activer ou désactiver.
ios-a11y-outil-actif-touchez-deux-fois = Outil actif. Touchez deux fois pour régler son style.
ios-a11y-outil-actif = Outil actif.
ios-a11y-touchez-deux-fois-choisir-cet = Touchez deux fois pour choisir cet outil.
ios-a11y-note-sans-titre = Note sans titre
ios-a11y-encre-noire = Encre noire
ios-a11y-ardoise = Ardoise
ios-a11y-sarcelle = Sarcelle
ios-a11y-bleu = Bleu
ios-a11y-violet = Violet
ios-a11y-framboise = Framboise
ios-a11y-rouge = Rouge
ios-a11y-orange = Orange
ios-a11y-jaune = Jaune
ios-a11y-vert = Vert
ios-a11y-brun = Brun
ios-a11y-blanc = Blanc
ios-bar-enregistrement = Enregistrement
ios-bar-pause = En pause
ios-bar-ecriture = Écriture…
ios-menu-appliquer-rognage = Appliquer le rognage
ios-menu-image-entiere = Image entière
ios-menu-annuler = Annuler
ios-menu-coller = Coller
ios-menu-deverrouiller-page = Déverrouiller la page
ios-menu-couper = Couper
ios-menu-copier = Copier
ios-menu-dupliquer = Dupliquer
ios-menu-couleur = Couleur
ios-menu-grouper = Grouper
ios-menu-degrouper = Dégrouper
ios-menu-ordre = Ordre
ios-menu-premier-plan = Premier plan
ios-menu-avancer = Avancer
ios-menu-reculer = Reculer
ios-menu-arriere-plan = Arrière-plan
ios-menu-verrouiller = Verrouiller
ios-menu-enregistrer-comme-autocollant = Enregistrer comme autocollant…
ios-menu-modifier-graphique = Modifier le graphique…
ios-menu-convertir = Convertir
ios-menu-texte = En texte
ios-menu-formule-latex = En formule (LaTeX)
ios-menu-graphique = En graphique
ios-menu-rogner = Rogner
ios-menu-pivoter-gauche = Pivoter à gauche
ios-menu-pivoter-droite = Pivoter à droite
ios-menu-miroir-horizontal = Miroir horizontal
ios-menu-miroir-vertical = Miroir vertical
ios-menu-supprimer = Supprimer
ios-export-note-encre-ntb = Note Dowze Note (.ntb)
ios-export-texte-enrichi-rtf = Texte enrichi (RTF)
ios-export-texte-brut = Texte brut
ios-export-images-png-pages = Images PNG (pages)
ios-export-images-jpeg-pages = Images JPEG (pages)
ios-graph-minimum-doit-etre-inferieur-maximum = Le minimum doit être inférieur au maximum.
ios-graph-automatique = Automatique
ios-graph-saisissez-expression-par-exemple-x = Saisissez une expression, par exemple x^2 ou sin(x).
ios-graph-deux-fonctions-plus-par-graphique = Deux fonctions au plus par graphique.
ios-paywall-fonction-offre-superieure = Fonction de l'offre supérieure
ios-paywall-cette-fonction-n-est-pas = Cette fonction n'est pas comprise dans votre offre.
ios-paywall-quota-atteint = Quota atteint
ios-paywall-vous-avez-utilise-tout-quota = Vous avez utilisé tout le quota de cette période.
ios-paywall-contactez-administrateur-votre-organisation = Contactez l'administrateur de votre organisation.
ios-reminder-evenement = Événement
ios-reminder-commence-maintenant-touchez-enregistrer-prendre = Commence maintenant — touchez « Enregistrer » pour prendre des notes.
ios-reminder-commence-1-minute = Commence dans 1 minute.
ios-shortcut-nouvelle-note = Nouvelle note
ios-shortcut-nouvelle-note-depuis-modele = Nouvelle note depuis un modèle
ios-shortcut-nouvelle-fenetre = Nouvelle fenêtre
ios-shortcut-reglages = Réglages
ios-shortcut-afficher-masquer-bibliotheque = Afficher ou masquer la bibliothèque
ios-shortcut-aide = Aide
ios-shortcut-rechercher = Rechercher
ios-shortcut-resultat-suivant = Résultat suivant
ios-shortcut-resultat-precedent = Résultat précédent
ios-shortcut-dupliquer = Dupliquer
ios-shortcut-mettre-corbeille = Mettre à la corbeille
ios-shortcut-annuler = Annuler
ios-shortcut-retablir = Rétablir
ios-shortcut-imprimer = Imprimer
ios-shortcut-partager = Partager
ios-shortcut-gestionnaire-pages = Gestionnaire de pages
ios-shortcut-selecteur-notes = Sélecteur de notes
ios-shortcut-mode-concentration = Mode concentration
ios-shortcut-mode-nuit = Mode nuit
ios-shortcut-zoom-100 = Zoom 100 %
ios-shortcut-zoom-avant = Zoom avant
ios-shortcut-zoom-arriere = Zoom arrière
ios-shortcut-page-precedente = Page précédente
ios-shortcut-page-suivante = Page suivante
ios-shortcut-vue-suivante = Vue suivante
ios-shortcut-vue-precedente = Vue précédente
ios-shortcut-zone-texte = Zone de texte
ios-shortcut-photo = Photo
ios-shortcut-maths = Maths
ios-shortcut-graphe = Graphe
ios-shortcut-audio-10-s = Audio −10 s
ios-shortcut-audio-10-s-2 = Audio +10 s
ios-shortcut-enregistrer = Enregistrer
ios-shortcut-fermer = Fermer
ios-shortcut-copier = Copier
ios-shortcut-couper = Couper
ios-shortcut-coller = Coller
ios-shortcut-tout-selectionner = Tout sélectionner
ios-shortcut-supprimer-selection = Supprimer la sélection
ios-shortcut-gras = Gras
ios-shortcut-italique = Italique
ios-shortcut-souligne = Souligné
ios-shortcut-augmenter-retrait = Augmenter le retrait
ios-shortcut-diminuer-retrait = Diminuer le retrait
ios-shortcut-terminer-saisie = Terminer la saisie
ios-shortcut-supprimer = Supprimer
ios-shortcut-outil-1 = Outil 1
ios-shortcut-outil-2 = Outil 2
ios-shortcut-outil-3 = Outil 3
ios-shortcut-outil-4 = Outil 4
ios-shortcut-outil-5 = Outil 5
ios-shortcut-outil-6 = Outil 6
ios-shortcut-outil-7 = Outil 7
ios-shortcut-outil-8 = Outil 8
ios-shortcut-outil-9 = Outil 9
ios-store-transaction-sans-identifiant = transaction sans identifiant
ios-store-achat-refuse-par-app-store = achat refusé par l'App Store
ios-study-revoir = À revoir
ios-study-difficile = Difficile
ios-study-bien = Bien
ios-study-facile = Facile
ios-sync-adresse-doit-commencer-par-ws = L'adresse doit commencer par ws:// ou wss://
ios-sync-adresse-incomplete = Adresse incomplète
ios-sync-desactivee-vos-notes-restent-cet = Désactivée — vos notes restent sur cet appareil.
ios-transcript-file-attente = En file d'attente
ios-transcript-chargement-modele = Chargement du modèle…
ios-transcript-prete = Prête
ios-transcript-aucune-parole-detectee = Aucune parole détectée
ios-transcript-echec = Échec
ios-transcript-annulee = Annulée
ios-transcript-pas-encore-transcrit = Pas encore transcrit
ios-transcript-model-ready = prêt
ios-transcript-model-failed = échec
ios-transcript-model-to-download = à télécharger

## Logique de la coquille : messages avec arguments
ios-paywall-note-limit-title = Limite de notes atteinte
ios-paywall-note-limit = Votre offre permet { $limit } notes.
ios-paywall-recover-title = Récupération impossible
ios-paywall-recover = Votre offre permet { $limit } notes : libérez de la place ou changez d'offre.
ios-paywall-history-title = Historique limité
ios-paywall-history = Votre offre garde { $days } jours d'historique.
ios-paywall-cards-title = Limite de fiches
ios-paywall-cards = Vous pouvez encore importer { $remaining } fiches.
ios-reminder-starts-in = Commence dans { $minutes } minutes.
ios-transcript-downloading-model = Téléchargement du modèle… { $pct } %
ios-transcript-transcribing = Transcription… { $pct } %
ios-transcript-failed-reason = Échec : { $error }
ios-transcript-model-paused = interrompu à { $pct } %
ios-transcript-model-downloading = téléchargement… { $pct } %
ios-transcript-model-line = { $id } — { $size } Mo, { $state }
ios-a11y-page-zoom = Page { $page } sur { $pages }, zoom { $zoom } %
ios-a11y-favorite = favorite
ios-a11y-color-hex = Couleur #{ $hex }
ios-sync-pending = { $count ->
    [one] 1 modification en attente
   *[other] { $count } modifications en attente
}
ios-sync-peers = { $count ->
    [one] 1 appareil connecté
   *[other] { $count } appareils connectés
}
ios-graph-two-numbers = « { $input } » : deux nombres attendus, par exemple −10, 10

## Coquille Web (apps/dowze-note-web), clés `web-<module>-…` ; versées le 14 novembre 2026.

# web : account
web-account-connexion-impossible = Connexion impossible
web-account-lien-ne-correspond-demande = Ce lien ne correspond pas à la demande de connexion de ce navigateur.
web-account-connecte-bibliotheque-compte-arrive = Connecté à { $server } ({ $email }) : la bibliothèque du compte arrive par la synchronisation.
web-account-jeton-absent = jeton absent
web-account-appareil-non-enregistre = appareil non enregistré
web-account-deconnecte-notes-restent-cet = Déconnecté : les notes restent sur cet appareil.

# web : audio
web-audio-audio-non-disponible-version = Audio non disponible dans cette version.
web-audio-enregistrement-impossible = Enregistrement impossible
web-audio-micro-indisponible = Micro indisponible : { $e }
web-audio-audio = Audio
web-audio-enregistrement-cours-autre-note = Enregistrement en cours dans une autre note
web-audio-depart = Départ dans { $countdown }
web-audio-reprendre-enregistrement = Reprendre l'enregistrement
web-audio-mettre-enregistrement-pause = Mettre l'enregistrement en pause
web-audio-arreter = Arrêter
web-audio-reculer-10-secondes = Reculer de 10 secondes
web-audio-pause = Pause
web-audio-lire = Lire
web-audio-avancer-10-secondes = Avancer de 10 secondes
web-audio-position-lecture = Position de lecture
web-audio-vitesse-lecture = Vitesse de lecture
web-audio-pendant-lecture-encre-ecrite = Pendant la lecture, l'encre écrite plus tard est atténuée ou masquée
web-audio-encre-venir-masquee = Encre à venir masquée
web-audio-encre-venir-attenuee = Encre à venir atténuée
web-audio-enregistrements = Enregistrements
web-audio-nouvel-enregistrement = Nouvel enregistrement
web-audio-lire-2 = Lire { $name }
web-audio-nom-enregistrement = Nom de l'enregistrement
web-audio-exporter-ogg = Exporter (Ogg)
web-audio-exporter-ogg-2 = Exporter { $name } en Ogg
web-audio-exporter-wav = Exporter (WAV)
web-audio-exporter-wav-2 = Exporter { $name } en WAV
web-audio-transcrire = Transcrire
web-audio-transcrire-2 = Transcrire { $name }
web-audio-supprimer = Supprimer { $name }

# web : billing
web-billing-contactez-administrateur-organisation = Contactez l'administrateur de votre organisation.
web-billing-fonction-desactivee-organisation = Fonction désactivée par votre organisation.
web-billing-limite-notes-atteinte = Limite de notes atteinte
web-billing-offre-permet-notes-vous =
    Votre offre permet { $limit ->
        [one] { $limit } note
       *[other] { $limit } notes
    } : vous pouvez encore en créer { $allowed }.
web-billing-offre-permet-notes-passez =
    Votre offre permet { $limit ->
        [one] { $limit } note
       *[other] { $limit } notes
    }. Passez à l'offre supérieure pour en créer d'autres.
web-billing-restauration-impossible = Restauration impossible
web-billing-offre-permet-notes =
    Votre offre permet { $limit ->
        [one] { $limit } note
       *[other] { $limit } notes
    }.
web-billing-fonction-offre-superieure = Fonction de l'offre supérieure
web-billing-chat-avec-notes-fait = Le chat avec vos notes fait partie de l'offre supérieure.
web-billing-syntheses-ia-font-partie = Les synthèses par l'IA font partie de l'offre supérieure.
web-billing-quiz-fiches-ia-font = Quiz et fiches par l'IA font partie de l'offre supérieure.
web-billing-transcription-fait-partie-offre = La transcription fait partie de l'offre supérieure.
web-billing-conversion-maths-fait-partie = La conversion des maths fait partie de l'offre supérieure.
web-billing-fonction-fait-partie-offre = Cette fonction ({ $c }) fait partie de l'offre supérieure.
web-billing-quota-atteint = Quota atteint
web-billing-vous-avez-utilise-tout = Vous avez utilisé tout le quota de l'offre gratuite.
web-billing-quota-se-reinitialise = Votre quota se réinitialise le { $v0 }.
web-billing-quota-epuise-periode = Votre quota est épuisé pour cette période.
web-billing-historique-limite = Historique limité
web-billing-offre-garde-jours-historique =
    Votre offre garde { $unlocked_days ->
        [one] { $unlocked_days } jour d'historique
       *[other] { $unlocked_days } jours d'historique
    }.
web-billing-limite-cartes = Limite de cartes
web-billing-vous-pouvez-encore-importer =
    Vous pouvez encore importer { $remaining ->
        [one] { $remaining } carte
       *[other] { $remaining } cartes
    }.
web-billing-fermer = Fermer
web-billing-organisation-gere-abonnement-contactez = Votre organisation gère votre abonnement : contactez son administrateur.
web-billing-compris = Compris
web-billing-passer = Passer à { $plan }
web-billing-voir-offres = Voir les offres
web-billing-renouvellement-automatique = Renouvellement automatique le { $v0 }
web-billing-expire = Expire le { $v0 }
web-billing-se-termine = Se termine le { $v0 }
web-billing-essai-se-termine-j = Essai : se termine le { $v0 } ({ $days_left } j)
web-billing-paiement-refuse-mettez-jour = Paiement refusé : mettez à jour le moyen de paiement avant le { $v0 }
web-billing-ouverture-paiement = Ouverture du paiement…
web-billing-activation-abonnement = Activation de l'abonnement…
web-billing-paiement-attente = Paiement en attente
web-billing-achat-impossible = Achat impossible ({ $error })
web-billing-abonnement-actif-merci = Abonnement { $plan } actif. Merci !
web-billing-abonnement = Abonnement
web-billing-payant = Payant
web-billing-gerer-abonnement = Gérer l'abonnement
web-billing-utilisation-ia = Utilisation de l'IA · { $percent } %
web-billing-code-cadeau-ou-promotionnel = Code cadeau ou promotionnel
web-billing-utiliser = Utiliser
web-billing-actualiser = Actualiser

# web : calendar
web-calendar-calendrier-synchronise = Calendrier synchronisé.
web-calendar-synchronisation-calendrier-impossible = Synchronisation du calendrier impossible.
web-calendar-deconnexion-impossible-reessayez = Déconnexion impossible : réessayez.
web-calendar-lien-calendrier-refuse = Lien de calendrier refusé ({ $v0 }).
web-calendar-calendrier-ajoute = Calendrier { $v0 } ajouté.
web-calendar-connexion-calendrier-impossible = Connexion du calendrier impossible.
web-calendar-pensez-aussi-retirer-acces = Pensez aussi à retirer l'accès de Dowze Note dans votre compte Microsoft.
web-calendar-min-ouvrez-encre-prendre = Dans { $minutes_until_start } min · ouvrez Dowze Note pour prendre des notes
web-calendar-maintenant-ouvrez-encre-prendre = Maintenant · ouvrez Dowze Note pour prendre des notes
web-calendar-commande-illisible = commande illisible : { $e }
web-calendar-toute-journee = Toute la journée
web-calendar-cours = En cours
web-calendar-bientot = Bientôt
web-calendar-termine = Terminé
web-calendar-ouvrir-note = Ouvrir la note
web-calendar-enregistrer = Enregistrer
web-calendar-prendre-notes = Prendre des notes
web-calendar-rejoindre = Rejoindre
web-calendar-rappel-active = Rappel activé
web-calendar-rappel-desactive = Rappel désactivé
web-calendar-rappel-avant-evenement = Rappel avant l'événement
web-calendar-venir = À venir
web-calendar-calendrier = Calendrier
web-calendar-connectez-calendrier-retrouver-cours = Connectez votre calendrier pour retrouver vos cours et réunions ici, avec une note prête pour chacun.
web-calendar-connecter-calendrier = Connecter un calendrier
web-calendar-je-ai-calendrier = Je n'ai pas de calendrier
web-calendar-ajoutez-cours-main-ou = Ajoutez vos cours à la main ou importez un syllabus depuis le calendrier.
web-calendar-chargement-evenements = Chargement des événements…
web-calendar-encre-acces-agenda-reconnectez = Dowze Note n'a pas accès à votre agenda : reconnectez-le en autorisant la lecture.
web-calendar-connexion-calendrier-expire = La connexion à votre calendrier a expiré.
web-calendar-reconnecter = Reconnecter
web-calendar-evenements-indisponibles = Événements indisponibles.
web-calendar-reessayer = Réessayer
web-calendar-rien-prevu-prochains-jours = Rien de prévu dans les prochains jours.
web-calendar-min = Dans { $minutes_until_start } min
web-calendar-maintenant = Maintenant
web-calendar-rappel = Rappel
web-calendar-ignorer-rappel = Ignorer le rappel
web-calendar-demandez-accord-participants-avant = Demandez l'accord des participants avant d'enregistrer.
web-calendar-ne-plus-prevenir = Ne plus prévenir
web-calendar-recevoir-aussi-notification-systeme = Recevoir aussi une notification du système
web-calendar-synchronisation = Synchronisation…
web-calendar-synchroniser = Synchroniser
web-calendar-journee = Journée
web-calendar-jour-precedent = Jour précédent
web-calendar-jour-suivant = Jour suivant
web-calendar-plus-evenements-aujourd-hui = Plus d'événements aujourd'hui.
web-calendar-aucun-evenement-jour = Aucun événement ce jour-là.
web-calendar-sources-evenements = Sources et événements
web-calendar-sources = Sources
web-calendar-connectez-vous-compte-encre = Connectez-vous à un compte Dowze Note (Réglages → Compte) pour relier Google Agenda ou Outlook.
web-calendar-deconnecter = Déconnecter
web-calendar-connexion = Connexion…
web-calendar-acces-agenda-refuse = Accès à l'agenda refusé.
web-calendar-connexion-impossible = Connexion impossible.
web-calendar-google-agenda = Google Agenda
web-calendar-outlook = Outlook
web-calendar-retirer = Retirer
web-calendar-lien-calendrier-ics = Lien de calendrier ICS
web-calendar-ajouter = Ajouter
web-calendar-ajouter-evenement = Ajouter un événement
web-calendar-nom-cours-reunion = Nom (cours, réunion…)
web-calendar-nom-evenement = Nom de l'événement
web-calendar-date = Date
web-calendar-heure = Heure
web-calendar-chaque-semaine = {" "}Chaque semaine
web-calendar-syllabus = Syllabus
web-calendar-analyse-syllabus = Analyse de votre syllabus…
web-calendar-ajout-cours = Ajout du cours…
web-calendar-echec-analyse-syllabus = Échec de l'analyse du syllabus
web-calendar-importez-syllabus-cours-pdf = Importez le syllabus d'un cours (PDF) : Dowze Note propose les séances et les examens à ajouter.
web-calendar-importer-syllabus = Importer un syllabus…
web-calendar-cours-2 = Cours
web-calendar-exporter-seances-ics = Exporter les séances (ICS)
web-calendar-nom-cours = Nom du cours
web-calendar-ajouter-cours = Ajouter le cours
web-calendar-annuler = Annuler

# web : canvas
web-canvas-surface-non-configurable = surface non configurable

# web : capture
web-capture-webaudio-indisponible = WebAudio indisponible

# web : core
web-core-identifiant-invalide = identifiant invalide
web-core-ouverture-impossible = Ouverture impossible
web-core-encre-ouverte-ecriture-autre = Dowze Note est ouverte en écriture dans un autre onglet.
web-core-creation-impossible = Création impossible
web-core-note-placee-supprimees-recemment = Note placée dans Supprimées récemment.
web-core-notes-placees-supprimees-recemment =
    { $n ->
        [one] { $n } note placée
       *[other] { $n } notes placées
    } dans Supprimées récemment.
web-core-suppression-impossible = Suppression impossible

# web : io
web-io-import = Import de « { $name } » ({ $v1 }/{ $n })…
web-io-import-2 = Import de « { $name } »…
web-io-import-incomplet = Import incomplet
web-io-importe = Importé : { $v0 }
web-io-fichiers-importes =
    { $len ->
        [one] { $len } fichier importé
       *[other] { $len } fichiers importés
    }.
web-io-documents-ne-peuvent-encore = les documents ne peuvent pas encore aller sur un tableau blanc ; importez-le dans une nouvelle note
web-io-pages-ajoutees =
    { $name } ({ $n ->
        [one] { $n } page ajoutée
       *[other] { $n } pages ajoutées
    })
web-io-note-ios-illisible = Note iOS illisible : { $e }
web-io-image-illisible-png-jpeg = image illisible (PNG, JPEG, GIF ou WebP)
web-io-aucune-note-ouverte = aucune note ouverte
web-io-format-non-pris-charge = format non pris en charge (PDF, images, .ntb, .note)
web-io-files = Files
web-io-note = Note
web-io-format-non-pris-charge-2 = format non pris en charge
web-io-export = Export…
web-io-exporte = Exporté : { $v0 }
web-io-fichiers-exportes =
    { $n ->
        [one] { $n } fichier exporté
       *[other] { $n } fichiers exportés
    }
web-io-export-impossible = Export impossible
web-io-note-exportee = Note exportée.
web-io-notes-exportees =
    { $len ->
        [one] { $len } note exportée
       *[other] { $len } notes exportées
    }.
web-io-export-incomplet = Export incomplet
web-io-impression-impossible = Impression impossible
web-io-archive-bibliotheque = Archive de la bibliothèque…
web-io-archive-exportee-ko = Archive exportée ({ $v0 } Ko)
web-io-archive-impossible = Archive impossible
web-io-restauration = Restauration…
web-io-bibliotheque-restauree-note-deja =
    Bibliothèque restaurée : { $restored ->
        [one] { $restored } note
       *[other] { $restored } notes
    }, { $skipped ->
        [one] { $skipped } déjà présente
       *[other] { $skipped } déjà présentes
    }

# web : learn
web-learn-note-ouverte = Note ouverte
web-learn-note-inconnue = Note inconnue
web-learn-enregistrement-demarre = Enregistrement démarré
web-learn-learn-ouvert = Learn ouvert
web-learn-outil-indisponible-web = Outil { $other } indisponible sur le Web
web-learn-note-creee-elle-arrive = Note « { $title } » créée : elle arrive par la synchronisation.
web-learn-aucun-resultat-inserer = Aucun résultat à insérer.
web-learn-note-change-depuis-demande = La note a changé depuis la demande : relancez « Compléter mes notes ».
web-learn-regenerer = Régénérer
web-learn-generer = Générer
web-learn-ajoute-note = Ajouté à la note.
web-learn-inserer-note = Insérer dans la note
web-learn-bonnes-reponses-erreurs-passees =
    { $correct ->
        [one] { $correct } bonne réponse
       *[other] { $correct } bonnes réponses
    }, { $incorrect ->
        [one] { $incorrect } erreur
       *[other] { $incorrect } erreurs
    }, { $skipped ->
        [one] { $skipped } passée
       *[other] { $skipped } passées
    }.
web-learn-recommencer = Recommencer
web-learn-question = Question { $v0 } sur { $total }
web-learn-precedente = Précédente
web-learn-passer = Passer
web-learn-explication = Explication…
web-learn-terminer = Terminer
web-learn-suivante = Suivante
web-learn-quiz-choix-multiples-contenu = Un quiz à choix multiples sur le contenu de la note.
web-learn-nouveau-quiz = Nouveau quiz
web-learn-creer-quiz = Créer un quiz
web-learn-commencer-questions =
    Commencer ({ $n ->
        [one] { $n } question
       *[other] { $n } questions
    })
web-learn-portee-discussion = Portée de la discussion
web-learn-note = Cette note
web-learn-toutes-notes = Toutes les notes
web-learn-discussions-precedentes = Discussions précédentes
web-learn-discussions = Discussions…
web-learn-historique = Historique
web-learn-posez-question-notes-assistant = Posez une question sur vos notes : l'assistant cite les notes qu'il utilise et demande votre accord avant d'agir.
web-learn-recherche-notes = Recherche dans vos notes
web-learn-autoriser = Autoriser
web-learn-refuser = Refuser
web-learn-note-citee = Note citée
web-learn-quota-messages-atteint = Quota de messages atteint
web-learn-question-2 = Votre question…
web-learn-message = Message
web-learn-envoyer = Envoyer
web-learn-learn = Learn
web-learn-utilisation-ia = Utilisation de l'IA
web-learn-fermer-learn = Fermer Learn
web-learn-chargement-learn = Chargement de Learn…
web-learn-learn-chat-passent-serveur = Learn et le chat passent par le serveur Dowze Note : connectez-vous (Réglages → Compte).
web-learn-se-connecter = Se connecter
web-learn-synthese = Synthèse
web-learn-quiz = Quiz
web-learn-fiches = Fiches
web-learn-chat = Chat
web-learn-points-cles = Points clés
web-learn-actions = Actions
web-learn-completer-mes-notes = Compléter mes notes
web-learn-fiches-question-reponse-tirees = Des fiches question / réponse tirées de la note, ajoutées à ses cartes d'étude.
web-learn-fiches-2 =
    { $card_count ->
        [one] { $card_count } fiche
       *[other] { $card_count } fiches
    } dans « { $deck_name } »
web-learn-cours-synchronisation = {" "}(en cours de synchronisation)
web-learn-reviser = Réviser
web-learn-creer-fiches = Créer des fiches

# web : pdfimport
web-pdfimport-pdf-illisible = PDF illisible : { $e }
web-pdfimport-pdf-illisible-aucune-page = PDF illisible : aucune page
web-pdfimport-modele-inconnu = modèle inconnu
web-pdfimport-modele-vide = modèle vide
web-pdfimport-page-inconnue = page inconnue
web-pdfimport-pages-ajoutees =
    { $n ->
        [one] { $n } page ajoutée
       *[other] { $n } pages ajoutées
    } ({ $file_name }).
web-pdfimport-insertion-impossible = Insertion impossible : { $e }

# web : pdfworker
web-pdfworker-worker-pdf-indisponible = worker PDF indisponible
web-pdfworker-worker-pdf-interrompu = worker PDF interrompu
web-pdfworker-apercu-vide = aperçu vide
web-pdfworker-stockage-indisponible = stockage indisponible
web-pdfworker-document-pdf-absent = document PDF absent
web-pdfworker-page-vide = page vide

# web : persist
web-persist-echec-requete-indexeddb = échec d'une requête IndexedDB
web-persist-transaction-indexeddb-echec = transaction IndexedDB en échec
web-persist-transaction-indexeddb-annulee-quota = transaction IndexedDB annulée (quota ?)
web-persist-indexeddb-indisponible = IndexedDB indisponible

# web : present
web-present-presentation-impossible = Présentation impossible
web-present-navigateur-bloque-fenetre-presentation = Le navigateur a bloqué la fenêtre de présentation (fenêtres surgissantes).
web-present-presentation-deplacez-fenetre-autre = Présentation : déplacez la fenêtre sur l'autre écran (Échap pour arrêter).
web-present-presentation-autre-ecran-echap = Présentation sur l'autre écran (Échap pour arrêter).
web-present-presentation-seul-ecran-detecte = Présentation : un seul écran détecté ; la fenêtre reste ici.
web-present-document = pas de document
web-present-encre-presentation = Dowze Note — présentation
web-present-body = pas de body

# web : recognize
web-recognize-worker-reconnaissance-indisponible = worker de reconnaissance indisponible
web-recognize-worker-interrompu = worker interrompu
web-recognize-formule-non-lue = formule non lue
web-recognize-selection-ne-contient-ecriture = La sélection ne contient pas d'écriture
web-recognize-conversion-maths-serveur-connectez = Conversion des maths par le serveur : connectez-vous (Réglages → Compte), ou activez le modèle local (Réglages → Écriture et dessin).
web-recognize-conversion-impossible = conversion impossible
web-recognize-rien-ete-reconnu = Rien n'a été reconnu
web-recognize-ecriture-convertie-texte = Écriture convertie en texte.
web-recognize-formule-convertie-latex-modifiable = Formule convertie (LaTeX modifiable).
web-recognize-graphique-cree = Graphique créé.
web-recognize-texte-reconnu-page-il =
    Texte reconnu dans { $n ->
        [one] { $n } page
       *[other] { $n } pages
    } : il est maintenant cherchable.
web-recognize-image-absente = image absente
web-recognize-reconnaissance-ecriture = Reconnaissance de l'écriture
web-recognize-convertir-ecriture-texte-chercher = Convertir l'écriture en texte, chercher dans l'écriture et dans les PDF numérisés. Modèles ouverts PP-OCRv5 exécutés dans le navigateur (≈ 21 Mo, téléchargés une fois).
web-recognize-langue-ecriture = Langue de l'écriture
web-recognize-recherche-ecriture = Recherche dans l'écriture
web-recognize-pages-reconnues-repos-fois = Pages reconnues au repos, une à la fois.
web-recognize-modeles-presents-cet-appareil = Modèles présents sur cet appareil.
web-recognize-modele-ecriture-present-detecteur = Modèle d'écriture présent ; détecteur (OCR) à télécharger.
web-recognize-modeles-non-telecharges = Modèles non téléchargés.
web-recognize-telechargement-mo-fichiers =
    Téléchargement… { $v0 } Mo ({ $files ->
        [one] { $files } fichier
       *[other] { $files } fichiers
    })
web-recognize-telechargement-impossible = Téléchargement impossible : { $e }
web-recognize-telecharger-21-mo = Télécharger (≈ 21 Mo)
web-recognize-conversion-maths-appareil = Conversion des maths sur l'appareil
web-recognize-modele-pix2text-120-mo = Modèle Pix2Text (≈ 120 Mo). Sinon, la formule est lue par le serveur Dowze Note (compte requis).
web-recognize-modele-maths-indisponible = Modèle de maths indisponible : { $e }
web-recognize-telechargement-modele-reconnaissance-mo = Téléchargement du modèle de reconnaissance… { $v0 } Mo
web-recognize-reconnaissance = Reconnaissance…
web-recognize-bornes-ecrivez-min-max = Bornes « { $s } » : écrivez « min ; max »
web-recognize-ecrivez-moins-fonction-exemple = Écrivez au moins une fonction (par exemple « x^2 » ou « y = sin x »).
web-recognize-deux-fonctions-plus = Deux fonctions au plus.
web-recognize-modifier-graphique = Modifier le graphique
web-recognize-graphique = Graphique
web-recognize-fonction = Fonction
web-recognize-seconde-fonction-facultative = Seconde fonction (facultative)
web-recognize-g-x-sin-x = g(x) = sin x
web-recognize-quadrillage = {" "}Quadrillage
web-recognize-points-remarquables = {" "}Points remarquables
web-recognize-graduations = {" "}Graduations en π
web-recognize-placer = Placer

# web : services
web-services-services-indisponibles-module-non = Services indisponibles (module non chargé).
web-services-module-services-non-charge = module des services non chargé

# web : text
web-text-occupe = occupé
web-text-lien-non-pris-charge = Lien non pris en charge.

# web : transcribe
web-transcribe-aucune-parole-detectee = Aucune parole détectée
web-transcribe-audio-illisible-serveur = Audio illisible par le serveur
web-transcribe-quota-transcription-epuise = Quota de transcription épuisé
web-transcribe-serveur-pu-transcrire-cet = Le serveur n'a pas pu transcrire cet enregistrement
web-transcribe-serveur-occupe-reessayez-plus = Serveur occupé : réessayez plus tard
web-transcribe-echec-transcription = Échec de la transcription
web-transcribe-echec-transcription-2 = Échec de la transcription ({ $c })
web-transcribe-serveur-injoignable = Serveur injoignable
web-transcribe-note-absente-serveur-attendez = Note absente du serveur : attendez la fin de la synchronisation
web-transcribe-erreur-serveur = Erreur du serveur ({ $status })
web-transcribe-connectez-vous-compte-encre = Connectez-vous à un compte Dowze Note (Réglages → Compte) pour transcrire par le serveur.
web-transcribe-audio-enregistrement-introuvable-cet = Audio de l'enregistrement introuvable sur cet appareil.
web-transcribe-compte-deconnecte = Compte déconnecté
web-transcribe-reponse-serveur-illisible = Réponse du serveur illisible
web-transcribe-delai-depasse = Délai dépassé
web-transcribe-transcription-terminee-aucune-parole = Transcription terminée : aucune parole détectée.
web-transcribe-transcription-terminee-segments =
    Transcription terminée ({ $n ->
        [one] { $n } segment
       *[other] { $n } segments
    }).
web-transcribe-transcription-copiee = Transcription copiée.
web-transcribe-transcriptions = Transcriptions
web-transcribe-transcription = Transcription
web-transcribe-langue-transcription = Langue de la transcription
web-transcribe-copier-toute-transcription = Copier toute la transcription
web-transcribe-rechercher-transcription = Rechercher dans la transcription
web-transcribe-resultats = Résultats
web-transcribe-aucun-passage-trouve = Aucun passage trouvé
web-transcribe-file-serveur = En file sur le serveur…
web-transcribe-transcription-cours = Transcription en cours…
web-transcribe-lire-partir = Lire à partir de { $time_label }

# web : dialogs
web-dialogs-supprimer-definitivement-note = Supprimer définitivement cette note ?
web-dialogs-supprimer-definitivement-notes =
    Supprimer définitivement { $len ->
        [one] { $len } note
       *[other] { $len } notes
    } ?
web-dialogs-action-definitive-note-fichiers = Cette action est définitive : la note et ses fichiers seront effacés de cet appareil.
web-dialogs-supprimer-definitivement = Supprimer définitivement
web-dialogs-supprimee-definitivement = Supprimée définitivement.
web-dialogs-supprimer = Supprimer « { $title } » ?
web-dialogs-sous-dossiers-sont-supprimes =
    Ses sous-dossiers sont supprimés et { $n ->
        [one] { $n } note va
       *[other] { $n } notes vont
    } dans Supprimées récemment (30 jours).
web-dialogs-dossier-sous-dossiers-sont = Le dossier et ses sous-dossiers sont supprimés.
web-dialogs-supprimer-2 = Supprimer
web-dialogs-vider-supprimees-recemment = Vider Supprimées récemment ?
web-dialogs-toutes-notes-corbeille-seront = Toutes les notes de la corbeille seront effacées définitivement de cet appareil.
web-dialogs-vider = Vider
web-dialogs-corbeille-videe = Corbeille vidée.
web-dialogs-passer-disposition-paginee = Passer en disposition paginée ?
web-dialogs-contenu-suit-marges-limites = Le contenu suit les marges et les limites des pages. Ce qui dépasse est masqué, mais rien n'est perdu.
web-dialogs-continuer-paginee = Continuer en paginée
web-dialogs-disposition-paginee-appliquee = Disposition paginée appliquée.
web-dialogs-passer-disposition-sans-pages = Passer en disposition sans pages ?
web-dialogs-plus-limites-page-contenu = Plus de limites de page : le contenu peut être légèrement réagencé, sans aucune perte.
web-dialogs-continuer-sans-pages = Continuer sans pages
web-dialogs-disposition-sans-pages-appliquee = Disposition sans pages appliquée.
web-dialogs-renommer-note = Renommer la note
web-dialogs-titre = Titre
web-dialogs-renommer = Renommer
web-dialogs-modifier-dossier = Modifier le dossier
web-dialogs-nom = Nom
web-dialogs-couleur = Couleur
web-dialogs-aucune-couleur = Aucune couleur
web-dialogs-emoji-facultatif = Émoji (facultatif)
web-dialogs-modification-impossible = Modification impossible
web-dialogs-deplacer-note = Déplacer la note
web-dialogs-deplacer-notes =
    Déplacer { $n ->
        [one] { $n } note
       *[other] { $n } notes
    }
web-dialogs-destination = Destination
web-dialogs-deplacee-non-classees = Déplacée dans Non classées.
web-dialogs-non-classees = Non classées
web-dialogs-deplacee = Déplacée dans « { $t } ».
web-dialogs-ouvrez-note-personnaliser-boite = Ouvrez une note pour personnaliser la boîte à outils.
web-dialogs-personnaliser-boite-outils = Personnaliser la boîte à outils
web-dialogs-position = Position
web-dialogs-position-boite-outils = Position de la boîte à outils
web-dialogs-haut = En haut
web-dialogs-bas = En bas
web-dialogs-outils-affiches = Outils affichés
web-dialogs-monter = Monter { $label }
web-dialogs-descendre = Descendre { $label }
web-dialogs-dupliquer = Dupliquer { $label }
web-dialogs-masquer = Masquer { $label }
web-dialogs-outils-masques = Outils masqués
web-dialogs-afficher = Afficher { $label }

# web : editor
web-editor-sans-titre = Sans titre
web-editor-element-deverrouille =
    { $value ->
        [one] { $value } élément déverrouillé
       *[other] { $value } éléments déverrouillés
    }
web-editor-canevas-ecriture = canevas d'écriture
web-editor-pages-note-ecrivez-stylet = Pages de la note. Écrivez au stylet, à la souris ou au doigt ; molette pour défiler, ⌘ + molette pour zoomer.
web-editor-saisie-texte-zone-selectionnee = Saisie du texte de la zone sélectionnée
web-editor-notes-ouvertes = Notes ouvertes
web-editor-fermer-onglet = Fermer l'onglet { $title }
web-editor-ouvrir-note-k = Ouvrir une note (⌘K)
web-editor-ouvrir-note = Ouvrir une note
web-editor-panneau-droite-actif = Panneau de droite actif
web-editor-panneau-gauche-actif = Panneau de gauche actif
web-editor-echanger-panneaux = Échanger les panneaux
web-editor-echanger-deux-notes-vue = Échanger les deux notes de la vue partagée
web-editor-echanger = Échanger
web-editor-fermer-vue-partagee = Fermer la vue partagée
web-editor-vue-simple = Vue simple
web-editor-barre-note = Barre de la note
web-editor-bibliotheque = Bibliothèque
web-editor-retour-bibliotheque = Retour à la bibliothèque
web-editor-masquer-bibliotheque = Masquer la bibliothèque
web-editor-afficher-bibliotheque = Afficher la bibliothèque
web-editor-titre-note = Titre de la note
web-editor-lecture-seule = Lecture seule
web-editor-paginee = Paginée
web-editor-sans-pages = Sans pages
web-editor-tableau-blanc = Tableau blanc
web-editor-pages-p = Pages (⌥⌘P)
web-editor-gestionnaire-pages = Gestionnaire de pages
web-editor-inserer = Insérer
web-editor-learn-chat = Learn et chat
web-editor-rechercher-note-f = Rechercher dans la note (⌘F)
web-editor-rechercher-note = Rechercher dans la note
web-editor-vue-partagee-ouvrir-autre = Vue partagée : ouvrir une autre note à droite
web-editor-vue-partagee = Vue partagée
web-editor-mode-concentration = Mode concentration
web-editor-arreter-presentation = Arrêter la présentation
web-editor-presenter-autre-ecran = Présenter sur un autre écran
web-editor-presentation = Présentation
web-editor-options-note = Options de la note
web-editor-plus-options = Plus d'options
web-editor-affichage = Affichage
web-editor-disposition = Disposition
web-editor-tableau-blanc-infini = Tableau blanc infini
web-editor-niveaux-zoom = Niveaux de zoom
web-editor-reinitialiser-zoom = Réinitialiser le zoom
web-editor-exporter-pdf = Exporter en PDF
web-editor-exporter-ntb = Exporter en .ntb
web-editor-exporter-texte-markdown = Exporter le texte (Markdown)
web-editor-exporter-texte-rtf = Exporter le texte (RTF)
web-editor-exporter-texte-txt = Exporter le texte (TXT)
web-editor-exporter-pages-png = Exporter les pages en PNG
web-editor-exporter-pages-jpeg = Exporter les pages en JPEG
web-editor-impression-impossible-tableau-blanc = Impression impossible pour un tableau blanc : exportez en PDF.
web-editor-imprimer = Imprimer
web-editor-papier-page = Papier de la page…
web-editor-inserer-page-modele = Insérer une page modèle…
web-editor-cartes-etude = Cartes d'étude
web-editor-personnaliser-boite-outils = Personnaliser la boîte à outils…
web-editor-copie-ouverte = Copie ouverte.
web-editor-dupliquer = Dupliquer
web-editor-reglages-encre = Réglages de Dowze Note
web-editor-canevas-ne-peut-afficher = Le canevas ne peut pas s'afficher
web-editor-navigateur-ni-webgpu-ni = Ce navigateur n'a ni WebGPU ni WebGL 2 utilisable (accélération matérielle désactivée ?).
web-editor-recharger-note = Recharger la note
web-editor-quitter-mode-concentration-echap = Quitter le mode concentration (Échap)
web-editor-quitter-concentration = Quitter la concentration
web-editor-telechargement-cours = { $label } : téléchargement en cours
web-editor-passer-sans-pages = Passer en sans pages
web-editor-navigation-pages = Navigation dans les pages
web-editor-page-courante = Page courante, sur { $pages }
web-editor-zoom = Zoom
web-editor-zoom-arriere = Zoom arrière
web-editor-zoom-reinitialiser-100 = Zoom { $zoom } % : réinitialiser à 100 %
web-editor-zoom-avant = Zoom avant
web-editor-selection-objets =
    Sélection : { $count ->
        [one] { $count } objet
       *[other] { $count } objets
    }
web-editor-couper = Couper
web-editor-copier = Copier
web-editor-copie = Copié.
web-editor-coller = Coller
web-editor-grouper = Grouper
web-editor-degrouper = Dégrouper
web-editor-premier-plan = Premier plan
web-editor-avancer = Avancer
web-editor-avancer-plan = Avancer d'un plan
web-editor-reculer = Reculer
web-editor-reculer-plan = Reculer d'un plan
web-editor-arriere-plan = Arrière-plan
web-editor-verrouiller = Verrouiller
web-editor-verrouiller-clic-droit-page = Verrouiller (clic droit sur la page pour déverrouiller)
web-editor-verrouille-clic-droit-page = Verrouillé — clic droit sur la page pour déverrouiller.
web-editor-epaisseur-pt = Épaisseur { $w } pt
web-editor-rogner = Rogner
web-editor-rogner-image = Rogner l'image
web-editor-pivoter = Pivoter
web-editor-pivoter-quart-tour = Pivoter d'un quart de tour
web-editor-miroir-horizontal = Miroir horizontal
web-editor-miroir-vertical = Miroir vertical
web-editor-convertir-encre = Convertir en encre
web-editor-convertir-image-encre = Convertir l'image en encre
web-editor-enregistrer-comme-autocollant = Enregistrer comme autocollant
web-editor-convertir-ecriture = Convertir l'écriture
web-editor-convertir-texte = Convertir en texte
web-editor-convertir-ecriture-texte = Convertir l'écriture en texte
web-editor-convertir-formule-latex = Convertir en formule (LaTeX)
web-editor-convertir-ecriture-formule = Convertir l'écriture en formule
web-editor-convertir-graphique = Convertir en graphique
web-editor-convertir-fonction-ecrite-graphique = Convertir la fonction écrite en graphique
web-editor-couleur-selection = Couleur de la sélection
web-editor-rognage-image = Rognage de l'image
web-editor-tirez-poignees-rogner = Tirez les poignées pour rogner
web-editor-reinitialiser = Réinitialiser

# web : extras
web-extras-ouvrir-droite-vue-partagee = Ouvrir à droite (vue partagée)
web-extras-titre-ou-contenu = Titre ou contenu…
web-extras-rechercher-note = Rechercher une note
web-extras-ouvrir-ouvrir-droite-vue = ⏎ ouvrir · ⌥⏎ ouvrir à droite (vue partagée)
web-extras-notes = Notes
web-extras-ouverte = Ouverte
web-extras-ouvrir-droite = Ouvrir à droite
web-extras-ouvrir-droite-2 = Ouvrir { $title } à droite
web-extras-modeles-page-appliquent-notes = Les modèles de page s'appliquent aux notes paginées.
web-extras-modele = Modèle
web-extras-modele-applique = Modèle « { $name } » appliqué
web-extras-modele-impossible = Modèle impossible
web-extras-nouvelle-note-partir-modele = Nouvelle note à partir d'un modèle
web-extras-inserer-page-modele = Insérer une page modèle
web-extras-orientation = Orientation
web-extras-portrait = Portrait
web-extras-paysage = Paysage
web-extras-modele-2 = Modèle { $name }
web-extras-pdf-ou-image = PDF ou image…
web-extras-image-convertie-encre = Image convertie en encre…
web-extras-tableau-3-3 = Tableau (3 × 3)
web-extras-graphique = Graphique…
web-extras-page-modele = Page modèle…
web-extras-autocollants = Autocollants
web-extras-selectionnez-traits-lasso-puis = Sélectionnez des traits au lasso puis « Enregistrer comme autocollant ».
web-extras-inserer-autocollant = Insérer l'autocollant { $name }
web-extras-autocollant-introuvable = Autocollant introuvable.
web-extras-autocollant = Autocollant { $v0 }
web-extras-enregistre-inserer-autocollants = « { $name } » enregistré (Insérer ▸ Autocollants)
web-extras-selectionnez-abord-traits-ou = Sélectionnez d'abord des traits ou des formes.
web-extras-image-encre = Image en encre
web-extras-image-illisible-ou-sans = Image illisible ou sans tracé exploitable.
web-extras-aucun-trace-trouve-image = Aucun tracé trouvé dans l'image
web-extras-trait-cree-partir-image =
    { $n ->
        [one] { $n } trait créé
       *[other] { $n } traits créés
    } à partir de l'image
web-extras-image-absente-stockage = Image absente du stockage.

# web : find
web-find-aucun-resultat = Aucun résultat
web-find-resultat =
    { $n ->
        [one] { $n } résultat
       *[other] { $n } résultats
    }
web-find-precedent = Précédent (⇧⏎)
web-find-occurrence-precedente = Occurrence précédente
web-find-suivant = Suivant (⏎)
web-find-occurrence-suivante = Occurrence suivante
web-find-respecter-casse = Respecter la casse
web-find-aa = Aa
web-find-mot-entier = Mot entier
web-find-mot = Mot
web-find-masquer-remplacement = Masquer le remplacement
web-find-remplacer = Remplacer…
web-find-remplacer-2 = Remplacer
web-find-fermer-recherche = Fermer la recherche
web-find-remplacer-3 = Remplacer par
web-find-tout-remplacer = Tout remplacer
web-find-lien = Lien
web-find-adresse = Adresse
web-find-texte = Texte
web-find-retirer-lien = Retirer le lien
web-find-appliquer = Appliquer
web-find-mise-forme-texte = Mise en forme du texte
web-find-gras-b = Gras (⌘B)
web-find-gras = Gras
web-find-italique-i = Italique (⌘I)
web-find-italique = Italique
web-find-souligne-u = Souligné (⌘U)
web-find-souligne = Souligné
web-find-barre = Barré
web-find-liste-puces = Liste à puces
web-find-liste-numerotee = Liste numérotée
web-find-cases-cocher = Cases à cocher
web-find-taille-pt = Taille { $s } pt
web-find-couleur-texte = Couleur du texte
web-find-lien-k = Lien (⌘K)
web-find-rechercher-f = Rechercher (⌘F)
web-find-ligne-dessous = Ligne dessous
web-find-colonne-droite = Colonne à droite
web-find-supprimer-ligne = Supprimer la ligne
web-find-supprimer-colonne = Supprimer la colonne
web-find-tete = En-tête
web-find-commandes = Commandes
web-find-emojis = Émojis

# web : library
web-library-encre = Dowze Note
web-library-theme-clair = Thème clair
web-library-theme-sombre = Thème sombre
web-library-passer-theme-clair = Passer au thème clair
web-library-passer-theme-sombre = Passer au thème sombre
web-library-reglages = Réglages (⌘,)
web-library-reglages-2 = Réglages
web-library-collections = Collections
web-library-dossiers = Dossiers
web-library-nouveau-dossier = Nouveau dossier
web-library-rangez-notes-dossiers = Rangez vos notes dans des dossiers.
web-library-enregistre-cet-appareil = Enregistré sur cet appareil
web-library-hors-ligne-enregistre-cet = Hors ligne — enregistré sur cet appareil
web-library-stockage-persistant = {" "}· stockage persistant
web-library-rechercher-titre = Rechercher par titre
web-library-rechercher-notes-dossiers = Rechercher des notes et des dossiers
web-library-effacer-recherche = Effacer la recherche
web-library-recherches-recentes = Recherches récentes
web-library-retirer = Retirer « { $r } »
web-library-note-deplacee = Note déplacée.
web-library-deplacement-impossible = Déplacement impossible
web-library-separateur = Séparateur { $title }
web-library-options-separateur = Options du séparateur { $title }
web-library-deplacement-refuse-profondeur-maximale = Déplacement refusé (profondeur maximale ou dossier parent).
web-library-replier = Replier
web-library-deplier = Déplier
web-library-nom-dossier = Nom du dossier
web-library-options-dossier = Options du dossier { $title }
web-library-date-creation = Date de création
web-library-date-modification = Date de modification
web-library-actions-liste = Actions de la liste
web-library-trier-actuellement = Trier (actuellement : { $sort_label })
web-library-afficher-liste = Afficher en liste
web-library-afficher-grille = Afficher en grille
web-library-selectionner-notes = Sélectionner des notes
web-library-importer-pdf-images-ntb = Importer (PDF, images, .ntb, .note)
web-library-importer-fichiers = Importer des fichiers
web-library-nouvelle-note = Nouvelle note
web-library-autres-creations = Autres créations
web-library-dossiers-trouves = Dossiers trouvés
web-library-creer-note = Créer une note
web-library-importer-pdf = Importer un PDF
web-library-supprimee-definitivement-j = { $folder } · supprimée définitivement dans { $d } j
web-library-trouve = Trouvé dans : { $source }
web-library-note-recuperee-non-classees = Note récupérée dans Non classées ou son dossier.
web-library-recuperer = Récupérer
web-library-options = Options de « { $title } »
web-library-notes-selectionnees = Notes sélectionnées
web-library-1-note-selectionnee = 1 note sélectionnée
web-library-notes-selectionnees-2 =
    { $count ->
        [one] { $count } note sélectionnée
       *[other] { $count } notes sélectionnées
    }
web-library-tout-selectionner-deselectionner = Tout sélectionner / désélectionner
web-library-favori = Favori
web-library-deplacer = Déplacer
web-library-exporter = Exporter
web-library-decroissant = décroissant
web-library-trier = Trier par
web-library-nouveau-tableau-blanc = Nouveau tableau blanc
web-library-nouvelle-note-avec-papier = Nouvelle note avec papier…
web-library-importer = Importer…
web-library-ouvrir = Ouvrir
web-library-retirer-favoris = Retirer des favoris
web-library-ajouter-favoris = Ajouter aux favoris
web-library-deplacer-2 = Déplacer…
web-library-creer = Créer
web-library-dossier = Dossier
web-library-sujet = Sujet
web-library-separateur-2 = Séparateur
web-library-profondeur-maximale-atteinte-6 = Profondeur maximale atteinte (6 niveaux).
web-library-nouveau-sous-dossier = Nouveau sous-dossier
web-library-nouvelle-note-ici = Nouvelle note ici
web-library-modifier-couleur-emoji = Modifier (couleur, émoji)…
web-library-importer-ici = Importer ici…

# web : app
web-app-encre-ouverte-autre-onglet = Dowze Note est ouverte dans un autre onglet : cet onglet est en lecture seule.
web-app-utiliser-ici = Utiliser ici
web-app-enregistrement-impossible = Enregistrement impossible : { $e }
web-app-nouvelle-version-encre-prete = Une nouvelle version de Dowze Note est prête.
web-app-mettre-jour = Mettre à jour
web-app-bienvenue-encre = Bienvenue dans Dowze Note
web-app-prenez-notes-manuscrites-annotez = Prenez des notes manuscrites, annotez vos PDF et retrouvez tout, même hors ligne.
web-app-ecriture-fluide-stylet-souris = Écriture fluide au stylet, à la souris ou au doigt
web-app-import-pdf-images-notes = Import de PDF, d'images et de notes .ntb / .note
web-app-notes-restent-cet-appareil = Vos notes restent sur cet appareil (aucun compte nécessaire)
web-app-commencer = Commencer
web-app-comptes-synchronisation-arriveront-avec = Connectez-vous à un compte Dowze Note depuis les réglages pour synchroniser vos notes.
web-app-deposez-importer-pdf-images = Déposez pour importer (PDF, images, .ntb, .note)

# web : pages
web-pages-vierge = Vierge
web-pages-lignes = Lignes
web-pages-carreaux = Carreaux
web-pages-points = Points
web-pages-lettre-us = Lettre US
web-pages-legal-us = Légal US
web-pages-page = Page { $v0 }
web-pages-page-pdf = , page PDF { $p }
web-pages-page-affichee = , page affichée
web-pages-pages = Pages
web-pages-fermer-gestionnaire-pages = Fermer le gestionnaire de pages
web-pages-pages-note-alt-fleches = Pages de la note (Alt + flèches pour déplacer)
web-pages-pdf-p = PDF p. { $p }
web-pages-retirer-signet-page = Retirer le signet de la page { $v0 }
web-pages-ajouter-signet-page = Ajouter un signet à la page { $v0 }
web-pages-faire-pivoter-page = Faire pivoter la page { $v0 }
web-pages-inserer-page-apres-page = Insérer une page après la page { $v0 }
web-pages-inserer-page-apres = Insérer une page après
web-pages-dupliquer-page = Dupliquer la page { $v0 }
web-pages-supprimer-page = Supprimer la page { $v0 }
web-pages-page-supprimee-z-annuler = Page supprimée (⌘Z pour annuler).
web-pages-ajouter-page = Ajouter une page
web-pages-modele = Modèle…
web-pages-papier = Papier…
web-pages-papier-page = Papier de la page
web-pages-papier-2 = Papier
web-pages-format = Format
web-pages-appliquer-toutes-pages = Appliquer à toutes les pages
web-pages-utiliser-nouvelles-notes = Utiliser pour les nouvelles notes
web-pages-creer-note = Créer la note

# web : settings
web-settings-cours-reunions-venir-note = Cours et réunions à venir, note prête pour chacun, rappels, import de syllabus.
web-settings-ouvrir-calendrier = Ouvrir le calendrier
web-settings-archive-bibliotheque = Archive de la bibliothèque
web-settings-toutes-notes-ntb-dossiers = Toutes les notes (.ntb), dossiers et enregistrements dans un fichier zip ; la restauration garde les notes déjà présentes.
web-settings-exporter-bibliotheque = Exporter la bibliothèque
web-settings-restaurer-archive = Restaurer une archive…
web-settings-theme = Thème
web-settings-clair = Clair
web-settings-sombre = Sombre
web-settings-systeme = Système
web-settings-papier-nouvelles-notes = Papier des nouvelles notes
web-settings-format-pages = Format des pages
web-settings-titre-date = Titre daté
web-settings-note-13-nov-2026 = « Note du 13 nov. 2026 » au lieu de « Note sans titre ».
web-settings-bibliotheque-cote-note = Bibliothèque à côté de la note
web-settings-grand-ecran = Sur grand écran.
web-settings-formes-parfaites = Formes parfaites
web-settings-tracer-puis-maintenir-forme = Tracer puis maintenir : la forme est redessinée.
web-settings-lignes-droites = Lignes droites
web-settings-tracer-puis-maintenir-redresse = Tracer puis maintenir redresse le trait.
web-settings-prediction-trait = Prédiction du trait
web-settings-reduit-retard-percu-encre = Réduit le retard perçu de l'encre sur la pointe.
web-settings-ecrire-avec-souris-ou = Écrire avec la souris ou le doigt
web-settings-sinon-seul-stylet-ecrit = Sinon seul le stylet écrit ; la souris et le doigt font défiler.
web-settings-stabilisation-defaut = Stabilisation par défaut
web-settings-aucune = Aucune
web-settings-faible = Faible
web-settings-moyenne = Moyenne
web-settings-forte = Forte
web-settings-affichage-notes = Affichage des notes
web-settings-grille = Grille
web-settings-liste = Liste
web-settings-effacer = Effacer
web-settings-notes-supprimees-restent-30 = Les notes supprimées restent 30 jours dans Supprimées récemment, puis sont effacées.
web-settings-1-note-trouve-actuellement = 1 note s'y trouve actuellement.
web-settings-notes-trouvent-actuellement =
    { $n ->
        [one] { $n } note s'y trouve actuellement.
       *[other] { $n } notes s'y trouvent actuellement.
    }
web-settings-ouvrir-supprimees-recemment = Ouvrir Supprimées récemment
web-settings-sections-reglages = Sections des réglages
web-settings-fermer-reglages = Fermer les réglages
web-settings-stockage = Stockage
web-settings-utilise-mo-go-disponibles = Utilisé : { $v0 } Mo sur { $v1 } Go disponibles.
web-settings-stockage-persistant-accorde-navigateur = Stockage persistant accordé : le navigateur ne l'effacera pas pour libérer de la place.
web-settings-stockage-persistant-non-accorde = Stockage persistant non accordé : installez Dowze Note (PWA) pour le demander à nouveau.
web-settings-hayro-web-worker = hayro, dans un Web Worker
web-settings-encre-web = Dowze Note { $v0 } (Web)
web-settings-coquille-dioxus-web-canevas = Coquille Dioxus web, canevas nb-render (wgpu), texte nb-text, PDF nb-pdf ({ $pdf }), stockage nb-store (IndexedDB).
web-settings-mesures-session = Mesures de la session : { $lat }
web-settings-licences = Licences
web-settings-icones-lucide-isc-polices = Icônes Lucide (ISC). Polices Inter, JetBrains Mono, Noto Sans Arabic et Hebrew (SIL OFL 1.1). Moteurs : wgpu, lyon, parley, hayro, krilla (MIT / Apache-2.0).
web-settings-synchronisation-ne-tourne-que = La synchronisation ne tourne que dans l'onglet où Dowze Note est ouverte en écriture.
web-settings-statut = Statut
web-settings-op-attente-envoi =
    { $pending_ops ->
        [one] { $pending_ops } op en attente d'envoi
       *[other] { $pending_ops } ops en attente d'envoi
    }
web-settings-presents = Présents :{" "}
web-settings-serveur = Serveur
web-settings-jeton-acces = Jeton d'accès
web-settings-synchronisation-desactivee = Synchronisation désactivée
web-settings-synchronisation-configuree = Synchronisation configurée
web-settings-desactiver = Désactiver
web-settings-compte-encre = Compte Dowze Note
web-settings-compte = Compte
web-settings-apparence = Apparence
web-settings-editeur-notes = Éditeur de notes
web-settings-ecriture-dessin = Écriture et dessin
web-settings-synchronisation = Synchronisation
web-settings-supprimees-recemment = Supprimées récemment
web-settings-propos = À propos
web-settings-serveur-notes-compte-apparaissent = Serveur { $srv } · les notes du compte apparaissent dans la bibliothèque et se synchronisent à l'ouverture.
web-settings-mode-local = Mode local
web-settings-encre-fonctionne-sans-compte = Dowze Note fonctionne sans compte : vos notes sont enregistrées dans ce navigateur (IndexedDB) et restent disponibles hors ligne.
web-settings-lien-connexion-envoye-adresse = Un lien de connexion est envoyé à votre adresse ; ouvrez-le dans ce navigateur. La synchronisation s'active ensuite d'elle-même.
web-settings-envoi-lien-impossible = Envoi du lien impossible

# web : study
web-study-cartes-importees = Cartes importées
web-study-revision = Révision
web-study-revision-2 = Révision · { $deck_name }
web-study-terminer-seance = Terminer la séance
web-study-revisee-restante =
    { $done ->
        [one] { $done } révisée
       *[other] { $done } révisées
    } · { $remaining ->
        [one] { $remaining } restante
       *[other] { $remaining } restantes
    }
web-study-seance-terminee-bravo = Séance terminée. Bravo !
web-study-afficher-reponse-espace = Afficher la réponse (Espace)
web-study-difficulte = Difficulté
web-study-revoir = À revoir
web-study-difficile = Difficile
web-study-correct = Correct
web-study-facile = Facile
web-study-fermer-cartes-etude = Fermer les cartes d'étude
web-study-cartes-nouvelles-cours-revoir =
    { $cards ->
        [one] { $cards } carte
       *[other] { $cards } cartes
    } · { $new ->
        [one] { $new } nouvelle
       *[other] { $new } nouvelles
    } · { $learning } en cours · { $review } à revoir
web-study-aucun-paquet-note = Aucun paquet dans cette note.
web-study-nouveau-paquet = Nouveau paquet
web-study-nom-nouveau-paquet = Nom du nouveau paquet
web-study-retour-paquets = Retour aux paquets
web-study-reactiver = Réactiver
web-study-suspendre = Suspendre
web-study-reactiver-carte = Réactiver la carte
web-study-suspendre-carte = Suspendre la carte
web-study-supprimer-carte = Supprimer la carte
web-study-recto = Recto
web-study-recto-nouvelle-carte = Recto de la nouvelle carte
web-study-verso = Verso
web-study-verso-nouvelle-carte = Verso de la nouvelle carte
web-study-ajouter-carte = Ajouter la carte
web-study-exporter-csv = Exporter en CSV
web-study-supprimer-paquet = Supprimer le paquet

# web : toolbox
web-toolbox-boite-outils = Boîte à outils
web-toolbox-annuler-z = Annuler (⌘Z)
web-toolbox-retablir-z = Rétablir (⇧⌘Z)
web-toolbox-retablir = Rétablir
web-toolbox-couleur-prise = Couleur prise : { $to_hex }
web-toolbox-pipette-touchez-couleur-page = Pipette : touchez une couleur sur la page.
web-toolbox-touchez-page-creer-zone = Touchez la page pour créer une zone de texte. Touchez une zone existante pour la modifier.
web-toolbox-reglages = Réglages : { $label }
web-toolbox-couleurs = Couleurs
web-toolbox-couleurs-recentes = Couleurs récentes
web-toolbox-palette-compacte = Palette compacte
web-toolbox-plus-couleurs = Plus de couleurs
web-toolbox-palette-etendue = Palette étendue
web-toolbox-palette = Palette
web-toolbox-hex = Hex
web-toolbox-code-hexadecimal-invalide-6 = Code hexadécimal invalide (6 caractères).
web-toolbox-pipette = Pipette
web-toolbox-pipette-prendre-couleur = Pipette : prendre une couleur
web-toolbox-epaisseur = Épaisseur
web-toolbox-cran = Cran { $step_label }
web-toolbox-style = Style
web-toolbox-style-trait = Style du trait
web-toolbox-pression = Pression
web-toolbox-fixe = Fixe
web-toolbox-tirets = Tirets
web-toolbox-stabilisation = Stabilisation
web-toolbox-plateau-styles = Plateau de styles
web-toolbox-plateau = Plateau
web-toolbox-style-deja-present-ou = Style déjà présent ou plateau plein (8).
web-toolbox-retirer-style = Retirer le style { $v0 }
web-toolbox-type-gomme = Type de gomme
web-toolbox-trait-entier = Trait entier
web-toolbox-partielle = Partielle
web-toolbox-taille = Taille
web-toolbox-cran-12 = Cran { $v0 } sur 12
web-toolbox-mode-selection = Mode de sélection
web-toolbox-main-levee = Main levée
web-toolbox-rectangle = Rectangle
web-toolbox-entourez-objets-puis-glissez = Entourez des objets, puis glissez l'intérieur pour les déplacer.
web-toolbox-forme = Forme
web-toolbox-remplissage = Remplissage
web-toolbox-astuce-avec-stylo-tracez = Astuce : avec le stylo, tracez une forme puis maintenez pour la rendre parfaite.
web-toolbox-image-ou-pdf = Image ou PDF…
web-settings-langue = Langue
web-settings-langue-navigateur = Langue du navigateur

# web : live
web-live-transcription-direct = Transcription en direct
web-live-en-direct = En direct
web-live-connexion = Connexion à la transcription en direct…
web-live-interrompue = Transcription en direct interrompue ({ $reason })
web-live-enregistree =
    Transcription en direct enregistrée ({ $n ->
        [one] { $n } segment
       *[other] { $n } segments
    }).

## Coquille ordinateur (apps/dowze-note-desktop), clés `desktop-<module>-…` ; abonnement (écran 43).
desktop-billing-per-month = / mois
desktop-billing-per-year = / an
desktop-billing-price-at-checkout = Prix affiché au paiement
desktop-billing-link-unknown = Lien de paiement non reconnu.
desktop-billing-browser-opened = Le paiement s'est ouvert dans votre navigateur.
desktop-billing-error-other = Achat impossible ({ $code }).
desktop-billing-hidden = Cette fonction est désactivée par votre organisation.
desktop-billing-quota-title = Quota atteint
desktop-billing-upgrade-body = Choisissez l'offre qui vous convient : le paiement se fait dans votre navigateur et l'offre s'active dès votre retour.
desktop-billing-free-desc = Fonctions de base avec { $limit } notes modifiables, sans synchronisation ni sauvegarde automatique.
desktop-billing-free-desc-unlimited = Accès limité aux fonctions avancées.
desktop-billing-opening-checkout = Ouverture du paiement…
desktop-billing-verifying = Vérification de l'achat…
desktop-billing-refreshing = Relecture de vos droits…
desktop-billing-bullets-notes = Notes illimitées | Synchronisation et sauvegarde | Recherche dans l'écriture manuscrite
desktop-billing-bullets-study = Tout ce que contient Notes | Résumés, quiz et cartes par l'IA | Transcription des enregistrements
desktop-billing-bullets-study-max = Tout ce que contient l'offre conseillée | IA sans plafond mensuel | Transcription en direct | Discussion avec toute la bibliothèque
desktop-billing-welcome-notes = Vos notes sont désormais illimitées, synchronisées et sauvegardées.
desktop-billing-welcome-study = Résumés, quiz, cartes et transcriptions sont prêts : ouvrez une note pour commencer.
desktop-billing-welcome-study-max = Toute l'IA de Dowze Note, sans plafond mensuel, y compris la transcription en direct.
desktop-billing-welcome-generic = Votre nouvelle offre est active sur tous vos appareils.
desktop-billing-cap-generic = Cette fonction n'est pas incluse dans votre offre actuelle.
desktop-billing-cap-ai-chat = La discussion avec vos notes est incluse dans les offres Étude.
desktop-billing-cap-ai-summaries = Les résumés par l'IA sont inclus dans les offres Étude.
desktop-billing-cap-ai-study = Quiz et cartes générés par l'IA sont inclus dans les offres Étude.
desktop-billing-cap-ai-realtime-notes = « Compléter mes notes » est inclus dans les offres Étude.
desktop-billing-cap-live-transcription = La transcription en direct est incluse dans l'offre Étude Max.
desktop-billing-cap-youtube-import = L'apprentissage à partir de vidéos YouTube est inclus dans les offres Étude.
desktop-billing-cap-link-sharing = Le partage par lien demande une offre payante.
desktop-billing-cap-live-collaboration = La collaboration en direct demande une offre payante.

# web : a11y (accessibilité, phase 7)
web-a11y-aller-contenu = Aller au contenu
web-a11y-editeur-note = Éditeur de note
web-a11y-plan-note = Plan de la note
web-a11y-texte-note = Texte de la note
web-a11y-page = Page { $n }
web-a11y-page-courante = (page courante)
web-a11y-page-pdf = (page PDF)
web-a11y-page-signet = (signet)
web-a11y-aller-page = Afficher cette page
web-a11y-traits =
    { $n ->
        [one] { $n } trait manuscrit.
       *[other] { $n } traits manuscrits.
    }
web-a11y-ecriture-reconnue = Écriture reconnue :
web-a11y-ecriture-non-reconnue = Écriture pas encore reconnue (Réglages → Écriture et dessin → Reconnaissance).
web-a11y-ajouter-bloc-texte = Ajouter un bloc de texte
web-a11y-bloc-texte-ajoute = Bloc de texte ajouté : tapez votre texte, Échap pour terminer.
web-a11y-modifier = Modifier
web-a11y-modifier-bloc = Modifier — { $text }
web-a11y-objets-page = Objets de la page
web-a11y-objet-texte = Bloc de texte : { $text }
web-a11y-objet-image = Image
web-a11y-objet-forme = Forme
web-a11y-objet-formule = Formule : { $latex }
web-a11y-objet-tableau = Tableau
web-a11y-objet-enregistrement = Enregistrement audio
web-a11y-objet-selectionne = Objet sélectionné sur le canevas.
web-a11y-sans-titre = Sans titre
web-a11y-resume-note = Note « { $title } », { $pages ->
        [one] { $pages } page
       *[other] { $pages } pages
    }, page { $page } affichée ; { $strokes ->
        [one] { $strokes } trait
       *[other] { $strokes } traits
    }, { $objects ->
        [one] { $objects } objet
       *[other] { $objects } objets
    }. Tab mène au plan de la note : le texte s’y lit et les objets s’y atteignent.
web-a11y-synchronisation = Synchronisation : { $status }
web-a11y-synchronisation-erreur = Erreur de synchronisation : { $error }
web-a11y-enregistrement-demarre = Enregistrement démarré
web-a11y-enregistrement-pause = Enregistrement en pause
web-a11y-enregistrement-arrete = Enregistrement arrêté
web-a11y-raccourcis-clavier = Raccourcis clavier
web-a11y-raccourcis-general = Général
web-a11y-raccourcis-editeur = Éditeur
web-a11y-raccourcis-audio = Audio
web-a11y-raccourcis-lettres-canevas = Les raccourcis à une lettre (outils) ne fonctionnent que lorsque le canevas a le focus.
web-a11y-raccourci-nouvelle-note = Nouvelle note
web-a11y-raccourci-ouvrir-note = Ouvrir une note
web-a11y-raccourci-rechercher = Rechercher (bibliothèque ou note)
web-a11y-raccourci-reglages = Réglages
web-a11y-raccourci-aide = Cette liste de raccourcis
web-a11y-raccourci-echap = Fermer la fenêtre, le menu ou la sélection
web-a11y-raccourci-tab = Passer au contrôle suivant ou précédent
web-a11y-raccourci-fleches-barres = Se déplacer dans une barre d'outils ou un menu
web-a11y-raccourci-annuler = Annuler · rétablir
web-a11y-raccourci-tout-selectionner = Tout sélectionner sur la page
web-a11y-raccourci-copier = Copier · couper · coller
web-a11y-raccourci-dupliquer = Dupliquer la sélection
web-a11y-raccourci-grouper = Grouper · dissocier
web-a11y-raccourci-outil-numero = Choisir l'outil de la boîte par sa position
web-a11y-raccourci-zoom = Zoom avant · arrière · 100 %
web-a11y-raccourci-imprimer = Imprimer · présenter
web-a11y-raccourci-pages = Page précédente · suivante
web-a11y-raccourci-defiler = Faire défiler la note (canevas)
web-a11y-raccourci-supprimer = Supprimer la sélection
web-a11y-raccourci-espace = Maintenir pour déplacer la vue
web-a11y-raccourci-lettres = Outils : stylo, surligneur, gomme, texte…
web-a11y-raccourci-enregistrer = Démarrer · arrêter l'enregistrement
web-a11y-raccourci-lecture = Lecture · pause
web-a11y-raccourci-sauter = Reculer · avancer de 10 s
web-a11y-touche-echap = Échap
web-a11y-touche-espace = Espace
web-a11y-touche-suppr = Suppr
web-a11y-touches-pages = Page ↑ · Page ↓

## Coquille de bureau : reconnaissance, étude, bibliothèque, audio
desktop-recognize-langue-globale = Langue globale
desktop-recognize-ecriture-reconnaissance = Écriture et reconnaissance
desktop-recognize-reconnaissance-ecriture-n-pas-incluse = La reconnaissance d'écriture n'est pas incluse dans cette version.
desktop-recognize-aucun-moteur-ecriture-telechargez-modele = Aucun moteur d'écriture : téléchargez le modèle PP-OCRv5 ci-dessous.
desktop-recognize-langue-ecriture = LANGUE DE L'ÉCRITURE
desktop-recognize-defaut = Par défaut
desktop-recognize-convertir-formules-latex = Convertir les formules en LaTeX
desktop-recognize-indexer-ecriture-documents = Indexer l'écriture et les documents
desktop-recognize-indexation-tourne-repos-rend-ecriture = L'indexation tourne au repos et rend l'écriture, les PDF scannés et les images trouvables par la recherche.
desktop-recognize-modeles = MODÈLES
desktop-recognize-telecharges-demande-cache-encre-jamais = Téléchargés à la demande dans le cache de Dowze Note ; jamais inclus dans l'application.
desktop-recognize-installe = Installé
desktop-recognize-modele-installe = Modèle installé.
desktop-recognize-nouveau-graphe = Nouveau graphe
desktop-recognize-modifier-graphe = Modifier le graphe
desktop-recognize-fonctions = FONCTIONS
desktop-recognize-bornes = BORNES
desktop-recognize-axe-x-automatique = Axe des x automatique
desktop-recognize-x = x de / à
desktop-recognize-axe-y-automatique = Axe des y automatique
desktop-recognize-y = y de / à
desktop-recognize-affichage = AFFICHAGE
desktop-recognize-courbes-seules-sans-axes = Courbes seules (sans axes)
desktop-recognize-axe-x = Axe x
desktop-recognize-etiquette = étiquette
desktop-recognize-axe-y = Axe y
desktop-recognize-apercu = APERÇU
desktop-recognize-apercu-graphe = Aperçu du graphe
desktop-recognize-points-remarquables = POINTS REMARQUABLES
desktop-learn-passez-offre-superieure-continuer = Passez à l'offre supérieure pour continuer.
desktop-learn-fonction-non-incluse-offre = Fonction non incluse dans votre offre.
desktop-learn-fermer-etude = Fermer l'étude
desktop-learn-fonctions-etude-ia-passent-serveur = Les fonctions d'étude par l'IA passent par le serveur Dowze Note. Indiquez son adresse dans Réglages › Synchronisation.
desktop-learn-ouvrir-reglages = Ouvrir les réglages
desktop-learn-bonne-reponse = , bonne réponse
desktop-learn-reponse-incorrecte = , réponse incorrecte
desktop-learn-explication-cours = Explication en cours…
desktop-learn-explication = EXPLICATION
desktop-learn-precedent = Précédent
desktop-learn-continuer = Continuer
desktop-learn-parfait = Parfait !
desktop-learn-bien-joue = Bien joué !
desktop-learn-continuez-reviser = Continuez à réviser
desktop-learn-resume-note-ses-points-cles = Un résumé de la note, ses points clés et les actions à mener.
desktop-learn-points-cles = POINTS CLÉS
desktop-learn-faire = À FAIRE
desktop-learn-questions-choix-multiple-vous-tester = Des questions à choix multiple pour vous tester (250 mots au moins).
desktop-learn-fiches-recto-verso-generees-depuis = Des fiches recto verso générées depuis la note, ajoutées à ses cartes d'étude.
desktop-learn-ouvrir-cartes-etude = Ouvrir les cartes d'étude
desktop-learn-reunit-notes-transcription-enregistrement-notes = Réunit vos notes et la transcription de l'enregistrement en notes complètes ; votre texte reste en gras.
desktop-learn-completer = Compléter
desktop-learn-discuter-avec-notes = Discuter avec vos notes
desktop-learn-posez-question-note-toute-bibliotheque = Posez une question sur cette note ou toute la bibliothèque.
desktop-learn-cours = En cours…
desktop-learn-renvoyer = Renvoyer
desktop-learn-discussion = Discussion
desktop-learn-conversations = Conversations
desktop-learn-fermer-discussion = Fermer la discussion
desktop-learn-discussion-passe-serveur-encre-indiquez = La discussion passe par le serveur Dowze Note. Indiquez son adresse dans Réglages › Synchronisation.
desktop-learn-aucune-conversation = Aucune conversation.
desktop-learn-supprimer-conversation = Supprimer la conversation
desktop-learn-posez-question-toute-bibliotheque = Posez une question sur toute votre bibliothèque.
desktop-learn-posez-question-note = Posez une question sur cette note.
desktop-learn-assistant-repond-partir-notes-demande = L'assistant répond à partir de vos notes et demande votre accord avant d'agir.
desktop-learn-limite-usage-ia-atteinte = Limite d'usage de l'IA atteinte
desktop-learn-quota-discussions-epuise-periode = Votre quota de discussions est épuisé pour cette période.
desktop-learn-envoi-cours = , envoi en cours
desktop-learn-echec = , échec
desktop-learn-envoi = Envoi…
desktop-learn-joindre-image-4-plus = Joindre une image (4 au plus)
desktop-learn-limite-usage-atteinte = Limite d'usage atteinte
desktop-learn-demandez-notes = Demandez à vos notes…
desktop-learn-arreter-reponse = Arrêter la réponse
desktop-library-modifier-dossier = Modifier le dossier…
desktop-library-inserer-dossier = Insérer un dossier
desktop-library-inserer-sujet = Insérer un sujet
desktop-library-barre-laterale-bibliotheque = Barre latérale de la bibliothèque
desktop-library-favorite = , favorite
desktop-library-deplacer-vers = Déplacer vers…
desktop-library-exporter = Exporter…
desktop-library-terminer-selection = Terminer la sélection
desktop-library-discuter-avec-toute-bibliotheque = Discuter avec toute la bibliothèque
desktop-library-nouvelle-note-avec-enregistrement = Nouvelle note avec enregistrement
desktop-library-nouveau = Nouveau
desktop-library-nouvelle-note-depuis-modele = Nouvelle note depuis un modèle…
desktop-library-importer-fichier = Importer un fichier
desktop-library-notes-sont-supprimees-definitivement-apres = Les notes sont supprimées définitivement après 30 jours.
desktop-library-vider-corbeille = Vider la corbeille
desktop-library-dossiers = DOSSIERS
desktop-library-aucune-note-selectionnee = Aucune note sélectionnée
desktop-library-tout-deselectionner = Tout désélectionner
desktop-library-ordre-croissant = Ordre croissant
desktop-library-ordre-decroissant = Ordre décroissant
desktop-audio-extra-niveau-micro = Niveau du micro
desktop-audio-extra-niveau-son-ordinateur = Niveau du son de l'ordinateur
desktop-audio-extra-enregistrer = ENREGISTRER
desktop-audio-extra-micro = Micro
desktop-audio-extra-son-ordinateur = Son de l'ordinateur
desktop-audio-extra-visioconference-video = Visioconférence, vidéo
desktop-audio-extra-micro-ordinateur = Micro + ordinateur
desktop-audio-extra-reunion-voix-celle-autres = Réunion : votre voix et celle des autres
desktop-audio-extra-acces-son-ordinateur-refuse = Accès au son de l'ordinateur refusé.
desktop-audio-extra-ouvrir-reglages-systeme = Ouvrir les Réglages du système
desktop-audio-extra-sources = SOURCES
desktop-audio-extra-ordinateur = Ordinateur
desktop-audio-extra-gain-micro = Gain du micro
desktop-audio-extra-gain-ordinateur = Gain ordinateur
desktop-audio-extra-gain-son-ordinateur = Gain du son de l'ordinateur
desktop-audio-extra-j-utilise-ecouteurs = J'utilise des écouteurs
desktop-audio-extra-voix-n-jamais-attenuee = Votre voix n'est jamais atténuée.
desktop-audio-extra-sans-ecouteurs-micro-attenue-quand = Sans écouteurs, votre micro est atténué quand l'ordinateur parle (évite l'écho).
desktop-audio-extra-pret = , prêt
desktop-audio-extra-equilibre = équilibré
desktop-audio-extra-precis = précis
desktop-audio-extra-pret-utilise = Prêt · utilisé
desktop-audio-extra-modeles-transcription = Modèles de transcription
desktop-audio-extra-transcription-se-fait-cet-ordinateur = La transcription se fait sur cet ordinateur. Les modèles sont téléchargés au premier usage dans le cache de Dowze Note (jamais envoyés ailleurs) ; plus le modèle est grand, plus il est précis et lent.
desktop-audio-extra-transcrit = Transcrit
desktop-audio-extra-transcription-indisponible-version = Transcription indisponible dans cette version.
desktop-audio-extra-modeles = Modèles…
desktop-audio-extra-pas-moteur-cet-appareil-transcription = Pas de moteur sur cet appareil : la transcription passe par le serveur.
desktop-audio-extra-direct = EN DIRECT
desktop-audio-extra-transcription-direct-interrompue = Transcription en direct interrompue
desktop-audio-extra-aucun-passage-trouve = Aucun passage trouvé.
desktop-audio-extra-aucun-enregistrement-transcrire-note = Aucun enregistrement à transcrire dans cette note.
desktop-audio-extra-relancer = Relancer
desktop-settings-language = Langue
desktop-settings-language-hint = La langue de l'interface s'applique aussitôt à toutes les fenêtres.

## Bureau : application, éditeur, calendrier, abonnement
desktop-app-outils-boite = Outils de la boîte
desktop-app-outils-masques = OUTILS MASQUÉS
desktop-app-titre-dossier = Titre du dossier
desktop-app-emoji = Émoji
desktop-app-facultatif-remplace-couleur = (facultatif, remplace la couleur)
desktop-app-papier-format = Papier et format
desktop-app-page-courante = Page courante
desktop-app-passer-tableau-blanc = Passer en tableau blanc ?
desktop-app-contenu-suivra-marges-limites-pages = Le contenu suivra les marges et les limites des pages. Ce qui dépasse sera masqué, mais récupérable.
desktop-app-limites-page-disparaissent-contenu-peut = Les limites de page disparaissent. Le contenu peut être légèrement réagencé ; rien n'est perdu.
desktop-app-note-devient-surface-infinie = La note devient une surface infinie.
desktop-app-glissez-poignee-reordonner-dupliquez-stylo = Glissez la poignée pour réordonner. Dupliquez un stylo pour garder deux réglages ; masquez les outils peu utilisés. ⌘1…⌘9 suivent cet ordre.
desktop-app-pdf = PDF
desktop-app-note-encre-notability-ntb = Note Dowze Note / Notability (.ntb)
desktop-app-images-png = Images PNG
desktop-app-images-jpeg = Images JPEG
desktop-app-texte-note-zones-corps-tableaux = Texte de la note (zones, corps, tableaux, formules)
desktop-app-markdown = Markdown
desktop-app-rtf = RTF
desktop-app-rechercher-note = Rechercher une note…
desktop-app-ouvrir-ici = Ouvrir ici
desktop-app-ajouter-page-depuis-modele = Ajouter une page depuis un modèle
desktop-app-format-celui-reglages = Format : celui des réglages
desktop-app-connexion-reussie = Connexion réussie
desktop-app-demande-refusee = Demande refusée
desktop-app-application-non-verifiee-n-autorisez = Application non vérifiée : n'autorisez que si vous lui faites confiance.
desktop-app-creer-notes-accorde = Créer des notes (accordé)
desktop-app-ne-pourra-rien-creer-modifier = Ne pourra rien créer, modifier ni supprimer
desktop-app-autoriser-aussi-creation-notes = Autoriser aussi la création de notes
desktop-app-annuler-revenir-arriere = Annuler et revenir en arrière
desktop-app-signalement-aide-ameliorer-reponses-ia = Votre signalement aide à améliorer les réponses de l'IA. Un extrait de la réponse est transmis pour vérification.
desktop-app-motif = MOTIF
desktop-app-commentaire-facultatif = Commentaire (facultatif)
desktop-app-importer-video-youtube = Importer une vidéo YouTube
desktop-app-encre-cree-note-avec-transcription = Dowze Note crée une note avec la transcription horodatée de la vidéo (sous-titres disponibles).
desktop-app-https-www-youtube-com-watch = https://www.youtube.com/watch?v=…
desktop-app-importer = Importer
desktop-app-audio-transcription = Audio et transcription
desktop-app-ia-apps-ia = IA et apps d'IA
desktop-app-afficher-bibliotheque-cote-editeur = Afficher la bibliothèque à côté de l'éditeur
desktop-app-francais = Français
desktop-app-english = English
desktop-app-reconnaissance-formes-tracer-puis-maintenir = Reconnaissance des formes (tracer puis maintenir)
desktop-app-ecrire-avec-souris-trackpad-sinon = Écrire avec la souris ou le trackpad (sinon : défilement)
desktop-app-titre-defaut-date = Titre par défaut daté
desktop-app-tri = Tri
desktop-app-archive = Archive
desktop-app-toute-bibliotheque-fichier-zip-notes = Toute la bibliothèque dans un fichier .zip (notes .ntb, dossiers, enregistrements, révisions), restaurable ici ou sur un autre appareil. Une note déjà présente est restaurée en copie.
desktop-app-audio-indisponible-cet-ordinateur = Audio indisponible sur cet ordinateur.
desktop-app-transcription = TRANSCRIPTION
desktop-app-sous-titres-direct-pendant-enregistrement = Sous-titres en direct pendant l'enregistrement
desktop-app-modeles-telecharges-premier-usage-cache = Modèles (téléchargés au premier usage dans le cache de Dowze Note)
desktop-app-desactivee-defaut-notes-restent-cet = Désactivée par défaut : vos notes restent sur cet appareil tant qu'aucun serveur n'est indiqué.
desktop-app-adresse-serveur = Adresse du serveur
desktop-app-wss-serveur-exemple-v1-sync = wss://serveur.exemple/v1/sync (vide = désactivée)
desktop-app-jeton = Jeton
desktop-app-presents-note = Présents sur la note
desktop-app-demarrage = Démarrage
desktop-app-ouvrir-encre-ouverture-session = Ouvrir Dowze Note à l'ouverture de session
desktop-app-icone-barre-menus-reunions-enregistrement = Icône dans la barre des menus (réunions, enregistrement)
desktop-app-sans-icone-encre-ne-s = Sans l'icône, Dowze Note ne s'ouvre pas à l'ouverture de session et quitte avec sa dernière fenêtre.
desktop-app-garder-ordinateur-eveille-pendant-enregistrement = Garder l'ordinateur éveillé pendant un enregistrement
desktop-app-mises-jour = Mises à jour
desktop-app-canal = Canal
desktop-app-stable = Stable
desktop-app-beta = Bêta
desktop-app-rechercher-mises-jour = Rechercher des mises à jour
desktop-app-redemarrer-mettre-jour = Redémarrer pour mettre à jour
desktop-app-services-systeme-inactifs-session-captures = Services système inactifs dans cette session (captures ou essais).
desktop-app-ia = IA
desktop-app-fonctions-ia-passent-serveur-encre = Les fonctions IA passent par le serveur Dowze Note : indiquez son adresse dans Synchronisation.
desktop-app-apps-ia = Apps d'IA
desktop-app-apps-ia-peuvent-chercher-lire = Les apps d'IA peuvent chercher et lire vos notes, sans les modifier.
desktop-app-revoquer = Révoquer
desktop-app-aucune-app-connectee = Aucune app connectée.
desktop-app-autoriser-app-lien-encre-mcp = Autoriser une app (lien dowze-note://mcp-consent…)
desktop-app-encre-mcp-consent-request-id = dowze-note://mcp-consent?request_id=…
desktop-app-afficher-notes-supprimees = Afficher les notes supprimées
desktop-app-prise-notes-manuscrites-icones-lucide = Prise de notes manuscrites. Icônes Lucide (licence ISC).
desktop-app-fichier = Fichier
desktop-app-imprimer = Imprimer…
desktop-app-exporter-pages-images = Exporter les pages en images…
desktop-app-importer-video-youtube-2 = Importer une vidéo YouTube…
desktop-app-convertir-document-office-serveur = Convertir un document Office (serveur)…
desktop-app-reglages = Réglages…
desktop-app-fermer-fenetre = Fermer la fenêtre
desktop-app-edition = Édition
desktop-app-taille-reelle = Taille réelle
desktop-app-etude-ia = Étude (IA)
desktop-app-basculer-clair-sombre = Basculer clair / sombre
desktop-app-propos-encre = À propos de Dowze Note
desktop-app-retourner-note = Retourner à la note
desktop-app-enregistrement-cours = Un enregistrement est en cours
desktop-app-enregistrement-sera-arrete-sauvegarde-sa = L'enregistrement sera arrêté et sauvegardé dans sa note avant la fermeture de la fenêtre.
desktop-app-continuer-enregistrement = Continuer l'enregistrement
desktop-app-arreter-fermer = Arrêter et fermer
desktop-editor-retirer-plateau = Retirer du plateau
desktop-editor-autres-outils = Autres outils
desktop-editor-roue-chromatique-teinte-saturation = Roue chromatique : teinte et saturation
desktop-editor-luminosite = Luminosité
desktop-editor-roue = Roue
desktop-editor-pipette-prendre-couleur-page = Pipette : prendre une couleur dans la page
desktop-editor-palette-14-teintes-5-nuances = Palette : 14 teintes × 5 nuances
desktop-editor-code-hexadecimal = Code hexadécimal
desktop-editor-ajouter-plateau = Ajouter au plateau
desktop-editor-cotes-polygone = Côtés du polygone
desktop-editor-moins-cotes = Moins de côtés
desktop-editor-plus-cotes = Plus de côtés
desktop-editor-image-cours-telechargement = Image en cours de téléchargement
desktop-editor-chargement-page = Chargement de la page…
desktop-editor-telechargement-image = Téléchargement de l'image…
desktop-editor-g = G
desktop-editor-i = I
desktop-editor-s = S
desktop-editor-b = B̶
desktop-editor-ligne = +ligne
desktop-editor-ajouter-ligne-dessous = Ajouter une ligne dessous
desktop-editor-col = +col.
desktop-editor-ajouter-colonne-droite = Ajouter une colonne à droite
desktop-editor-ligne-2 = −ligne
desktop-editor-col-2 = −col.
desktop-editor-ligne-tete = Ligne d'en-tête
desktop-editor-avec-signet = , avec signet
desktop-editor-monter-page = Monter la page
desktop-editor-descendre-page = Descendre la page
desktop-editor-dupliquer-page = Dupliquer la page
desktop-editor-pivoter-page = Pivoter la page
desktop-editor-enregistrement-cours-ecriture = Enregistrement en cours d'écriture
desktop-editor-enregistrer-audio-r = Enregistrer l'audio (⌘R)
desktop-editor-mettre-pause-espace = Mettre en pause (Espace)
desktop-editor-lire-audio-espace = Lire l'audio (Espace)
desktop-editor-telechargement-enregistrement = Téléchargement de l'enregistrement…
desktop-editor-mettre-pause = Mettre en pause
desktop-editor-lire-audio = Lire l'audio
desktop-editor-vitesse = VITESSE
desktop-editor-0-7 = 0,7×
desktop-editor-normale = Normale
desktop-editor-1-25 = 1,25×
desktop-editor-1-5 = 1,5×
desktop-editor-2 = 2×
desktop-editor-reglage-son = RÉGLAGE DU SON
desktop-editor-amplification-voix = Amplification de la voix
desktop-editor-egaliseur-neutre = Égaliseur neutre
desktop-editor-microphone = MICROPHONE
desktop-editor-aucun-enregistrement-bouton-enregistrer-barre = Aucun enregistrement. Le bouton Enregistrer de la barre supérieure capte le son pendant que vous écrivez ; l'encre sera synchronisée.
desktop-editor-monter = Monter
desktop-editor-descendre = Descendre
desktop-editor-modifier-extrait = Modifier l'extrait
desktop-editor-rogner-faites-glisser-debut-fin = Rogner : faites glisser le début et la fin.
desktop-editor-debut = Début
desktop-editor-debut-extrait = Début de l'extrait
desktop-editor-fin = Fin
desktop-editor-fin-extrait = Fin de l'extrait
desktop-editor-scinder-ici = Scinder ici
desktop-editor-exporter-ogg = Exporter OGG
desktop-editor-wav = WAV
desktop-editor-m4a = M4A
desktop-editor-fusionner-enregistrements = Fusionner les enregistrements
desktop-editor-enregistrement-commence = L'enregistrement commence dans
desktop-editor-demarrer-maintenant = Démarrer maintenant
desktop-editor-terminee = terminée
desktop-editor-seance-terminee-cartes-reviendront-leur = Séance terminée. Les cartes reviendront à leur échéance.
desktop-editor-arreter-seance = Arrêter la séance
desktop-editor-paquets = PAQUETS
desktop-editor-aucun-paquet-creez-importez-fichier = Aucun paquet. Créez-en un ou importez un fichier TXT, CSV ou Anki (.apkg).
desktop-editor-exporter-csv = Exporter CSV…
desktop-editor-reviser-paquet = Réviser ce paquet
desktop-editor-cartes = CARTES
desktop-editor-recto-terme-question = Recto (terme, question)
desktop-editor-verso-definition-reponse = Verso (définition, réponse)
desktop-editor-barre-superieure-note = Barre supérieure de la note
desktop-editor-local = Local
desktop-editor-changer-note-k = Changer de note (⌘K)
desktop-editor-vue-partagee-deux-notes = Vue partagée (deux notes)
desktop-editor-intervertir-notes = Intervertir les notes
desktop-editor-mode-concentration = Mode concentration (⌘.)
desktop-editor-statistiques-rendu = Statistiques de rendu
desktop-editor-partager-bientot-disponible = Partager (bientôt disponible)
desktop-editor-lecture-seule-acces-ecriture-note = Lecture seule — l'accès en écriture à cette note a été retiré. Vous pouvez la lire, la parcourir et la copier.
desktop-editor-separateur-vue-partagee = Séparateur de la vue partagée
desktop-editor-navigateur-pages = Navigateur de pages
desktop-editor-page = Page
desktop-editor-menu-selection = Menu de la sélection
desktop-editor-convertir-latex = Convertir en LaTeX
desktop-editor-convertir-graphe = Convertir en graphe
desktop-editor-recolorer = Recolorer
desktop-editor-https = https://…
desktop-editor-adresse-lien = Adresse du lien
desktop-editor-texte-affiche = Texte affiché
desktop-editor-texte-lien = Texte du lien
desktop-editor-tout = Tout
desktop-editor-nouvelle-formule = Nouvelle formule
desktop-editor-latex-apercu-direct-page = LaTeX (aperçu direct sur la page)
desktop-editor-source-latex-formule = Source LaTeX de la formule
desktop-editor-moins-lignes = Moins de lignes
desktop-editor-plus-lignes = Plus de lignes
desktop-editor-colonnes = Colonnes
desktop-editor-moins-colonnes = Moins de colonnes
desktop-editor-plus-colonnes = Plus de colonnes
desktop-editor-inserer-tableau = Insérer le tableau
desktop-editor-quitter-concentration-echap = Quitter la concentration (Échap)
desktop-editor-pipette-cliquez-couleur-prendre-echap = Pipette : cliquez sur la couleur à prendre (Échap pour annuler)
desktop-editor-document-pdf = Document PDF…
desktop-editor-image = Image…
desktop-editor-graphe = Graphe…
desktop-editor-tableau = Tableau…
desktop-editor-formule = Formule…
desktop-editor-image-encre = Image en encre…
desktop-editor-page-depuis-modele = Page depuis un modèle…
desktop-editor-autocollant = Autocollant…
desktop-editor-reinitialiser-0 = Réinitialiser (⌘0)
desktop-editor-langue-ecriture = Langue de l'écriture…
desktop-editor-disposition = DISPOSITION
desktop-editor-completer-mes-notes-ia = Compléter mes notes (IA)
desktop-editor-imprimer-p = Imprimer… (⌘P)
desktop-editor-recopie-note-gauche = Recopie : note de gauche
desktop-editor-recopie-note-droite = Recopie : note de droite
desktop-editor-reglages-application = Réglages de l'application
desktop-calendar-ne-plus-me-prevenir-cet = Ne plus me prévenir pour cet événement
desktop-calendar-me-prevenir-avant-cet-evenement = Me prévenir avant cet événement
desktop-calendar-options-calendrier = Options du calendrier
desktop-calendar-plus-rien-prevu-aujourd-hui = Plus rien de prévu aujourd'hui.
desktop-calendar-importer-syllabus = Importer un syllabus
desktop-calendar-mettre-jour-evenements = Mettre à jour les événements…
desktop-calendar-cours-examens = Cours et examens…
desktop-calendar-ajouter-evenement = Ajouter un événement…
desktop-calendar-connecter-calendrier = Connecter un calendrier…
desktop-calendar-note-cours-reunion-rappel-moment = Une note par cours ou par réunion, et un rappel au moment d'enregistrer.
desktop-calendar-microsoft-outlook = Microsoft Outlook
desktop-calendar-google-microsoft-passent-serveur-encre = Google et Microsoft passent par votre serveur Dowze Note : renseignez-le dans Réglages ▸ Synchronisation.
desktop-calendar-lien-ics = LIEN ICS
desktop-calendar-https-calendrier-ics = https://…/calendrier.ics
desktop-calendar-cours-chimie-reunion-equipe = Cours de chimie, réunion d'équipe…
desktop-calendar-se-repete-chaque-semaine = Se répète chaque semaine
desktop-calendar-date-aaaa-mm-jj = Date (AAAA-MM-JJ)
desktop-calendar-jours = Jours
desktop-calendar-heure-hh-mm = Heure (HH:MM)
desktop-calendar-duree-minutes = Durée (minutes)
desktop-calendar-mettre-jour-evenements-2 = Mettre à jour les événements
desktop-calendar-choisissez-evenements-qui-apparaissent-venir = Choisissez les événements qui apparaissent dans « À venir » et ceux qui vous préviennent.
desktop-calendar-aucun-evenement-instant = Aucun événement pour l'instant.
desktop-calendar-prevenir = Prévenir
desktop-calendar-supprimer-evenement = Supprimer l'événement
desktop-calendar-enregistrer-modifications = Enregistrer les modifications
desktop-calendar-cours-examens-2 = Cours et examens
desktop-calendar-aucun-cours-ajoutez-importez-syllabus = Aucun cours. Ajoutez-en un ou importez un syllabus.
desktop-calendar-ouvrir-dossier = Ouvrir le dossier
desktop-calendar-creer-dossier = Créer le dossier
desktop-calendar-supprimer-cours = Supprimer le cours
desktop-calendar-ajouter-examen = Ajouter un examen
desktop-calendar-ajouter-seances = Ajouter des séances
desktop-calendar-modifier-date = Modifier la date
desktop-calendar-ajouter-date = Ajouter une date
desktop-calendar-partiel-rendu-devoir = Partiel, rendu du devoir…
desktop-calendar-heure-facultative = Heure (facultative)
desktop-calendar-hh-mm = HH:MM
desktop-calendar-modifier-seances = Modifier les séances
desktop-calendar-cours-magistral-td = Cours magistral, TD…
desktop-calendar-debut-hh-mm = Début (HH:MM)
desktop-calendar-fin-hh-mm = Fin (HH:MM)
desktop-calendar-lieu-facultatif = Lieu (facultatif)
desktop-calendar-verifier-cours = Vérifier le cours
desktop-calendar-import-syllabus = Import du syllabus
desktop-calendar-seances = SÉANCES
desktop-calendar-ajouter-seance = Ajouter une séance
desktop-calendar-dates = DATES
desktop-calendar-cours-n-pas-pu-etre = Le cours n'a pas pu être ajouté. Réessayez.
desktop-calendar-ajout = Ajout…
desktop-calendar-encre-rappel = Dowze Note — rappel
desktop-calendar-enregistrez-sa-note = Enregistrez-le dans sa note.
desktop-billing-conseillee = Conseillée
desktop-billing-offre = Votre offre
desktop-billing-offre-geree-organisation-contactez-son = Votre offre est gérée par votre organisation : contactez son administrateur pour l'étendre.
desktop-billing-paiement-s-ouvre-navigateur-paiement = Le paiement s'ouvre dans votre navigateur (paiement sécurisé). Vous revenez ensuite automatiquement dans Dowze Note.
desktop-billing-connectez-compte-encre-reglages-synchronisation = Connectez votre compte Dowze Note (Réglages ▸ Synchronisation) pour changer d'offre.
desktop-billing-toujours-cours-paiement-bien-recu = Toujours en cours : votre paiement est bien reçu, l'activation peut prendre une minute.
desktop-billing-instant-nous-confirmons-paiement = Un instant, nous confirmons votre paiement.
desktop-billing-abonnement-lie-compte-encre-sans = L'abonnement est lié à votre compte Dowze Note. Sans compte (aucun serveur dans Réglages ▸ Synchronisation), Dowze Note fonctionne sur cet appareil sans limite de notes ; les fonctions d'IA et la synchronisation demandent un compte.
desktop-billing-offre-actuelle = OFFRE ACTUELLE
desktop-billing-abonne = Abonné
desktop-billing-allez-plus-loin-avec-notes = Allez plus loin avec vos notes
desktop-billing-notes-illimitees-synchronisation-resumes-quiz = Notes illimitées, synchronisation, résumés, quiz et transcription selon l'offre.
desktop-billing-code-essai = CODE OU ESSAI
desktop-billing-actualiser-mes-droits = Actualiser mes droits
desktop-billing-questions-frequentes = QUESTIONS FRÉQUENTES
desktop-billing-abonnement-suit-compte-encre-connectez = • Votre abonnement suit votre compte Dowze Note : connectez-vous avec le même compte sur vos autres appareils.
desktop-billing-vous-avez-paye-mais-offre = • Vous avez payé mais l'offre ne change pas ? Utilisez « Actualiser mes droits » ; sinon contactez l'assistance.

## Bureau : textes avec valeurs (Tr.t1 / t2 / t3)
desktop-app-deplacer = Déplacer { $a }
desktop-app-dupliquer = Dupliquer { $a }
desktop-app-masquer = Masquer { $a }
desktop-app-ajouter = Ajouter { $a }
desktop-app-papier = Papier { $a }
desktop-app-exporter = Exporter « { $a } »
desktop-app-ouverte = { " " }· ouverte
desktop-app-modele = Modèle { $a }, { $b }
desktop-app-connecter-encre = Connecter { $a } à Dowze Note
desktop-app-pourra = { $a } POURRA :
desktop-app-autoriser = Autoriser { $a }
desktop-app-retournez-continuer = Retournez dans { $a } pour continuer.
desktop-app-modification = Modification
desktop-app-creation = Création
desktop-app-modification-s-attente-envoi = { $a } modification(s) en attente d'envoi
desktop-app-serveur = Serveur : { $a }
desktop-app-usage-mois-ci = Usage ce mois-ci : { $a }
desktop-app-note-s-recuperables-pendant-30 = { $a } note(s). Récupérables pendant 30 jours, puis supprimées définitivement. Une note récupérée revient dans son dossier, ou dans « Non classées ».
desktop-app-enregistrement-cours-2 = Enregistrement en cours dans { $a }
desktop-app-enregistrement-cours-3 = Enregistrement en cours dans « { $a } » · { $b }
desktop-audio-extra-source-enregistrement = Source de l'enregistrement : { $a }
desktop-audio-extra-autorise = Autorisé
desktop-audio-extra-refuse-autorisez-encre-reglages-systeme = Refusé : autorisez Dowze Note dans les réglages du système
desktop-audio-extra-pas-encore-demande-systeme-demandera = Pas encore demandé : le système le demandera au premier enregistrement
desktop-audio-extra-verifie-enregistrement-systeme-ne-permet = Vérifié à l'enregistrement (le système ne permet pas de le consulter)
desktop-audio-extra-indisponible-cet-ordinateur = Indisponible sur cet ordinateur
desktop-audio-extra-db = { $a } dB
desktop-audio-extra-telechargement = , téléchargement { $a } %
desktop-audio-extra-telechargement-2 = Téléchargement… { $a } %
desktop-audio-extra-telechargement-interrompu-reprise-possible = Téléchargement interrompu à { $a } % (reprise possible)
desktop-audio-extra-supprimer-modele = Supprimer le modèle { $a }
desktop-audio-extra-langue-transcription = Langue de la transcription : { $a }
desktop-audio-extra-telechargement-modele = Téléchargement du modèle… { $a } %
desktop-audio-extra-transcription = Transcription… { $a } %
desktop-audio-extra-modele = Modèle : { $a }
desktop-audio-extra-lire-passage = Lire le passage à { $a } : { $b }
desktop-audio-extra-sous-titres-direct = Sous-titres en direct : { $a }
desktop-billing-mensuel = Mensuel
desktop-billing-annuel = Annuel
desktop-billing-choisir = Choisir { $a }
desktop-calendar-connecte = Connecté à { $a }
desktop-calendar-ajoute-vous = { " " }· ajouté par vous
desktop-calendar-supprimer = Supprimer « { $a } »
desktop-calendar-examen = Examen
desktop-calendar-termine = { " " }· terminé
desktop-calendar-modifier = Modifier « { $a } »
desktop-calendar-retirer = Retirer « { $a } »
desktop-editor-style-favori = Style favori { $a }
desktop-editor-couleur-recente = Couleur récente { $a }
desktop-editor-teinte-nuance = Teinte { $a }, nuance { $b }
desktop-editor-page-note = Page de la note { $a }
desktop-editor-taille = Taille { $a }
desktop-editor-page-2 = Page { $a }
desktop-editor-arreter-enregistrement = Arrêter l'enregistrement, { $a }
desktop-editor-vitesse-2 = Vitesse { $a }
desktop-editor-pause = En pause ·{ " " }
desktop-editor-enregistrement = Enregistrement ·{ " " }
desktop-editor-graves = Graves
desktop-editor-bas-mediums = Bas-médiums
desktop-editor-mediums = Médiums
desktop-editor-aigus = Aigus
desktop-editor-brillance = Brillance
desktop-editor-microphone-2 = Microphone { $a }
desktop-editor-enregistrement-commence-2 = L'enregistrement commence dans { $a }
desktop-editor-restante-s = { $a } restante(s)
desktop-editor-vue-s = { $a } vue(s)
desktop-editor-cartes-2 = { $a }, { $b } cartes
desktop-editor-carte-s = { $a } carte(s)
desktop-editor-nouvelle-s = { $a } nouvelle(s)
desktop-editor-cours-apprentissage = { $a } en cours d'apprentissage
desktop-editor-revoir = { $a } à revoir
desktop-editor-supprimer-carte = Supprimer la carte { $a }
desktop-editor-modification-s-attente = , { $a } modification(s) en attente
desktop-editor-synthese-quiz-fiches = Synthèse, quiz, fiches
desktop-editor-etude-ia-serveur-non-configure = Étude par l'IA : serveur non configuré
desktop-editor-discussion-serveur-non-configure = Discussion : serveur non configuré
desktop-editor-fermer-onglet = Fermer l'onglet { $a }
desktop-editor-zoom = Zoom { $a }
desktop-editor-convertir-texte-indisponible-version = Convertir en texte : indisponible dans cette version
desktop-editor-convertir-latex-indisponible-version = Convertir en LaTeX : indisponible dans cette version
desktop-editor-convertir-graphe-indisponible-version = Convertir en graphe : indisponible dans cette version
desktop-editor-aucun-autocollant-selectionnez-traits-lasso = Aucun autocollant. Sélectionnez des traits au lasso, puis « Enregistrer comme autocollant ».
desktop-editor-autocollant-2 = Autocollant { $a }
desktop-learn-usage-ia = Usage de l'IA : { $a }
desktop-learn-question = Question { $a } sur { $b }
desktop-learn-score = Score : { $a } %
desktop-learn-juste-s-fausse-s-passee = { $a } juste(s) · { $b } fausse(s) · { $c } passée(s)
desktop-learn-courte = Courte
desktop-learn-longue = Longue
desktop-learn-synthese = Synthèse { $a }
desktop-learn-questions-pretes = { $a } questions prêtes
desktop-learn-paquet-fiches-ajoute-note-il = Paquet « { $a } » ({ $b } fiches) ajouté à la note : il arrive par la synchronisation.
desktop-learn-fiches-generees-note-lecture-seule = { $a } fiches générées (note en lecture seule : non ajoutées).
desktop-learn-inserer-quand-meme = Insérer quand même
desktop-learn-vous = Vous : { $a }
desktop-learn-image-s-jointe-s = { $a } image(s) jointe(s)
desktop-learn-interrompu = { " " }(interrompu)
desktop-learn-assistant = Assistant : { $a }
desktop-learn-sources-note-s-citee-s = Sources : { $a } note(s) citée(s)
desktop-learn-toute-bibliotheque = Toute la bibliothèque
desktop-learn-retirer = Retirer { $a }
desktop-library-separateur = Séparateur { $a }
desktop-library-dossier-notes = Dossier { $a }, { $b } notes
desktop-library-note = Note { $a }, { $b }
desktop-library-supprimee-j-restants = Supprimée · { $a } j restants
desktop-library-pages = { $a } pages
desktop-library-page = { $a } page
desktop-library-menu-note = Menu de la note { $a }
desktop-library-notes-selectionnees = { $a } notes sélectionnées
desktop-library-trier = Trier par { $a }
desktop-recognize-langue-globale-2 = Langue globale ({ $a })
desktop-recognize-non-reconnue-moteur = { " " }(non reconnue par ce moteur)
desktop-recognize-langue-ecriture-note = Langue de l'écriture de la note : { $a }
desktop-recognize-langue-ecriture-2 = Langue de l'écriture : { $a }
desktop-recognize-moteur-ecriture = Moteur d'écriture : { $a }
desktop-recognize-mo = { $a } · { $b } Mo
desktop-recognize-echec = Échec : { $a }
desktop-recognize-telecharger = Télécharger { $a }
desktop-recognize-taille-mo-enregistre-cache-encre = Taille : { $a } Mo · enregistré dans le cache de Dowze Note (réutilisé ensuite, supprimable dans les réglages).
desktop-recognize-telechargement-mo = Téléchargement… { $a } % ({ $b } / { $c } Mo)
desktop-recognize-apercu-indisponible = Aperçu indisponible : { $a }
desktop-audio-extra-transcrit-2 = Transcrit · { $a }

## Bureau : messages produits par Rust (toasts, erreurs, dialogues)
desktop-audio-enregistrement-exporte = Enregistrement exporté
desktop-calendar-cours = COURS
desktop-calendar-examens-echeances = EXAMENS ET ÉCHÉANCES
desktop-calendar-autres = AUTRES
desktop-calendar-min = { $a } · dans { $b } min
desktop-calendar-1-min = { $a } · dans 1 min
desktop-calendar-commence-maintenant = { $a } · commence maintenant
desktop-calendar-cours-ajoute-calendrier = Cours ajouté au calendrier.
desktop-engines-copie-arrive = La copie arrive…
desktop-engines-copies-creees-notes-synchronisees-arrivent = Copies créées ; les notes synchronisées arrivent…
desktop-engines-importer-cartes = Importer des cartes
desktop-engines-cartes-txt-csv-anki = Cartes (TXT, CSV, Anki)
desktop-engines-exporter-texte = Exporter le texte
desktop-engines-exporter-pages-images = Exporter les pages en images
desktop-engines-image-s-exportee-s = { $a } image(s) exportée(s) dans { $b }
desktop-engines-images-ajoutees-pages = Images ajoutées en pages
desktop-engines-images-importees-page-image = Images importées (une page par image)
desktop-engines-import-images-impossible = Import des images impossible
desktop-engines-export-bibliotheque-impossible = Export de la bibliothèque impossible
desktop-engines-restaurer-archive = Restaurer une archive
desktop-engines-archive-encre = Archive Dowze Note
desktop-engines-note-s-restauree-s = { $a } note(s) restaurée(s)
desktop-engines-ignoree-s = , { $a } ignorée(s)
desktop-engines-choisissez-abord-paquet = Choisissez d'abord un paquet
desktop-engines-exporter-cartes = Exporter les cartes
desktop-learn-importee-note-arrive-synchronisation = « { $a } » importée : la note arrive par la synchronisation.
desktop-learn-note-n-pas-encore-cet = cette note n'est pas encore sur cet appareil
desktop-learn-ouverture-impossible = Ouverture impossible : { $a }
desktop-learn-page-s-ajoutee-s-depuis = { $a } page(s) ajoutée(s) depuis « { $b } »
desktop-learn-importe-nouvelle-note = « { $a } » importé en nouvelle note
desktop-learn-creee-serveur-elle-arrive-synchronisation = « { $a } » créée sur le serveur : elle arrive par la synchronisation
desktop-learn-ouvrez-abord-note = Ouvrez d'abord une note
desktop-learn-texte-transcriptions-reunis-notes-completes = Texte et transcriptions réunis en notes complètes
desktop-learn-synthese-inseree-note-z-annuler = Synthèse insérée dans la note (⌘Z pour annuler)
desktop-learn-copie-presse-papiers-markdown = Copié dans le presse-papiers (Markdown)
desktop-learn-joindre-images = Joindre des images
desktop-learn-images = Images
desktop-learn-lecture-impossible = Lecture impossible : { $a }
desktop-learn-ouvrez-abord-note-qui-recevra = Ouvrez d'abord la note qui recevra le document
desktop-learn-convertir-document-office-serveur = Convertir un document Office (serveur)
desktop-learn-conversion-serveur = Conversion de « { $a } » par le serveur…
desktop-phase2-presentation-note-gauche-recopiee-autre = Présentation : la note de gauche est recopiée sur l'autre écran (Échap pour arrêter).
desktop-phase2-ouvrez-seconde-note-vue-partagee = Ouvrez une seconde note (vue partagée) pour la recopier.
desktop-phase2-reponse-inattendue = réponse inattendue
desktop-phase2-modele-applique = Modèle « { $a } » appliqué
desktop-phase2-enregistre-inserer-autocollant = « { $a } » enregistré (Insérer ▸ Autocollant)
desktop-phase2-trait-s-cree-s-partir = { $a } trait(s) créé(s) à partir de l'image
desktop-phase2-pipette-rien-lire-ici = Pipette : rien à lire ici.
desktop-phase2-import-impossible = Import de « { $a } » impossible
desktop-phase2-fichier-s-importe-s = { $a } fichier(s) importé(s)
desktop-phase2-aucune-note = Aucune note
desktop-platform-pdf-illisible-impression = PDF illisible pour l'impression
desktop-platform-aucune-application-ne-sait-imprimer = Aucune application ne sait imprimer les PDF
desktop-platform-ouverture-code = ouverture de { $a } : code { $b }
desktop-platform-ouverture = ouverture de { $a } : { $b }
desktop-platform-lien-non-ouvert-schema-non = lien non ouvert (schéma non pris en charge) : { $a }
desktop-platform-affichage = affichage de { $a } : { $b }
desktop-recognize-lecture-pdf-scannes-images-ecriture = Lecture des PDF scannés et des images, écriture hors macOS (Apache-2.0).
desktop-recognize-formules-manuscrites-latex-mit = Formules manuscrites → LaTeX (MIT).
desktop-recognize-lecture-secours-alphabet-latin-sans = Lecture de secours, alphabet latin sans accents (MIT / Apache-2.0).
desktop-recognize-pages-ecriture-indexees-attente = Pages d'écriture indexées : { $a }, en attente : { $b }
desktop-recognize-page-s-document-lire = { $a } page(s) de document à lire
desktop-recognize-modele-installe-2 = Modèle { $a } installé
desktop-recognize-telechargement-impossible = Téléchargement impossible : { $a }
desktop-recognize-ecriture-convertie-texte = Écriture convertie en texte
desktop-recognize-formule-convertie-latex = Formule convertie en LaTeX
desktop-recognize-graphe-place = Graphe placé
desktop-recognize-conversion-formules-manuscrites-latex-utilise = La conversion des formules manuscrites en LaTeX utilise le modèle Pix2Text MFR, téléchargé une seule fois. La conversion reprend dès qu'il est installé.
desktop-sys-transcription-terminee = Transcription terminée
desktop-sys-enregistrement-transcrit = Votre enregistrement est transcrit.
desktop-sys-transcrite = « { $a } » est transcrite.
desktop-sys-arretez-enregistrement-avant-quitter = Arrêtez l'enregistrement avant de quitter.
desktop-sys-arretez-enregistrement-avant-redemarrer-mettre = Arrêtez l'enregistrement avant de redémarrer pour mettre à jour.
desktop-sys-desactivee-reglages-systeme = Désactivée dans les réglages du système.
desktop-sys-autoriser-reglages-systeme-general-ouverture = À autoriser dans Réglages du système ▸ Général ▸ Ouverture.
desktop-sys-indisponible = Indisponible : { $a }
desktop-sys-mises-jour-gerees-hors-encre = Mises à jour gérées hors de Dowze Note (version de développement ou paquet du système).
desktop-sys-aucun-flux-mises-jour-configure = Aucun flux de mises à jour configuré.
desktop-sys-pas-encore-verifie = Pas encore vérifié.
desktop-sys-recherche-mises-jour = Recherche de mises à jour…
desktop-sys-encre-jour = Dowze Note est à jour.
desktop-sys-telechargement-mise-jour = Téléchargement de la mise à jour… { $a } %
desktop-sys-version-prete-redemarrer-installer = Version { $a } prête : redémarrer pour l'installer.
desktop-sys-echec-mise-jour = Échec de la mise à jour : { $a }
desktop-sys-ouverture-session = Ouverture de session : { $a }
desktop-text-sur = { $a } sur { $b }
desktop-text-resultat-s = { $a } résultat(s)
desktop-transcribe-passage-trouve-enregistrement = Passage trouvé dans l'enregistrement à { $a }
desktop-transcribe-aucune-transcription-copier = Aucune transcription à copier
desktop-transcribe-transcription-copiee = Transcription copiée
desktop-app-supprimer-definitivement-notes = Supprimer définitivement { $a } notes ?
desktop-app-supprimer-note = Supprimer cette note ?
desktop-app-supprimer-notes = Supprimer { $a } notes ?
desktop-app-notes-restent-30-jours-supprimees = Les notes restent 30 jours dans « Supprimées récemment ».
desktop-app-supprimer = Supprimer « { $a } » ?
desktop-app-dossier-ses-sous-dossiers-note = Le dossier, ses sous-dossiers et { $a } note(s) iront dans « Supprimées récemment ».
desktop-app-deplacer-note-vers = Déplacer la note vers…
desktop-app-deplacer-notes-vers = Déplacer { $a } notes vers…
desktop-app-toutes-notes-supprimees-seront-effacees = Toutes les notes supprimées seront effacées définitivement.
desktop-app-inserer-image = Insérer une image
desktop-app-aucune-note-ouverte = Aucune note ouverte
desktop-app-insertion-impossible = Insertion de « { $a } » impossible
desktop-app-importer-encre = Importer dans Dowze Note
desktop-app-documents-images = Documents et images
desktop-app-inserer-pdf-images-pages = Insérer un PDF ou des images en pages
desktop-app-pdf-images = PDF et images
desktop-app-page-s = { $a } page(s)
desktop-app-import-note-compiler-avec-fonction = Import .note : compiler avec la fonction legacy-note
desktop-app-conversion-office-compiler-avec-fonction = Conversion Office : compiler avec la fonction office (LibreOffice requis)
desktop-app-note-importee = Note importée
desktop-app-disposition-paginee-appliquee = Disposition paginée appliquée
desktop-app-disposition-sans-pages-appliquee = Disposition sans pages appliquée
desktop-app-tableau-blanc-applique = Tableau blanc appliqué
desktop-app-six-niveaux-dossiers-plus = Six niveaux de dossiers au plus.
desktop-app-deplacement-impossible-boucle-plus-six = Déplacement impossible (boucle ou plus de six niveaux).
desktop-app-rien-verrouille-page = Rien de verrouillé sur cette page
desktop-app-element-s-deverrouille-s = { $a } élément(s) déverrouillé(s)
desktop-app-verrouille-clic-droit-page-deverrouiller = Verrouillé — clic droit sur la page pour déverrouiller
desktop-engines-exporte = Exporté : { $a }
desktop-engines-ecriture-impossible = Écriture impossible
desktop-audio-exporter-enregistrement = Exporter l'enregistrement
desktop-learn-conversion-office = Conversion Office
desktop-learn-documents = Documents
desktop-phase2-autocollant-numero = Autocollant { $a }
desktop-phase2-couleur-prise = Couleur prise : { $a }
desktop-sys-enregistrement-audio-cours = Enregistrement audio en cours
desktop-sys-lien-non-reconnu = Lien Dowze Note non reconnu.
desktop-text-formule-erreur = Formule : { $a }
desktop-app-conversion-erreur = Conversion : { $a }
desktop-calendar-kind-course = Cours
desktop-calendar-kind-deadline = Échéance

# Compte : e-mail et mot de passe (comptes Supabase)
web-account-intro = Un seul compte pour le site et toutes les applications Dowze Note.
web-account-name = Nom (facultatif)
web-account-password = Mot de passe
web-account-sign-in = Se connecter
web-account-create = Créer un compte
web-account-switch-login = Déjà un compte ? Se connecter
web-account-switch-register = Pas de compte ? En créer un

# Étiquettes et barre latérale de la bibliothèque
desktop-library-tags = Étiquettes
desktop-library-edit-tags = Modifier les étiquettes…
desktop-library-tags-hint = Séparez les étiquettes par des virgules.
desktop-library-collapse-sidebar = Réduire la barre latérale
desktop-library-expand-sidebar = Développer la barre latérale
desktop-library-resize-sidebar = Redimensionner la barre latérale
