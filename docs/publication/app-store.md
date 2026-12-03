# App Store Connect — fiche de Dowze Note (iPad, iPhone)

> **Brouillon.** Textes rédigés pour Dowze Note, en français (fr-FR) et en anglais (en-US). Toute valeur
> inconnue est notée `<À DÉCIDER>` et reprise dans [`README.md`](README.md). Les longueurs ont été
> mesurées par script (`len()` Python, en caractères Unicode ; octets UTF-8 indiqués quand la limite
> peut être appliquée en octets). Données collectées et étiquette « Confidentialité de l'app » :
> voir [`../conformite/app-store-confidentialite.md`](../conformite/app-store-confidentialite.md) et
> [`../conformite/politique-confidentialite.md`](../conformite/politique-confidentialite.md) — elles ne
> sont pas répétées ici.

## 0. Identité de l'app

| Champ | Valeur | Source |
|---|---|---|
| Plateformes | iPadOS et iOS (`TARGETED_DEVICE_FAMILY: "1,2"`), iOS/iPadOS 17.0 minimum | `apps/dowze-note-ios/project.yml` |
| Identifiant de paquet | `ch.dowzenote.DowzeNote` | `project.yml` (`PRODUCT_BUNDLE_IDENTIFIER`), `docs/BUILD.md` |
| SKU | `<À DÉCIDER>` (proposition : `DOWZENOTE-IOS-001`) | — |
| Équipe Apple (Team ID) | `<À DÉCIDER>` (variable `DOWZE_NOTE_TEAM_ID`, jamais versionnée) | `project.yml` |
| Version marketing / build | `0.1.0` / `1` dans le dépôt ; à fixer pour la 1re soumission (`<À DÉCIDER>`) | `project.yml` |
| Langue principale | Français ; localisation supplémentaire : anglais (U.S.) | `Info.plist` (`CFBundleDevelopmentRegion = fr`, `CFBundleLocalizations = fr, en`) |
| Mac | **Pas de Mac App Store pour l'instant.** L'app Mac est l'app de bureau (Slint), distribuée hors store (Developer ID + notarisation, `ch.dowzenote.desktop`), avec paiement Stripe : incompatible en l'état avec le Mac App Store (sandbox absente, achats intégrés obligatoires). Voir [`checklist-release.md`](checklist-release.md) §2. | `apps/dowze-note-desktop/packaging/` |

