# Play Console : « Sécurité des données »

> Brouillon du 14 novembre 2026, d'après le schéma du serveur (`README.md` §1). Préparé avant la
> coquille Android : à revérifier sur l'APK réel (bibliothèques incluses).

## Vue d'ensemble

| Question | Réponse | Justification |
|---|---|---|
| L'app collecte-t-elle ou partage-t-elle des types de données requis ? | **Oui** | |
| Toutes les données collectées sont-elles chiffrées en transit ? | **Oui** | HTTPS/TLS et WSS uniquement |
| Les utilisateurs peuvent-ils demander la suppression de leurs données ? | **Oui** | dans l'app (`DELETE /v1/me`) et par une page web `<URL À DÉCIDER>` exigée par Google pour les comptes |
| Engagement Families / politique pour les enfants | **Non applicable** (public cible 13 ans et plus) | les moins de 13 ans n'ont accès qu'à un compte géré par un établissement |
| Évaluation de sécurité indépendante (MASA) | Non | facultative |

« Partage » au sens de Google = transfert à un tiers **autre** qu'un prestataire agissant pour nous.
Nos sous-traitants (hébergeur, Anthropic, Stripe, e-mail) agissent pour notre compte : **aucun
partage** à déclarer. Les données transmises à Google Play Billing pour un achat sont traitées par
Google lui-même.

## Types de données

Légende : C = collecté ; Facultatif = l'utilisateur peut refuser sans perdre l'app ; Éphémère =
traité en mémoire seulement.

| Catégorie Google | Type | C | Partagé | Facultatif | Finalités |
|---|---|---|---|---|---|
| Informations personnelles | Nom | Oui | Non | Oui | Fonctionnalités de l'app, gestion du compte |
| Informations personnelles | Adresse e-mail | Oui | Non | Non | Gestion du compte, communications du développeur (e-mails de service) |
| Informations personnelles | ID utilisateur | Oui | Non | Non | Gestion du compte, fonctionnalités de l'app, prévention des fraudes et sécurité |
| Informations personnelles | Autres infos | Oui | Non | Oui | tranche d'âge, profil d'usage : fonctionnalités de l'app |
| Informations financières | Historique des achats | Oui | Non | Oui | Fonctionnalités de l'app (droits d'abonnement) |
| Messages | Autres messages intégrés | Oui | Non | Oui | commentaires sur les notes, discussion avec l'IA : fonctionnalités de l'app |
| Photos et vidéos | Photos | Oui | Non | Oui | images insérées dans les notes |
| Fichiers audio | Enregistrements vocaux ou sonores | Oui | Non | Oui | enregistrements des notes, transcription |
| Fichiers et documents | Fichiers et documents | Oui | Non | Oui | PDF et pièces importées |
| Agenda | Événements d'agenda | Oui | Non | Oui | connexion d'un calendrier (bloc « À venir », notes de réunion) |
| Activité dans l'app | Autre contenu généré par l'utilisateur | Oui | Non | Non | notes |
| Activité dans l'app | Interactions avec l'app | Oui | Non | Oui | mesures anonymes avec consentement : analyses |
| Infos et performances de l'app | Diagnostics | Oui | Non | Oui | joints volontairement à une demande d'assistance |
| ID de l'appareil ou autres ID | ID de l'appareil | **Non** | — | — | identifiant attribué par notre serveur, pas d'identifiant publicitaire ni Android ID `<À VÉRIFIER dans la coquille Android>` |
| Position | — | **Non** | — | — | fuseau horaire seulement |
| Contacts | — | **Non** | — | — | |
| Historique de navigation, apps installées, SMS, santé | — | **Non** | — | — | |

## Autres déclarations de la Play Console

* **Annonces** : l'app ne contient pas de publicité.
* **Public cible** : 13 ans et plus ; mention « peut intéresser les enfants » à éviter dans les
  visuels. Comptes d'établissement pour les plus jeunes (géré, consentement de l'établissement).
* **IA générative** (règlement Google Play sur les contenus générés par IA) : signalement d'une
  réponse côté serveur (`POST /v1/ai/reports`, motif et commentaire, modération par
  l'opérateur) ; bouton « Signaler » à ajouter dans les coquilles ; l'IA est désactivée par défaut
  sous 16 ans et désactivable par l'organisation ou la gestion MDM.
* **Contenu généré par les utilisateurs** (galerie) : règles de la communauté, signalement
  (`POST /v1/gallery/{id}/report`), modération, blocage d'un auteur `<à construire>`.
* **Suppression du compte** : URL web de demande `<À DÉCIDER>` (exigée même si l'app propose la
  suppression).
