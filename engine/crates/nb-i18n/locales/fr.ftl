# Dowze Note — catalogue français (langue de référence).
# Identifiants et textes propres à Dowze Note. Les sens viennent de docs/specs/chaines-par-ecran.md,
# la formulation est la nôtre.

## Formats : mois, jours, dates, temps relatif, durées

month-long-1 = janvier
month-long-2 = février
month-long-3 = mars
month-long-4 = avril
month-long-5 = mai
month-long-6 = juin
month-long-7 = juillet
month-long-8 = août
month-long-9 = septembre
month-long-10 = octobre
month-long-11 = novembre
month-long-12 = décembre
month-short-1 = janv.
month-short-2 = févr.
month-short-3 = mars
month-short-4 = avr.
month-short-5 = mai
month-short-6 = juin
month-short-7 = juil.
month-short-8 = août
month-short-9 = sept.
month-short-10 = oct.
month-short-11 = nov.
month-short-12 = déc.
weekday-long-1 = lundi
weekday-long-2 = mardi
weekday-long-3 = mercredi
weekday-long-4 = jeudi
weekday-long-5 = vendredi
weekday-long-6 = samedi
weekday-long-7 = dimanche
weekday-short-1 = lun
weekday-short-2 = mar
weekday-short-3 = mer
weekday-short-4 = jeu
weekday-short-5 = ven
weekday-short-6 = sam
weekday-short-7 = dim
# Gabarits de date : $day (nombre), $month (nom), $year, $weekday.
date-short = { $day } { $month }
date-long = { $day } { $month } { $year }
date-weekday = { $weekday } { $day } { $month }
# Horloge : h24 ou h12.
clock-style = h24
time-am = AM
time-pm = PM
relative-now = à l'instant
relative-minutes-ago = { $count ->
    [one] il y a 1 minute
   *[other] il y a { $count } minutes
}
relative-hours-ago = { $count ->
    [one] il y a 1 heure
   *[other] il y a { $count } heures
}
relative-days-ago = { $count ->
    [one] il y a 1 jour
   *[other] il y a { $count } jours
}
relative-in-minutes = { $count ->
    [one] dans 1 minute
   *[other] dans { $count } minutes
}
relative-in-hours = { $count ->
    [one] dans 1 heure
   *[other] dans { $count } heures
}
relative-in-days = { $count ->
    [one] dans 1 jour
   *[other] dans { $count } jours
}
relative-today-at = aujourd'hui, { $time }
relative-yesterday-at = hier, { $time }
relative-tomorrow-at = demain, { $time }
day-today = Aujourd'hui
day-tomorrow = Demain
day-yesterday = Hier
duration-under-minute = moins d'une minute
duration-minutes-short = { $count } min
duration-hours-short = { $count } h
duration-days-short = { $count } j
duration-months = { $count } mois
duration-years = { $count ->
    [one] { $count } an
   *[other] { $count } ans
}

## Bibliothèque

library-all-notes = Toutes les notes
library-recents = Récentes
library-favorites = Favoris
library-unfiled = Non classées
library-unfiled-one = Non classée
library-trash = Supprimées récemment
library-shared-with-me = Partagées avec moi
library-my-library = Ma bibliothèque
library-empty-all = Vos notes et vos imports s'afficheront ici.
library-empty-folder = Le dossier « { $name } » est vide.
library-empty-search = Rien ne correspond à cette recherche.
library-empty-trash = Les notes supprimées sont gardées ici pendant 30 jours.
library-empty-favorites = Marquez des notes comme favorites pour les retrouver ici.
library-empty-recents = Les notes que vous ouvrez s'afficheront ici.
library-search-results = Résultats pour « { $query } »
library-untitled-divider = Séparateur sans titre
library-untitled-subject = Sujet sans titre
library-untitled-folder = Dossier sans titre
library-untitled-note = Note sans titre
library-dated-note = Note du { $date }
library-untitled = Sans titre
library-folders = Dossiers
library-copy-title = { $title } (copie)
library-export-archive-name = Bibliothèque Dowze Note.zip
library-folder-not-found = Dossier introuvable.
library-folder-too-deep = Six niveaux de dossiers au maximum.
library-move-impossible = Déplacement impossible : boucle ou trop de niveaux.

