//! Décodage des jetons (identifiant → texte) depuis un `tokenizer.json` Hugging Face, sans le
//! crate `tokenizers` (dépendances C, pas de wasm) : seule la **détokenisation** est utile ici.
//!
//! * BPE « ByteLevel » (RoBERTa, GPT-2) : table d'octets inverse de GPT-2 ;
//! * Unigram / SentencePiece (« Metaspace ») : `▁` → espace.

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    ByteLevel,
    Metaspace,
}

/// Table inverse d'un vocabulaire.
#[derive(Clone, Debug)]
pub struct Detokenizer {
    vocab: Vec<String>,
    special: Vec<bool>,
    kind: Kind,
    byte_of: HashMap<char, u8>,
}

/// Table GPT-2 octet → caractère imprimable.
fn bytes_to_unicode() -> Vec<(u8, char)> {
    let mut bs: Vec<u32> = (b'!' as u32..=b'~' as u32).chain(0xA1..=0xAC).chain(0xAE..=0xFF).collect();
    let mut cs = bs.clone();
    let mut n = 0;
    for b in 0..256u32 {
        if !bs.contains(&b) {
            bs.push(b);
            cs.push(256 + n);
            n += 1;
        }
    }
    bs.into_iter().zip(cs).map(|(b, c)| (b as u8, char::from_u32(c).unwrap_or('?'))).collect()
}

impl Detokenizer {
    /// Lit un `tokenizer.json`.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let v: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let model = &v["model"];
        let mut vocab: Vec<String> = Vec::new();
        match model["type"].as_str() {
            Some("BPE") | Some("WordPiece") | Some("WordLevel") => {
                let map = model["vocab"].as_object().ok_or("vocabulaire absent")?;
                vocab = vec![String::new(); map.len()];
                for (tok, id) in map {
                    let id = id.as_u64().ok_or("identifiant invalide")? as usize;
                    if id >= vocab.len() {
                        vocab.resize(id + 1, String::new());
                    }
                    vocab[id] = tok.clone();
                }
            }
            Some("Unigram") => {
                for e in model["vocab"].as_array().ok_or("vocabulaire absent")? {
                    vocab.push(e[0].as_str().unwrap_or("").to_owned());
                }
            }
            other => return Err(format!("modèle de tokeniseur non pris en charge : {other:?}")),
        }
        let mut special = vec![false; vocab.len()];
        for a in v["added_tokens"].as_array().into_iter().flatten() {
            let id = a["id"].as_u64().unwrap_or(0) as usize;
            if id >= vocab.len() {
                vocab.resize(id + 1, String::new());
                special.resize(id + 1, false);
            }
            vocab[id] = a["content"].as_str().unwrap_or("").to_owned();
            special[id] = a["special"].as_bool().unwrap_or(true);
        }
        let dec = v["decoder"]["type"].as_str().unwrap_or("");
        let pre = v["pre_tokenizer"]["type"].as_str().unwrap_or("");
        let kind = if dec == "ByteLevel" || pre == "ByteLevel" { Kind::ByteLevel } else { Kind::Metaspace };
        let byte_of = bytes_to_unicode().into_iter().map(|(b, c)| (c, b)).collect();
        Ok(Detokenizer { vocab, special, kind, byte_of })
    }

    pub fn vocab_size(&self) -> usize {
        self.vocab.len()
    }

    /// Texte d'une suite de jetons (jetons spéciaux omis).
    pub fn decode(&self, ids: &[u32]) -> String {
        let pieces = ids.iter().filter_map(|&i| {
            let i = i as usize;
            (i < self.vocab.len() && !self.special[i]).then(|| self.vocab[i].as_str())
        });
        match self.kind {
            Kind::ByteLevel => {
                let mut bytes = Vec::new();
                for p in pieces {
                    for c in p.chars() {
                        match self.byte_of.get(&c) {
                            Some(&b) => bytes.push(b),
                            None => bytes.extend(c.to_string().as_bytes()),
                        }
                    }
                }
                String::from_utf8_lossy(&bytes).trim().to_owned()
            }
            Kind::Metaspace => pieces.collect::<String>().replace('\u{2581}', " ").trim().to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_level_and_metaspace() {
        let bpe = r#"{"model":{"type":"BPE","vocab":{"<s>":0,"Ġhello":1,"Ġw":2,"orld":3,"Ã©":4}},"added_tokens":[{"id":0,"content":"<s>","special":true}],"decoder":{"type":"ByteLevel"}}"#;
        let d = Detokenizer::from_json(bpe).unwrap();
        assert_eq!(d.decode(&[0, 1, 2, 3]), "hello world");
        assert_eq!(d.decode(&[4]), "é");
        let uni = r#"{"model":{"type":"Unigram","vocab":[["<s>",0.0],["▁bon",-1.0],["jour",-2.0],["▁à",-3.0]]},"added_tokens":[{"id":0,"content":"<s>","special":true}],"decoder":{"type":"Metaspace"}}"#;
        let d = Detokenizer::from_json(uni).unwrap();
        assert_eq!(d.decode(&[0, 1, 2, 3]), "bonjour à");
    }
}
