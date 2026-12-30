# nb-transcribe — transcription des enregistrements

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

`nb-transcribe` transcrit les enregistrements d'une note, **après coup** et **en direct**, avec
whisper.cpp (`whisper-rs`) sur l'appareil. Il donne des segments et des mots horodatés, reconnaît
les 100 langues de whisper et détecte la langue automatiquement. Il range les transcriptions dans
la note (`.ntb`) et dans la bibliothèque, et les indexe dans `nb-search`.

Références : `docs/specs/ecrans/27-transcription.md`, `docs/specs/etats-ui.md` §4.3–4.5,
`docs/specs/api-serveur.md` §14, `docs/PLAN_PRODUCTION.md` §3.6 et phase 4, `docs/adr/ADR-007-audio.md`.

```text
src/
  transcript.rs  Transcript / Segment / Word (ms du fichier audio), invariants, JSON
  lang.rs        100 langues (code whisper, nom français), réglage « auto »
  models.rs      catalogue ggml : taille, SHA-256, révision figée du dépôt Hugging Face
  download.rs    cache des modèles : téléchargement avec reprise (Range), SHA-256, témoin
  pcm.rs         audio → PCM 16 kHz : fichiers (nb-audio/symphonia), capture (rééchantillonnage),
                 OggTail (fichier Ogg/Opus en cours d'écriture, décodé par ropus à 16 kHz)
  recognizer.rs  trait Recognizer (whisper, moteur factice des tests, plus tard Web/serveur)
  whisper.rs     whisper.cpp : jetons → mots horodatés, détection de langue, annulation
  batch.rs       après coup : morceaux de 2 min, marge retraitée, points de reprise
  jobs.rs        points de reprise sur disque (JSON écrit atomiquement)
  live.rs        direct : fenêtre glissante, accord local (préfixe stable + queue révisable)
  tapfeed.rs     entrée du direct par la prise PCM de nb-audio (trous comblés par l'Ogg)
  service.rs     file de tâches sur un fil, téléchargements, annulation, reprise après plantage
  persist.rs     .ntb (transcripts/<sha512>.json) et réglages nb-store (transcript/<sha512>)
  search.rs      TranscriptPart pour nb-search, résultat → instant du mot
  metrics.rs     taux d'erreur de mots (WER)
```

## Ce qu'il faut savoir

**Clé : l'audio, pas l'enregistrement.** Une transcription est rattachée à l'empreinte SHA-512 de
l'asset audio, comme les tâches `asr` de l'app de référence. Les temps sont en ms **du fichier**.
Rogner ou scinder un enregistrement ne change pas la transcription : la vue garde les segments qui
recoupent la `Segmentation` et affiche le temps de l'extrait (`nb_audio::timeline::file_to_clip`).

**Modèles.** Ils ne sont jamais dans le dépôt. Au premier usage, ils sont téléchargés dans
`<cache de l'app>/whisper/` depuis une révision figée de `huggingface.co/ggerganov/whisper.cpp`.
Le fichier `.part` est haché au fil de l'eau, puis vérifié (taille et SHA-256) et renommé. Un témoin
`.sha256` évite de rehacher au lancement. Annuler garde le `.part` ; le téléchargement suivant
reprend par une requête `Range`. Une empreinte fausse supprime le fichier. Défaut : `base`
(après coup et direct). Le catalogue va de `tiny-q5_1` (32 Mo) à `large-v3` (3,1 Go).

**Après coup.** L'audio est lu par morceaux de 2 min, sans jamais tout décoder en mémoire. Les
segments qui finissent dans les 4 dernières secondes d'un morceau sont rejetés et retraités au
morceau suivant, si bien qu'un mot coupé n'est jamais validé. La langue est détectée une fois,
sur les 30 premières secondes, puis imposée. La fin du texte validé sert de contexte au morceau
suivant. Après chaque morceau, un point de reprise est écrit
(`<cache>/transcribe-jobs/<sha512>.json`). Après un plantage, `resume_pending` repart de là.