## Éditeur

editor-unknown-panel = Cette vue n'existe plus.
editor-invalid-id = Identifiant non valide.
editor-unknown-sticker = Autocollant introuvable.
editor-unknown-template = Modèle introuvable.
editor-no-thumbnail = Aucune vignette disponible.
editor-select-two = Sélectionnez au moins deux éléments.
editor-no-group = La sélection ne contient aucun groupe.
editor-empty-selection = Rien n'est sélectionné.
editor-select-one-image = Sélectionnez une seule image.
editor-feature-unavailable = Cette fonction n'est pas disponible ici.
editor-last-page = Impossible de supprimer la dernière page.
editor-unknown-page = Page introuvable.
editor-image-unreadable = Cette image ne peut pas être lue.
editor-no-strokes-in-image = Aucun tracé n'a été trouvé dans l'image.
editor-no-image-selected = Aucune image sélectionnée.
editor-image-missing = L'image est introuvable dans le stockage.
editor-unknown-tool = Outil inconnu.
editor-templates-whiteboard = Les modèles ne s'appliquent pas en tableau blanc.
editor-unknown-deck = Paquet de fiches introuvable.
editor-unknown-card = Fiche introuvable.
editor-no-text-editing = Aucun texte n'est en cours de modification.
editor-no-table-cell = Aucune cellule de tableau n'est en cours de modification.
editor-not-a-formula = Ce n'est pas une formule.
editor-pageless-hint = Passez en disposition sans pages pour écrire en dehors des pages.
editor-read-only = Cette note est en lecture seule.
editor-no-open-note = Aucune note n'est ouverte.

## Audio

audio-recording-elsewhere = Un enregistrement est déjà en cours dans une autre note.
audio-recording-other-tab = Un enregistrement est en cours dans un autre onglet.
audio-mic-permission-denied = Dowze Note n'a pas accès au micro. Autorisez-le dans les réglages du système.
audio-no-microphone = Aucun micro disponible. Branchez ou activez un micro.
audio-mic-in-use = Une autre application utilise le micro.
audio-format-unsupported = Ce format audio n'est pas pris en charge.
audio-could-not-start = L'enregistrement n'a pas démarré. Réessayez.
audio-mic-muted = Le micro est coupé : aucun son n'est enregistré.
audio-mic-unplugged = Le micro a été débranché. L'enregistrement est arrêté et sauvegardé.
audio-error = Problème d'enregistrement.
audio-error-detail = Problème d'enregistrement : { $detail }
audio-playback-failed = Impossible de lire cet enregistrement.
audio-stopped = Enregistrement arrêté.
audio-input-from = Enregistrement depuis { $device }
audio-poor-input = La qualité du son capté est faible.
audio-no-sound = Aucun son n'est capté.
audio-stopped-silence = Enregistrement arrêté après 15 minutes de silence.
audio-stopped-meeting-ended = Fin de la réunion : enregistrement arrêté.
audio-stopped-note-deleted = La note a été supprimée : enregistrement arrêté.
audio-recording-deleted = Enregistrement supprimé.
audio-recovered = Un enregistrement interrompu a été récupéré.
audio-cannot-delete-recording-note = Impossible de supprimer une note pendant qu'elle enregistre.
audio-still-saving = Un instant : l'enregistrement est en cours de sauvegarde.
audio-recording-in-progress = Un enregistrement est en cours.
audio-stop-before-update = Arrêtez l'enregistrement avant d'installer la mise à jour.
audio-system-audio-unavailable = Le son de l'ordinateur n'est pas accessible. Autorisez Dowze Note dans les réglages du système.
audio-unavailable = L'audio n'est pas disponible.
audio-unknown-recording = Enregistrement introuvable.

