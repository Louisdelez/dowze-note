# Dowze Note pour ordinateur (macOS, Windows, Linux)

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Coquille **Slint 1.18** (moteur **Skia sur wgpu**) au-dessus de `engine/crates/nb-app`, selon
`docs/adr/ADR-001-interface.md`. Le canevas est `nb-render` (tuiles, couche en direct,
superpositions, dispositions, vignettes) dessiné dans une texture wgpu partagée avec Slint
(`slint::Image::try_from(wgpu::Texture)`). Design original « Dowze Note » (neutres papier chaud,
accent sarcelle), icônes Lucide (ISC, `assets/icons/LICENSE-lucide.txt`).

Espace de travail cargo autonome ; dépend des crates du moteur par chemin.

## Lancer

```sh
cd ~/Desktop/Notability-Rust/apps/dowze-note-desktop
export CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-app
cargo run --release                         # base SQLite : ~/Library/Application Support/Dowze Note/dowze-note.sqlite
cargo run --release -- --memory --demo      # bibliothèque de démonstration en mémoire
cargo run --release -- --db /tmp/essai.sqlite
cargo run --release -- --shots /tmp/captures   # parcours scripté des écrans, captures PNG
cargo run --release -- --exit-after-first-frame
DOWZE_NOTE_RENDERER=femtovg-wgpu cargo run       # autre moteur Slint (comparaison)
DOWZE_NOTE_AUDIO_SYNTHETIC=1 cargo run          # audio sans micro (voix synthétique, lecteur manuel)
```

Premier lancement : `skia-bindings` télécharge les binaires Skia précompilés.

### pdfium

Le rendu PDF natif utilise pdfium (bibliothèque dynamique) ; sans elle, `nb-pdf` se replie sur
hayro (100 % Rust). Recherche, dans l'ordre :

