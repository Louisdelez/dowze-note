# E-mails du serveur Dowze Note (français, langue de référence). Rédaction propre à Dowze Note.
# Chaque modèle : <nom>-subject, <nom>-body (texte, un paragraphe par ligne vide), <nom>-action
# (libellé du bouton, facultatif). Le lien et le pied de page sont ajoutés par le serveur.

mail-greeting = Bonjour,
mail-greeting-named = Bonjour { $name },
mail-footer = Cet e-mail vous est envoyé par Dowze Note au sujet de votre compte. Si vous n'êtes pas à l'origine de cette demande, vous pouvez l'ignorer.
mail-link-fallback = Si le bouton ne fonctionne pas, copiez ce lien dans votre navigateur :

sign-in-subject = Votre lien de connexion à Dowze Note
sign-in-body = Voici le lien demandé pour vous connecter à Dowze Note. Il reste valable 15 minutes et ne sert qu'une fois.
sign-in-action = Se connecter

verify-email-subject = Confirmez votre adresse e-mail
verify-email-body = Confirmez cette adresse pour finaliser la création de votre compte Dowze Note.
verify-email-action = Confirmer l'adresse

password-reset-subject = Choisir un nouveau mot de passe
password-reset-body = Vous avez demandé à changer le mot de passe de votre compte Dowze Note. Le lien ci-dessous permet d'en choisir un nouveau.
password-reset-action = Choisir un mot de passe

recovery-email-subject = Confirmez votre adresse de secours
recovery-email-body = Cette adresse a été indiquée comme adresse de secours d'un compte Dowze Note. Confirmez-la pour pouvoir récupérer l'accès au compte si besoin.
recovery-email-action = Confirmer

deletion-scheduled-subject = Suppression de votre compte Dowze Note programmée
deletion-scheduled-body =
    Votre compte et toutes ses données seront définitivement effacés le { $date }.

    Vous avez changé d'avis ? Il suffit de vous reconnecter avant cette date pour annuler la suppression.

deletion-cancelled-subject = Suppression de votre compte annulée
deletion-cancelled-body = Vous vous êtes reconnecté : la suppression de votre compte Dowze Note est annulée et vos données sont conservées.

export-ready-subject = Votre export Dowze Note est prêt
export-ready-body = L'archive de vos données est prête à être téléchargée. Le lien reste valable { $days ->
        [one] { $days } jour
       *[other] { $days } jours
    }.
export-ready-action = Télécharger l'archive

org-invite-subject = Invitation à rejoindre { $org } sur Dowze Note
org-invite-body = Vous êtes invité à rejoindre l'espace « { $org } » sur Dowze Note. Acceptez l'invitation depuis l'application.
org-invite-action = Voir l'invitation

org-invite-reminder-subject = Rappel : invitation à rejoindre { $org }
org-invite-reminder-body = Votre invitation à rejoindre « { $org } » sur Dowze Note est toujours en attente.
org-invite-reminder-action = Voir l'invitation

note-shared-subject = « { $title } » a été partagée avec vous
note-shared-body = { $sender } vous a donné accès à la note « { $title } » sur Dowze Note.
note-shared-action = Ouvrir la note

note-invite-subject = Invitation à la note « { $title } »
note-invite-body = { $sender } vous invite à consulter la note « { $title } ». Créez votre compte Dowze Note gratuit pour y accéder.
note-invite-action = Accepter l'invitation

mail-personal-message = Message de { $sender } :

mcp-consent-subject = Une application demande l'accès à vos notes
mcp-consent-body = Une application demande à lire vos notes Dowze Note. Ouvrez le lien pour accepter ou refuser. Si vous n'êtes pas à l'origine de cette demande, refusez-la.
mcp-consent-action = Examiner la demande

school-export-ready-subject = Données de { $student } : export prêt
school-export-ready-body = L'archive des données de { $student }, demandée au nom de votre établissement, est prête. Le lien reste valable { $days ->
        [one] { $days } jour
       *[other] { $days } jours
    }. Conservez-la selon les règles de votre établissement.
school-export-ready-action = Télécharger l'archive

school-export-notice-subject = Votre établissement a demandé un export de vos données
school-export-notice-body = { $org } a demandé une copie des données de votre compte Dowze Note, comme le permet son contrat avec Dowze Note. Pour toute question, adressez-vous à votre établissement.

school-erasure-subject = Votre compte Dowze Note va être supprimé
school-erasure-body =
    { $org } a demandé la suppression de votre compte Dowze Note. Il sera définitivement effacé le { $date }.

    Pensez à exporter ou récupérer ce dont vous avez besoin avant cette date. Pour toute question, adressez-vous à votre établissement.