## Transcription et reconnaissance

transcribe-unknown-language = Langue inconnue.
transcribe-unknown-model = Modèle de transcription inconnu.
transcribe-no-note = Aucune note.
transcribe-unknown-recording = Enregistrement introuvable.
transcribe-cut-passage = Passage retiré de l'enregistrement
transcribe-local-unavailable-web = Sur le Web, la transcription passe par le serveur.
transcribe-local-unavailable = La transcription sur l'appareil n'est pas disponible.
transcribe-audio-missing = Le son de l'enregistrement est introuvable.
transcribe-not-recording = Aucun enregistrement n'est en cours dans cette note.
transcribe-auto-detect = Détection automatique
recognize-no-handwriting = La sélection ne contient pas d'écriture.
recognize-unavailable = La reconnaissance d'écriture n'est pas disponible sur cet appareil.
recognize-math-disabled = La conversion des maths est désactivée dans les réglages.
recognize-nothing = Aucun texte n'a été reconnu.
recognize-ocr-unavailable = La reconnaissance de texte dans les images n'est pas disponible.
graph-not-a-function = « { $expression } » n'est pas une fonction de x.
graph-unreadable = Cette expression ne peut pas être lue.
graph-key-root = Racine de { $name }
graph-key-minimum = Minimum de { $name }
graph-key-maximum = Maximum de { $name }
graph-key-intersection = Intersection { $f } ∩ { $g }

## Synchronisation

sync-disabled = Synchronisation désactivée
sync-connecting = Connexion…
sync-synced = À jour
sync-offline = Hors ligne
sync-note-reloaded = La note a été rechargée depuis le serveur. Rouvrez-la.
sync-change-rejected = Une modification a été refusée par le serveur.
sync-connection-error = Connexion impossible : { $detail }

## Fiches d'étude

study-due-under-minute = < 1 min
study-unknown-extension = Format non reconnu. Utilisez un fichier .txt, .csv ou .apkg.

## Modèles et boîte à outils

template-day = Journée
template-todo = Liste de tâches
template-month = Mois
template-cornell = Notes Cornell
template-timeline = Frise chronologique
template-music = Portées
template-tablature = Tablature (6 cordes)
template-engineering = Grille d'ingénieur
template-dot-grid = Points
template-category-creative = Créatif
template-my-week = Ma semaine
template-my-day = Ma journée
template-priorities = Priorités
template-deadline = Échéance
template-cues = Mots-clés et questions
template-summary = Synthèse
template-empty = Ce modèle est vide.
tool-selection = Sélection
tool-insert = Insérer
tool-study-tape = Ruban d'étude
tool-ruler = Règle
tool-laser = Pointeur laser
tool-arrow = Flèche

## Import et export

import-pdf-unreadable = Ce PDF ne peut pas être ouvert.
import-ntb-unreadable = Ce fichier .ntb ne peut pas être ouvert.
import-legacy-unreadable = Cette note iOS ne peut pas être ouverte.
import-image-format = Format d'image non reconnu.
import-image-format-named = « { $name } » : format d'image non reconnu.
import-image-unreadable-named = « { $name } » : image illisible.
import-office-failed = La conversion du document Office a échoué.
import-pdf-pending = L'import des PDF arrive bientôt.
export-pdf-failed = L'export PDF a échoué.
export-ntb-failed = L'export .ntb a échoué.
export-render-failed = Le rendu de la page a échoué.
export-no-image = Aucune image à exporter.
export-font-unreadable = La police d'export ne peut pas être chargée.

## IA (Learn, discussion, imports)

