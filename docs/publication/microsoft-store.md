# Microsoft Store (Partner Center) — fiche de Dowze Note pour Windows

> **Brouillon.** Paquet visé : MSIX produit par `apps/dowze-note-desktop/packaging/windows/package.ps1`
> d'après `windows/AppxManifest.xml` (application Win32 « full trust » empaquetée). **Le script n'a
> jamais été exécuté** (pas de machine Windows, cf. `packaging/README.md` « Ce qui a été essayé ») :
> toute la fiche suppose un premier MSIX validé (voir [`checklist-release.md`](checklist-release.md) §4).
> Données collectées : [`../conformite/politique-confidentialite.md`](../conformite/politique-confidentialite.md).
> Longueurs mesurées par script.

## 0. Identité du paquet (Partner Center → Gestion des produits → Identité du produit)

| Élément du manifeste | Valeur dans le dépôt | Valeur à poser |
|---|---|---|
| `Identity/@Name` | `$IDENTITY$`, défaut `DowzeNote.DowzeNote` (`DOWZE_NOTE_MSIX_IDENTITY`) | `<MSIX_IDENTITY_NAME>` (« Package/Identity/Name » donné par Partner Center après réservation du nom) |
| `Identity/@Publisher` | `$PUBLISHER$`, défaut `CN=Dowze Note Dev` (`DOWZE_NOTE_MSIX_PUBLISHER`) | `<MSIX_PUBLISHER>` (« CN=XXXXXXXX-XXXX-… » de Partner Center) |
| `Properties/PublisherDisplayName` | `Dowze Note` (en dur) | doit être **identique** au nom d'éditeur du compte Partner Center (`<NOM_EDITEUR_PARTNER_CENTER>`) |
| `Properties/DisplayName` | `Dowze Note` | nom réservé (§1) |
| `Version` | `$VERSION$` | `X.Y.Z.0` (le 4e nombre doit être 0 pour le Store) |
| `ProcessorArchitecture` | `$ARCH$` (`x64` ou `arm64`) | soumettre les deux paquets, ou un `.msixbundle` (`<À DÉCIDER>`) |
| `TargetDeviceFamily` | `Windows.Desktop`, min `10.0.17763.0`, testé `10.0.26100.0` | inchangé |
| Langues de ressources | `fr-FR`, `en-US` | fiches en fr-FR et en-US |
| Capacités | `internetClient`, `microphone`, `rescap:runFullTrust` | `runFullTrust` est restreinte → justification §8 |
| Extensions | protocole `dowze-note:`, association `.ntb`, ouverture `.pdf`, `StartupTask` désactivée | — |

Les mises à jour du paquet Store passent par le Store, pas par Velopack (déjà prévu par le script).

## 1. Nom du produit

```text
Dowze Note
```
À réserver dans Partner Center (`<À DÉCIDER>` si déjà pris : « Dowze Note – Notes manuscrites » /
« Dowze Note – Handwritten Notes », 25 caractères chacun).

## 2. Description courte

Affichée en tête de fiche sur certaines vues. Garder court.

<!-- count:ms_short_fr max=1000 -->
```text
Écrivez à la main ou au clavier, annotez vos PDF et enregistrez vos cours et réunions : l'audio reste relié à vos notes. Révisez avec des fiches et des outils d'étude facultatifs.
```
fr-FR : 179 caractères.

<!-- count:ms_short_en max=1000 -->
```text
Write by hand or type, mark up PDFs and record lectures and meetings: the audio stays linked to your notes. Review with flashcards and optional study tools.
```
en-US : 156 caractères.

## 3. Description (10 000 caractères max)

Spécificités du bureau reprises du README de `dowze-note-desktop` : onglets, fenêtres multiples, vue
partagée, présentation sur un second écran, impression, raccourcis. **Pression du stylet sous Windows**
(`WM_POINTER`) vérifiée seulement à la compilation : à confirmer sur une tablette Windows avant
soumission. Retirer la ligne transcription si la fonction `transcribe` n'est pas active dans le build
(la capture `44-audio-transcription.png` la montre « indisponible dans cette version »).

