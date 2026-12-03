# Google Play Console — fiche de Dowze Note (Android)

> **Brouillon préparé avant la coquille Android.** Le dépôt n'a **pas** d'application Android
> native : `apps/` contient `dowze-note` (ancien prototype Dioxus, qui sait produire un APK de
> démonstration, cf. `dist/DowzeNote-Android-debug.apk` et `docs/BUILD.md` § Android),
> `dowze-note-desktop`, `dowze-note-ios` et `dowze-note-web`. Seuls existent côté Android le schéma de configuration
> gérée (`docs/mdm/android/app_restrictions.xml`) et la vérification Google Play Billing du serveur
> (`server/src/rights/google.rs`). Cette fiche est donc prête **en avance** : à relire quand la
> coquille Android existera (autorisations, captures, niveau d'API).
>
> Section « Sécurité des données » : voir
> [`../conformite/google-play-securite-donnees.md`](../conformite/google-play-securite-donnees.md) et
> [`../conformite/politique-confidentialite.md`](../conformite/politique-confidentialite.md) (non
> répétée ici). Longueurs mesurées par script (`len()` Python).

## 0. Identité

| Champ | Valeur |
|---|---|
| Nom du paquet (`applicationId`) | `<À DÉCIDER>` — **définitif après la 1re publication**. Proposition : `ch.dowzenote.app` (identifiant déjà utilisé par le prototype Dioxus, `apps/dowze-note/Dioxus.toml`). À reporter dans `DOWZE_NOTE_GOOGLE_PLAY_PACKAGE` |
| Langue par défaut | Français (fr-FR) ; traduction : anglais (en-US) |
| Type | Application, gratuite avec achats intégrés |
| Coordonnées | e-mail `<EMAIL_ASSISTANCE>`, site `<URL_MARKETING>`, politique de confidentialité `<URL_CONFIDENTIALITE>` |
| URL de suppression du compte (exigée par Play pour toute app avec création de compte) | `<URL_SUPPRESSION_COMPTE>` : page web qui permet de demander la suppression **sans réinstaller l'app** |
| minSdk | 28 dans le prototype (`apps/dowze-note/Dioxus.toml`) ; à confirmer pour la coquille |
| targetSdk | niveau exigé par Google à la date de soumission (`<À DÉCIDER>` ; vérifier l'exigence en vigueur dans la Play Console) |

## 1. Nom de l'app (30 caractères max)

<!-- count:gp_name max=30 -->
```text
Dowze Note : notes manuscrites
```
fr-FR : 25 / 30.

<!-- count:gp_name_en max=30 -->
```text
Dowze Note: Handwritten Notes
```
en-US : 24 / 30.

(Repli : « Dowze Note » seul, 5 caractères, si l'équipe préfère un nom court identique partout.)

## 2. Description courte (80 caractères max)

<!-- count:gp_short_fr max=80 -->
```text
Notes au stylet, PDF annotés et audio calé sur l'encre. Révisez avec l'IA.
```
fr-FR : 74 / 80.

<!-- count:gp_short_en max=80 -->
```text
Stylus notes, marked-up PDFs and audio synced to your ink. Study with AI.
```
en-US : 73 / 80.

## 3. Description complète (4 000 caractères max)

Même ligne conditionnelle que pour l'App Store : retirer « Galerie communautaire » si la version ne
l'affiche pas. Pas d'émoji, pas de classement ni de superlatif (règles de métadonnées de Play).

<!-- count:gp_desc_fr max=4000 -->
```text
Dowze Note est un carnet numérique pour écrire à la main, annoter vos documents et garder le fil de ce qui s'est dit en cours ou en réunion.

ÉCRIRE COMME SUR LE PAPIER
• Stylos sensibles à la pression des stylets compatibles, crayon, surligneur, gomme au trait ou partielle, lasso.
• Formes nettes en gardant le stylet appuyé en fin de trait, règle, loupe, pointeur laser.
• Texte mis en forme, tableaux, formules mathématiques, images, autocollants.
• Papiers ligné, quadrillé, pointé, Cornell, portées, et modèles de page : semaine, journée, tâches, storyboard…

ANNOTER VOS DOCUMENTS
• Importez un PDF et écrivez directement dessus.
• Réorganisez, dupliquez et marquez vos pages.
• Exportez en PDF, en images, en Markdown, en RTF ou en texte, ou sauvegardez toute votre bibliothèque dans une archive.

L'AUDIO RELIÉ À VOTRE ÉCRITURE
• Enregistrez un cours ou une réunion pendant que vous prenez des notes.
• Touchez un passage écrit : la lecture reprend à l'instant où vous l'avez noté.
• Pendant la relecture, l'encre réapparaît au rythme de l'enregistrement.
• Transcrivez vos enregistrements pour les relire et les rechercher.

RÉVISER
• Fiches de révision avec échéances, à créer vous-même ou à importer (CSV, TXT, .apkg).
• Outils d'étude facultatifs, fondés sur l'IA : synthèses, points clés, quiz, fiches générées à partir de vos notes et discussion avec vos notes.

ORGANISER ET RETROUVER
• Dossiers, sujets, favoris et notes récentes.
• Recherche dans le contenu de vos notes.

SYNCHRONISER ET PARTAGER
• Un compte Dowze Note : lien envoyé par e-mail, mot de passe, Google, Microsoft, Apple, ou l'authentification unique de votre établissement.
• Vos notes vous suivent sur Android, iPad, iPhone, Mac, Windows, Linux et le web.
• Partage par lien, écriture à plusieurs en direct et commentaires.
• Galerie communautaire de notes et de modèles, avec signalement et modération (publication réservée aux 16 ans et plus).
• Calendrier Google, Microsoft ou ICS : rappels avant vos cours et note prête pour l'enregistrement.

VOTRE VIE PRIVÉE
• Aucune publicité, aucun traceur publicitaire, aucun outil d'analyse tiers : seulement une télémétrie anonyme.
• Les fonctions d'IA sont facultatives. Elles passent par notre serveur, qui s'appuie sur les modèles d'Anthropic. Elles sont désactivées par défaut pour les moins de 16 ans et peuvent être coupées par un établissement.
• Exportez toutes vos données ou supprimez votre compte depuis l'app.

ÉCOLES ET ORGANISATIONS
Licences en volume, authentification unique et configurations gérées (Android Enterprise) : l'établissement choisit les fonctions disponibles, y compris l'IA, le partage et les achats.

ABONNEMENTS
Dowze Note se télécharge gratuitement, avec un nombre limité de notes. Les abonnements mensuels ou annuels, gérés par Google Play, débloquent les notes illimitées et des quotas plus larges pour la transcription et les outils d'étude. Résiliez à tout moment dans Google Play > Paiements et abonnements.
```
fr-FR : 2961 / 4 000.

<!-- count:gp_desc_en max=4000 -->
```text
Dowze Note is a digital notebook for writing by hand, marking up your documents and keeping track of what was said in class or in a meeting.

WRITE THE WAY YOU DO ON PAPER
• Pens that respond to pressure on supported styluses, pencil, highlighter, stroke or partial eraser, lasso.
• Clean shapes by holding the pen at the end of a stroke, ruler, magnifier, laser pointer.
• Formatted text, tables, math formulas, images and stickers.
• Ruled, grid, dotted, Cornell and music papers, plus page templates: week, day, to-do, storyboard and more.

MARK UP YOUR DOCUMENTS
• Import a PDF and write right on it.
• Reorder, duplicate and bookmark pages.
• Export to PDF, images, Markdown, RTF or plain text, or back up your whole library to a single archive.

AUDIO THAT FOLLOWS YOUR HANDWRITING
• Record a lecture or a meeting while you take notes.
• Tap a passage you wrote: playback jumps to the moment you wrote it.
• During playback, your ink reappears in step with the recording.
• Transcribe your recordings to read them back and search them.

STUDY
• Flashcards with review scheduling, written by you or imported (CSV, TXT, .apkg).
• Optional AI study tools: summaries, key points, quizzes, flashcards generated from your notes, and a chat with your notes.

ORGANIZE AND FIND
• Folders, subjects, favorites and recent notes.
• Search across the content of your notes.

SYNC AND SHARE
• One Dowze Note account: email link, password, Google, Microsoft, Apple, or your organization's single sign-on.
• Your notes follow you on Android, iPad, iPhone, Mac, Windows, Linux and the web.
• Share by link, write together in real time and leave comments.
• Community gallery of notes and templates, with reporting and moderation (publishing requires age 16+).
• Google, Microsoft or ICS calendar: reminders before class and a note ready to record.

YOUR PRIVACY
• No ads, no ad trackers, no third-party analytics: only anonymous telemetry.
• AI features are optional. They run through our server, which uses Anthropic's models. They are off by default for users under 16 and can be turned off by a school or company.
• Export all your data or delete your account from within the app.

SCHOOLS AND ORGANIZATIONS
Volume licenses, single sign-on and managed configurations (Android Enterprise): the organization decides which features are available, including AI, sharing and purchases.

SUBSCRIPTIONS
Dowze Note is free to download with a limited number of notes. Monthly or yearly subscriptions, managed by Google Play, unlock unlimited notes and higher limits for transcription and study tools. Cancel anytime in Google Play > Payments & subscriptions.
```
en-US : 2627 / 4 000.

## 4. Catégorie et tags

| Champ | Valeur |
|---|---|
| Catégorie | **Productivité** (`<À DÉCIDER>` ; alternative : Éducation) |
| Tags (5 au plus, choisis dans la liste de Google) | proposition : Prise de notes, Productivité, Éducation, Documents/PDF, Étude — à choisir parmi les libellés réellement proposés par la Play Console (`<À DÉCIDER>`) |

## 5. Classification du contenu (questionnaire IARC)

| Question | Réponse | Justification |
|---|---|---|
| Catégorie de l'app | « Utilitaires, productivité, communication ou autre » | pas un jeu, pas un réseau social ; la galerie est une fonction annexe |
| Violence, peur, sexualité, langage grossier, substances, humour cru, discrimination | Non à tout | aucun contenu propre à l'app |
| Jeux d'argent (réels ou simulés) | Non | — |
| Les utilisateurs peuvent-ils interagir ou échanger du contenu ? | **Oui** | commentaires et collaboration sur notes partagées, galerie publique |
| Partage d'informations personnelles de l'utilisateur avec des tiers / autres utilisateurs | **Oui** (prudent) | publication publique dans la galerie (nom d'utilisateur, contenu) ; invitation de collaborateurs par adresse e-mail |
| Partage de la position | Non | aucune géolocalisation |
| Achats numériques | **Oui** | abonnements Google Play |
| Accès Internet sans restriction (navigateur) | Non | pas de navigateur intégré ; liens ouverts dans le navigateur du système |

Résultat attendu (indicatif, calculé par l'IARC) : PEGI 3 / ESRB « Everyone » / USK 0 avec mentions
« Interactions entre utilisateurs », « Partage d'informations », « Achats numériques ». À recopier tel
quel dans [`README.md`](README.md) une fois obtenu.

## 6. Public cible et contenu

* **Tranches d'âge cibles : 13–15, 16–17, 18 ans et plus.** Ne **pas** cocher les tranches de moins
  de 13 ans : cela soumettrait l'app au programme Familles (SDK certifiés, contraintes sur l'IA et le
  contenu généré) alors que le serveur refuse les comptes personnels de moins de 13 ans
  (`parental_consent_required`, effacement immédiat, `server/src/compliance.rs`).
* « La fiche pourrait-elle attirer involontairement les enfants ? » : **Non** (pas de personnages,
  visuels sobres orientés étude et travail).
* **Moins de 13 ans** : uniquement sur comptes gérés par un établissement (SSO ou licence), distribués
  par Google Play géré / Android Enterprise ; l'IA y suit le réglage de l'établissement
  (`privacy.minor_ai`). À décrire tel quel si Google pose la question.
* 13–15 ans : IA désactivée par défaut, galerie fermée (16 ans déclarés pour publier).

## 7. Autres déclarations de la Play Console

| Déclaration | Réponse |
|---|---|
| Annonces | **Non, l'app ne contient pas d'annonces** |
| Accès à l'app | « Tout ou partie des fonctions est restreint » → instructions §8 |
| Sécurité des données | voir [`../conformite/google-play-securite-donnees.md`](../conformite/google-play-securite-donnees.md) |
| Applis gouvernementales, fonctionnalités financières, santé, actualités | Non |
| Contenu généré par IA (règle « AI-Generated Content ») | l'app génère du contenu (synthèses, quiz, discussion) : Google exige un **moyen de signaler un contenu choquant généré par l'IA, dans l'app**. Aucun bouton de signalement des réponses de l'IA n'existe aujourd'hui (le README du bureau note « pas de pouces ») → à ajouter dans la coquille Android |
| Contenu généré par les utilisateurs | conditions d'utilisation acceptées avant publication, signalement, modération, blocage — voir les manques notés dans [`app-store.md`](app-store.md) §7.3 |
| Service de premier plan (micro) | l'enregistrement d'un cours écran éteint exigera `FOREGROUND_SERVICE_MICROPHONE` et sa déclaration (vidéo de démonstration) — à préparer avec la coquille |
| Photos et vidéos | utiliser le sélecteur de photos du système plutôt que `READ_MEDIA_IMAGES` (règle Play sur les autorisations photos) |
| Calendrier | aucune autorisation `READ_CALENDAR` prévue : les calendriers passent par le serveur (Google, Microsoft, ICS) |
| Identifiant publicitaire | non utilisé ; déclarer « Non » et ne pas inclure `com.google.android.gms.permission.AD_ID` |

## 8. Accès à l'app (instructions pour les examinateurs)

<!-- count:gp_access_en max=500 -->
```text
Sign in with email and password: Email <REVIEWER_EMAIL> / Password <REVIEWER_PASSWORD>. The account has an active paid plan. AI study tools (sparkle icon in a note) need a network connection. Recording: microphone button in the note toolbar; tap handwriting to jump playback.
```
Longueur : 275 caractères (le champ « autres informations » de la Play Console
est limité ; garder ce texte court). Identifiants : gestionnaire de mots de passe de l'équipe, jamais
dans le dépôt ; création : [`checklist-release.md`](checklist-release.md) §6.

## 9. Abonnements Google Play (placeholders)

Le serveur attend `DOWZE_NOTE_GOOGLE_PRODUCTS` au format `produit[:offre_de_base]=plan:période`. Proposition
(un produit par niveau, deux offres de base) :

| ID produit | Offre de base | Plan serveur | Période | Prix |
|---|---|---|---|---|
| `ch.dowzenote.notes` | `monthly` | `notes` | mensuelle | `<À DÉCIDER>` |
| `ch.dowzenote.notes` | `yearly` | `notes` | annuelle | `<À DÉCIDER>` |
| `ch.dowzenote.study` | `monthly` | `study` | mensuelle | `<À DÉCIDER>` |
| `ch.dowzenote.study` | `yearly` | `study` | annuelle | `<À DÉCIDER>` |
| `ch.dowzenote.study_max` | `monthly` | `study_max` | mensuelle | `<À DÉCIDER>` |
| `ch.dowzenote.study_max` | `yearly` | `study_max` | annuelle | `<À DÉCIDER>` |
| `ch.dowzenote.perpetual` *(option, produit ponctuel)* | — | `perpetual` | `once` | `<À DÉCIDER>` |

Exemple de configuration **sans secret** :
`DOWZE_NOTE_GOOGLE_PRODUCTS=ch.dowzenote.notes:monthly=notes:monthly,ch.dowzenote.notes:yearly=notes:yearly,ch.dowzenote.study:monthly=study:monthly,ch.dowzenote.study:yearly=study:yearly,ch.dowzenote.study_max:monthly=study_max:monthly,ch.dowzenote.study_max:yearly=study_max:yearly`

* Le serveur accuse réception des achats (sinon Google rembourse après 3 jours) et reçoit les
  notifications en temps réel (RTDN) par Pub/Sub push authentifié.
* Le lien achat ↔ compte passe par `obfuscatedExternalAccountId` : la coquille doit le renseigner.
* Facturation alternative (choix de l'utilisateur, selon les pays) : `<À DÉCIDER>` ; par défaut,
  Google Play Billing seul dans l'app Android.