ai-error-server-missing-title = Serveur non configuré
ai-error-server-missing-body = Indiquez l'adresse du serveur dans Réglages › Synchronisation pour utiliser l'IA.
ai-error-offline-title = Pas de connexion
ai-error-offline-body = Vérifiez votre connexion, puis réessayez.
ai-error-session-title = Session expirée
ai-error-session-body = Reconnectez-vous dans Réglages › Synchronisation.
ai-error-quota-title = Vous avez atteint la limite d'utilisation de l'IA
ai-error-quota-resets = Votre quota se renouvelle le { $date }.
ai-error-quota-lifetime = Ce quota ne se renouvelle pas.
ai-error-capability-title = Cette fonction ne fait pas partie de votre offre
ai-error-capability-body = Passez à une offre supérieure pour l'utiliser.
ai-error-disabled-title = IA désactivée
ai-error-disabled-body = L'IA est désactivée pour ce compte ou par votre organisation.
ai-error-context-title = Pas assez d'informations
ai-error-context-body = Vos notes ne contiennent pas assez d'éléments pour répondre.
ai-error-too-short-title = Contenu trop court
ai-error-too-short-body = Il faut au moins { $count } mots pour créer un quiz ou des fiches. Complétez la note puis réessayez.
ai-error-too-long-title = Note très longue
ai-error-too-long-body = Seuls les { $count } premiers mots sont utilisés.
ai-error-no-transcript-title = Aucune transcription
ai-error-no-transcript-body = Enregistrez puis transcrivez un passage dans cette note pour compléter vos notes.
ai-error-note-missing-title = Note absente du serveur
ai-error-note-missing-body = Synchronisez la note puis réessayez.
ai-error-model-title = Le modèle n'a pas répondu
ai-error-model-body = Réessayez dans quelques instants.
ai-error-superseded-title = Demande remplacée
ai-error-superseded-body = Une demande plus récente a pris sa place.
ai-error-cancelled = Annulé
ai-error-busy = Le serveur est très sollicité. Réessayez bientôt.
ai-error-turn-conflict-title = Conversation modifiée ailleurs
ai-error-turn-conflict-body = La conversation a changé sur un autre appareil et vient d'être rechargée.
ai-error-interrupted-title = Réponse interrompue
ai-error-interrupted-body = La connexion a été perdue pendant la réponse.
ai-error-no-captions-title = Pas de sous-titres
ai-error-no-captions-body = Cette vidéo n'a pas de sous-titres utilisables.
ai-error-youtube-off-title = Import YouTube indisponible
ai-error-youtube-off-body = Le serveur n'est pas configuré pour importer des vidéos.
ai-error-convert-off-title = Conversion indisponible
ai-error-convert-off-body = Le serveur ne peut pas convertir les documents Office.
ai-error-too-large-title = Fichier trop volumineux
ai-error-stale-title = La note a changé pendant le traitement
ai-error-stale-body = Vos modifications sont gardées. Relancez la complétion.
ai-error-max-images = Quatre images au maximum par message.
ai-error-images-only-title = Images uniquement
ai-error-images-only-body = Pour un autre type de fichier, importez-le comme note depuis la bibliothèque.
ai-error-image-too-large-title = Image trop lourde
ai-error-image-too-large-body = 20 Mo au maximum par image.
ai-error-uploading-title = Envoi des images en cours
ai-error-uploading-body = Attendez la fin de l'envoi des images.
ai-error-nothing-to-insert-title = Rien à insérer
ai-error-nothing-to-insert-body = Générez d'abord le contenu.
ai-error-outdated-title = Mise à jour nécessaire
ai-error-outdated-body = Cette version de Dowze Note est trop ancienne pour le serveur.
ai-error-generic-title = Un problème est survenu
ai-error-generic-body = Code : { $code }
ai-progress-summary = Rédaction du résumé…
ai-progress-key-points = Recherche des points clés…
ai-progress-actions = Recherche des actions à faire…
ai-progress-quiz = Préparation du quiz…
ai-progress-flashcards = Préparation des fiches…
ai-progress-blanks = Préparation des textes à trous…
ai-progress-finish = Lecture de vos notes…
ai-progress-thinking = Réflexion…
ai-progress-waiting = En attente…
ai-progress-retry = Nouvel essai…
ai-progress-searching = Recherche dans vos notes…
ai-progress-indexing = Préparation de vos notes pour la discussion…
ai-progress-youtube = Import de la vidéo…
ai-progress-captions = Lecture des sous-titres…
ai-progress-upload = Envoi du document…
ai-progress-convert = Conversion en PDF…
ai-progress-download = Téléchargement du PDF…
ai-failed = Échec : { $detail }
ai-approve-record = Autoriser la discussion à lancer un enregistrement ?
ai-approve-open-note = Autoriser la discussion à ouvrir une note ?
ai-approve-create-note-named = Autoriser la discussion à créer la note « { $title } » ?
ai-approve-create-note = Autoriser la discussion à créer une note ?
ai-approve-read-note = Autoriser la discussion à lire une note ?
ai-approve-open-study = Autoriser la discussion à ouvrir l'étude ?
ai-approve-tool = Autoriser la discussion à utiliser « { $tool } » ?
ai-tool-record-ok = Enregistrement lancé
ai-tool-record-denied = Enregistrement refusé
ai-tool-open-ok = Note ouverte
ai-tool-open-denied = Ouverture refusée
ai-tool-create-ok = Note créée
ai-tool-create-denied = Création refusée
ai-tool-read-ok = Note lue
ai-tool-read-denied = Lecture refusée
ai-tool-study-ok = Étude ouverte
ai-tool-ok = Action autorisée
ai-tool-denied = Action refusée
ai-usage-actions = Actions d'IA
ai-usage-summaries = Résumés
ai-usage-uploads = Images envoyées
ai-usage-youtube = Imports YouTube
ai-usage-flashcards = Fiches importées
ai-usage-transcription = Transcription (secondes)
ai-usage-unlimited = IA : sans limite
ai-new-conversation = Nouvelle conversation
ai-todo = À faire
ai-youtube-invalid = Ce lien YouTube n'est pas valide.
ai-youtube-imported = Vidéo importée
ai-youtube-imported-body = « { $title } » est importée : la note arrive par la synchronisation.
ai-document-converted = Document converti
ai-deck-added = { $count ->
    [one] Le paquet « { $deck } » (1 fiche) a été ajouté à la note et arrive par la synchronisation.
   *[other] Le paquet « { $deck } » ({ $count } fiches) a été ajouté à la note et arrive par la synchronisation.
}
ai-connector-default-name = Une application d'IA
ai-connector-scope-search = Rechercher dans vos notes
ai-connector-scope-read = Lire vos notes et leurs résumés
ai-connector-scope-transcripts = Lire vos transcriptions
ai-error-busy-title = Serveur occupé
ai-index-ready = { $count ->
    [one] 1 note prête pour la discussion
   *[other] { $count } notes prêtes pour la discussion
}
ai-notice-prefix = IA : { $text }
ai-usage-badge = IA : { $used } / { $limit }
ai-usage-other = Compteur
ai-deck-default-name = Cartes
ai-report-reason-inaccurate = Inexact ou trompeur
ai-report-reason-harmful = Dangereux
ai-report-reason-offensive = Offensant ou haineux
ai-report-reason-sexual = Contenu sexuel
ai-report-reason-self-harm = Automutilation
ai-report-reason-privacy = Atteinte à la vie privée
ai-report-reason-copyright = Droits d'auteur
ai-report-reason-other = Autre
ai-report-unknown-reason = Motif de signalement inconnu
ai-report-answer-missing-title = Réponse introuvable
ai-report-answer-missing-body = Cette réponse n'est pas encore enregistrée sur le serveur.
ai-report-result-missing = Résultat introuvable
ai-report-sent = Merci : votre signalement a été envoyé.
ai-report-already = Vous avez déjà signalé cette réponse.
ai-report-rate-title = Trop de signalements
ai-report-rate-body = Vous avez atteint la limite de signalements pour aujourd'hui. Réessayez demain.

