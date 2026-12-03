// Dowze Note Web : AudioWorklet de capture. Mélange les canaux en mono et envoie des blocs de 2048
// échantillons au Web Worker d'encodage par le MessagePort reçu (le fil principal ne voit pas le
// PCM). Chargé à l'ouverture de l'éditeur (contexte audio suspendu), pas au premier appui.
class DowzeNoteCapture extends AudioWorkletProcessor {
  constructor() {
    super();
    this.out = null;
    this.buf = new Float32Array(2048);
    this.n = 0;
    this.port.onmessage = (e) => {
      if (e.data && e.data.port) this.out = e.data.port;
      if (e.data && e.data.detach) this.out = null;
    };
  }
  process(inputs) {
    const ch = inputs[0];
    if (this.out && ch && ch.length) {
      const nc = ch.length, len = ch[0].length;
      for (let i = 0; i < len; i++) {
        let s = 0;
        for (let c = 0; c < nc; c++) s += ch[c][i];
        this.buf[this.n++] = s / nc;
        if (this.n === this.buf.length) {
          this.out.postMessage(this.buf, [this.buf.buffer]);
          this.buf = new Float32Array(2048);
          this.n = 0;
        }
      }
    }
    return true;
  }
}
registerProcessor("dowze-note-capture", DowzeNoteCapture);