<!-- count:ms_desc_fr max=10000 -->
```text
Dowze Note est un carnet numérique pour écrire à la main, annoter vos documents et garder le fil de ce qui s'est dit en cours ou en réunion.

Écrire comme sur le papier
Stylos sensibles à la pression et à l'inclinaison sur les stylets compatibles, crayon, surligneur, gomme au trait ou partielle, lasso, formes nettes, règle et loupe. Ajoutez du texte mis en forme, des tableaux, des formules mathématiques, des images et des autocollants, sur des papiers ligné, quadrillé, pointé, Cornell ou à partir de modèles de page.

Annoter vos documents
Importez un PDF ou des images et écrivez directement dessus. Exportez en PDF, en images, en Markdown, en RTF ou en texte, imprimez, ou sauvegardez toute votre bibliothèque dans une archive.

L'audio relié à votre écriture
Enregistrez un cours ou une réunion pendant que vous prenez des notes. Cliquez sur un passage écrit : la lecture reprend à l'instant où vous l'avez noté, et l'encre réapparaît au rythme de l'enregistrement. Transcrivez vos enregistrements pour les relire et les rechercher.

Pensé pour l'ordinateur
Onglets, plusieurs fenêtres, deux notes côte à côte, mode concentration, présentation sur un second écran avec pointeur laser, raccourcis clavier et barre d'outils déplaçable.

Réviser
Fiches de révision avec échéances, à créer ou à importer (CSV, TXT, .apkg). Outils d'étude facultatifs fondés sur l'IA : synthèses, quiz, fiches générées à partir de vos notes et discussion avec vos notes.

Synchroniser et partager
Un compte Dowze Note synchronise vos notes entre Windows, Mac, Linux, iPad, iPhone et le web. Partage par lien, écriture à plusieurs en direct, commentaires et calendrier Google, Microsoft ou ICS pour ne rater aucun cours.

Votre vie privée
Aucune publicité, aucun outil d'analyse tiers : seulement une télémétrie anonyme. Les fonctions d'IA sont facultatives ; elles passent par notre serveur, qui s'appuie sur les modèles d'Anthropic, et sont désactivées par défaut pour les moins de 16 ans. Exportez vos données ou supprimez votre compte depuis l'app.

Écoles et entreprises
Licences en volume, authentification unique et stratégies de groupe (ADMX) pour choisir les fonctions disponibles.

Dowze Note est gratuit avec un nombre limité de notes ; les abonnements débloquent les notes illimitées et des quotas plus larges pour la transcription et l'étude.
```
fr-FR : 2325 / 10 000.

<!-- count:ms_desc_en max=10000 -->
```text
Dowze Note is a digital notebook for writing by hand, marking up your documents and keeping track of what was said in class or in a meeting.

Write the way you do on paper
Pens that respond to pressure and tilt on supported styluses, pencil, highlighter, stroke or partial eraser, lasso, clean shapes, ruler and magnifier. Add formatted text, tables, math formulas, images and stickers on ruled, grid, dotted or Cornell paper, or start from a page template.

Mark up your documents
Import a PDF or images and write right on them. Export to PDF, images, Markdown, RTF or plain text, print, or back up your whole library to a single archive.

Audio that follows your handwriting
Record a lecture or a meeting while you take notes. Click a passage you wrote: playback jumps to the moment you wrote it, and your ink reappears in step with the recording. Transcribe your recordings to read them back and search them.

Built for the desktop
Tabs, multiple windows, two notes side by side, focus mode, presenting on a second display with a laser pointer, keyboard shortcuts and a movable toolbar.

Study
Flashcards with review scheduling, written by you or imported (CSV, TXT, .apkg). Optional AI study tools: summaries, quizzes, flashcards generated from your notes, and a chat with your notes.

Sync and share
One Dowze Note account syncs your notes across Windows, Mac, Linux, iPad, iPhone and the web. Share by link, write together in real time, leave comments, and connect a Google, Microsoft or ICS calendar so you never miss a class.

Your privacy
No ads, no third-party analytics: only anonymous telemetry. AI features are optional; they run through our server, which uses Anthropic's models, and are off by default for users under 16. Export your data or delete your account from within the app.

Schools and businesses
Volume licenses, single sign-on and Group Policy templates (ADMX) to choose which features are available.

Dowze Note is free with a limited number of notes; subscriptions unlock unlimited notes and higher limits for transcription and study tools.
```
en-US : 2054 / 10 000.

## 4. Fonctionnalités (20 au plus, 200 caractères chacune)

