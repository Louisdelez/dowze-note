# Politique de confidentialité de Dowze Note

> Brouillon du 14 novembre 2026, à faire relire par un juriste. `<À DÉCIDER>` marque les
> informations à compléter.

**Responsable du traitement** : `<À DÉCIDER : raison sociale, adresse, numéro d'immatriculation>`.
**Contact confidentialité** : `<À DÉCIDER : privacy@…>`. **Délégué à la protection des données** :
`<À DÉCIDER>`.

Dowze Note est une application de prise de notes (écriture manuscrite, texte, PDF, enregistrements
audio) avec synchronisation, partage, calendrier et fonctions d'étude assistées par IA. Cette
politique explique quelles données nous traitons, pourquoi, combien de temps, et comment exercer
vos droits.

## 1. Les données que nous traitons

**Votre compte.** Adresse e-mail, nom affiché, photo de profil (facultative), langue, fuseau
horaire, réglages de l'application. Si vous choisissez un mot de passe, nous n'en gardons qu'une
empreinte (Argon2). Si vous vous connectez avec Apple, Google, Microsoft ou le système de votre
organisation, nous recevons l'identifiant et l'adresse e-mail que ce service nous transmet. Vous
pouvez indiquer un profil d'usage (élève, enseignant, professionnel…) ; c'est facultatif.

**Votre âge, sous forme de tranche.** Quand l'application vous le demande, nous ne gardons que la
tranche (moins de 13 ans, moins de 16 ans, 16 ans et plus) et la date de la déclaration, jamais
votre date de naissance.

**Vos contenus.** Notes, écriture, texte, images, PDF, enregistrements audio, dossiers,
commentaires, autocollants, ainsi que les vignettes et le texte indexé qui permettent la recherche.
Ils sont stockés sur nos serveurs pour être synchronisés entre vos appareils et partagés avec les
personnes que vous invitez.

**Vos appareils et vos sessions.** Nom et type d'appareil, version de l'application, date de
dernière activité, pour vous permettre de voir et de déconnecter vos appareils.

**Fonctions IA (si vous les utilisez).** Le texte de la note concernée, sa transcription, vos
questions et les réponses produites, les résultats de quiz et de fiches, les compteurs
d'utilisation. Voir la section 4.

**Transcription.** Les segments de texte produits à partir de vos enregistrements.

**Calendrier (si vous le connectez).** L'adresse du compte d'agenda, un jeton d'accès conservé
chiffré, et les événements (titre, horaires, lieu, lien de réunion) de la période affichée. Pour un
calendrier par lien ICS, l'adresse du lien, conservée chiffrée.

**Abonnement.** Votre offre, son état et ses échéances ; les identifiants de transaction transmis
par l'App Store, Google Play ou Stripe ; un identifiant client Stripe. **Nous ne recevons jamais
vos coordonnées bancaires** : le paiement est traité par Apple, Google ou Stripe.

**Organisation.** Si vous rejoignez une équipe ou un établissement : votre appartenance, votre
rôle, et un journal des actions d'administration.

**Galerie communautaire (si vous publiez).** La note publiée et les signalements qu'elle reçoit.

**Assistance.** Le contenu de vos demandes et les diagnostics que vous choisissez de joindre.

**Mesures d'usage anonymes, uniquement si vous les acceptez.** Elles ne sont reliées ni à votre
compte ni à votre appareil : nous retirons tout identifiant à la réception.

**Ce que nous ne faisons pas** : pas de publicité, pas d'identifiant publicitaire, pas de traceurs
tiers, pas de vente ni de location de données, pas de géolocalisation, pas d'accès à vos contacts.
Votre adresse IP sert seulement à limiter les abus, en mémoire, sans être enregistrée.

## 2. Pourquoi, et sur quelle base

| Finalité | Base légale |
|---|---|
| Fournir le service : compte, synchronisation, partage, recherche, transcription, IA à votre demande | exécution du contrat |
| Sécurité : sessions, appareils, prévention des abus | intérêt légitime |
| Facturation et conservation des pièces comptables | contrat ; obligation légale |
| Connexion d'un calendrier, publication dans la galerie, mesures d'usage | consentement, retirable à tout moment |
| Preuve du traitement de vos demandes (export, effacement) | obligation légale |