## Calendrier

calendar-new-course = Nouveau cours
calendar-meeting = Réunion
calendar-event = Événement
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = Actions à faire du { $date }
calendar-recurrence-daily = tous les jours
calendar-recurrence-weekdays = en semaine
calendar-recurrence-weekends = le week-end
calendar-recurrence-every-two-weeks = une semaine sur deux
calendar-recurrence-weekly = chaque semaine
calendar-recurrence-monthly = chaque mois
calendar-recurrence-yearly = chaque année
calendar-recurrence-frequent = plusieurs fois par jour
calendar-recurrence-recurring = récurrent
calendar-happening-now = En cours
calendar-starting-soon = Bientôt
calendar-no-more-today = Plus rien de prévu aujourd'hui
calendar-coming-up = À venir
calendar-start-note = Démarrer une note
calendar-start-note-for = Démarrer une note pour { $title }
calendar-open-note = Ouvrir la note
calendar-record = Enregistrer
calendar-join = Rejoindre la réunion
calendar-join-prompt = Rejoindre aussi la réunion ?
calendar-reminder-title = { $title } commence
calendar-reminder-title-untitled = Un appel commence
calendar-reminder-subtitle = Enregistrez-le dans une nouvelle note.
calendar-reminder-mute-cant-record = Je ne peux pas enregistrer
calendar-reminder-mute-no-notes = Je n'ai pas besoin de notes
calendar-recording-consent = En enregistrant, vous confirmez avoir informé les participants.
calendar-connect-title = Connecter un calendrier
calendar-connecting = Connexion en cours…
calendar-finish-in-browser = Terminez la connexion dans votre navigateur, puis revenez ici.
calendar-connected-as = Connecté à { $service } avec { $email }
calendar-link-connected-to = Connecté à { $host }
calendar-sync-complete = Calendrier synchronisé.
calendar-sync-failed = La synchronisation du calendrier a échoué.
calendar-disconnect-failed = La déconnexion a échoué. Réessayez.
calendar-connect-failed = La connexion n'a pas pu démarrer. Réessayez.
calendar-microsoft-revoke-hint = Pour retirer aussi l'accès, ouvrez les réglages de votre compte Microsoft.
calendar-link-invalid = Ce lien n'est pas valide.
calendar-link-not-calendar = Ce lien ouvre une page web. Collez le lien qui se termine par .ics.
calendar-link-failed = Le calendrier n'a pas pu être chargé. Réessayez.
calendar-link-too-large = Ce calendrier est trop volumineux.
calendar-state-not-connected = Connectez votre calendrier pour avoir une note par cours ou par réunion.
calendar-state-no-calendar = Pas de calendrier ? Ajoutez vos événements vous-même.
calendar-state-loading = Chargement des événements…
calendar-state-no-events = Aucun événement dans ce calendrier.
calendar-state-no-access = Dowze Note n'a pas accès à votre agenda. Reconnectez-le en autorisant le calendrier.
calendar-state-reconnect = Reconnectez votre calendrier pour voir vos événements.
calendar-state-load-failed = Impossible de charger le calendrier. Réessayez.
calendar-form-missing-name = Donnez un nom à l'événement.
calendar-form-missing-time = Choisissez une heure.
calendar-form-missing-date = Choisissez une date ou des jours de répétition.
calendar-error-server-required = Connectez-vous pour utiliser cette fonction.
calendar-error-unknown-event = Événement introuvable.
calendar-error-unknown-course = Cours introuvable.
calendar-error-empty-name = Le nom ne peut pas être vide.
calendar-error-past-date = Cette date est déjà passée.
calendar-error-folder-not-created = Le dossier n'a pas pu être créé.
calendar-error-no-card = Aucun rappel affiché.
calendar-error-no-file = Aucun fichier sélectionné.
calendar-error-no-retry = Impossible de réessayer.
calendar-error-no-review = Aucune relecture en cours.
calendar-error-nothing-to-add = Rien à ajouter.
calendar-error-adding = Ajout en cours…
calendar-error-folder-deleted = Le dossier a été supprimé.
syllabus-analyzing-title = Lecture de votre syllabus…
syllabus-analyzing-body = Nous repérons les cours, les examens et les échéances.
syllabus-not-syllabus-title = Ce document ne semble pas être un syllabus
syllabus-not-syllabus-body = Essayez un document qui contient des horaires, des examens ou des échéances.
syllabus-invalid-pdf-title = Fichier illisible
syllabus-invalid-pdf-body = Ce fichier ne s'ouvre pas comme un PDF. Exportez-le de nouveau ou choisissez-en un autre.
syllabus-too-large-title = Fichier trop volumineux
syllabus-too-large-body = Les syllabus peuvent faire jusqu'à { $limit }.
syllabus-rate-limited-title = Limite horaire atteinte
syllabus-rate-limited-body = Vous avez importé beaucoup de syllabus en peu de temps.
syllabus-retry-at = Réessayez après { $time }.
syllabus-unavailable-title = Indisponible
syllabus-unavailable-body = L'import de syllabus n'est pas proposé pour ce compte.
syllabus-busy-title = Serveurs très sollicités
syllabus-busy-body = Beaucoup de syllabus sont en cours d'analyse. Réessayez bientôt.
syllabus-network-blocked = Votre réseau bloque peut-être l'import. Essayez un autre réseau.
syllabus-generic-error = Un problème est survenu. Réessayez.
syllabus-import-anyway = Importer le document comme note
syllabus-report = Signaler un problème
syllabus-banner-review = Vérifiez le cours et les dates : ils seront ajoutés à votre calendrier.
syllabus-banner-all-past = Tout est déjà passé : rien ne sera ajouté.
syllabus-banner-no-dates = Vérifiez le nom du cours.
syllabus-no-classes = Aucune séance trouvée.
syllabus-classes-all-past = Ces séances sont terminées.
syllabus-no-dates = Aucune date à venir.
syllabus-dates-all-past = Toutes les dates sont passées.
syllabus-end-before-start = L'heure de fin doit être après l'heure de début.
syllabus-fill-required = Remplissez les champs obligatoires pour enregistrer.
syllabus-add-course = Ajouter le cours