| # | fr-FR | en-US |
|---|---|---|
| 1 | Écriture au stylet sensible à la pression et à l'inclinaison | Pressure- and tilt-sensitive pen input |
| 2 | Stylos, crayon, surligneur, gomme au trait ou partielle | Pens, pencil, highlighter, stroke or partial eraser |
| 3 | Lasso : déplacer, recolorer, grouper, verrouiller | Lasso: move, recolor, group, lock |
| 4 | Formes nettes, règle, loupe, pointeur laser | Clean shapes, ruler, magnifier, laser pointer |
| 5 | Texte mis en forme, tableaux et formules mathématiques | Formatted text, tables and math formulas |
| 6 | Annotation de PDF et d'images | Annotate PDFs and images |
| 7 | Papiers et modèles de page (semaine, Cornell, storyboard…) | Papers and page templates (week, Cornell, storyboard…) |
| 8 | Enregistrement audio relié à l'écriture | Audio recording linked to your handwriting |
| 9 | Relecture synchronisée : cliquez l'encre pour réécouter | Synced playback: click your ink to hear that moment |
| 10 | Transcription des enregistrements | Transcription of recordings |
| 11 | Fiches de révision avec échéances, import CSV / TXT / .apkg | Flashcards with review scheduling, CSV / TXT / .apkg import |
| 12 | Outils d'étude facultatifs par IA : synthèses, quiz, discussion | Optional AI study tools: summaries, quizzes, chat |
| 13 | Recherche plein texte dans vos notes | Full-text search across your notes |
| 14 | Onglets, plusieurs fenêtres, vue partagée | Tabs, multiple windows, split view |
| 15 | Présentation sur un second écran | Present on a second display |
| 16 | Exports PDF, images, Markdown, RTF, texte ; impression | Export to PDF, images, Markdown, RTF, text; printing |
| 17 | Synchronisation entre Windows, Mac, Linux, iPad, iPhone et web | Sync across Windows, Mac, Linux, iPad, iPhone and web |
| 18 | Partage par lien, collaboration en direct, commentaires | Link sharing, live collaboration, comments |
| 19 | Rappels de cours depuis Google, Microsoft ou ICS | Class reminders from Google, Microsoft or ICS calendars |
| 20 | Sans publicité ; stratégies de groupe pour les organisations | No ads; Group Policy support for organizations |

Longueur maximale mesurée : 63 caractères (limite 200).

## 5. Termes de recherche (7 au plus)

| fr-FR | en-US |
|---|---|
| prise de notes | note taking |
| notes manuscrites | handwritten notes |
| annoter PDF | PDF annotation |
| stylet | stylus |
| enregistrement de cours | lecture recording |
| fiches de révision | flashcards |
| carnet numérique | digital notebook |

Mesures : 23 caractères au plus par terme (limite 30) ; 16 mots
(fr) et 12 mots (en) au total (limite 21 mots par langue).

## 6. Catégorie et classification

| Champ | Valeur |
|---|---|
| Catégorie | **Productivité** (`<À DÉCIDER>` ; alternative : Éducation) |
| Classification par âge | questionnaire **IARC** dans Partner Center : mêmes réponses que pour Google Play ([`play-store.md`](play-store.md) §5) — interactions entre utilisateurs : oui ; partage d'informations : oui ; achats numériques : oui ; navigateur sans restriction : non ; aucun contenu violent, sexuel, etc. |
| Public | 13 ans et plus pour un compte personnel ; moins de 13 ans uniquement par comptes d'établissement |

## 7. Propriétés et URL

| Champ | Valeur |
|---|---|
| Politique de confidentialité | `<URL_CONFIDENTIALITE>` (obligatoire : l'app utilise le réseau et des comptes) |
| Site web | `<URL_MARKETING>` |
| Contact du support | `<URL_ASSISTANCE>` / `<EMAIL_ASSISTANCE>` |
| Copyright | « © 2026 Dowze Note » (repris de `apps/dowze-note/Dioxus.toml` ; `<À DÉCIDER>` : raison sociale exacte) |
| Configuration matérielle | entrées : souris, clavier, tactile, stylet (recommandé) ; micro : facultatif (enregistrement) ; GPU compatible DirectX 12 / Vulkan pour wgpu (`<À DÉCIDER>` : valeur minimale après essais) |
| Achats | abonnements **par notre propre paiement (Stripe)** depuis l'app de bureau. Les règles du Microsoft Store autorisent un système de paiement tiers pour les applications qui ne sont pas des jeux : **à confirmer** dans la version des règles en vigueur au moment de la soumission. Déclarer « gratuit » comme prix de base. |

## 8. Notes pour la certification

<!-- count:ms_cert_en max=2000 -->
```text
Dowze Note is a packaged Win32 desktop app (full trust). runFullTrust is required because the app is a native Win32 executable (dowze-note.exe, Rust) packaged with the Desktop Bridge; it does not use any other restricted capability. The microphone capability is used only to record lectures and meetings when the user presses Record. In-app updates are disabled in the Store package: updates come from the Store.
Test account (email + password): <REVIEWER_EMAIL> / <REVIEWER_PASSWORD>. The account has an active paid plan, so no purchase is needed. AI study tools (sparkle button in a note) need a network connection and are processed by our server using Anthropic's models.
Subscriptions are sold through our own payment provider (Stripe) in the system browser; Dowze Note is not a game.
No ads, no third-party analytics.
```
Longueur : 807 caractères.

## 9. Ressources graphiques

Voir [`captures.md`](captures.md) §4 (captures 16:9 ou 16:10, logos de fiche). Le logo du paquet vient
de `apps/dowze-note/icons/` (copié par `package.ps1` en `Square44x44Logo`, `Square150x150Logo`,
`StoreLogo`) : prévoir aussi les tailles à échelle (`.scale-200`, etc.) recommandées par le kit de
certification (WACK), sinon avertissement.