## 3. Combien de temps

* Vos contenus et votre compte : tant que le compte existe. Les notes mises à la corbeille sont
  supprimées après 30 jours ; l'historique détaillé des notes est condensé après 90 jours.
* Après une demande de suppression du compte : 30 jours de délai (vous pouvez annuler en vous
  reconnectant), puis effacement définitif de vos données et des fichiers associés.
* Archives d'export : 7 jours. Tâches IA et de transcription terminées : 90 jours. Demandes
  d'assistance : 2 ans. Mesures d'usage anonymes : 90 jours.
* Pièces comptables : durée légale (10 ans en France), sous forme d'identifiants opaques.
* Sauvegardes : 35 jours ; une donnée effacée disparaît des sauvegardes à leur rotation, et tout
  effacement est rejoué si une sauvegarde est restaurée.

Le détail à jour est public : `GET /v1/privacy/retention`.

## 4. Intelligence artificielle

Les fonctions IA (résumés, points clés, quiz, fiches, discussion sur vos notes, import de
syllabus) envoient le contenu nécessaire à notre sous-traitant **Anthropic** par notre serveur,
seulement quand vous lancez l'action. Notre contrat ne permet pas l'utilisation de vos données
pour entraîner des modèles `<À VÉRIFIER : conditions commerciales Anthropic en vigueur>`. Vous
pouvez désactiver l'IA dans les réglages ; votre organisation ou l'appareil géré peut aussi la
désactiver. **Pour les moins de 16 ans, l'IA est désactivée par défaut.**

## 5. Enfants et élèves

Dowze Note n'est pas destinée aux enfants de moins de 13 ans en dehors d'un cadre scolaire. Si une
personne déclare avoir moins de 13 ans sur un compte personnel, le compte est refusé et effacé
immédiatement. Dans un établissement, les comptes des élèves sont créés ou gérés par
l'établissement, qui agit comme responsable du traitement et peut demander l'export ou
l'effacement des données d'un élève ; nous agissons alors comme sous-traitant (voir l'accord de
traitement des données proposé aux établissements). La galerie communautaire est réservée aux
16 ans et plus.

## 6. Partage des données

Vos données ne sont communiquées qu'aux personnes avec qui vous partagez une note, à votre
organisation si votre compte en dépend, et à nos sous-traitants pour faire fonctionner le service
(hébergement, IA, paiement, envoi d'e-mails ; liste à jour : `<URL de sous-traitants.md>`).
Certains sont situés hors de l'Union européenne ; les transferts sont encadrés par les clauses
contractuelles types de la Commission européenne ou le cadre UE–États-Unis de protection des
données.

## 7. Vos droits

Vous pouvez à tout moment, depuis l'application ou en nous écrivant :

* **accéder** à vos données et les **emporter** : export complet en un fichier ZIP ;
* les **rectifier** : profil et réglages ;
* les **effacer** : suppression du compte, effective après 30 jours ;
* vous **opposer** à un traitement ou en demander la **limitation** : désactiver l'IA, refuser les
  mesures d'usage, déconnecter un calendrier, retirer une publication ;
* retirer votre consentement, sans effet sur ce qui a été fait avant ;
* consulter le **journal** de vos demandes (`Réglages > Confidentialité` `<écran à construire dans les coquilles ; route serveur GET /v1/me/privacy/events>`).

Vous pouvez aussi saisir la CNIL (www.cnil.fr) ou l'autorité de votre pays.

## 8. Sécurité

Chiffrement des échanges (TLS), jetons de calendrier et liens ICS chiffrés (AES-256-GCM),
mots de passe en empreinte Argon2, accès aux données limité et journalisé, sauvegardes chiffrées
`<À VÉRIFIER : chiffrement au repos chez l'hébergeur>`.

## 9. Modifications

Nous vous préviendrons dans l'application de tout changement important. Version du
`<À DÉCIDER : date de publication>`.
