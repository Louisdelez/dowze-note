# Plan des captures d'écran par boutique

> **Brouillon.** Inventaire fait le 14 novembre 2026 sur les fichiers du dépôt. Les dimensions ont été
> lues sur les fichiers (en-tête PNG, `sips` pour les JPEG).

## 1. Ce qui existe

| Dossier | Fichiers | Dimensions | Remarques |
|---|---|---|---|
| `apps/dowze-note-desktop/captures/*.png` | 54 captures, de `01-bibliotheque.png` à `51-ia-youtube.png` | 2560×1640 (16:10 « Retina »), sauf `30-presentation-ecran.png` 2560×1440 (16:9) et `40-export-page-nb-render.png` 612×792 | captures **de vérification** produites par `cargo run -- --shots <dossier>` (rendu FemtoVG) : bibliothèque de démonstration en français, traits d'essai (vagues) au lieu d'une vraie écriture, indicateur « Local », toasts techniques, faux serveur pour l'IA. Bonnes **maquettes de cadrage**, pas des visuels de fiche |
| `apps/dowze-note-web/captures/*.jpg` | 62 captures (`00-bienvenue.jpg` … `p3-07-code-colore.jpg`) | 2560×1640 pour les `13-…19-headless-*` et la plupart des `p2-*` / `p3-*` ; 800×512, 560×358, 480×307, 400×300, 1100×760 ou 800×600 pour les autres | JPEG (Flathub et Microsoft préfèrent le PNG) ; plusieurs montrent des ports de développement (`p3-04-connexion-9333.jpg`, `p3-04-connexion-9334.jpg`), des comptes d'essai ou des états techniques |
| `apps/dowze-note-ios` | **aucune capture** (seulement les icônes `resources/icons/AppIcon-*.png` et `AppIcon-1024.png`) | — | Xcode n'est pas installé sur la machine de développement : l'app iOS n'a jamais été lancée |
| Android | **aucune** (pas de coquille Android) | — | — |

