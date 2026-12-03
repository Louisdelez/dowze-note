# Flathub — fiche et soumission de Dowze Note pour Linux

> **Brouillon.** Le dépôt contient déjà un manifeste `flatpak-builder`
> (`apps/dowze-note-desktop/packaging/linux/flatpak/ch.dowzenote.desktop.yml`), un fichier `.desktop`, un type
> MIME et un `metainfo.xml` minimal (`apps/dowze-note-desktop/packaging/linux/`). **Rien n'a été construit
> sous Linux** (`packaging/README.md`). Ce document propose le metainfo complet et les étapes de
> soumission ; il ne modifie pas les fichiers du dépôt (à reporter par le responsable du paquet).

## 1. Identifiant de l'app

| | Valeur |
|---|---|
| Identifiant actuel du dépôt | `ch.dowzenote.desktop` (manifeste, `.desktop`, metainfo, icône, et `CFBundleIdentifier` du paquet Mac) |
| **Proposition pour Flathub** | **`ch.dowzenote.DowzeNote`** (`<À DÉCIDER>`) |

Raisons :

1. Le linter de Flathub (`flatpak-builder-lint`) refuse, d'après sa liste d'erreurs, un identifiant
   qui se termine par `.desktop` en minuscules (`appid-ends-with-lowercase-desktop`) : il produit des
   noms ambigus comme `ch.dowzenote.desktop.desktop`. **À confirmer en lançant le linter** sur le
   manifeste actuel.
2. `ch.dowzenote.DowzeNote` est déjà l'identifiant iOS et le domaine des préférences gérées macOS
   (`docs/mdm/README.md`) : un seul identifiant partout simplifie le support.