URL à fournir (toutes `<À DÉCIDER>`) : assistance `<URL_ASSISTANCE>`, marketing `<URL_MARKETING>`,
politique de confidentialité `<URL_CONFIDENTIALITE>`, conditions d'utilisation (CLUF) `<URL_CONDITIONS>`
(ou CLUF standard d'Apple — décision `<À DÉCIDER>`), e-mail de contact de l'examen `<EMAIL_REVIEW>`.

## 1. Nom (30 caractères max)

<!-- count:as_name max=30 -->
```text
Dowze Note
```
Longueur : 5 / 30. Identique en fr-FR et en-US.

Le nom « Dowze Note » seul peut déjà être réservé dans App Store Connect (les noms sont uniques). Replis,
dans l'ordre (`<À DÉCIDER>` selon disponibilité) :

<!-- count:as_name_fb_fr max=30 -->
```text
Dowze Note – Notes manuscrites
```
Longueur (fr-FR) : 25 / 30.

<!-- count:as_name_fb_en max=30 -->
```text
Dowze Note – Handwritten Notes
```
Longueur (en-US) : 25 / 30.

## 2. Sous-titre (30 caractères max)

<!-- count:as_sub_fr max=30 -->
```text
Notes à la main, PDF et audio
```
fr-FR : 29 / 30.

<!-- count:as_sub_en max=30 -->
```text
Handwriting, PDFs and audio
```
en-US : 27 / 30.

## 3. Texte promotionnel (170 caractères max, modifiable sans nouvelle version)

<!-- count:as_promo_fr max=170 -->
```text
Écrivez au stylet, annotez vos PDF et enregistrez le cours : l'audio se cale sur votre encre. Révisez ensuite avec des fiches et des quiz.
```
fr-FR : 138 / 170.

<!-- count:as_promo_en max=170 -->
```text
Write with your stylus, mark up PDFs and record the lecture: the audio lines up with your ink. Then review with flashcards and quizzes.
```
en-US : 135 / 170.

## 4. Mots-clés (100 caractères max, séparés par des virgules, sans espace)

Règles suivies : aucun mot déjà présent dans le nom ou le sous-titre de la même langue (ils sont déjà
indexés), aucun nom d'app ou de marque tierce, singulier seulement.

<!-- count:as_kw_fr max=100 -->
```text
stylet,manuscrite,annoter,cours,étudiant,enregistrer,révision,fiches,quiz,carnet,transcription
```
fr-FR : 94 / 100 caractères (96 octets UTF-8 : sous 100 même si App
Store Connect compte en octets).

<!-- count:as_kw_en max=100 -->
```text
notes,stylus,annotate,notebook,lecture,student,study,flashcards,quiz,record,transcribe,whiteboard
```
en-US : 97 / 100.

## 5. Description (4 000 caractères max)

> Ligne « Galerie communautaire » : **à retirer** si la version soumise n'a pas encore l'interface de
> la galerie (aujourd'hui seul le serveur l'implémente : `server/src/misc.rs`, `/v1/gallery*` ; aucune
> coquille ne l'affiche). Toute affirmation de la liste « à vérifier » de [`README.md`](README.md) §4
> doit être vraie dans le build soumis (directive 2.3.1).

<!-- count:as_desc_fr max=4000 -->
```text
Dowze Note est un carnet numérique pour écrire à la main, annoter vos documents et garder le fil de ce qui s'est dit en cours ou en réunion.

ÉCRIRE COMME SUR LE PAPIER
• Stylos sensibles à la pression et à l'inclinaison de l'Apple Pencil, crayon, surligneur, gomme au trait ou partielle, lasso.
• Formes nettes en gardant le stylet appuyé en fin de trait, règle, loupe, pointeur laser.
• Texte mis en forme, tableaux, formules mathématiques, images, autocollants.
• Papiers ligné, quadrillé, pointé, Cornell, portées, et modèles de page : semaine, journée, tâches, storyboard…
• Disposition paginée, sans pages ou en tableau blanc.

ANNOTER VOS DOCUMENTS
• Importez un PDF et écrivez directement dessus.
• Réorganisez, dupliquez et marquez vos pages.
• Exportez en PDF, en images, en Markdown, en RTF ou en texte, ou sauvegardez toute votre bibliothèque dans une archive.

L'AUDIO RELIÉ À VOTRE ÉCRITURE
• Enregistrez un cours ou une réunion pendant que vous prenez des notes, même en arrière-plan.
• Touchez un passage écrit : la lecture reprend à l'instant où vous l'avez noté.
• Pendant la relecture, l'encre réapparaît au rythme de l'enregistrement.
• Transcrivez vos enregistrements pour les relire et les rechercher.

RÉVISER
• Fiches de révision avec échéances, à créer vous-même ou à importer (CSV, TXT, .apkg).
• Outils d'étude facultatifs, fondés sur l'IA : synthèses, points clés, quiz, fiches générées à partir de vos notes et discussion avec vos notes.

ORGANISER ET RETROUVER
• Dossiers, sujets, favoris et notes récentes.
• Recherche dans le contenu de vos notes.
• Sur iPad : plusieurs fenêtres, vue partagée de deux notes, mode concentration et présentation sur un écran externe.

SYNCHRONISER ET PARTAGER
• Un compte Dowze Note : lien envoyé par e-mail, mot de passe, Se connecter avec Apple, Google ou Microsoft, ou l'authentification unique de votre établissement.
• Vos notes vous suivent sur iPad, iPhone, Mac, Windows, Linux et le web.
• Partage par lien, écriture à plusieurs en direct et commentaires.
• Galerie communautaire de notes et de modèles, avec signalement et modération (publication réservée aux 16 ans et plus).
• Calendrier Google, Microsoft ou ICS : rappels avant vos cours et note prête pour l'enregistrement.

VOTRE VIE PRIVÉE
• Aucune publicité, aucun traceur publicitaire, aucun outil d'analyse tiers : seulement une télémétrie anonyme.
• Les fonctions d'IA sont facultatives. Elles passent par notre serveur, qui s'appuie sur les modèles d'Anthropic. Elles sont désactivées par défaut pour les moins de 16 ans et peuvent être coupées par un établissement.
• Exportez toutes vos données ou supprimez votre compte depuis l'app.

ÉCOLES ET ORGANISATIONS
Licences en volume, authentification unique et configuration gérée (MDM) : l'établissement choisit les fonctions disponibles, y compris l'IA, le partage et les achats.

ABONNEMENTS
Dowze Note se télécharge gratuitement, avec un nombre limité de notes. Les abonnements mensuels ou annuels débloquent les notes illimitées et des quotas plus larges pour la transcription et les outils d'étude. Le paiement est prélevé sur votre compte Apple à la confirmation de l'achat. L'abonnement se renouvelle automatiquement sauf s'il est résilié au moins 24 heures avant la fin de la période en cours. Gérez ou résiliez-le dans les réglages de votre compte App Store.

Conditions d'utilisation : <URL_CONDITIONS>
Politique de confidentialité : <URL_CONFIDENTIALITE>
```
fr-FR : 3433 / 4 000 (avant remplacement des deux URL).

<!-- count:as_desc_en max=4000 -->
```text
Dowze Note is a digital notebook for writing by hand, marking up your documents and keeping track of what was said in class or in a meeting.

WRITE THE WAY YOU DO ON PAPER
• Pens that respond to Apple Pencil pressure and tilt, pencil, highlighter, stroke or partial eraser, lasso.
• Clean shapes by holding the pen at the end of a stroke, ruler, magnifier, laser pointer.
• Formatted text, tables, math formulas, images and stickers.
• Ruled, grid, dotted, Cornell and music papers, plus page templates: week, day, to-do, storyboard and more.
• Paged, pageless or whiteboard layouts.

MARK UP YOUR DOCUMENTS
• Import a PDF and write right on it.
• Reorder, duplicate and bookmark pages.
• Export to PDF, images, Markdown, RTF or plain text, or back up your whole library to a single archive.

AUDIO THAT FOLLOWS YOUR HANDWRITING
• Record a lecture or a meeting while you take notes, even in the background.
• Tap a passage you wrote: playback jumps to the moment you wrote it.
• During playback, your ink reappears in step with the recording.
• Transcribe your recordings to read them back and search them.

STUDY
• Flashcards with review scheduling, written by you or imported (CSV, TXT, .apkg).
• Optional AI study tools: summaries, key points, quizzes, flashcards generated from your notes, and a chat with your notes.

ORGANIZE AND FIND
• Folders, subjects, favorites and recent notes.
• Search across the content of your notes.
• On iPad: multiple windows, two notes side by side, focus mode and presenting on an external display.

SYNC AND SHARE
• One Dowze Note account: email link, password, Sign in with Apple, Google or Microsoft, or your organization's single sign-on.
• Your notes follow you on iPad, iPhone, Mac, Windows, Linux and the web.
• Share by link, write together in real time and leave comments.
• Community gallery of notes and templates, with reporting and moderation (publishing requires age 16+).
• Google, Microsoft or ICS calendar: reminders before class and a note ready to record.

YOUR PRIVACY
• No ads, no ad trackers, no third-party analytics: only anonymous telemetry.
• AI features are optional. They run through our server, which uses Anthropic's models. They are off by default for users under 16 and can be turned off by a school or company.
• Export all your data or delete your account from within the app.

SCHOOLS AND ORGANIZATIONS
Volume licenses, single sign-on and managed configuration (MDM): the organization decides which features are available, including AI, sharing and purchases.

SUBSCRIPTIONS
Dowze Note is free to download with a limited number of notes. Monthly or yearly subscriptions unlock unlimited notes and higher limits for transcription and study tools. Payment is charged to your Apple Account when you confirm the purchase. Subscriptions renew automatically unless cancelled at least 24 hours before the end of the current period. Manage or cancel them in your App Store account settings.

Terms of Use: <URL_CONDITIONS>
Privacy Policy: <URL_CONFIDENTIALITE>
```
en-US : 3009 / 4 000 (avant remplacement des deux URL).

## 6. Catégories

| | Valeur | Justification |
|---|---|---|
| Principale | **Productivité** (`<À DÉCIDER>` : finale) | usage le plus large (étudiants, réunions, organisations) ; cohérent avec `LSApplicationCategoryType = public.app-category.productivity` du paquet Mac |
| Secondaire | **Éducation** | outils d'étude, licences d'établissement |

Alternative : Éducation en principale si le lancement vise d'abord les étudiants. Ne pas choisir la
catégorie « Enfants » (l'app n'est pas conçue pour les moins de 13 ans hors comptes gérés).

## 7. Classification par âge (questionnaire App Store Connect)

Depuis 2025, Apple utilise les tranches **4+, 9+, 13+, 16+ et 18+** et un questionnaire élargi
(fonctions de l'app, contrôles intégrés, vérification de l'âge, sujets médicaux ou de bien-être).
Les intitulés exacts sont à relire dans App Store Connect au moment de la soumission.

### 7.1 Contenus

| Question | Réponse | Justification |
|---|---|---|
| Violence (dessin animé, réaliste, prolongée, crue) | Aucune | aucun contenu fourni par l'app |
| Sexualité, nudité | Aucune | idem ; contenus d'utilisateurs : voir « contenu généré par les utilisateurs » |
| Grossièretés, humour cru | Aucun | idem |
| Thèmes matures ou suggestifs, horreur, peur | Aucun | idem |
| Alcool, tabac, drogues | Aucun | idem |
| Jeux d'argent simulés, concours | Aucun | — |
| Jeux d'argent réels, coffres à butin | Non | — |
| Informations médicales ou thérapeutiques | Non | — |
| Santé, bien-être | Non | la pause / minuteur d'étude n'est pas un contenu de santé |

### 7.2 Fonctions (« capabilities »)

| Question | Réponse | Justification |
|---|---|---|
| Accès Web sans restriction | **Non** | pas de navigateur intégré : les liens (http, https, mailto seulement) s'ouvrent dans Safari. L'import d'une vidéo YouTube ou d'un extrait web est traité par le serveur et produit une note : l'utilisateur ne navigue pas sur le Web dans l'app. *À revalider si un navigateur intégré (ex. `SFSafariViewController` pour un extrait web) est ajouté.* |
| Contenu généré par les utilisateurs | **Oui** | galerie communautaire publique (publication, téléchargement, signalement, modération ; publication à partir de 16 ans déclarés, `server/src/compliance.rs` `require_gallery_age`) ; notes partagées par lien public |
| Messagerie et discussion (entre utilisateurs) | **Oui** (réponse prudente) | commentaires sur les notes partagées et collaboration en direct entre personnes invitées. La discussion avec l'IA n'est pas une messagerie entre utilisateurs, mais elle est signalée dans les notes de l'examen (§10) |
| Publicité | **Non** | aucune publicité ni SDK publicitaire |
| Contrôles intégrés (contrôle parental) | Non | il n'y a pas de contrôle parental. Les contrôles d'établissement (MDM, politiques d'organisation) existent mais ne sont pas des contrôles parentaux. Si le questionnaire les accepte comme « in-app controls », répondre Oui et décrire `docs/mdm/README.md` |
| Vérification de l'âge (« age assurance ») | Non | l'app demande une **tranche d'âge déclarée** (`PUT /v1/me/age`, jamais la date de naissance) ; pas de vérification. Moins de 13 ans sans compte d'établissement : compte refusé et effacé (`parental_consent_required`) |

### 7.3 Résultat attendu et décision

* **Recommandation : 13+.** Contenus d'utilisateurs et commentaires modérés, aucun contenu propre à
  l'app qui justifie davantage ; cohérent avec la règle du serveur (compte personnel à partir de
  13 ans, IA désactivée par défaut et galerie fermée avant 16 ans).
* **Alternative : 16+** (surclassement manuel, « âge plus élevé ») si l'équipe veut aligner la note
  sur l'âge de publication dans la galerie, ou si l'examen d'Apple juge la modération insuffisante.
  Inconvénient : les 13–15 ans hors appareils gérés ne pourraient plus l'installer sous Temps d'écran.
* Les établissements qui déploient l'app à des moins de 13 ans le font par MDM sur des comptes gérés.
* Décision finale : `<À DÉCIDER>`.

Exigences liées au contenu généré (directive 1.2) à vérifier dans le build : filtrage du contenu
choquant, signalement (prévu : `POST /v1/gallery/{id}/report`), **blocage d'un utilisateur abusif par
l'utilisateur lui-même** (la spec 40 ne prévoit que le blocage par la modération : *manque probable*),
coordonnées de contact publiées (`<URL_ASSISTANCE>`).

## 8. Achats intégrés (abonnements)

Identifiants déjà codés dans l'app (`apps/dowze-note-ios/crates/dowze-note-ios-core/src/store_kit.rs`,
`PRODUCTS`) et dans `docs/BUILD.md`. Ils doivent rester identiques à `DOWZE_NOTE_APPLE_PRODUCTS` du serveur
(`produit=plan:période`).

| Identifiant produit | Type | Plan serveur | Période | Nom affiché fr / en | Prix |
|---|---|---|---|---|---|
| `ch.dowzenote.notes.monthly` | abonnement auto-renouvelable | `notes` | mensuelle | Dowze Note Notes (mensuel) / Dowze Note Notes (monthly) | `<À DÉCIDER>` |
| `ch.dowzenote.notes.yearly` | idem | `notes` | annuelle | Dowze Note Notes (annuel) / Dowze Note Notes (yearly) | `<À DÉCIDER>` |
| `ch.dowzenote.study.monthly` | idem | `study` | mensuelle | Dowze Note Étude (mensuel) / Dowze Note Study (monthly) | `<À DÉCIDER>` |
| `ch.dowzenote.study.yearly` | idem | `study` | annuelle | Dowze Note Étude (annuel) / Dowze Note Study (yearly) | `<À DÉCIDER>` |
| `ch.dowzenote.study_max.monthly` | idem | `study_max` | mensuelle | Dowze Note Étude Max (mensuel) / Dowze Note Study Max (monthly) | `<À DÉCIDER>` |
| `ch.dowzenote.study_max.yearly` | idem | `study_max` | annuelle | Dowze Note Étude Max (annuel) / Dowze Note Study Max (yearly) | `<À DÉCIDER>` |
| `ch.dowzenote.perpetual` *(option)* | non consommable | `perpetual` | `once` | Licence perpétuelle / Lifetime licence | `<À DÉCIDER>` — produit **non** présent dans `PRODUCTS` : à ajouter côté app si retenu |

* Groupe d'abonnements : **un seul groupe** (proposition « Dowze Note ») pour que l'utilisateur passe d'un
  niveau à l'autre ; ordre de niveau : Étude Max > Étude > Notes.
* Essais, offres d'introduction, codes d'offre : `<À DÉCIDER>` (l'app sait déjà ouvrir l'écran des
  codes d'offre).
* Valeur à poser sur le serveur, exemple **sans secret** :
  `DOWZE_NOTE_APPLE_PRODUCTS=ch.dowzenote.notes.monthly=notes:monthly,ch.dowzenote.notes.yearly=notes:yearly,ch.dowzenote.study.monthly=study:monthly,ch.dowzenote.study.yearly=study:yearly,ch.dowzenote.study_max.monthly=study_max:monthly,ch.dowzenote.study_max.yearly=study_max:yearly`
* Chaque produit doit avoir une capture d'écran de l'écran d'achat et une note de revue (exigée par
  App Store Connect à la première soumission d'un achat intégré).
* Dans l'app (directive 3.1.2) : titre, durée et prix de chaque abonnement visibles avant l'achat ;
  liens vers les conditions et la confidentialité sur l'écran d'achat ; bouton « Restaurer ».
* Paiement Stripe : **jamais proposé dans l'app iOS** (lien `dowze-note://billing` réservé au bureau et au
  web). Avec `PurchasesAllowed = false` (MDM), aucun bouton d'achat.

## 9. Conformité à l'exportation (chiffrement)

* **Réponse : `ITSAppUsesNonExemptEncryption = NO`** — déjà déclaré dans
  `apps/dowze-note-ios/resources/Info.plist` (et dans l'Info.plist dérivé pour Xcode), ce qui évite la
  question à chaque build TestFlight.
* Justification : l'app n'utilise le chiffrement que pour protéger ses échanges réseau (HTTPS et
  WebSocket sécurisé `wss://` vers le serveur Dowze Note, TLS par `rustls` ; `NSURLSession` pour le
  calendrier). Aucun algorithme propriétaire, aucune fonction de chiffrement offerte à l'utilisateur.
  Le chiffrement AES-256-GCM des jetons de calendrier est fait **sur le serveur**, pas dans l'app.
* Point à confirmer `<À DÉCIDER>` (juridique) : `rustls` est une implémentation TLS embarquée, et non
  celle du système. Elle reste du chiffrement standard limité à l'authentification et à la protection
  des communications, ce qui correspond à l'exemption ; le faire valider une fois, ainsi que l'absence
  d'obligation de déclaration française (ANSSI) pour cette distribution.
* À revoir si l'on ajoute des **dossiers verrouillés chiffrés** (clé MDM `LockedFoldersAllowed`
  prévue) : un chiffrement de données au repos propre à l'app peut changer la réponse.

## 10. Notes pour l'examen (App Review Information)

Contact : `<NOM_CONTACT_REVIEW>`, `<TELEPHONE_REVIEW>`, `<EMAIL_REVIEW>`.
Compte de démonstration : **identifiant** `<REVIEWER_EMAIL>`, **mot de passe** `<REVIEWER_PASSWORD>`
(conservés dans le gestionnaire de mots de passe de l'équipe, coffre `<COFFRE_PUBLICATION>` ; jamais
dans le dépôt). Création : [`checklist-release.md`](checklist-release.md) §6.

<!-- count:as_review_en max=4000 -->
```text
Dowze Note is a note-taking app for handwriting, PDF annotation and audio recording synced to notes.

SIGN-IN
Use the demo account below (email + password). It has an active paid plan so every feature can be tested without a purchase. Other sign-in options: email link, Sign in with Apple, Google, Microsoft, and organization SSO.
Email: <REVIEWER_EMAIL>
Password: <REVIEWER_PASSWORD>

WHAT TO TRY
1. Library > "+" > New note. Write with Apple Pencil (or a finger after enabling Settings > Draw with finger).
2. Tap the microphone in the note toolbar to record; write while recording; stop, then tap any handwriting to jump playback to that moment. Background audio (UIBackgroundModes: audio) keeps a lecture recording running when the screen locks.
3. Study panel (sparkle icon): summary, quiz and flashcards. These AI features are optional, require a network connection and are processed by our server using Anthropic's models. The user is informed before first use. They are off by default for users who declare an age under 16, and organizations can disable them.
4. Account: Settings > Account > <CHEMIN_SUPPRESSION_COMPTE> deletes the account (30-day grace period, then full erasure). Settings > Account > <CHEMIN_EXPORT> exports all data.

PURCHASES
Auto-renewable subscriptions are sold only through In-App Purchase. Receipts are verified by our server with the App Store Server API; sandbox purchases are accepted for review.

COMMUNITY GALLERY
Users aged 16+ can publish notes to a public gallery. Every item can be reported (… > Report); reports are reviewed by our moderation team within <DELAI_MODERATION>. Moderation contact: <EMAIL_MODERATION>.

PERMISSIONS
Microphone: recording lectures and meetings. Camera: scanning documents. Photos: inserting images, saving exported pages. Notifications: class reminders from a connected calendar. Local network: optional self-hosted Dowze Note server.

No ads, no third-party analytics or tracking SDKs.
```
Longueur : 1949 / 4 000.

<!-- count:as_review_fr max=4000 -->
```text
Dowze Note est une app de prise de notes : écriture manuscrite, annotation de PDF et enregistrement audio synchronisé avec les notes.

CONNEXION
Utilisez le compte de démonstration ci-dessous (e-mail + mot de passe). Il dispose d'une offre payante active : toutes les fonctions peuvent être testées sans achat. Autres moyens de connexion : lien par e-mail, Se connecter avec Apple, Google, Microsoft, authentification unique d'une organisation.
E-mail : <REVIEWER_EMAIL>
Mot de passe : <REVIEWER_PASSWORD>

À ESSAYER
1. Bibliothèque > « + » > Nouvelle note. Écrivez à l'Apple Pencil (ou au doigt après Réglages > Dessiner au doigt).
2. Touchez le micro de la barre de la note pour enregistrer ; écrivez pendant l'enregistrement ; arrêtez, puis touchez une écriture pour reprendre la lecture à cet instant. L'audio en arrière-plan (UIBackgroundModes : audio) poursuit l'enregistrement d'un cours écran verrouillé.
3. Panneau Étude (icône étincelle) : synthèse, quiz, fiches. Ces fonctions d'IA sont facultatives, demandent une connexion et sont traitées par notre serveur avec les modèles d'Anthropic. L'utilisateur en est informé avant la première utilisation. Elles sont désactivées par défaut pour les utilisateurs qui déclarent moins de 16 ans et peuvent être coupées par une organisation.
4. Compte : Réglages > Compte > <CHEMIN_SUPPRESSION_COMPTE> supprime le compte (30 jours de grâce, puis effacement complet). Réglages > Compte > <CHEMIN_EXPORT> exporte toutes les données.

ACHATS
Les abonnements auto-renouvelables sont vendus uniquement par l'achat intégré. Notre serveur vérifie les transactions avec l'App Store Server API ; les achats Sandbox sont acceptés pour l'examen.

GALERIE COMMUNAUTAIRE
Les utilisateurs de 16 ans et plus peuvent publier des notes dans une galerie publique. Chaque publication peut être signalée (… > Signaler) ; la modération traite les signalements sous <DELAI_MODERATION>. Contact : <EMAIL_MODERATION>.

AUTORISATIONS
Micro : enregistrer cours et réunions. Appareil photo : numériser des documents. Photos : insérer des images, enregistrer des pages exportées. Notifications : rappels de cours d'un calendrier connecté. Réseau local : serveur Dowze Note auto-hébergé, facultatif.

Aucune publicité, aucun SDK d'analyse ou de pistage tiers.
```
Longueur : 2271 / 4 000. **Saisir la version anglaise** dans App Store Connect (l'équipe
d'examen lit l'anglais) ; la version française sert de référence interne.

Avant d'envoyer : retirer les paragraphes qui ne correspondent pas au build (galerie, chemin réel de
suppression du compte), et vérifier que l'écran d'information sur l'IA existe (voir §11).