**Direct.** Toutes les secondes d'audio nouveau, la fenêtre (au plus 24 s) est reconnue. Les mots
sur lesquels deux passes successives s'accordent sont validés et ne changent plus. Le reste forme
la queue provisoire, remplacée à chaque passe. Les mots validés forment des segments, fermés sur
une fin de phrase, après 1,5 s de silence ou au bout de 15 s. La fenêtre est coupée à la fin du
dernier segment fermé. À l'arrêt, une dernière passe valide tout. Trois sources sont possibles. **Source recommandée** : la prise PCM de `nb-audio`
(`LiveSource::Tap { reader: audio_service.subscribe_pcm(DEFAULT_TAP_CAPACITY)?, fallback:
Some(<flux>.ogg) }`). Elle lit toutes les 20 ms des blocs horodatés sur le fichier. La latence
mesurée entre la capture et l'audio disponible est d'environ 13 ms en moyenne, 70 ms au maximum. Les
blocs jetés sont comblés par l'Ogg, sinon par du silence. Si la prise se tait plus de 1,5 s, la
session revient au suivi de l'Ogg. Les deux autres sources : le PCM poussé par l'hôte
(`LiveSession::push_pcm`), et le fichier `<flux>.ogg` seul (`LiveSource::OggFile`, secours). Le
fichier seul ajoute une latence d'environ 690 ms en moyenne, 1,27 s au maximum, car `nb-audio`
l'écrit page par page, à raison d'une page par seconde.

**Annulation.** Un drapeau est vérifié par ggml pendant l'inférence (rappel d'abandon) et entre
les morceaux. Une annulation volontaire efface le point de reprise.

## Brancher dans nb-app