## Offres et achats

billing-current-plan = Offre actuelle
billing-renews-on = Renouvellement automatique le { $date }
billing-expires-on = Expire le { $date }
billing-ends-on = Se termine le { $date }
billing-trial-ends = { $count ->
    [one] Essai : 1 jour restant
   *[other] Essai : { $count } jours restants
}
billing-trial-ends-today = Votre essai se termine aujourd'hui.
billing-payment-issue = Le paiement a échoué. Mettez à jour votre moyen de paiement avant le { $date }.
billing-manage = Gérer l'abonnement
billing-managed-by-apple = Cet abonnement est géré par Apple, depuis les réglages de votre compte Apple.
billing-managed-by-google = Cet abonnement est géré dans Google Play.
billing-contact-admin = Contactez l'administrateur de votre organisation.
billing-note-limit = Limite de notes
billing-note-count = { $used } / { $limit } notes
billing-note-limit-reached = Vous avez atteint la limite de notes de votre offre.
billing-ai-usage = Utilisation de l'IA
billing-ai-usage-percent = { $percent } % utilisés
billing-ai-resets-on = Se renouvelle le { $date }
billing-ai-never-resets = Ne se renouvelle pas
billing-upgrade = Passer à l'offre supérieure
billing-restore = Restaurer les achats
billing-start-trial = Essayer gratuitement
billing-subscribed-title = Bienvenue dans { $plan }
billing-activating = Activation de votre abonnement…
billing-pending = Achat en attente d'autorisation.
billing-org-inactive-title = L'abonnement de votre organisation est inactif
billing-org-inactive-owner = Mettez à jour la facturation pour continuer.
billing-org-inactive-member = Contactez le propriétaire de l'organisation.
billing-org-inactive-notes = Vos notes restent consultables.
paywall-note-limit-title = Limite de notes atteinte
paywall-note-limit-body = { $allowed ->
    [0] Passez à une offre supérieure pour créer d'autres notes.
    [one] Vous pouvez encore créer 1 note. Passez à une offre supérieure pour ne plus avoir de limite.
   *[other] Vous pouvez encore créer { $allowed } notes. Passez à une offre supérieure pour ne plus avoir de limite.
}
paywall-recover-blocked = Ces notes ne peuvent pas être restaurées tant que la limite est atteinte.
paywall-capability-title = Fonction réservée aux offres supérieures
paywall-quota-monthly = Vous avez utilisé tout votre quota du mois. Il se renouvelle le { $date }.
paywall-quota-lifetime = Vous avez utilisé tout votre quota, qui ne se renouvelle pas.
paywall-history-locked = { $days ->
    [one] Votre offre donne accès à 1 jour d'historique.
   *[other] Votre offre donne accès à { $days } jours d'historique.
}
paywall-flashcard-limit = { $remaining ->
    [one] Vous pouvez encore importer 1 fiche.
   *[other] Vous pouvez encore importer { $remaining } fiches.
}
purchase-error-cancelled = Achat annulé.
purchase-error-not-allowed = Les achats sont désactivés sur cet appareil.
purchase-error-unavailable = Ce produit n'est pas disponible.
purchase-error-other-account = Cet achat appartient à un autre compte Dowze Note.
purchase-error-invalid = L'achat n'a pas pu être vérifié.
purchase-error-store = Le magasin d'applications ne répond pas.
purchase-error-network = Connexion requise pour acheter.
purchase-error-session-expired = La session de paiement a expiré. Recommencez.
purchase-error-no-subscription = Aucun abonnement à gérer.

