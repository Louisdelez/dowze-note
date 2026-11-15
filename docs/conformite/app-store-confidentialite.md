# App Store Connect : « Confidentialité de l'app » (étiquette)

> Brouillon du 14 novembre 2026, établi d'après le schéma du serveur (`README.md` §1). À revoir à
> chaque version : toute nouvelle donnée ou tout nouveau SDK change les réponses.

## Réponses générales

| Question | Réponse | Justification |
|---|---|---|
| Collectez-vous des données depuis cette app ? | **Oui** | compte, contenus synchronisés, achats |
| Les données servent-elles au **suivi** (tracking) ? | **Non** | aucun SDK publicitaire ni d'attribution, aucune donnée partagée avec des courtiers ; pas d'App Tracking Transparency nécessaire |
| URL de la politique de confidentialité | `<À DÉCIDER>` | `politique-confidentialite.md` publiée |
| URL des choix de l'utilisateur (facultatif) | `<À DÉCIDER>` | page décrivant export et suppression |

## Types de données collectés

Pour chaque type : **lié à l'identité** (oui sauf mention), **non utilisé pour le suivi**.

| Catégorie Apple | Type | Collecté | Finalités déclarées | Lié | Remarques |
|---|---|---|---|---|---|
| Coordonnées | Adresse e-mail | Oui | Fonctionnalité de l'app | Oui | compte, partage, e-mails de service |
| Coordonnées | Nom | Oui | Fonctionnalité de l'app | Oui | nom affiché (facultatif) |
| Contenu de l'utilisateur | Audio | Oui | Fonctionnalité de l'app | Oui | enregistrements synchronisés |
| Contenu de l'utilisateur | Photos ou vidéos | Oui | Fonctionnalité de l'app | Oui | images insérées dans les notes |
| Contenu de l'utilisateur | Autre contenu de l'utilisateur | Oui | Fonctionnalité de l'app | Oui | notes, encre, texte, PDF, commentaires, questions à l'IA |
| Contenu de l'utilisateur | Assistance client | Oui | Fonctionnalité de l'app | Oui | demandes d'assistance |
| Identifiants | Identifiant de l'utilisateur | Oui | Fonctionnalité de l'app | Oui | identifiant de compte, identifiant Apple/Google/Microsoft, `appAccountToken` |
| Identifiants | Identifiant de l'appareil | **Non** | — | — | l'identifiant d'appareil est attribué par notre serveur, pas l'IDFV ni l'IDFA `<À VÉRIFIER dans la coquille iOS>` |
| Achats | Historique des achats | Oui | Fonctionnalité de l'app | Oui | offre, transactions App Store (vérification des droits) |
| Données d'utilisation | Interaction avec le produit | Oui | Analytique | **Non** | uniquement avec consentement, anonymisé à la réception |
| Diagnostics | Données de plantage / performances / autres | Oui | Fonctionnalité de l'app | Oui | diagnostics joints volontairement à une demande d'assistance ; `<À VÉRIFIER : aucun rapport de plantage automatique dans la coquille iOS>` |
| Autres données | Autres types de données | Oui | Fonctionnalité de l'app | Oui | tranche d'âge déclarée, événements de calendrier, profil d'usage |
| Localisation | Précise / approximative | **Non** | — | — | fuseau horaire seulement (non considéré comme localisation) |
| Contacts | — | **Non** | — | — | les e-mails invités sont saisis par l'utilisateur (contenu) |
| Historique de navigation, recherches | — | **Non** | — | — | les recherches dans les notes restent sur l'appareil et dans l'index des notes de l'utilisateur |
| Données sensibles, santé, finances | — | **Non** | — | — | paiement traité par Apple |

## Notes pour la revue

* **IA tierce** : expliquer dans l'app, avant le premier envoi, que le contenu part chez Anthropic
  et recueillir l'accord (règle 5.1.2(i) d'Apple, révisée en 2025). Écran à construire dans la
  coquille iOS.
* **Suppression du compte dans l'app** (règle 5.1.1(v)) : `DELETE /v1/me` existe ; l'écran est à
  construire. Avec Sign in with Apple, le serveur révoque le jeton Apple à la suppression
  (`/auth/revoke`, jeton de rafraîchissement conservé chiffré).
* **Manifeste de confidentialité** (`PrivacyInfo.xcprivacy`) : `NSPrivacyTracking = false`, aucun
  domaine de suivi, types de données ci-dessus, raisons d'API requises (voir
  `../publication/checklist-release.md`).
* **Mineurs** : barrière d'âge neutre (`PUT /v1/me/age`), IA désactivée par défaut sous 16 ans,
  galerie 16+.
