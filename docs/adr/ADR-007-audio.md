# ADR-007 — Audio : Opus pur Rust, Ogg écrit seconde par seconde, horloge audio de la note, WSOLA

**Français** | [English](../en/adr/ADR-007-audio.md) | [简体中文](../zh-CN/adr/ADR-007-audio.md)

- **Statut** : proposé (phase 2, réalisé dans `engine/crates/nb-audio`)
- **Date** : 13 novembre 2026
- **Portée** : capture, encodage, stockage durable et récupération, lecture, vitesse, réglage du son,
  relecture synchronisée, montage, export ; crochets de plateforme (veille, interruptions, session iOS,
  son système)
- **Documents liés** : `docs/PLAN_PRODUCTION.md` §3.1 (`nb-audio`), §4 phase 2, §7 n°7 ;
  `docs/INVENTAIRE_FONCTIONS.md` §9 ; `docs/specs/ecrans/26-audio.md` ; `docs/specs/etats-ui.md` §4.1 ;
  `docs/specs/persistance.md` §8, §10 ; `docs/specs/format-ntb.md` §4 (`AudioTime`), §6.12 ;
  `engine/crates/nb-audio/README.md`

## Contexte

La relecture synchronisée (l'encre réapparaît au rythme de l'audio, toucher un trait saute au moment
où il a été écrit) est l'une des 15 fonctions les plus difficiles du plan. Elle repose sur trois
choses : un horodatage audio par op (`Op::audio_time`), des enregistrements segmentés
(`CreateRecording`/`ModifyRecording`, `Segmentation`), et un audio qui ne se perd pas (plantage,
coupure). Les cibles vont du navigateur (wasm, sans fil d'exécution) à l'iPad. L'app de référence
enregistre en webm/opus ou mp4 via `MediaRecorder` sur le Web, à 64 kbit/s, par tranches de 1 s.

Contraintes : 100 % Rust ; même code de codec partout (aucune bibliothèque C à lier sur iOS ni à
compiler pour wasm) ; licences compatibles MIT/Apache.

## Décisions

### 1. Codec : Opus 64 kbit/s mono 48 kHz, encodé par `ropus`, décodé par `symphonia` + `symphonia-opus`

| Option | Pour | Contre | Verdict |
|---|---|---|---|
| **ropus** (portage Rust de libopus, virgule fixe) | Bit à bit identique à la référence xiph ; pur Rust ; wasm ; BSD-3 | Jeune (0.12) ; MSRV 1.88 | **Encodage** |
| `opus` / `audiopus` (libopus) | Éprouvé | C à compiler pour iOS, Android, wasm | Rejeté |
| `MediaRecorder` / WebCodecs (Web seulement) | Rien à embarquer | Deux formats (webm, mp4 sur Safari), deux chemins de code | **Secours Web** (`WebMediaRecorder`) |
| **symphonia 0.6 + symphonia-opus** | Pur Rust ; Ogg, WebM, MP4/M4A (AAC), MP3, WAV, FLAC ; MPL-2.0 (copyleft par fichier, compatible) | `isomp4` 0.6.1 lit mal le `pre-skip` de `dOps` | **Décodage** |

Réglages : application « Audio » (meilleure fidélité de forme d'onde que « VoIP » : corrélation
> 0,9 contre 0,74 sur la voix synthétique des tests), `Signal::Voice`, VBR, complexité 8, DTX coupé
(une trame toutes les 20 ms : la durée du fichier reste exacte).

### 2. Conteneur : Ogg Opus écrit par nous, une page par seconde

L'écrivain Ogg (CRC, laçage, granules RFC 7845) tient en 300 lignes et donne le contrôle exact des
pages : une page = 50 paquets = 1 s, écrite et vidée vers le système à chaque page, synchronisée
sur disque toutes les 10 pages. Le dernier paquet est retenu pour que la page finale (`EOS`) porte
la granule de fin exacte (`pre-skip + échantillons réels`, rognage de la dernière trame). Un
plantage perd au plus ~1 s ; une coupure de courant au plus ~10 s. `ogg::recover` garde le plus
long préfixe de pages valides et pose `EOS` sur la dernière. WebM n'est pas écrit (seulement lu) :
Ogg suffit et se répare trivialement.

**Piège corrigé** : la granule compte les échantillons **décodés**, `pre-skip` compris ; la fin de
flux exige de pousser `pre-skip` échantillons de silence dans l'encodeur (`OpusEncoder::finish`).
Le décodeur Dowze Note jette les trames d'horodatage inférieur au délai de la piste (`track.delay`), ce
que symphonia ne fait pas lui-même.

### 3. Flux durables et validation (`persistance.md` §8)

Un flux = audio ajouté + fiche texte (`StreamMeta` : id, note, début, MIME, durée, prises, dernière
mise à jour, fermé), remplacée atomiquement. Natif : `FileStreamStore` (`<id>.ogg`, `<id>.meta`) ;
Web : morceaux en mémoire (`MemoryStream`) que la coquille range dans IndexedDB (`audioSegment`).
À l'arrêt : ≤ 3 000 ms → jeté ; sinon SHA-512 → `AssetMeta` → `CreateRecording` (sans entrée
d'annulation). Au démarrage : les flux non fermés dont la mise à jour date de plus de 30 s sont
réparés et validés de la même façon.

### 4. Horloge audio de la note

`format-ntb.md` §6.12 : le temps audio d'une op est `audio_time`, sinon `client_time`, sur une
**horloge en ms Unix** commune avec `[StartTime, EndTime]` des enregistrements. Dowze Note l'écrit
pendant une capture : `audio_time = début + durée enregistrée` (figée pendant une pause,
interpolée ≤ 100 ms entre deux blocs reçus). Conséquences :

- `EndTime − StartTime` = durée du **fichier** (pas du temps mural) ; les pauses n'y figurent pas ;
- les prises (pause/reprise) deviennent des segments **contigus** de la `Segmentation` ;
- l'encre écrite pendant une pause est rattachée à l'instant de la pause ;
- l'encre écrite hors capture garde `client_time` et ne pointe vers aucun enregistrement.

Le commentaire de `nb_model::op::Op::audio_time` (« position dans l'enregistrement en cours »)
contredit la spécification ; nb-audio suit la spécification (horloge absolue) et le signale au
propriétaire de `nb-model`.

**Convention traits** : `nb-app` valide un trait avec `audio_time` = horloge **au poser** du
stylet et `audio_duration` = levée − pose. Le tracé est révélé de `audio_time` à
`audio_time + audio_duration`, au prorata de la longueur d'arc ; toucher le trait saute au poser.

### 5. Segmentation, frise, montage

`Segmentation` = morceaux **conservés** du fichier. Rogner et scinder ne réécrivent pas l'audio :
scinder crée un second `CreateRecording` sur le **même asset et le même intervalle**, avec la
seconde moitié des segments, donc la synchro reste exacte. Fusionner deux morceaux d'un même asset
réunit les segments ; fusionner des enregistrements différents produit un nouvel asset où chaque
audio garde sa place sur l'horloge (le vide entre eux est du silence encodé, retiré par la
segmentation ; écart maximal 6 h) — refusé pour un audio importé (règle de l'app de référence).
La frise de lecture met bout à bout les segments conservés de tous les enregistrements, dans
l'ordre de la liste (Z, sinon création).

### 6. Lecture : moteur « tiré », WSOLA, réglage du son

`PlaybackEngine` (sans E/S) : frise → décodage en flux avec saut précis (pré-roulage 80 ms) →
WSOLA (trames 32 ms, Hann 50 %, recherche ±8 ms, identité exacte à 1×) pour 0,5–2× sans changement
de hauteur → égaliseur 5 bandes et « amplification de la voix » (passe-haut, présence, compresseur
4:1, limiteur doux) → rééchantillonnage vers la sortie. Chaque échantillon garde sa position
source : la position affichée et la relecture de l'encre suivent exactement ce qu'on entend.
Natif : `RealtimePlayer` (fil d'alimentation + tampon `rtrb` de 100 ms vidé à chaque saut). Web :
le rappel WebAudio appelle `render` (`ManualPlayer`). Écrire WSOLA nous-mêmes (≈ 250 lignes) évite
une dépendance jeune et garde le suivi de position.

### 7. Capture et plateformes

| Plateforme | Capture | Veille | Interruptions |
|---|---|---|---|
| macOS, Windows, Linux | cpal → `rtrb` → fil d'encodage | IOKit / `SetThreadExecutionState` / `systemd-inhibit` | `DeviceChanged`, `DeviceNotAvailable` de cpal → bascule vers l'entrée par défaut, sinon arrêt + sauvegarde |
| iOS / iPadOS | cpal (CoreAudio) ; `AVAudioSession` `PlayAndRecord` + `DefaultToSpeaker` + `AllowBluetoothHFP` | session audio d'arrière-plan | la coquille traduit les notifications en `Interruption` |
| Web | `getUserMedia` → AudioWorklet (Blob URL) → Opus Rust ; `MediaRecorder` en secours | Screen Wake Lock (coquille) | `devicechange` (coquille) |
| Son système (Desktop, phase 5) | trait `SystemAudioCapture` + mixeur `Mixer2` | — | — |

Son système : voir §10.

### 8. Intégration : `AudioService`, sans dépendre de `nb-app`

`nb-audio` ne dépend que de `nb-model`. `AudioService` porte la machine d'états
(`etats-ui` §4.1), les réservations, les arrêts automatiques, les messages (clés de la
spécification), la lecture et la relecture ; il émet des événements (`CommitRecording`, `Commit`,
`StoreAsset`, `Notice`) que `nb-app` applique à sa note et à `nb-store`. Le temps est passé par
l'hôte : le service est déterministe et testé sans matériel.

### 9. Prise PCM en direct (transcription)

Le direct de `nb-transcribe` suivait le fichier Ogg qui grandit : il voyait donc l'audio avec une
seconde de retard environ. La session publie maintenant chaque bloc reçu vers des abonnés
(`subscribe_pcm`). Le bloc est en mono 48 kHz et porte sa position dans le fichier et son
instant sur l'horloge. Côté capture, deux tampons `rtrb` préalloués évitent toute allocation et
tout verrou. Un bloc qui ne tient pas est jeté entier et compté. L'abonné reconstruit un flux
continu aligné sur le fichier : il comble les trous avec l'Ogg, sinon avec du silence. Si la
prise se tait, il revient au suivi du fichier.

Latence mesurée entre la capture et la disponibilité pour le direct, sur une machine chargée :

| Chemin | Moyenne | Maximum |
|---|---|---|
| Suivi Ogg | ≈ 690 ms | ≈ 1,27 s |
| Prise PCM | ≈ 13 ms | ≈ 70 ms |

En natif, il faut ajouter au plus 10 ms pour le fil d'encodage et le tampon du périphérique.

### 10. Réunions : micro + son de l'ordinateur (phase 5)

**Un flux mixé, pas deux pistes.** `CreateRecording` porte un seul asset (`format-ntb.md` §6.12).
L'app de référence enregistre « le micro, éventuellement mixé avec le son de l'appareil »
(`persistance.md` §8.1). La transcription, la relecture et l'export ne lisent qu'un flux.
`MeetingMixer` mixe donc les deux sources en mono, avec un gain par source.

**Une horloge.** Le micro est la source maîtresse : il fixe le minuteur, l'horloge de la note et
la durée du fichier. Le son système passe par un rééchantillonneur adaptatif et une file de
60 ms. Un régulateur PI (erreur filtrée sur 1 s, anti-emballement, ±2 000 ppm) compense la
dérive entre les deux périphériques. Si le son système se tait (WASAPI ne livre rien quand rien
ne joue), la file est réamorcée sans perdre la correction acquise.

**Écho.** Sans casque, le micro capte les participants distants sortis des haut-parleurs. Quand
le son système est actif, le micro est atténué de 6 dB (attaque 10 ms, relâchement 300 ms).
Avec un casque, régler `duck_db = 0`. Il n'y a pas d'annulation d'écho adaptative : c'est une
question ouverte.

La prise PCM (§9) reçoit le mélange, comme le fichier.

**Moteurs :**

| Plateforme | Moteur | Permission | Vérifié |
|---|---|---|---|
| macOS 14.2+ | prise de processus Core Audio : tout sauf Dowze Note, appareil agrégé privé dont la sortie par défaut est l'horloge | « audio du système », sans API publique pour la consulter : `Unverified`, puis `Granted` dès qu'un échantillon non nul arrive | exécuté sur ce Mac : la prise et l'agrégat démarrent (48 kHz stéréo), mais livrent **du silence**, car la permission n'est pas accordée au processus de test |
| macOS 13+ (secours) | ScreenCaptureKit en audio seul | « Enregistrement de l'écran », lue par `CGPreflightScreenCaptureAccess` (ici `NotDetermined`) | compilé, non exécuté faute de permission |
| Windows 10+ | WASAPI en boucle sur la sortie par défaut | aucune | `clippy` pour `x86_64-pc-windows-msvc` |
| Linux | source `<puits>.monitor` par l'hôte PulseAudio de cpal (client pur Rust, aussi pour `pipewire-pulse`) | aucune | `clippy` pour `x86_64-unknown-linux-gnu`, avec un `alsa.pc` factice pour la sonde pkg-config d'alsa-sys |
| iOS, Android, Web | micro seul (`Unsupported`) | — | — |

**Sources demandées :** `SourceSelection::{Microphone, System, Both}`. Si le son système échoue
avec « les deux », le micro continue seul, avec le message `errorRecordingNoSystemAudioTitle`.
Avec « système seul », le démarrage est refusé.

## Valeurs provisoires (à relever sur le banc)

Seuils du vumètre et des avertissements (volume faible −50 dBFS RMS sur 10 s, aucun son après 5 s
de silence numérique, activité si crête ≥ −45 dBFS), bandes de l'égaliseur, réglages de
l'amplification de la voix, durée de mise en évidence de l'encre (1,5 s), opacité du futur (0,25).
Le saut des boutons est de **10 s** (spécification iPad) ; le cahier des charges du lot parlait de
15 s : `skip(delta)` accepte n'importe quelle valeur.

## Conséquences

- Positives : un seul codec et un seul format de fichier partout ; récupération après plantage
  testée ; synchro exacte après rognage, scission et fusion ; service testable sans micro.
- Négatives : export M4A en Opus-dans-MP4 (lu par Chrome, Firefox, Safari 17+, QuickTime récent)
  et non en AAC ; un encodeur AAC (AudioToolbox sur Apple, Media Foundation sur Windows) reste à
  brancher pour la compatibilité maximale. Le décodage MP4/Opus de symphonia 0.6.1 a un défaut de
  `pre-skip`. Pages d'1 s : jusqu'à ~1 s perdue en cas de plantage.
