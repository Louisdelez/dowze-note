# Sous-traitants ultérieurs

> Brouillon du 14 novembre 2026. Liste établie d'après les intégrations présentes dans le code
> (`server/src/`). À publier avec la politique de confidentialité et à annexer à l'accord de
> traitement des établissements ; tout ajout est notifié aux établissements 30 jours à l'avance.

| Sous-traitant | Rôle | Données concernées | Localisation | Garanties | Activation dans le code |
|---|---|---|---|---|---|
| `<HÉBERGEUR À DÉCIDER>` (calcul, PostgreSQL, stockage objet S3) | hébergement de l'API, de la base, des fichiers | toutes | `<UE souhaitée>` | contrat art. 28, `<certifications>` | `DATABASE_URL`, `DOWZE_NOTE_STORAGE=s3` (`DOWZE_NOTE_S3_*`) |
| Anthropic, PBC | génération IA : résumés, quiz, fiches, discussion, extraction de syllabus | contenu de la note concernée, transcription, questions, pièces jointes de la discussion (images) | États-Unis | DPA Anthropic et clauses contractuelles types ; pas d'entraînement sur les données d'API selon les conditions commerciales `<À VÉRIFIER à la signature>` ; rétention côté Anthropic `<À VÉRIFIER>` | `ANTHROPIC_API_KEY` ; sans clé, fournisseur de démonstration local |
| Stripe Payments Europe, Ltd. | paiement web (ordinateur, Web), portail d'abonnement | identifiant client, e-mail de facturation, offre ; données de carte saisies chez Stripe uniquement | Irlande / États-Unis | DPA Stripe, clauses contractuelles types | `DOWZE_NOTE_STRIPE_*` |
| `<PRESTATAIRE D'E-MAIL À DÉCIDER>` | e-mails de service (liens de connexion, invitations, export prêt) | adresse e-mail, contenu du message, liens signés | `<À DÉCIDER>` | contrat art. 28 | `DOWZE_NOTE_SMTP_URL` (SMTP) ou `DOWZE_NOTE_MAIL_HTTP_URL` (API, formats Resend / Postmark) ; sans valeur, journal de développement |
| `<SERVICE DE TRANSCRIPTION, facultatif>` | transcription côté serveur | audio des enregistrements | `<À DÉCIDER>` | contrat art. 28 | `DOWZE_NOTE_TRANSCRIBE_URL` ; sinon transcription sur l'appareil (whisper.cpp) |

**Responsables indépendants, pas sous-traitants** (l'utilisateur y a son propre compte et
contrat) : Apple (App Store, Sign in with Apple), Google (Google Play Billing, connexion Google,
Google Agenda, YouTube Data API pour l'import d'une vidéo), Microsoft (connexion, Outlook / Graph
pour le calendrier), fournisseur d'identité de l'organisation (SSO OIDC). Seules les données
nécessaires à l'action demandée leur sont transmises (jeton, identifiant de transaction, adresse
de la vidéo).

**Non utilisés** : aucun outil d'analyse tiers, aucune régie publicitaire, aucun service de
rapport de plantage tiers, aucun réseau social.

Bus Redis (`DOWZE_NOTE_REDIS_URL`) et conversion Office (`soffice`) tournent sur notre infrastructure.