1. variable `PDFIUM_DYNAMIC_LIB_PATH` (fichier ou dossier) ;
2. `DowzeNote.app/Contents/Frameworks/libpdfium.dylib` (paquet macOS : copier la bibliothèque dans
   `Contents/Frameworks` et la signer avec l'application) ; à côté de `dowze-note.exe` sous Windows
   (`pdfium.dll`) ; `lib/libpdfium.so` à côté de l'exécutable sous Linux ;
3. en développement : `engine/crates/nb-pdf/vendor/pdfium/mac-x64/lib` (posée automatiquement
   par `main.rs` si elle existe).

Les autres plateformes récupèrent pdfium avec `engine/crates/nb-pdf/scripts/fetch-pdfium.sh`
(job CI `dowze-note-desktop`).

## Écrans P0

| Écran (spec) | Réalisé | Écarts |
|---|---|---|
| 04 Bibliothèque | barre latérale (collections, séparateurs, sujets, dossiers imbriqués, compteurs, dépliage persisté, nouveau dossier en renommage immédiat, double-clic = renommer), grille / liste, tri (nom, modification, création, ordre), recherche (dossiers puis notes, 5 recherches récentes), favoris, récentes (10), non classées, supprimées récemment (jours restants, récupérer, purger, vider), glisser une note (ou la sélection) sur un dossier, glisser un dossier avant / dans / après un autre, sélection multiple (dupliquer, favori, déplacer, exporter, supprimer, tout sélectionner), « Nouveau » (clic droit : note, tableau blanc, note depuis un modèle, importer), **menu au survol** (bouton « ⋯ » après 400 ms ; le clic droit reste), **fichiers déposés** sur la fenêtre importés (PDF, `.ntb` ; les images forment une note, une page par image) | pas de bibliothèques partagées (phase 3) ; pas d'onglet Chat |
| 05 Menu d'une note | ouvrir, nouvelle fenêtre, renommer, dupliquer, favori, déplacer vers…, exporter (PDF, .ntb), supprimer / supprimer définitivement | pas de couverture ni d'historique de versions (phases 2–3) |
| 06 Menu d'un dossier | renommer, modifier (palette 14 × 5 ou émoji, l'un remplace l'autre), insérer un dossier / sujet (≤ 6 niveaux), supprimer avec décompte récursif | pas de verrou (iCloud), pas de tri des dossiers |
| 08 Nouvelle note | ⌘N, bouton, tableau blanc ; papier et format par défaut des réglages ; titre daté en option | pas de barre papier en bas de la note vide |
| 10 Éditeur | retour, titre éditable (200 car.), annuler / rétablir, gestionnaire de pages, vue partagée de deux notes, options ⋯, statistiques de rendu, navigateur de pages (2,5 s), barre de zoom (crans, menu, ⌘+ ⌘− ⌘0, ⌘ + molette), défilement (molette, flèches 50 px, Page↑/↓), dispositions paginée / sans pages / tableau blanc avec confirmation et toast, bandeau « hors des pages », menu contextuel du canevas (coller, annuler, rétablir, zoom, tout sélectionner, supprimer la page) | rechercher dans la note, impression, mode concentration, minuteur : non faits |
| 11 Boîte à outils | déplaçable (poignée) et ancrée en haut / bas / gauche / droite, outils de la spec iPad, plateau de styles favoris, personnalisation (glisser pour réordonner, dupliquer, masquer / réafficher, OK / Annuler), raccourcis ⌘1…⌘9 et lettres, règle / loupe en bascule, **chevron « autres outils »** quand la barre ne tient pas (fenêtre étroite, ancrage latéral), masquée en mode concentration | — |
| 12 Popover stylo / surligneur | styles (pression, fixe, tirets, points), 7 couleurs récentes, palette compacte 16, grille 14 × 5, HEX, 14 crans, stabilisation (4 niveaux), aperçu, « Ajouter au plateau » ; règle « stylo seulement si le stylo est actif, sinon surligneur » ; **roue chromatique** (teinte / saturation + luminosité, dessin propre à Dowze Note) et **pipette** (clic dans la page : pixel relu sur le GPU) | — |
| 13 Gomme | trait entier (aperçu pâli) ou partielle exacte, 12 tailles | pas de « gomme : retour automatique » |
| 14 Sélection | lasso libre ou rectangle (encre, formes, images, texte, graphes), déplacement (une étape), barre : couper, copier, dupliquer, supprimer, grouper / dégrouper, premier plan / arrière-plan, verrouiller (clic droit sur la page : déverrouiller), recolorer ; **Convertir** : en texte, en LaTeX (modèle Pix2Text téléchargé sur demande, 120 Mo, dialogue avec progression), en graphe (éditeur prérempli) | pas de poignées de redimensionnement / rotation libre (quart de tour pour images et graphes) |
| 37 Éditeur de graphe | Insérer ▸ Graphe… ou Convertir en graphe : deux fonctions, bornes automatiques ou imposées, graduations en π, quadrillage, points remarquables, courbes seules, étiquettes des axes, aperçu en direct (tracé de `nb-plot`), « Placer » ; graphe sélectionné : Modifier, Pivoter | pas de tableau de valeurs |
| 15 Formes | ligne, rectangle, ellipse, triangle, étoile, losange, polygone 5–8, flèche (non mémorisée), remplissage, tracer puis maintenir → forme parfaite | pas de connecteurs |
| 16 Texte | outil Texte → zone de texte ; **texte riche pendant l'édition** : texte, curseur, sélection et composition IME dessinés par `nb-text` dans le canevas (un champ Slint invisible posé sur le curseur ne sert que de source clavier / IME) ; double / triple clic → mot / paragraphe ; barre de mise en forme (gras, italique, souligné, barré, lien, listes, cases, tailles, couleurs, état de la sélection) ; Markdown (`#`, `-`, `1.`, `[]`…) ; menu « / » au curseur (flèches, Entrée) ; liens (⌘K ou 🔗, ⌘ + clic pour ouvrir — http, https, mailto seulement) ; presse-papiers système texte + HTML ; **rechercher / remplacer** dans la note (⌘F : occurrences surlignées, suivante / précédente, remplacer, tout remplacer, casse, mot entier) ; **tableaux** (Insérer ▸ Tableau…, Tab entre cellules, lignes / colonnes / en-tête depuis la barre) ; **formules** (Insérer ▸ Formule…, source LaTeX avec aperçu direct sur la page, Typst) ; **corps de la note** en disposition sans pages (pleine largeur, en haut de la colonne) | pas de poignées de taille des zones et des colonnes ; curseur sans clignotement ; corps non édité en disposition paginée ; émojis : petite table intégrée |
| 19 Options de la note | papier et format (page ou toutes), dispositions, exporter, réglages | pas d'infos de la note ni de partage |
| 04 Recherche (bibliothèque) | **plein texte par `nb-search`** (titres, texte tapé, corps, tableaux ; accents et casse ignorés, préfixe, fautes de frappe), notes classées par pertinence, **extrait surligné** sous chaque note (origine « Texte », « PDF »…), ouvrir une note trouvée reprend la requête dans ⌘F (termes surlignés, première occurrence affichée) ; index tenu à jour à chaque modification (locale ou d'une autre fenêtre), persisté au repos, notes non indexées traitées au repos | texte des PDF, écriture et transcriptions pas encore extraits |
| 51 Cartes d'étude | bouton « Cartes » de la barre : panneau des paquets (nouvelles / en apprentissage / à réviser), cartes du paquet (ajouter, supprimer), **séance de révision** (recto, « Afficher la réponse », À revoir / Difficile / Bien / Facile avec l'échéance de chaque bouton, progression), **import** TXT / CSV / Anki `.apkg` (limite de 3 000 cartes), **export CSV** | pas d'édition en ligne d'une carte ni de cartes manuscrites |
| 22 / 54 Synchronisation | **indicateur** dans la barre (« Local » tant qu'aucun serveur ; en ligne, hors ligne, modifications en attente), Réglages ▸ **Synchronisation** (adresse du serveur, jeton, statut, ops en attente, pairs présents, dernière erreur ; **désactivée par défaut**), **bandeau lecture seule** si l'accès à la note est retiré | serveur à venir (phase 3), `ws://` seulement |
| 21 Export, impression | PDF (krilla, pages PDF vectorielles, texte réel, images), `.ntb`, **Markdown, RTF, texte brut** (couche texte, `nb-ntb`), **pages en images PNG / JPEG** rendues par `nb-render` (crochet `PageRenderer`, note ouverte ; sinon rendu du PDF exporté), **images importées en pages** (Importer… ou Insérer : une page par image), **archive de la bibliothèque** (Fichier ou Réglages ▸ Bibliothèque : exporter / restaurer), **impression** ⌘P (macOS : panneau d'impression natif PDFKit ; Windows : verbe « print » ; Linux : visionneuse) | réglages d'impression propres à Dowze Note (pages, annotations) : non |
| 09 Modèles | catalogue de 12 modèles **dessinés par Dowze Note** (semaine, journée, tâches, mois, Cornell, frise, portées, tablature, millimétré, points, hexagones, storyboard), portrait / paysage, aperçus rendus ; nouvelle note depuis un modèle, page depuis un modèle (Insérer) | pas de modèles importés par l'utilisateur |
| 17 Insertion | Insérer : PDF, page vierge, image, **image en encre** (photo ou scan vectorisé en traits), **page depuis un modèle**, **autocollant** ; image sélectionnée → « Convertir en encre » ; sélection → « Enregistrer comme autocollant » (vignette rendue, carnet persisté) | — |
| 26 Audio | **un seul service audio** (nb-audio par nb-app) partagé par les fenêtres ; barre supérieure : Lecture / Pause, **frise** (un segment par enregistrement, bulle « Enregistrement N », glisser, valeur accessible « pos sur total »), **Enregistrer** / Arrêter avec minuteur et vumètre (4 barres), pause / reprise ; panneau « Enregistrements » : −10 s / +10 s, vitesses 0,7× à 2×, amplification de la voix, égaliseur 5 bandes, micro, liste (lire, renommer au double clic, monter / descendre, rogner début / fin, scinder à la position, supprimer, fusionner, exporter OGG / WAV / M4A) ; rideau du décompte 3-2-1 ; pilule « Enregistrement en cours dans « titre » » avec retour à la note ; **relecture synchronisée** sur le canevas (encre future atténuée ou masquée, trait en cours révélé) ; outil Main : toucher l'encre → lecture à l'instant écrit ; ⌘R, Espace, ⌘⇧← / ⌘⇧→ ; Nouvelle note avec enregistrement (⌘N, bouton de la bibliothèque), outil Micro ; toasts des incidents (clés de la spec) ; fermeture de la dernière fenêtre pendant une capture → confirmation, écriture en cours → refus ; suppression de la note qui enregistre refusée ; flux interrompus récupérés au démarrage ; macOS : **autorisation du micro demandée de façon asynchrone** avant le premier enregistrement | relecture sans effet sur les images et le texte ; Windows / Linux : capture cpal non vérifiée ici |
| 26 Audio de réunion | **sources** micro / son de l'ordinateur / les deux (bouton à côté d'Enregistrer, panneau, Réglages ▸ Audio et transcription ; mémorisées) ; **deux vumètres** (micro, ordinateur) dans la barre et le panneau pendant la capture ; mixage : gains micro / ordinateur, « J'utilise des écouteurs » (sans atténuation du micro ; sinon atténuation contre l'écho) ; **permission du son système** (accordée, refusée, jamais demandée, non vérifiable, indisponible) avec « Autoriser » et « Ouvrir les Réglages du système » (réglage exact de macOS) ; demande au choix d'une source système ; toast `errorRecordingNoSystemAudioTitle` (la capture continue au micro) | permission réelle et capture Core Audio non vérifiées ici (session sans écran ni son) |
| 27 Transcription | **whisper.cpp sur l'appareil** (fonction `transcribe` de nb-app) ; onglet Transcription du panneau audio : une section par enregistrement (Transcrire / Annuler / Relancer, état et avancement, langue détectée), **segments horodatés suivis pendant la relecture** (segment en cours surligné), clic → lecture au passage, recherche dans les transcriptions (clic → mot trouvé), copier tout ; **sous-titres en direct** sur le canevas pendant l'enregistrement (prise PCM de l'audio, ≈ 13 ms ; fichier Ogg en secours), texte rattaché au nouvel enregistrement puis remplacé par la transcription après coup ; **dialogue des modèles** (taille, rapide / équilibré / précis, téléchargement avec avancement, reprise, suppression) — modèles téléchargés au premier usage dans `<cache>/Dowze Note/whisper`, **jamais dans le paquet** ; **langue** (détection automatique par défaut, 100 langues) ; note ouverte depuis une recherche dont les termes sont dans une transcription → lecture placée sur le mot | le segment en cours n'est pas recentré automatiquement dans la liste ; intervenants non distingués |
| 39 Multi-notes | **onglets** des notes ouvertes (fermer, basculer, 12 au plus), **sélecteur de notes** ⌘K (récentes, filtre, ouvrir ici / à droite), vue partagée (intervertir, séparateur), plusieurs fenêtres synchronisées | pas de réordonnancement des onglets à la souris ; pas d'orientation haut / bas |
| 47 Présentation | fenêtre de présentation (plein écran sur un second moniteur s'il y en a un, sinon fenêtre déplaçable) : la page sans barres, encre et **laser** en direct ; recopie de la note de gauche (la seconde reste privée) ou de droite ; Échap arrête | vue « une page à la fois » non faite |
| Mode concentration | ⌘. ou bouton : barres, onglets et boîte à outils masqués ; Échap ou la pastille pour sortir | — |
| 32 Images | Insérer → Image… (PNG, JPEG, GIF, WebP) : bloc image au centre de la vue ; image seule sélectionnée : **rogner** (image entière atténuée, huit poignées, Terminer / Réinitialiser / Annuler, toucher hors de la zone = appliquer), pivoter d'un quart de tour, miroir horizontal / vertical | pas de glisser-déposer de fichiers image |
| 23 Gestionnaire de pages | pivoter une page (le contenu suit), vignettes **rendues du contenu** (encre, formes, texte, images, fonds PDF ; refaites au plus toutes les 800 ms quand la note change), aller à la page, ajouter, dupliquer, supprimer, monter / descendre, signet | pas de glisser-déposer des pages |
| 41 Réglages | apparence (thème), éditeur (formes, prédiction, souris, stabilisation, papier, format, titre daté), bibliothèque (vue, tri), supprimées récemment, à propos (`AboutSlint`, condition de la licence) | compte, offres, connexions : phases 3 et 6 |
| 46 Coquille Desktop | barre de menus native (Fichier : nouvelle note avec enregistrement ⌘N, nouvelle note, nouvelle fenêtre ⇧⌘N, importer ⌘O, exporter ⌘E, imprimer ⌘P, réglages ⌘,, fermer ⌘W ; Édition ; Affichage ; Aide), plusieurs fenêtres synchronisées par le serveur de stockage ; Affichage : changer de note ⌘K, mode concentration ⌘., présenter ; Windows : **Ctrl+Y** rétablit (en plus de Ctrl+Maj+Z) | Windows : Réglages et Quitter dans Fichier ; barre des menus, mises à jour : phase 5 |
| 49 Calendrier | bloc « À venir » (jour, pagination, badges, cloches, Rejoindre, Démarrer / Ouvrir / Enregistrer), états vides, connexion Google / Microsoft (navigateur + `dowze-note://calendar-connected`), lien ICS (lu par le serveur ou par le client), « Je n'ai pas de calendrier », événement ajouté à la main, « Mettre à jour les événements », cours et examens, carte de rappel (fenêtre au premier plan + notification, enregistrement de réunion), réunions du jour dans le menu de l'icône | `notify calendar_changed` non relayé par nb-sync (relecture toutes les 10 min) |
| 43 Abonnement | Réglages ▸ Abonnement (offre, échéance, jauges, portail Stripe, code, essai, actualiser), feuille d'incitation aux portes (notes, corbeille, discussion, Learn, YouTube, direct), paiement Stripe dans le navigateur + `dowze-note://billing/success`, activation, « Bienvenue dans … » | pas de comparatif complet des offres (page Tarifs du site) ; portes appliquées seulement avec un compte ; import de cartes non vérifié avant lecture du fichier (limite déjà appliquée par l'import) |
| 50 Import de syllabus | fichier PDF / texte, analyse par le serveur, échecs (réessayer, importer comme note), relecture modifiable (nom, séances, dates incluses), « Ajouter le cours » (dossier du cours) | pas de « Signaler un problème » |
| 54 Erreurs | modale d'erreur (import, export, ouverture), toasts | bannières réseau : phase 3 |

## IA : Étude, Discussion, apps d'IA (écrans 24, 25, 28, 53)

Logique dans `nb-app` (`learn`), interface dans `ui/learn.slint` et `src/learn_ui.rs`.

| Écran | Réalisé | Écarts |
|---|---|---|
| 24 Étude | bouton ✦ « Étude (IA) » de la barre (et Affichage ▸ Étude) : synthèse (courte / moyenne / longue, en flux, points clés, à faire, insérer en une étape d'annulation, copier en Markdown), quiz (création, séance, juste / faux, « Explique-moi », score, recommencer), fiches générées (écrites par le serveur dans les paquets de la note, arrivent par la synchronisation ; « Ouvrir les cartes d'étude »), badge d'usage, erreurs (serveur absent, hors ligne, contenu trop court, contexte insuffisant, quota, offre) | pas de mode plein écran, d'association ni de vrai / faux ; pas de plan des gros PDF |
| 25 Discussion | panneau de la note (« Cette note » / « Toute la bibliothèque ») et de la bibliothèque : fils (liste, reprise, suppression), réponse en flux, recherche dans les notes, sources citées, cartes d'autorisation des outils (ouvrir une note, démarrer un enregistrement, ouvrir l'étude exécutés par l'application ; lire / créer une note par le serveur), 4 images jointes, arrêt, renvoi, blocage au quota | pas de renommage de fil ni de glisser-déposer d'images sur le composeur ; pas de pouces |
| 28 Compléter mes notes | carte du panneau Étude et Options ▸ « Compléter mes notes (IA) » : erreur explicite sans transcription, insertion refusée si la note a changé (« Insérer quand même ») | pas de carte de découverte ni de toast « appliqué » avec Annuler (⌘Z annule) |
| 53 Consentement MCP | lien `dowze-note://mcp-consent?request_id=…` (argument au lancement ou Réglages ▸ IA et apps d'IA) : fenêtre « Connecter … à Dowze Note », droits fixes, écriture en option, ouverture de l'adresse de retour ; apps connectées et révocation dans les réglages | le nom de l'app vient du lien (`client=`), sinon « Une application d'IA » |
| Import | Fichier ▸ « Importer une vidéo YouTube… » (si l'offre le permet) et « Convertir un document Office (serveur)… » (si `GET /v1/conversions/capabilities` le dit) ; le PDF converti est inséré dans la note ouverte | — |

Les fonctions IA restent grisées ou expliquées tant que Réglages ▸ Synchronisation n'indique pas de
serveur.

## Commandes d'édition

Les actions de l'éditeur (outils, styles, sélection, pages, papier, disposition, images, zoom,
annuler) passent par `EditorController::apply(EditCommand)` de `nb-app` — le même chemin que
`AppCore::dispatch(Command::Edit { .. })` des coquilles Web et iPad (`edit()` et `style()` dans
`src/window.rs`) ; le texte (`src/text_ui.rs`) passe par les commandes `Text*`, `Find*`,
`InsertTable`, `TableOp`, `InsertMath`, `SetMathLatex`. Les icônes `assets/icons/dowze-note-*.svg` (verrou, rogner, pivoter, miroirs,
grouper, ordre) sont des dessins originaux de Dowze Note ; les autres viennent de Lucide (ISC).

## Entrées

* Les positions arrivent par la `TouchArea` de la page (Slint) ; la **pression, l'inclinaison et
  le type de pointeur** viennent d'un moniteur `NSEvent` (objc2) installé avant winit
  (`src/input.rs`), car le `PointerEvent` de Slint ne les transporte pas.
* Windows : `WM_POINTER` (sous-classement de la fenêtre winit, `src/input.rs`) donne pression,
  inclinaison et bout gomme ; vérifié à la compilation seulement (pas de machine Windows ici).
  Linux : souris seulement.
* **Bout gomme** du stylet (ou bouton du corps) : gomme le temps d'un trait, l'outil revient
  ensuite.
* **Pincement du trackpad** (macOS, `NSEventTypeMagnify`) : zoom autour du pointeur, dans le
  panneau survolé ; ⌘ + molette zoome aussi.
* Dates de la bibliothèque à l'heure locale (décalage lu au démarrage).

## Captures

`cargo run -- --shots <dossier>` remplit une bibliothèque de démonstration et enregistre 54
écrans. Les captures de référence de cette phase sont dans `captures/` :

| Fichier | Écran |
|---|---|
| `01-bibliotheque.png` | bibliothèque, grille, barre latérale (séparateur, sujets, dossiers imbriqués) |
| `02-liste-selection.png` | vue liste, sélection multiple et barre d'actions |
| `03-modifier-dossier.png` | modifier un dossier (palette 14 × 5 / émoji) |
| `04-supprimees.png` | supprimées récemment (jours restants, récupérer, vider) |
| `05-reglages.png` | réglages |
| `06-editeur.png` | éditeur, encre, surligneur sous l'encre, bloc image, boîte à outils |
| `06b-rognage.png` | rognage d'une image : image entière atténuée, poignées, barre d'actions |
| `07-popover-stylo.png` | popover stylo (styles, couleurs récentes, palette, HEX, épaisseurs, stabilisation) |
| `08-popover-gomme.png` | popover gomme |
| `09-formes.png` | formes (ellipse, étoile) et plateau |
| `10-selection.png` | lasso, poignées, barre de sélection (grouper, ordre, verrou, couleurs) |
| `11-gestionnaire-pages.png` | gestionnaire de pages : vignettes rendues du contenu, signet, A4 quadrillé |
| `12-papier.png` | choix du papier |
| `13-personnaliser.png` | personnalisation de la boîte à outils |
| `14-zoom.png` | zoom 200 % et menu des crans |
| `15-texte.png` | zone de texte **en cours d'édition** : texte riche (20 pt, gras bleu, lien), sélection dessinée par le canevas, barre de mise en forme (état gras) |
| `15a-texte-menu.png` | menu « / » ouvert au curseur, ligne active |
| `15b-texte-riche.png` | même zone hors édition |
| `16-vue-partagee-sombre.png` | vue partagée de deux notes, thème sombre |
| `17-tableau-blanc.png` | disposition tableau blanc |
| `18-a-propos.png` | à propos (`AboutSlint`) |
| `19-bibliotheque-vignettes.png` | vignettes rendues des notes ouvertes pendant le parcours |
| `20-menu-survol.png` | bouton « ⋯ » d'une carte après 400 ms de survol |
| `21-onglets-selecteur.png` | onglets des notes ouvertes et sélecteur de notes (⌘K) filtré |
| `22-concentration.png` | mode concentration (barres et boîte à outils masquées) |
| `23-roue-chromatique.png` | popover stylo : roue chromatique, luminosité, pipette |
| `24-autres-outils.png` | boîte à outils ancrée à gauche, chevron « autres outils » ouvert |
| `25-modeles.png` | catalogue des modèles de page (aperçus rendus) |
| `26-page-modele.png` | page Cornell ajoutée depuis le modèle |
| `27-autocollants.png` | autocollant enregistré depuis une sélection, sélecteur d'autocollants |
| `28-image-en-encre.png` | image vectorisée en traits d'encre |
| `29-presentation-presentateur.png` | présentateur : laser en cours, bouton Présenter actif |
| `30-presentation-ecran.png` | fenêtre de présentation (écran externe) : la page et le laser |
| `31-recherche.png` | rechercher / remplacer : occurrences surlignées sur deux zones, courante en orange |
| `32-tableau.png` | tableau 3 × 3 en édition (en-tête, Tab), barre avec les opérations de tableau |
| `33-formule.png` | formule LaTeX (Typst) et son popover d'édition à aperçu direct |
| `34-corps-sans-pages.png` | corps de la note en disposition sans pages : titre Markdown, paragraphe, puce, curseur |
| `35-recherche-extraits.png` | recherche plein texte (`nb-search`) : note trouvée par son corps, extrait avec le terme surligné |
| `36-reglages-synchro.png` | Réglages ▸ Synchronisation : désactivée par défaut, adresse, jeton, ops en attente |
| `37-cartes-paquet.png` | panneau des cartes d'étude : paquet, compteurs, cartes, ajout |
| `38-revision.png` | séance de révision : recto / verso, boutons avec l'échéance de chacun |
| `39-export-formats.png` | Exporter : PDF, `.ntb`, images, et Markdown / RTF / texte brut |
| `40-export-page-nb-render.png` | page exportée en PNG par `nb-render` (crochet `PageRenderer` de `nb-ntb`) |
| `41-audio-enregistrement.png` | enregistrement de réunion en cours (micro synthétique + son de l'ordinateur) : minuteur, deux vumètres, sous-titres en direct ; encre écrite pendant la capture |
| `41b-audio-sources-vumetres.png` | panneau pendant la capture : sources, permission du son système, vumètres micro / ordinateur, gains, écouteurs |
| `42-audio-panneau-relecture.png` | lecture au milieu de l'enregistrement : frise, panneau « Enregistrements » (sauts, vitesse, voix, égaliseur, micro, liste) ; l'encre écrite plus tard est atténuée |
| `43-audio-relecture-masquee.png` | relecture « encre à venir masquée » : seule l'encre déjà écrite à l'instant lu est visible |
| `44-audio-transcription.png` | onglet Transcription : langue, modèle, sous-titres, recherche, segments horodatés avec le segment en cours de lecture surligné (moteur de démonstration des captures) |
| `44b-modeles-transcription.png` | dialogue des modèles : taille, état, un téléchargement en cours (avancement simulé dans la capture) |
| `44c-reglages-audio.png` | Réglages ▸ Audio et transcription : sources, permission, mixage, langue, modèles |
| `45-selection-conversions.png` | menu de la sélection : « Convertir en texte », « Convertir en LaTeX », « Convertir en graphe » (fonction `recognize` active ; grisés avec une bulle d'aide quand elle est absente) |
| `46-ia-etude.png` | panneau Étude (IA) : synthèse (longueur, points clés, à faire, insérer, copier), quiz prêt, fiches ajoutées par le serveur (synchronisation), « Compléter mes notes », badge d'usage — faux serveur local |
| `47-ia-quiz.png` | quiz : réponse fausse marquée, bonne réponse cochée, explication et « Explique-moi » |
| `48-ia-discussion.png` | discussion sur la note : réponse en flux avec source citée, outil `open_note` en attente d'accord (Refuser / Autoriser) |
| `49-ia-consentement-mcp.png` | consentement d'une app d'IA (lien `dowze-note://mcp-consent`) : droits fixes, avertissement « non vérifiée », écriture en option |
| `50-ia-quota-epuise.png` | quota d'IA épuisé : badge rouge et carte d'erreur « Limite d'usage de l'IA atteinte » |
| `51-ia-youtube.png` | import d'une vidéo YouTube : note créée par le serveur, arrivée par la synchronisation |
| `52-partagees-avec-moi.png` | bibliothèque : collection « Partagées avec moi » (notes d'autres comptes reçues par la synchronisation) |
| `53-asset-manquant.png` | bloc image dont l'image n'est pas encore téléchargée : cadre en tirets « Téléchargement de l'image… » |
| `54-reglages-systeme.png` | Réglages ▸ Système : ouverture de session, icône de la barre des menus, rester éveillé, canal et recherche des mises à jour |
| `55-a-venir.png` | bibliothèque : bloc « À venir » du calendrier (jour affiché, réunion en cours, cours, échéance, cloches, actions) |
| `56-carte-rappel.png` | carte de rappel avant une réunion (petite fenêtre toujours au premier plan) : Enregistrer, Rejoindre, ne plus prévenir |
| `57-cours-examens.png` | Cours et examens : séances d'un cours, examen, dossier du cours, nouveau cours, import de syllabus |
| `58-mettre-a-jour-evenements.png` | « Mettre à jour les événements » : séries par section, interrupteurs, cloches, événements ajoutés à la main |
| `59-syllabus-relecture.png` | import de syllabus : relecture modifiable (nom du cours, séances, dates à inclure) avant « Ajouter le cours » |
| `60-connecter-calendrier.png` | connexion d'un calendrier : Google, Microsoft (par le serveur), lien ICS, « Je n'ai pas de calendrier » |
| `61-incitation-limite-notes.png` | feuille d'incitation à la limite de notes : Mensuel / Annuel, trois offres, prix du catalogue |
| `62-abonnement-gratuit.png` | Réglages ▸ Abonnement, offre gratuite : limite de notes atteinte, usage de l'IA, carte « Passer à l'offre supérieure » |
| `63-activation-paiement.png` | retour de Stripe Checkout : activation de l'abonnement |
| `64-bienvenue-abonnement.png` | confirmation « Bienvenue dans Étude » avec date de renouvellement |
| `65-abonnement-actif.png` | Réglages ▸ Abonnement, offre payante : renouvellement, usage de l'IA, « Gérer l'abonnement » |
| `66-convertir-texte.png` | écriture convertie en zone de texte (moteur de démonstration) |
| `67-telechargement-modele-latex.png` | Convertir en LaTeX sans modèle : dialogue de téléchargement de Pix2Text MFR (taille, progression simulée par le script) |
| `68-convertir-latex.png` | formule convertie en bloc LaTeX (moteur de maths de démonstration) |
| `69-editeur-graphe.png` | éditeur de graphe : sin x et x/2, graduations en π, aperçu, points remarquables |
| `70-graphe-pivote.png` | graphe placé, pivoté d'un quart de tour, sélectionné (Modifier, Pivoter) |
| `71-reglages-reconnaissance.png` | Réglages ▸ Écriture et reconnaissance : langue globale et de la note, maths, indexation, modèles |

Les captures utilisent FemtoVG : avec Skia, `Window::take_snapshot` ne restitue pas les
textures wgpu importées (la page sort vide), alors que l'affichage à l'écran passe par la même
texture. Les notes de démonstration jamais ouvertes n'ont pas encore de vignette : elle est
produite sur le GPU à la fermeture de la note et toutes les 40 ops écrites pendant l'édition.

## Services système (`crates/dowze-note-sys`, `src/sys_ui.rs`)

* **Ordre au lancement** (`main.rs`) : crochets Velopack en premier → instance unique (un second
  lancement transmet ses arguments — notes `dowze-note://note/…`, liens, fichiers `.ntb` / `.pdf` —
  puis quitte) → `BackendSelector::select()` → stockage → `sys_ui::install` (un seul
  `EventSink`, relayé par `slint::invoke_from_event_loop` vers `sys_ui::on_sys_event` ;
  gestionnaire d'ouverture du Finder sous macOS ; notifications ; mises à jour) → fenêtre (sauf
  lancement à l'ouverture de session avec l'icône) → ce que demandait la ligne de commande.
* **Icône** (barre des menus / zone de notification), créée une fois la boucle lancée : ouvrir,
  nouvelle note, démarrer / arrêter l'enregistrement (état réel de l'audio), nouvelle fenêtre,
  réunions du jour (`sys_ui::set_meetings`, alimenté par le calendrier), réglages, mises à jour,
  quitter (ferme les fenêtres, l'app continue) / quitter complètement. Avec l'icône, fermer la
  dernière fenêtre ne quitte pas l'app.
* **Rester éveillé** : garde `KeepAwake` tenue tant qu'un enregistrement tourne (réglage).
* **Notifications** : « Transcription terminée » (bouton « Ouvrir la note ») à la fin d'une
  transcription après coup ; « La réunion commence » (Enregistrer, Ouvrir la note) avec la carte de rappel du calendrier.
* **Liens `dowze-note://`** : un seul aiguillage, `sys_ui::open_link` — `calendar-connected`,
  `billing/success` et `billing/cancel` (retour de Stripe Checkout → `StripeReturned`), `mcp-consent`
  (apps d'IA). `scripts/bundle-macos.sh` déclare le schéma (`CFBundleURLTypes`).
* **Réglages ▸ Système** : ouverture de session (avec renvoi vers les Réglages du système si
  macOS demande un accord), icône, rester éveillé, canal de mises à jour (stable / bêta),
  « Rechercher des mises à jour », « Redémarrer pour mettre à jour » (refusé pendant un
  enregistrement). Flux : `DOWZE_NOTE_UPDATE_FEED` ou réglage `dowzeNote.sys.update_feed`.
* **Désactivés** pour `--shots`, `--memory`, `--db`, `--exit-after-first-frame` et avec
  `DOWZE_NOTE_NO_SYSTEM_SERVICES=1` (pas d'instance unique ni d'icône pendant les essais).

## Reconnaissance et graphes (`src/recognize_ui.rs`, `ui/recognize.slint` ; écrans 14, 37)

* **Moteurs** : Vision sur macOS (écriture et OCR, fonction `recognize-vision` sur cette cible) ;
  ailleurs PP-OCRv5 dès que son paquet est téléchargé ; maths par Pix2Text MFR (120 Mo,
  téléchargé **à la demande** quand on convertit une formule). Modèles dans
  `<cache>/Dowze Note/models`, **jamais** dans `DowzeNote.app` ; `DOWZE_NOTE_MODELS_SRC=<engine/models>` copie
  les modèles de `fetch-models.sh` au lieu de les télécharger ; `DOWZE_NOTE_MODELS_BASE` désigne
  l'hébergement des artefacts PP-OCRv5 (à fournir par le propriétaire). TrOCR n'est pas activé.
* **Fond** : fil de reconnaissance (une tâche à la fois, au repos) : écriture de la note affichée
  indexée dans la recherche (mots + traits), pages PDF (couche texte, sinon OCR) et images
  insérées lues et indexées.
* **Réglages ▸ Écriture et reconnaissance** : langue globale, langue de la note ouverte (aussi par
  Options de la note ▸ Langue de l'écriture…), conversion des maths, indexation, état de
  l'index, paquets de modèles (télécharger, annuler, supprimer).
* Captures : moteurs de démonstration (`DemoHand`, `DemoMath`), aucun modèle ni réseau.

## Calendrier et réunions (`src/calendar_ui.rs`, `ui/calendar.slint` ; écrans 49, 50, 46 §4.4)

Fonction `calendar` de nb-app (`CalendarController`, sans E/S). La coquille :

* **exécute les requêtes** du contrôleur (`take_requests`) sur des fils avec `ureq` (rustls) :
  chemin relatif à l'adresse de la synchronisation avec `Authorization: Bearer <jeton>`, ou URL
  absolue d'un flux ICS lu par le client (`external` : sans jeton, 5 redirections, 20 s, 5 Mo) ;
  la réponse revient par `HttpResponse` (statut 0 = échec réseau). Sans adresse de serveur, le
  calendrier reste local (événements ajoutés à la main, cours, syllabus déjà importés) ;
* **bloc « À venir »** en tête de « Toutes les notes » : jour affiché (‹ Aujourd'hui ›, 14 jours),
  badge « En cours » / « Bientôt », cloche par série, « Rejoindre », action principale
  (« Démarrer une note », « Ouvrir la note », « Enregistrer » pour une réunion), états vides
  (connecter, pas de calendrier, aucun événement, reconnecter, échec), menu ⋯ (synchroniser,
  mettre à jour les événements, cours et examens, ajouter un événement, importer un syllabus,
  connecter) ;
* **connexion** : Google / Microsoft ouvrent l'adresse d'autorisation dans le navigateur ; le
  retour `dowze-note://calendar-connected…` (schéma déclaré par `scripts/bundle-macos.sh`, instance
  unique de dowze-note-sys) arrive en `OAuthReturned` ; lien ICS, « Je n'ai pas de calendrier » ;
* **cours et examens**, **« Mettre à jour les événements »** (interrupteurs enregistrés d'un coup,
  cloches), **import de syllabus** (PDF / texte → analyse par le serveur → relecture modifiable :
  nom, séances, dates à inclure → « Ajouter le cours » ; échecs avec Réessayer ou « Importer le
  document comme note ») ;
* **carte de rappel** : petite fenêtre `always-on-top` en haut à droite, envoyée aussi en
  notification système (`sys_ui::notify_meeting`) ; « Enregistrer » ouvre ou crée la note de
  l'événement et démarre l'enregistrement de réunion (micro + son de l'ordinateur) ; les
  réunions du jour vont au menu de l'icône (`sys_ui::set_meetings`), qui ouvre leur note ;
* **réveils** : `ReminderTick` à `next_wake_ms`, relecture toutes les 10 min quand un serveur est
  configuré, vue rafraîchie chaque minute.

Limite : nb-sync ignore encore les messages `notify` du serveur (`client.rs`, `Message::Notify`) ;
`calendar_ui::server_notify` est prêt pour `calendar_changed`, la relecture périodique le remplace
en attendant.

## Abonnement (`src/billing_ui.rs`, `ui/billing.slint` ; écran 43)

Fonction `billing` de nb-app (`BillingController`, sans E/S ; magasin `Stripe`). La coquille :

* **exécute les requêtes** du contrôleur sur des fils (`ureq`, adresse HTTP déduite de celle de
  la synchronisation — `wss://…/v1/sync` → `https://…` — avec son jeton) et lit le catalogue
  `GET /v1/billing/plans` pour afficher les prix (sinon « Prix affiché au paiement ») ;
* **portes de l'offre** (`billing_ui::allow`, décision `BillingController::check`) avant : nouvelle
  note, import (fichiers, glisser-déposer), duplication, récupération depuis la corbeille, envoi
  d'un message de discussion, génération Learn (résumés → `ai_summaries`, quiz / cartes / textes
  à trous → `ai_study` + `ai_actions`, « Compléter mes notes » → `ai_realtime_notes`), import
  YouTube, transcription en direct (une fois par enregistrement). Un refus du serveur
  (`quota_exceeded`, `capability_required`, `note_limit_reached`) ouvre la même feuille
  (`from_error`) ; les cartes d'erreur IA ont un bouton « Voir les offres ». **Sans compte**
  (aucun serveur), aucune porte n'est appliquée : Dowze Note reste sans limite sur l'appareil ;
* **feuille d'incitation** (dessin propre à Dowze Note) : titre et texte selon l'incitation (limite de
  notes, récupération bloquée, fonction absente, quota mensuel ou à vie, historique, cartes),
  bascule Mensuel / Annuel, trois cartes (Notes, Étude — conseillée —, Étude Max) avec
  « Choisir … » → `BeginPurchase` ; organisation : « contactez son administrateur » à la place
  de l'achat ;
* **paiement** : l'URL Checkout (`OpenUrl`) s'ouvre dans le navigateur ; le retour
  `dowze-note://billing/success…` (ou `…/cancel`) passe par `sys_ui::open_link` →
  `StripeReturned` ; modale « Activation de votre abonnement… » avec relecture des droits toutes
  les 3 s (« toujours en cours » après 20 s, Actualiser / Fermer), puis « Bienvenue dans … »
  (texte par offre, date de renouvellement, « Commencer ») ; échecs en avis (clés
  `purchase-error-*`) ;
* **Réglages ▸ Abonnement** : offre actuelle (nom, description, échéance ou essai, paiement en
  échec en rouge), jauges « Limite de notes » et « Utilisation de l'IA » (renouvellement),
  « Gérer l'abonnement » (portail Stripe par `Manage` → `OpenUrl`) ou « géré par Apple / Google /
  votre organisation », carte « Passer à l'offre supérieure », code cadeau (`RedeemCode`),
  « Essayer gratuitement » (`StartTrial`), « Actualiser mes droits » (`Refresh`, tient lieu de
  « Restaurer » sur ordinateur), questions fréquentes ;
* **textes** : clés `billing-*`, `paywall-*`, `purchase-*` du cœur et `desktop-billing-*` du
  catalogue des coquilles (`nb-i18n/locales/shell/{fr,en}.ftl`).

## Synchronisation : ce que montre la coquille

* **Dupliquer** une note synchronisée : copie faite par le serveur (la copie arrive par la
  bibliothèque, toast « La copie arrive… ») ; les autres notes sont copiées localement.
* **Assets pas encore téléchargés** (`missing_assets` du service de synchronisation, vérifié
  chaque seconde) : cadre en tirets « Téléchargement de l'image… » sur les blocs image, voile
  « Chargement de la page… » sur les pages PDF, « Téléchargement de l'enregistrement… » dans le
  panneau audio ; à l'arrivée, les fonds PDF et les images sont rechargés
  (`CanvasView::assets_arrived`).
* **« Partagées avec moi »** dans la barre latérale dès qu'une note d'un autre compte est là.

## Thème des contrôles

Les contrôles sont ceux de Dowze Note (`ui/widgets.slint`), pas les widgets standard de Slint :
curseur `Slider` (piste neutre, remplissage et bouton sarcelle, anneau de focus, flèches,
Page↑/↓, Début/Fin, rôle d'accessibilité « slider »), interrupteur `CheckBox`, champ
`LineEdit` (cadre neutre, anneau sarcelle au focus), titres de section `SectionTitle` (hauteur
suffisante pour les capitales accentuées : « RÉGLAGE DU SON », « OUTILS MASQUÉS »), bulle
d'aide `tooltip` des `IconButton` (visible aussi sur un bouton grisé). Seuls `ScrollView` et
`AboutSlint` restent ceux de Slint.

## Langue de l'interface (nb-i18n)

* **Slint** : global `Tr` (`ui/theme.slint`) ; un texte s'écrit `Tr.t("desktop-…")`. Rust branche
  `Tr.lookup` sur `nb_app::i18n::t` pour chaque fenêtre (`window::install_tr` : fenêtre principale,
  présentation, carte de rappel). `t` lit `Tr.rev` : changer de langue incrémente `rev`, ce qui
  réévalue toutes les liaisons, puis les vues produites par Rust sont reconstruites (`push_all`).
* **Réglages › Apparence › Langue** : Français (défaut) ou English ; réglage `dowzeNote.locale`
  appliqué au lancement, valable pour toutes les fenêtres.
* **Textes avec valeurs** : `Tr.t1(clé, a)`, `Tr.t2(clé, a, b)`, `Tr.t3(clé, a, b, c)` → message
  Fluent `{ $a }`, `{ $b }`, `{ $c }` (`Tr.lookup-args`, branché sur `nb_app::i18n::t_args`) ; côté
  Rust, `window::tr`, `tr1`, `tr2`. Les entiers passent en nombres (pluriels Fluent), le reste en
  texte (versions, chemins, titres).
* **Clés** : catalogue « shell » de nb-i18n (`engine/crates/nb-i18n/locales/shell/fr.ftl` et
  `en.ftl`), préfixe `desktop-<fichier>-…` ; un texte identique à une clé existante (cœur ou
  coquilles) réutilise cette clé. **Toute l'interface est migrée** : les fichiers `ui/*.slint` et
  les textes produits par `src/*.rs` (toasts, erreurs, dialogues de fichiers, notifications,
  états des mises à jour). Restent en littéral : marques et noms propres (Dowze Note, Google,
  Microsoft, PP-OCRv5…), formats de papier (Letter, Legal), exemples LaTeX, données de
  démonstration des captures (`src/shots.rs`, événements et moteurs de démonstration). Les 21
  autres langues du catalogue « shell » reçoivent ces clés par l'outil de traduction de nb-i18n
  (en attendant, repli anglais) : le test de couverture de nb-i18n les signale.
* **Champ de saisie caché** (clavier, IME, dictée) : le champ n'est plus vidé à chaque caractère ;
  Rust garde un miroir (texte, curseur) et rejoue seulement la différence calculée par
  `nb_app::ime::ime_diff` (`EditCommand::TextImeEdit`). Le champ repart vide quand le curseur de la
  note bouge autrement (clic, flèches, autre zone) ou au-delà de 400 caractères à une coupure de
  mot. Évite « BonjourOnjour » avec les IME qui renvoient tout le champ (japonais, chinois, menu
  des accents, dictée).
* Captures `72-anglais-bibliotheque.png` et `73-anglais-editeur-etude.png` : interface en anglais.

## Vérifications

```sh
cargo clippy -- -D warnings                    # propre (le job CI le lance en --release)
cargo check --target x86_64-pc-windows-msvc    # voir ADR-001 : skia-bindings a besoin des outils MSVC
```

Le job `dowze-note-desktop` de `.github/workflows/build.yml` construit macOS, Windows et Linux.