À exclure des fiches (techniques ou trompeuses) : `18-a-propos.png`, `36-reglages-synchro.png`,
`40-export-page-nb-render.png`, `44-audio-transcription.png` (fonction affichée comme indisponible),
`45-selection-conversions.png` (actions grisées), `49-ia-consentement-mcp.png` (avertissement « non
vérifiée »), `50-ia-quota-epuise.png` (état d'erreur) ; côté web : `00-bienvenue.jpg`,
`13-headless-bibliotheque.jpg` à `17-headless-mise-a-jour.jpg`, `20-panneau-nb-app-direct.jpg`,
`p2-27-sync-A.jpg`, `p2-28-sync-B.jpg`, `p2-29-panneau-vue-partagee-echangee.jpg`,
`p3-04-connexion-9333.jpg`, `p3-04-connexion-9334.jpg`, `p3-05-compte-A.jpg`, `p3-06-compte-B.jpg`.

## 2. Exigences par boutique (à revérifier dans chaque console le jour de l'envoi)

| Boutique | Emplacement | Taille | Nombre | Format |
|---|---|---|---|---|
| App Store | iPhone 6,9 po (obligatoire) | 1320×2868 portrait ou 2868×1320 paysage (1290×2796 et 1260×2736 acceptés) | 1 à 10 par langue | PNG ou JPEG, sans transparence |
| App Store | iPad 13 po (obligatoire si l'app tourne sur iPad) | 2064×2752 ou 2752×2064 (2048×2732 accepté) | 1 à 10 par langue | idem |
| App Store | Aperçus vidéo (facultatif) | selon l'appareil | 0 à 3 | 15 à 30 s |
| Google Play | Téléphone | côtés de 320 à 3840 px, rapport 2:1 au plus ; 1080×1920 ou plus recommandé | 2 à 8 (4 au moins pour être mis en avant) | PNG ou JPEG 24 bits |
| Google Play | Tablette 7 po et 10 po | idem (1920×1200, 2560×1600…) | jusqu'à 8 chacune | idem |
| Google Play | Image de présentation (obligatoire) | 1024×500 | 1 | PNG ou JPEG, sans transparence |
| Google Play | Icône | 512×512 | 1 | PNG 32 bits |
| Microsoft Store | Bureau | 1366×768 au moins, 3840×2160 au plus | 1 à 10 (4 et plus recommandé) ; légende jusqu'à 200 caractères | PNG |
| Microsoft Store | Logos de fiche (recommandés) | carré 1:1 (ex. 1080×1080 ou 2160×2160) et affiche 2:3 (ex. 720×1080 ou 1440×2160) | — | PNG |
| Flathub | `<screenshots>` du metainfo | taille de fenêtre réelle, 16:9 ou 16:10 conseillé ; images hébergées à une URL stable | 1 au moins (4 à 6 conseillé), la 1re marquée `default` | PNG ; légende obligatoire ; prise **sous Linux**, thème par défaut, sans retouche |

Légendes : l'App Store et Google Play n'ont pas de champ de légende → le texte FR/EN ci-dessous est
**incrusté dans l'image** (bandeau au-dessus de la capture). Microsoft Store et Flathub ont un champ
légende → texte saisi tel quel.

## 3. Récit commun (emplacements numérotés)

Chaque emplacement donne la capture de référence existante (cadrage à reproduire) et la légende.

| # | Sujet | Références existantes | Légende fr-FR | Légende en-US |
|---|---|---|---|---|
| S1 | Écriture manuscrite | `06-editeur.png`, `15b-texte-riche.png` ; web `p2-01-selection-groupe.jpg` | Écrivez à la main, comme sur le papier | Write by hand, just like on paper |
| S2 | Annotation de PDF | web `14-headless-pdf-200-pages.jpg` (technique), `03-editeur-pdf-encre-texte.jpg` (800×512, trop petite) ; **rien côté bureau** | Annotez vos PDF directement | Mark up your PDFs directly |
| S3 | Audio relié à l'encre | `42-audio-panneau-relecture.png`, `43-audio-relecture-masquee.png`, `41-audio-enregistrement.png` ; web `p2-26-audio-relecture-attenuee.jpg`, `p2-24-audio-enregistrement.jpg` | Touchez l'encre, réécoutez le cours | Tap your ink, hear the lecture again |
| S4 | Outils d'étude (IA) | `46-ia-etude.png`, `47-ia-quiz.png` | Des quiz et des fiches tirés de vos notes | Quizzes and flashcards from your notes |
| S5 | Révision | `38-revision.png`, `37-cartes-paquet.png` ; web `p2-20-etude-revision.jpg`, `p2-19-etude-paquet.jpg` | Révisez au bon moment | Review at the right time |
| S6 | Bibliothèque et recherche | `19-bibliotheque-vignettes.png`, `01-bibliotheque.png`, `35-recherche-extraits.png` ; web `p2-22-recherche-extraits.jpg` | Tout est rangé, tout se retrouve | Everything organized, easy to find |
| S7 | Papiers et modèles | `25-modeles.png`, `26-page-modele.png`, `12-papier.png` ; web `p2-08-modeles.jpg` | Un papier pour chaque cours | The right paper for every class |
| S8 | Plusieurs notes | `16-vue-partagee-sombre.png`, `21-onglets-selecteur.png` ; web `p2-15-vue-partagee.jpg` | Deux notes côte à côte | Two notes side by side |
| S9 | Présentation | `29-presentation-presentateur.png`, `30-presentation-ecran.png` ; web `p2-18-presentation-fenetre.jpg` (800×477) | Présentez sur grand écran | Present on the big screen |
| S10 | Texte, tableaux, formules | `33-formule.png`, `32-tableau.png`, `15-texte.png` ; web `p2-12-tableau.jpg` | Texte, tableaux et formules | Text, tables and formulas |
| S11 | Discussion avec les notes (IA) | `48-ia-discussion.png` | Interrogez vos notes | Ask questions about your notes |
| S12 | Outils de dessin (détail) | `07-popover-stylo.png`, `23-roue-chromatique.png`, `09-formes.png`, `10-selection.png` | Vos couleurs, vos stylos, vos formes | Your colors, your pens, your shapes |

## 4. Sélection par boutique

| Boutique / emplacement | Ordre retenu | Capture utilisable aujourd'hui ? |
|---|---|---|
| App Store iPad 13 po (paysage 2752×2064) | S1, S3, S2, S4, S5, S6, S8, S9 | **Non** : tout est à prendre sur simulateur iPad Pro 13 po (rapport 4:3, alors que les captures de bureau sont en 16:10) |
| App Store iPhone 6,9 po (portrait 1320×2868) | S1, S3, S4, S5, S6 | **Non** : aucune capture au format téléphone |
| Google Play téléphone (portrait, 1080×1920 ou plus) | S1, S3, S4, S5, S6, S7 | **Non** (pas de coquille Android) |
| Google Play tablette 10 po (2560×1600) | S1, S3, S2, S4, S8 | **Non** ; les captures de bureau 2560×1640 ne sont pas représentatives de l'interface Android |
| Google Play image de présentation 1024×500 | visuel de marque (icône + accroche « Écrivez, écoutez, révisez » / « Write, listen, review ») | **Non** : à créer |
| Microsoft Store (2560×1440 ou 1920×1080) | S1, S3, S2, S4, S8, S9, S6, S10 | **Provisoirement** : les PNG 2560×1640 de `apps/dowze-note-desktop/captures/` respectent les tailles acceptées ; à refaire sous Windows (raccourcis Ctrl, rendu Skia/D3D) avec un contenu de démonstration soigné |
| Flathub | S1 (`default`), S3, S6, S5 → fichiers `linux-01-editeur.png`, `linux-02-audio.png`, `linux-03-bibliotheque.png`, `linux-04-revision.png` du metainfo ([`flathub.md`](flathub.md)) | **Non** : à prendre sous Linux (GNOME, thème par défaut), taille de fenêtre réelle |
| Mac (distribution directe) | site web et fond du DMG | les captures de bureau conviennent pour le site après refonte du contenu |

## 5. Manques à combler (prises de vue à planifier)

1. **iPad et iPhone** : aucune capture ; exige Xcode et le simulateur (`./scripts/build-ios.sh sim`).
   Fixer la barre d'état avant chaque prise :
   `xcrun simctl status_bar booted override --time 9:41 --batteryState charged --batteryLevel 100`,
   puis `xcrun simctl io booted screenshot <fichier>.png`.
2. **Android** : tout, une fois la coquille écrite.
3. **Contenu de démonstration « vitrine »** : remplacer les vagues d'essai par une vraie écriture (une
   note de cours de biologie, un PDF annoté libre de droits, une réunion), en **deux langues** (une
   bibliothèque française, une anglaise) ; aujourd'hui la démo n'existe qu'en français. Aucune donnée
   personnelle réelle, aucun nom de marque tierce dans les notes.
4. **Annotation de PDF** sur le bureau : aucune capture.
5. **Transcription** : aucune capture d'une transcription réelle (`44-audio-transcription.png` montre
   la fonction indisponible).
6. **IA** : refaire `46`, `47`, `48` contre un serveur de préproduction avec `ANTHROPIC_API_KEY`
   (les actuelles viennent d'un faux serveur local).
7. **Windows et Linux** : aucune capture prise sur ces systèmes.
8. **Interface anglaise** : aucune capture en anglais.
9. **Image de présentation Google Play**, **logos Microsoft Store**, **aperçus vidéo App Store** (facultatifs).
10. Galerie communautaire : aucune capture (pas d'interface cliente) — ne pas la montrer tant qu'elle
    n'est pas dans le build.