3. Un identifiant Flathub est **définitif** (le changer après publication impose un renommage avec
   fin de vie de l'ancien). Décider avant la première soumission.

Conséquences si `ch.dowzenote.DowzeNote` est retenu : renommer le manifeste, le `.desktop`, le metainfo, l'icône
(`/app/share/icons/hicolor/*/apps/ch.dowzenote.DowzeNote.png`) et le fichier MIME ; garder
`StartupWMClass=dowze-note` ou l'aligner sur l'identifiant. **Vérification du domaine** : Flathub ne marque
l'app « vérifiée » que si l'équipe prouve le contrôle de `dowze-note.ch` (fichier
`https://dowze-note.ch/.well-known/org.flathub.VerifiedApps.txt`). Si le domaine n'est pas à nous :
identifiant de repli `io.github.<COMPTE_GITHUB>.DowzeNote` (`<À DÉCIDER>`).

## 2. Metainfo AppStream proposé

Règles appliquées : texte **par défaut en anglais** (locale « C », attendue par Flathub) et
traduction française par `xml:lang="fr"` — le fichier actuel a le français par défaut, à inverser ;
résumé de 35 caractères au plus ; captures avec légende ; notes de version ; couleurs de marque
(reprises de `apps/dowze-note-web/web/manifest.webmanifest` : `#f5f3ee` fond, `#1d8582` accent).

Sous Linux la coquille de bureau ne lit **que la souris** (README de `dowze-note-desktop`, § Entrées) : la
description ne promet donc pas la pression du stylet. À enrichir quand la tablette graphique sera
gérée.

Longueurs mesurées : résumé en 33 caractères, résumé fr en 31
caractères (recommandation Flathub : 35 au plus).

<!-- count:fh_sum_en max=35 -->
```text
Handwritten notes, PDFs and audio
```
<!-- count:fh_sum_fr max=35 -->
```text
Notes manuscrites, PDF et audio
```

```xml
<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application">
  <id>ch.dowzenote.DowzeNote</id>
  <metadata_license>CC0-1.0</metadata_license>
  <project_license>MIT</project_license>

  <name>Dowze Note</name>
  <summary>Handwritten notes, PDFs and audio</summary>
  <summary xml:lang="fr">Notes manuscrites, PDF et audio</summary>

  <developer id="ch.dowzenote">
    <name>Dowze Note</name><!-- <À DÉCIDER> : nom de l'éditeur -->
  </developer>

  <description>
    <p>Dowze Note is a digital notebook for writing by hand, marking up documents and keeping track of
      what was said in class or in a meeting.</p>
    <ul>
      <li>Pens, pencil, highlighter, stroke or partial eraser, lasso, clean shapes and a ruler</li>
      <li>Formatted text, tables, math formulas, images and stickers</li>
      <li>Import a PDF and write right on it; export to PDF, images, Markdown, RTF or text</li>
      <li>Record a lecture while you write, then click your ink to hear that moment again</li>
      <li>Flashcards with review scheduling, plus optional AI study tools</li>
      <li>Tabs, multiple windows, split view and presenting on a second display</li>
      <li>Optional sync and sharing with an Dowze Note account</li>
    </ul>
    <p>No ads and no third-party analytics. AI features are optional and are processed by the Dowze Note
      server using Anthropic's models.</p>

    <p xml:lang="fr">Dowze Note est un carnet numérique pour écrire à la main, annoter des documents et
      garder le fil de ce qui s'est dit en cours ou en réunion.</p>
    <ul xml:lang="fr">
      <li>Stylos, crayon, surligneur, gomme au trait ou partielle, lasso, formes nettes et règle</li>
      <li>Texte mis en forme, tableaux, formules mathématiques, images et autocollants</li>
      <li>Importez un PDF et écrivez dessus ; exportez en PDF, images, Markdown, RTF ou texte</li>
      <li>Enregistrez un cours en écrivant, puis cliquez sur l'encre pour réécouter ce moment</li>
      <li>Fiches de révision avec échéances et outils d'étude facultatifs par IA</li>
      <li>Onglets, plusieurs fenêtres, vue partagée et présentation sur un second écran</li>
      <li>Synchronisation et partage facultatifs avec un compte Dowze Note</li>
    </ul>
    <p xml:lang="fr">Aucune publicité, aucun outil d'analyse tiers. Les fonctions d'IA sont
      facultatives et traitées par le serveur Dowze Note avec les modèles d'Anthropic.</p>
  </description>

  <launchable type="desktop-id">ch.dowzenote.DowzeNote.desktop</launchable>
  <provides>
    <binary>dowze-note</binary>
  </provides>

  <categories>
    <category>Office</category>
    <category>Education</category>
  </categories>
  <keywords>
    <keyword>notes</keyword>
    <keyword>handwriting</keyword>
    <keyword>PDF</keyword>
    <keyword>annotation</keyword>
    <keyword>audio</keyword>
    <keyword>flashcards</keyword>
    <keyword xml:lang="fr">notes</keyword>
    <keyword xml:lang="fr">écriture</keyword>
    <keyword xml:lang="fr">annotation</keyword>
    <keyword xml:lang="fr">fiches</keyword>
  </keywords>

  <url type="homepage">&lt;URL_MARKETING&gt;</url>
  <url type="help">&lt;URL_ASSISTANCE&gt;</url>
  <url type="bugtracker">&lt;URL_SUIVI_BOGUES&gt;</url>
  <url type="vcs-browser">&lt;URL_DEPOT_SOURCES&gt;</url>
  <url type="contact">&lt;URL_CONTACT&gt;</url>
  <url type="privacy">&lt;URL_CONFIDENTIALITE&gt;</url><!-- type reconnu par AppStream récent ; sinon le retirer -->

  <branding>
    <color type="primary" scheme_preference="light">#f5f3ee</color>
    <color type="primary" scheme_preference="dark">#1d8582</color>
  </branding>

  <requires>
    <display_length compare="ge">768</display_length>
  </requires>
  <supports>
    <control>pointing</control>
    <control>keyboard</control>
  </supports>
  <recommends>
    <control>tablet</control><!-- à garder seulement quand la tablette sera gérée sous Linux -->
  </recommends>

  <content_rating type="oars-1.1">
    <content_attribute id="social-chat">moderate</content_attribute>
    <content_attribute id="social-info">moderate</content_attribute>
    <content_attribute id="social-contacts">intense</content_attribute>
    <content_attribute id="money-purchasing">intense</content_attribute>
  </content_rating>

  <screenshots>
    <screenshot type="default">
      <image>&lt;URL_CAPTURES&gt;/linux-01-editeur.png</image>
      <caption>Write by hand on ruled paper or a PDF</caption>
      <caption xml:lang="fr">Écrivez à la main sur du papier ligné ou un PDF</caption>
    </screenshot>
    <screenshot>
      <image>&lt;URL_CAPTURES&gt;/linux-02-audio.png</image>
      <caption>Recordings linked to your handwriting</caption>
      <caption xml:lang="fr">Des enregistrements reliés à votre écriture</caption>
    </screenshot>
    <screenshot>
      <image>&lt;URL_CAPTURES&gt;/linux-03-bibliotheque.png</image>
      <caption>Folders, subjects and full-text search</caption>
      <caption xml:lang="fr">Dossiers, sujets et recherche plein texte</caption>
    </screenshot>
    <screenshot>
      <image>&lt;URL_CAPTURES&gt;/linux-04-revision.png</image>
      <caption>Review with flashcards</caption>
      <caption xml:lang="fr">Révisez avec des fiches</caption>
    </screenshot>
  </screenshots>

  <releases>
    <release version="0.1.0" date="&lt;AAAA-MM-JJ&gt;">
      <description>
        <p>First public release.</p>
        <p xml:lang="fr">Première version publique.</p>
      </description>
    </release>
  </releases>
</component>
```

Les `&lt;…&gt;` sont des placeholders échappés pour que le XML reste valide : les remplacer par les
vraies URL avant `appstreamcli validate`. Les captures doivent être hébergées à une URL stable (Flathub
les recopie) ; liste et légendes : [`captures.md`](captures.md) §5.

### 2.1 Classification OARS (réponses justifiées)

Générateur de référence : questionnaire OARS (hughsie) ; tout attribut absent vaut `none`.

| Attribut | Valeur | Justification |
|---|---|---|
| Violence, drogues, sexe, langage, discrimination, jeux d'argent | `none` (omis) | aucun contenu propre à l'app |
| `social-chat` | `moderate` | commentaires et collaboration entre utilisateurs invités, avec signalement et modération côté serveur. Passer à `intense` si les commentaires ne sont pas modérés au lancement |
| `social-audio` | `none` | pas d'appel audio/vidéo entre utilisateurs (les enregistrements ne sont pas diffusés en direct) |
| `social-contacts` | `intense` | invitation de collaborateurs par adresse e-mail ; adresses visibles des participants d'une note partagée (prudent ; `<À DÉCIDER>` après vérification de ce qui est affiché) |
| `social-info` | `moderate` | télémétrie anonyme qui ne permet pas d'identifier l'utilisateur. Les contenus envoyés aux fonctions d'IA (Anthropic, sous-traitant) ne sont transmis qu'à l'initiative de l'utilisateur |
| `social-location` | `none` | aucune position |
| `money-purchasing` | `intense` | abonnements payants (Stripe, dans le navigateur) |
| `money-advertising` | `none` | aucune publicité |

Note : la galerie communautaire (contenu public d'autres utilisateurs) n'a pas d'attribut OARS
dédié ; elle n'est pas affichée dans l'app de bureau (aucune coquille ne l'implémente aujourd'hui,
la spec 40 ne prévoit sur ordinateur qu'un accès par le site public dans le navigateur).

## 3. Permissions (`finish-args`) — justification

Manifeste actuel (`ch.dowzenote.desktop.yml`) et recommandation :

| Permission | But | Avis pour la revue Flathub |
|---|---|---|
| `--share=ipc`, `--socket=wayland`, `--socket=fallback-x11` | affichage | standard |
| `--device=dri` | rendu GPU (wgpu : Vulkan / GL) | standard pour une app accélérée |
| `--socket=pulseaudio` | **micro** pour l'enregistrement des cours et lecture audio (cpal → PulseAudio / PipeWire) | indispensable ; Flathub n'a pas de permission « micro » séparée |
| `--share=network` | synchronisation, compte, IA, calendrier | justifié ; l'app reste utilisable hors ligne sans compte |
| `--talk-name=org.kde.StatusNotifierWatcher` | icône de zone de notification (enregistrement en cours) | courant, accepté |
| `--talk-name=org.freedesktop.ScreenSaver` | empêcher la mise en veille pendant un enregistrement | **remplacer** par le portail `org.freedesktop.portal.Inhibit` (pas de permission nécessaire) |
| `--system-talk-name=org.freedesktop.login1` | idem (logind Inhibit) | **à retirer** : accès au bus système difficile à justifier ; le portail Inhibit suffit |
| `--env=PDFIUM_DYNAMIC_LIB_PATH=/app/lib` | trouver pdfium dans le paquet | sans risque |
| *(aucun `--filesystem`)* | fichiers ouverts et enregistrés par le **portail FileChooser** (import PDF/images, export) ; notifications et démarrage avec la session par portails | à conserver tel quel : c'est ce que Flathub attend |

## 4. Points du manifeste à régler avant soumission

1. Source de l'app : `type: dir` (racine locale) → `type: git` avec `url`, `tag` **et** `commit`.
2. `cargo-sources.json` à générer avec `flatpak-cargo-generator.py` (construction hors ligne).
3. **pdfium** : archive précompilée (`bblanchon/pdfium-binaries`) dont le `sha256` vaut aujourd'hui
   `000…0  # À REMPLIR` pour x86_64 et aarch64. Les relecteurs Flathub préfèrent une construction
   depuis les sources ; justifier l'usage du binaire (licence BSD-3/Apache, sommes vérifiées) ou
   prévoir le repli `hayro` (100 % Rust) déjà présent dans `nb-pdf`.
4. Version et date sont injectées en dur dans le manifeste (`sed … 0.1.0 … 2026-11-14`) : préférer un
   metainfo versionné avec `<releases>` complet.
5. Icônes : 16 à 512 px installées ; Flathub exige au moins 128×128 (présente). Une icône SVG
   (`apps/dowze-note/assets/icon.svg`) peut être ajoutée en `scalable`.
6. Pas de mise à jour interne : l'app voit `UpdateStatus::NotInstalled` sous Flatpak (déjà prévu).
7. Le paiement Stripe s'ouvre dans le navigateur du système (portail OpenURI).

## 5. Étapes de soumission

1. Fixer l'identifiant (§1) et préparer le domaine pour la vérification.
2. Construire et tester localement :
   ```sh
   flatpak install flathub org.freedesktop.Platform//24.08 org.freedesktop.Sdk//24.08 \
     org.freedesktop.Sdk.Extension.rust-stable//24.08 org.flatpak.Builder
   flatpak run org.flatpak.Builder --user --install --force-clean build-dir ch.dowzenote.DowzeNote.yml
   flatpak run ch.dowzenote.DowzeNote
   ```
3. Valider :
   ```sh
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest ch.dowzenote.DowzeNote.yml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder repo repo
   flatpak run --command=appstreamcli org.flatpak.Builder validate ch.dowzenote.DowzeNote.metainfo.xml
   desktop-file-validate ch.dowzenote.DowzeNote.desktop
   ```
4. Forker `github.com/flathub/flathub`, partir de la branche **`new-pr`**, ajouter le manifeste,
   `cargo-sources.json` et, si besoin, `flathub.json` (ex. `{"only-arches": ["x86_64", "aarch64"]}`).
5. Ouvrir la PR vers `new-pr` intitulée « Add ch.dowzenote.DowzeNote » ; lancer une construction d'essai en
   commentant `bot, build`.
6. Répondre à la revue (permissions, binaire pdfium, captures, licence). Les mainteneurs peuvent
   demander de retirer les permissions signalées au §3.
7. Après fusion : un dépôt `flathub/ch.dowzenote.DowzeNote` est créé, les membres de l'équipe y sont invités ;
   les mises à jour se font ensuite par PR sur ce dépôt (nouveau tag, `cargo-sources.json`
   régénéré, `<release>` ajoutée).
8. Vérification de l'éditeur dans le portail développeur de Flathub (domaine ou compte GitHub).
