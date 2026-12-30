# nb-audio — l'audio de Dowze Note

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

`nb-audio` enregistre l'audio pendant la prise de notes, le relit, synchronise l'encre avec le son
(« relecture synchronisée ») et monte les enregistrements. Tout est en Rust, codecs compris :

- Opus est encodé par `ropus`, un portage Rust de la référence xiph qui produit les mêmes octets ;
- le décodage passe par `symphonia` et `symphonia-opus`. Il lit Ogg/Opus, WebM/Opus, M4A/AAC, MP3,
  WAV, FLAC et Vorbis.

Le crate se compile pour macOS, Windows, Linux, iOS et `wasm32-unknown-unknown`. Il dépend seulement
de `nb-model`.

Références : `docs/adr/ADR-007-audio.md` (décisions), `docs/specs/ecrans/26-audio.md`,
`docs/specs/etats-ui.md` §4.1, `docs/specs/persistance.md` §8 et `docs/specs/format-ntb.md` §6.12.

```text
src/
  pcm.rs          formats, conversions, signaux de test, minuteur m:ss
  resample.rs     conversion de fréquence en flux (sinc fenêtré polyphase)
  meter.rs        vumètre ; alertes « volume faible » et « aucun son » ; arrêt après 15 min sans son
  opus.rs         encodeur Opus (64 kbit/s, mono, 48 kHz, trames de 20 ms), OpusHead, OpusTags
  ogg.rs          écriture Ogg page par page, lecture des pages, réparation d'un fichier tronqué
  container.rs    WAV et M4A (Opus dans MP4) pour l'export
  decode.rs       décodage en flux avec saut précis (pré-roulage de 80 ms, délai d'encodeur)
  session.rs      session d'enregistrement : pauses (prises), horloge audio, validation, récupération
  store.rs        flux sur disque (<id>.ogg et <id>.meta), flux prêts à valider (natif)
  timeline.rs     segments conservés, frise de plusieurs enregistrements, lecture ↔ horloge audio
  stretch.rs      WSOLA : vitesse de 0,5× à 2× sans changer la hauteur
  dsp.rs          égaliseur 5 bandes, amplification de la voix (compresseur, limiteur)
  player.rs       moteur de lecture : frise, sauts, vitesse, effets, sortie à toute fréquence
  output.rs       sortie native cpal (fil d'alimentation et tampon temps réel)
  tap.rs          prise PCM en direct (transcription) : blocs horodatés, sans allocation
  replay.rs       relecture synchronisée : état visible, tracé progressif, toucher pour sauter
  edit.rs         renommer, rogner, scinder, fusionner, supprimer, réordonner, exporter → ops
  capture/        enregistreurs : cpal (natif), Web (AudioWorklet, MediaRecorder), synthétique ;
                  mix.rs : mixage micro + son système (dérive, atténuation d'écho) ;
                  system/ : son système (macOS prise Core Audio + ScreenCaptureKit,
                  Windows WASAPI en boucle, Linux moniteur PulseAudio/PipeWire)
  platform/       maintien éveillé, interruptions, session audio iOS
  service.rs      AudioService : la façade pour nb-app
```

## Ce qu'il faut savoir

**Horloge audio.** Une op a un temps audio : son `audio_time`, sinon son `client_time`. Ce temps
est en ms Unix, sur la même horloge que `StartTime` et `EndTime` des enregistrements. Pendant une
capture, `audio_time` vaut le début de l'enregistrement plus la durée déjà enregistrée. Il reste
figé pendant une pause.
Un trait est validé avec `audio_time` pris au moment où le stylet touche l'écran, et avec
`audio_duration` = moment où le stylet se lève − moment où il touche (en ms).

**Segments.** La `Segmentation` liste les morceaux conservés du fichier. Chaque pause et reprise
crée une prise, et les prises se suivent sans trou. Rogner et scinder ne réécrivent jamais l'audio.
Scinder crée un second enregistrement sur le même asset, si bien que l'encre reste synchronisée.

**Durabilité.** Le fichier reçoit une page Ogg par seconde, et le disque est synchronisé toutes les
10 pages. Un plantage fait donc perdre au plus environ 1 s. Un flux de 3 s ou moins est jeté. Un flux
abandonné depuis plus de 30 s est réparé, puis validé au démarrage suivant.

**Relecture.** `ReplayController::update(position)` est appelé à chaque image. L'entité tracée
reçoit une opacité, une mise en évidence et la fraction de chemin à dessiner (`partial_path`).
`seek_time_for_entity` donne la correspondance inverse : toucher une entité renvoie l'instant où
elle a été écrite. `ExactReplay` calcule l'état exact à un instant donné : déplacements et
suppressions sont pris en compte, et le résultat est mis en cache entre deux ops.