## 11. Exigences d'Apple à vérifier dans le build (constatées en lecture)

| Exigence | État constaté | Action |
|---|---|---|
| **Connexion avec Apple** (directive 4.8) : l'app propose Google et Microsoft, elle doit donc offrir une option équivalente respectueuse de la vie privée ; Se connecter avec Apple la satisfait | serveur prêt (`DOWZE_NOTE_OIDC_APPLE_*`) ; **aucun écran de connexion dans l'app iOS** (seule une adresse de serveur et un jeton dans Réglages › Synchronisation) ; droit `com.apple.developer.applesignin` **absent** de `resources/DowzeNote.entitlements` ; le README iOS indique « Sign in with Apple viendra en phase 3 » | bloquant : écran de connexion ; bouton natif (`ASAuthorizationAppleIDProvider`, droit à ajouter et capacité à activer sur l'App ID) ou parcours web `ASWebAuthenticationSession` (Services ID Apple) |
| **Suppression du compte dans l'app** (5.1.1(v)) | serveur : `DELETE /v1/me` (grâce de 30 jours) ; **aucun écran dans l'app iOS** | bloquant : écran Réglages › Compte |
| **Révocation des jetons Apple** à la suppression d'un compte créé avec Se connecter avec Apple | aucun appel à `https://appleid.apple.com/auth/revoke` trouvé dans `server/src` | à ajouter côté serveur avant la sortie |
| **Partage de données avec une IA tierce** (5.1.2(i) : informer et obtenir l'accord explicite avant d'envoyer des données personnelles à une IA tierce) | aucun écran de consentement « IA / Anthropic » trouvé dans `nb-app` (seul le consentement MCP existe) | écran d'information et d'accord avant la 1re utilisation de l'IA |
| Contenu généré (1.2) | signalement côté serveur ; blocage par l'utilisateur non prévu | voir §7.3 |
| Texte d'autorisation **reconnaissance vocale** | `NSSpeechRecognitionUsageDescription` déclaré alors que la transcription passe par whisper.cpp (`nb-transcribe`) | retirer la clé si `SFSpeechRecognizer` n'est pas utilisé |
| **Manifeste de confidentialité** `PrivacyInfo.xcprivacy` | **absent** de `apps/dowze-note-ios` | à créer (voir [`checklist-release.md`](checklist-release.md) §3) |
| Achats Sandbox pendant l'examen | serveur : repli Sandbox si `DOWZE_NOTE_APPLE_ENVIRONMENTS` contient `Sandbox` | poser la variable en production |
| `NSAllowsLocalNetworking` | justifié par le serveur auto-hébergé | expliqué dans les notes (§10) |