## Outils, formes et modèles (libellés)

tool-pen = Stylo
tool-pencil = Crayon
tool-highlighter = Surligneur
tool-calligraphy = Plume
tool-eraser = Gomme
tool-shapes = Formes
tool-text = Texte
tool-hand = Déplacer
tool-zoom = Loupe
tool-comment = Commentaire
tool-record = Enregistrer
shape-line = Ligne
shape-rectangle = Rectangle
shape-ellipse = Ellipse
shape-triangle = Triangle
shape-star = Étoile
shape-diamond = Losange
shape-polygon = Polygone
template-week = Semaine
template-hexagons = Hexagones
template-storyboard = Storyboard
template-category-organization = Organisation
template-category-study = Études
template-category-music = Musique
template-category-grids = Grilles

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = Session expirée
sync-update-required = Mise à jour requise
sync-asset-rejected = Un fichier joint a été refusé par le serveur.
sync-asset-retry = Fichier joint reçu incomplet : nouvel essai.
sync-request-failed = Échec d'une requête de synchronisation (statut { $status }).
sync-log-unreadable = Le journal de synchronisation est illisible.
editor-sample-outside-stroke = Cet échantillon n'appartient pas au trait en cours.
recognize-language-unsupported = La langue { $language } n'est pas prise en charge.
recognize-math-blocks-unavailable = Les blocs de maths ne sont pas disponibles dans cette version.

## Offres : nom d'après l'identifiant du serveur (le nom affiché du serveur ne sert qu'en repli)
plan-name-free = Gratuit
plan-name-notes = Notes
plan-name-study = Étude
plan-name-study-max = Étude Max
plan-name-team = Équipe
plan-name-team-max = Équipe Max
plan-name-school = École
plan-name-perpetual = Achat unique
plan-name-unlimited = Auto-hébergé
recognize-model-too-long = { $file } : réponse plus longue que prévu
recognize-model-incomplete = { $file } : téléchargement incomplet ({ $have } / { $size } octets)
recognize-model-checksum = empreinte incorrecte : { $file }