**Prise PCM en direct.** `AudioService::subscribe_pcm(capacité)` rend un `PcmTapReader` : des
blocs mono 48 kHz, chacun avec sa position dans le fichier et son instant sur l'horloge de la note.
Ils arrivent au fil de la capture, sans attendre la page Ogg d'une seconde. Côté capture, il n'y a
ni allocation ni verrou : la prise utilise deux tampons circulaires `rtrb` préalloués. Si l'abonné
prend du retard, des blocs entiers sont jetés et comptés (`dropped_blocks`, `dropped_samples`).
`recording_stream()` donne l'identifiant du flux en cours, donc le chemin de son `.ogg`.

**Réunions.** `AudioService::set_sources(SourceSelection::Both)` enregistre le micro et le son de
l'ordinateur, mixés en un seul flux sur l'horloge du micro (la dérive est corrigée).
`system_audio_status()` et `request_system_audio_permission()` donnent le moteur, la permission et
le réglage système à ouvrir. Le modèle de vue expose `mic_level`, `system_level`, `mix_stats` et
`system_audio`.

## Brancher dans nb-app

`AudioService` (un seul pour toute l'app) se construit avec :

- une fabrique d'enregistreurs : `CpalFactory::new(<données>/audio-streams)` en natif, `WebFactory`
  sur le Web ;
- `SystemKeepAwake` pour empêcher la mise en veille ;
- un créateur de lecteur : `RealtimePlayer::new(engine, None)` en natif, `ManualPlayer` sur le Web ;
- un générateur d'UUID.

Le temps (`now_ms`) est toujours fourni par l'hôte.

Commandes : `start_recording`, `skip_countdown`, `pause_recording`, `resume_recording`,
`stop_recording`, `select_input`, `toggle_playback`, `play_recording`, `seek`, `skip`, `scrub`,
`set_speed`, `set_voice_boost`, `set_eq`, `tap_entity`, `tap_char`, `rename`, `trim`, `split`,
`delete`, `reorder`, `merge`, `export`.

À chaque image, l'hôte appelle :

- `tick(now)` ;
- `view_model(note affichée)` ;
- `replay_frame()` et `replay().entity_state(id)` pour le rendu ;
- `note.set_audio_time(service.audio_time(note, now))` avant de valider des ops.

Événements à traiter :

| Événement | Ce que fait nb-app |
|---|---|
| `CommitRecording` | Ranger l'asset, publier l'op sans entrée d'annulation, puis appeler `commit_settled(stream_id)` |
| `Commit(ops)` | Publier avec `note.commit_group` (annulable) |
| `StoreAsset` | Ranger l'asset avant le `Commit` qui suit |
| `Notice` / `DismissNotice` | Afficher ou fermer un toast (clés de la spécification) |

Avant de quitter, de supprimer une note ou de changer de note, nb-app appelle `guard(action)`. Au
démarrage, il appelle `recover_streams(now)`.

## Tests

```sh
CARGO_TARGET_DIR=target-audio cargo test -p nb-audio
CARGO_TARGET_DIR=target-audio cargo clippy -p nb-audio --all-targets -- -D warnings
CARGO_TARGET_DIR=target-audio cargo clippy -p nb-audio --target wasm32-unknown-unknown -- -D warnings
CARGO_TARGET_DIR=target-audio cargo clippy -p nb-audio --target aarch64-apple-ios -- -D warnings
# micro réel (peut attendre l'autorisation d'accès au micro de macOS) :
CARGO_TARGET_DIR=target-audio cargo test -p nb-audio --test real_device -- --ignored --nocapture
```

Ce que couvrent les tests :

- aller-retour encodage → décodage (longueur exacte, corrélation > 0,9) ;
- saut précis à l'échantillon ;
- réparation d'un fichier tronqué, en mémoire et sur disque ;
- écriture incrémentale ;
- pauses et reprises (prises, horloge figée) ;
- frise de plusieurs enregistrements rognés ;
- durée de lecture à 0,5–2× et hauteur conservée ;
- égaliseur et amplification de la voix ;
- relecture sur des notes synthétiques : traits, texte, pause, tracé progressif, toucher pour sauter ;
- rogner, scinder et fusionner sans perdre la synchronisation ;
- refus de fusionner un audio importé ;
- fusion avec un nouvel asset ;
- export WAV, Ogg et M4A relus ;
- `AudioService` : décompte, une seule capture à la fois, réservations, alertes, arrêts
  automatiques, récupération, lecture.

## Limites connues

- L'export M4A contient de l'Opus, pas de l'AAC. Un encodeur AAC reste à brancher : AudioToolbox sur
  Apple, Media Foundation sur Windows.
- Le son système n'a été vérifié pour de vrai que sur macOS (prise Core Audio), et sans la
  permission : la prise livre du silence. WASAPI et le moniteur PulseAudio sont seulement vérifiés
  par le compilateur. Aucune annulation d'écho adaptative : le micro est simplement atténué.
- Sur le Web, changer de micro passe par un nouveau `getUserMedia`, qui est asynchrone. C'est la
  coquille qui le fait.
- Les seuils des alertes, les bandes de l'égaliseur et l'amplification de la voix sont provisoires.
  Ils seront mesurés sur le banc.