Fonction `transcribe` de `nb-app` (module `transcribe`) : `TranscribeController::native(store,
cache_dir)`, commandes `TranscribeCommand`, `tick` à chaque tour d'horloge, `view(store, note,
position de lecture)` → `TranscriptViewRecord`. Sur wasm, `without_engine` : vue, persistance et
recherche seulement.

## Tests

```sh
# logique (sans modèle) : découpe, reprise, direct, OggTail, .ntb, téléchargement local
CARGO_TARGET_DIR=target-transcribe cargo test -p nb-transcribe
# bout en bout avec whisper.cpp (télécharge tiny + base dans models/, voix `say` de macOS)
CARGO_TARGET_DIR=target-transcribe cargo test -p nb-transcribe --release --test whisper_e2e -- --ignored --nocapture --test-threads=1
```

`models/` et `testdata/` sont ignorés par git.

## Mesures (13 novembre 2026, Intel i9-9880H 8 cœurs / 16 fils, CPU seul, 8 fils ggml)

La machine était **chargée** par d'autres compilations (charge moyenne 30 à 260 pour 16 fils
logiques) : les temps muraux sont pessimistes. Audio : voix `say` (Thomas en français 36,7 s,
Samantha en anglais 34,5 s).

| Mesure | tiny | base |
|---|---|---|
| WER après coup, français | 20,4 % | 9,7 % |
| WER après coup, anglais | 5,0 % | 5,9 % |
| Langue détectée | fr / en, justes | fr / en, justes |
| RTF mural après coup (charge ≈ 60) | 0,13–0,14 | 0,24–0,28 |
| WER après coup depuis l'Ogg/Opus de Dowze Note (fr) | — | 8,7 % |
| WER avec des morceaux de 15 s au lieu de 2 min (fr) | — | 9,7 % |
| Direct simulé (pas 2 s) : WER fr / en | — | 7,8 % / 5,0 % |
| Direct : écart avec l'après coup (WER direct ↔ après coup) fr / en | — | 5,9 % / 1,0 % |
| Direct simulé : passe moyenne / max (pas 2000 ms), charge ≈ 40 | — | 1,0–1,5 s / 1,6–2,7 s |
| Direct réel (fichier Ogg écrit au rythme de l'horloge) : RTF, retard max de l'affichage, WER (en, charge 31) | — | 0,47, 2,2 s, 4,0 % |
| Annulation : délai demande → arrêt | 49–86 ms | — |
| Plantage (SIGKILL) puis reprise : reprise à, WER final (fr) | 21 %, 21,4 % | — |

Le temps réel n'est **pas encore vérifié sur une machine au repos** : le test le vérifie quand la
charge est inférieure au nombre de cœurs, et se contente d'afficher la mesure sinon.

## Web : évaluation et décision

Tailles des modules et vitesses wasm : estimations (non mesurées ici) ; tailles des modèles : exactes.

| Option | Taille à charger | Vitesse attendue | Contraintes | Verdict |
|---|---|---|---|---|
| whisper.cpp compilé en wasm (Emscripten, SIMD + pthreads) | module ≈ 1–2 Mo + modèle : `tiny-q5_1` 32 Mo, `base-q5_1` 60 Mo (Cache API / IndexedDB) | même code que le natif, 128 bits SIMD au lieu d'AVX2, fils par `SharedArrayBuffer` | chaîne Emscripten (C++) à côté de la chaîne Rust ; les fils exigent l'isolation cross-origin (COOP/COEP), qui casse les intégrations tierces (vidéos YouTube, PDF distants) de l'app Web ; mémoire wasm 32 bits | possible plus tard en **module séparé**, pas maintenant |
| candle-whisper en wasm (`wasm32-unknown-unknown`, pur Rust) | module ≈ 3–5 Mo + modèle safetensors (`tiny` 75 Mo, `base` 145 Mo ; quantifiés gguf plus petits) | **un seul fil** (pas de fils wasm en Rust stable), SIMD128 ; candle n'a **pas** de moteur WebGPU officiel | même chaîne que le reste du Web | trop lent pour le direct ; acceptable seulement pour `tiny` après coup |
| burn + wgpu (WebGPU) | idem candle | rapide si WebGPU (Chrome/Edge, Safari 26) | portages whisper communautaires, non maintenus | à surveiller |
| **Serveur** (`api-serveur.md` §14) | rien | modèle `large-v3-turbo` sur GPU serveur | réseau, quota `transcription_seconds` | **retenu** |

Mesure de référence (natif, ce portable Intel i9-9880H, 8 cœurs) : voir le rapport de mesures
dans les tests (`whisper_e2e`). Un fil wasm SIMD128 est 2 à 4 fois plus lent qu'un fil natif
AVX2. `base` demande donc plusieurs fois le temps réel en wasm mono-fil : le direct ne tient pas sur
un portable moyen, et l'après-coup d'une heure de cours prendrait des heures dans un onglet.

**Décision.** Le Web passe par le serveur. Le cœur de `nb-transcribe` (transcription, langues,
direct « préfixe stable + queue », persistance, recherche) compile déjà en wasm ; il ne manque que
le moteur. Un module wasm pourra plus tard implémenter `Recognizer` et se brancher sans changer
le reste.

Points d'accès utilisés par la coquille Web (déjà décrits dans `docs/specs/api-serveur.md` §14) :

* **Après coup** : `POST /v1/transcriptions {recording_sha512, note_id, language: "auto"|code}` →
  `{job_id}` (l'audio est déjà un asset, §6), puis `GET /v1/transcriptions/{job_id}` →
  `{state, segments:[{start_ms, end_ms, text, speaker?}], language}`. La coquille convertit le
  résultat en `Transcript` (`producer.engine = "server"`, `words` vides) et le passe à
  `TranscribeController::insert_transcript` : vue, persistance et recherche sont les mêmes.
* **Direct** : WebSocket `wss://<hôte>/v1/live-transcription` ; `start {codec: opus 16 kHz mono,
  language?}`, trames `audio` (en-tête `{chunk_index, start_ms}`), `partial {segment_id, start_ms,
  text}` → queue provisoire, `final {segment_id, start_ms, end_ms, text}` → segment fermé (mêmes
  champs que `LiveUpdate`), `stopped {reason}` → bandeau « Transcription en direct interrompue »
  (`LiveView::incomplete`). Côté serveur, le même accord local (`live.rs`) peut tourner tel quel
  avec whisper.cpp.
