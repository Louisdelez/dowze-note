//! Étude : paquets de cartes (flashcards) d'une note et répétition espacée.
//!
//! * Les **paquets** et les **cartes** sont des entités de la note (sans placement), créées et
//!   modifiées par des ops ordinaires ([`Payload::Study`](crate::op::Payload::Study)) : elles se
//!   synchronisent et s'annulent comme le reste, et se suppriment par `SetDeleted`. Ces ops
//!   n'ont pas d'équivalent `.ntb` (le matériel d'étude de Notability vit côté service).
//! * Chaque face porte du texte enrichi (plages de style), et facultativement un extrait
//!   d'encre (chemins encodés comme ceux de `.ntb`) ou une image.
//! * La **progression** (révisions Again / Hard / Good / Easy) est propre à l'utilisateur : elle
//!   n'entre pas dans le journal partagé. [`Scheduler`] rejoue un journal de [`Review`]
//!   de façon déterministe (algorithme de la famille SM-2).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ids::{AssetHash, EntityId, OpId, PageId};
use crate::lww::lww_record;
use crate::text::CharStyle;
use crate::values::{Color, Rect, Size};

// ---------------------------------------------------------------------------------------------
// Données

/// Plage de style d'une face (positions en caractères Unicode, `start..end`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StyledSpan {
    /// Début.
    pub start: u32,
    /// Fin (exclue).
    pub end: u32,
    /// Style.
    pub style: CharStyle,
}

/// Trait d'un extrait d'encre.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SnippetStroke {
    /// Couleur.
    pub color: Color,
    /// Épaisseur.
    pub width: f32,
    /// Éléments de chemin encodés ([`crate::path`]), relatifs au coin de l'extrait.
    pub path: Vec<u8>,
}

/// Extrait d'encre copié d'une page (lasso → « Créer une carte »).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InkSnippet {
    /// Taille de l'extrait.
    pub size: Size,
    /// Traits.
    pub strokes: Vec<SnippetStroke>,
    /// Origine dans la note (page et zone), pour « aller à la source ».
    pub source: Option<(PageId, Rect)>,
}

/// Face d'une carte.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CardFace {
    /// Texte.
    pub text: String,
    /// Styles.
    pub spans: Vec<StyledSpan>,
    /// Extrait d'encre.
    pub ink: Option<InkSnippet>,
    /// Image.
    pub image: Option<AssetHash>,
}

impl CardFace {
    /// Face de texte brut.
    pub fn plain(text: impl Into<String>) -> Self {
        CardFace { text: text.into(), ..Default::default() }
    }

    /// Vrai si la face n'a aucun contenu.
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty() && self.ink.is_none() && self.image.is_none()
    }
}

/// Provenance d'une carte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardOrigin {
    /// Saisie dans l'application.
    #[default]
    Manual,
    /// Importée (TXT, CSV, APKG).
    Imported,
    /// Générée par le service (Learn).
    Generated,
}

lww_record! {
    /// Paquet de cartes d'une note.
    DeckProps / DeckPatch / DeckState {
        /// Nom.
        name: String = String::new(),
        /// Description.
        description: String = String::new(),
        /// Langue du matériel d'étude (BCP 47).
        language: Option<String> = None,
        /// Rang d'affichage (sinon l'ordre de création).
        order: Option<f64> = None,
    }
}

lww_record! {
    /// Carte (recto / verso).
    CardProps / CardPatch / CardState {
        /// Paquet.
        deck: EntityId = OpId::ZERO,
        /// Recto (terme, question).
        front: CardFace = CardFace::default(),
        /// Verso (définition, réponse).
        back: CardFace = CardFace::default(),
        /// Provenance.
        origin: CardOrigin = CardOrigin::Manual,
        /// Suspendue (exclue des révisions).
        suspended: bool = false,
        /// Rang dans le paquet (sinon l'ordre de création).
        order: Option<f64> = None,
    }
}

/// Op d'étude.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum StudyOp {
    /// Crée un paquet (entité `op`).
    CreateDeck(DeckProps),
    /// Modifie un paquet.
    ModifyDeck {
        /// Paquet.
        deck: EntityId,
        /// Champs.
        patch: DeckPatch,
    },
    /// Crée une carte (entité `op`).
    CreateCard(CardProps),
    /// Modifie une carte.
    ModifyCard {
        /// Carte.
        card: EntityId,
        /// Champs.
        patch: CardPatch,
    },
}

impl StudyOp {
    /// Dépendances causales.
    pub fn dependencies(&self, out: &mut Vec<OpId>) {
        match self {
            StudyOp::CreateDeck(_) => {}
            StudyOp::ModifyDeck { deck, .. } => out.push(*deck),
            StudyOp::CreateCard(c) => out.push(c.deck),
            StudyOp::ModifyCard { card, patch } => {
                out.push(*card);
                out.extend(patch.deck);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Répétition espacée

/// Note de révision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Rating {
    /// À revoir (oubliée).
    Again,
    /// Difficile.
    Hard,
    /// Bien.
    Good,
    /// Facile.
    Easy,
}

/// Phase d'une carte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardPhase {
    /// Jamais révisée.
    New,
    /// En apprentissage (étapes courtes), `step` = étape courante.
    Learning {
        /// Étape.
        step: u8,
    },
    /// En révision (intervalles en jours).
    Review,
    /// Oubliée, réapprentissage.
    Relearning {
        /// Étape.
        step: u8,
    },
}

/// Révision enregistrée (journal propre à l'utilisateur).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Review {
    /// Carte.
    pub card: EntityId,
    /// Instant (ms Unix).
    pub at_ms: i64,
    /// Note.
    pub rating: Rating,
}

/// État de planification d'une carte.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CardSchedule {
    /// Phase.
    pub phase: CardPhase,
    /// Facteur de facilité (2,5 au départ, 1,3 au moins).
    pub ease: f32,
    /// Intervalle courant en jours (0 pendant l'apprentissage).
    pub interval_days: f32,
    /// Prochaine échéance (ms Unix).
    pub due_ms: i64,
    /// Nombre de révisions.
    pub reps: u32,
    /// Nombre d'oublis (Again en révision).
    pub lapses: u32,
    /// Dernière révision.
    pub last_ms: Option<i64>,
}

impl Default for CardSchedule {
    fn default() -> Self {
        CardSchedule { phase: CardPhase::New, ease: 2.5, interval_days: 0.0, due_ms: 0, reps: 0, lapses: 0, last_ms: None }
    }
}

/// Paramètres du planificateur.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SchedulerConfig {
    /// Étapes d'apprentissage (minutes).
    pub learning_steps_min: Vec<u32>,
    /// Étapes de réapprentissage (minutes).
    pub relearning_steps_min: Vec<u32>,
    /// Intervalle à la sortie de l'apprentissage par Good (jours).
    pub graduating_days: f32,
    /// Intervalle par Easy depuis l'apprentissage (jours).
    pub easy_days: f32,
    /// Bonus Easy.
    pub easy_bonus: f32,
    /// Multiplicateur Hard.
    pub hard_factor: f32,
    /// Facteur appliqué à l'intervalle après un oubli.
    pub lapse_factor: f32,
    /// Facilité minimale.
    pub min_ease: f32,
    /// Intervalle maximal (jours).
    pub max_days: f32,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        SchedulerConfig {
            learning_steps_min: vec![1, 10],
            relearning_steps_min: vec![10],
            graduating_days: 1.0,
            easy_days: 4.0,
            easy_bonus: 1.3,
            hard_factor: 1.2,
            lapse_factor: 0.0,
            min_ease: 1.3,
            max_days: 36_500.0,
        }
    }
}

const MINUTE: i64 = 60_000;
const DAY: i64 = 86_400_000;

fn days_ms(d: f32) -> i64 {
    (d as f64 * DAY as f64).round() as i64
}

impl SchedulerConfig {
    /// Applique une révision à un état (fonction pure).
    pub fn review(&self, s: &CardSchedule, rating: Rating, now: i64) -> CardSchedule {
        let mut n = *s;
        n.reps += 1;
        n.last_ms = Some(now);
        let step_due = |steps: &[u32], i: usize| now + steps.get(i).copied().unwrap_or(10) as i64 * MINUTE;
        let graduate = |n: &mut CardSchedule, days: f32| {
            n.phase = CardPhase::Review;
            n.interval_days = days.min(self.max_days);
            n.due_ms = now + days_ms(n.interval_days);
        };
        match s.phase {
            CardPhase::New | CardPhase::Learning { .. } | CardPhase::Relearning { .. } => {
                let relearn = matches!(s.phase, CardPhase::Relearning { .. });
                let steps = if relearn { &self.relearning_steps_min } else { &self.learning_steps_min };
                let step = match s.phase {
                    CardPhase::Learning { step } | CardPhase::Relearning { step } => step as usize,
                    _ => 0,
                };
                let phase = |step: usize| {
                    let step = step.min(u8::MAX as usize) as u8;
                    if relearn {
                        CardPhase::Relearning { step }
                    } else {
                        CardPhase::Learning { step }
                    }
                };
                let after_lapse = (s.interval_days * self.lapse_factor).max(1.0);
                match rating {
                    Rating::Again => {
                        n.phase = phase(0);
                        n.due_ms = step_due(steps, 0);
                    }
                    Rating::Hard => {
                        // Répète l'étape (moyenne de l'étape et de la suivante pour la première).
                        n.phase = phase(step);
                        let a = steps.get(step).copied().unwrap_or(10) as i64;
                        let b = steps.get(step + 1).copied().map_or(a, |b| b as i64);
                        n.due_ms = now + if step == 0 { (a + b) / 2 } else { a } * MINUTE;
                    }
                    Rating::Good => {
                        if step + 1 < steps.len() {
                            n.phase = phase(step + 1);
                            n.due_ms = step_due(steps, step + 1);
                        } else if relearn {
                            graduate(&mut n, after_lapse);
                        } else {
                            graduate(&mut n, self.graduating_days);
                        }
                    }
                    Rating::Easy => {
                        if relearn {
                            graduate(&mut n, after_lapse * self.easy_bonus);
                        } else {
                            graduate(&mut n, self.easy_days);
                        }
                    }
                }
            }
            CardPhase::Review => {
                let ivl = s.interval_days.max(1.0);
                // Retard : une révision tardive réussie compte une partie du délai supplémentaire.
                let late_days = (now - s.due_ms).max(0) as f32 / DAY as f32;
                match rating {
                    Rating::Again => {
                        n.lapses += 1;
                        n.ease = (s.ease - 0.2).max(self.min_ease);
                        n.interval_days = ivl;
                        n.phase = CardPhase::Relearning { step: 0 };
                        n.due_ms = step_due(&self.relearning_steps_min, 0);
                        if self.relearning_steps_min.is_empty() {
                            graduate(&mut n, (ivl * self.lapse_factor).max(1.0));
                        }
                    }
                    Rating::Hard => {
                        n.ease = (s.ease - 0.15).max(self.min_ease);
                        graduate(&mut n, (ivl * self.hard_factor).max(ivl + 1.0));
                    }
                    Rating::Good => {
                        let next = (ivl + late_days / 2.0) * s.ease;
                        graduate(&mut n, next.max(ivl * self.hard_factor + 1.0));
                    }
                    Rating::Easy => {
                        n.ease = s.ease + 0.15;
                        let next = (ivl + late_days) * s.ease * self.easy_bonus;
                        graduate(&mut n, next.max(ivl * s.ease + 1.0));
                    }
                }
            }
        }
        n
    }

    /// Prochaines échéances pour chaque note possible (boutons « < 1 min », « 4 j »…).
    pub fn preview(&self, s: &CardSchedule, now: i64) -> [(Rating, i64); 4] {
        [Rating::Again, Rating::Hard, Rating::Good, Rating::Easy].map(|r| (r, self.review(s, r, now).due_ms - now))
    }
}

/// Planificateur : état de chaque carte obtenu en rejouant le journal de révisions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scheduler {
    /// Paramètres.
    pub config: SchedulerConfig,
    cards: BTreeMap<EntityId, CardSchedule>,
}

impl Scheduler {
    /// Planificateur vide.
    pub fn new(config: SchedulerConfig) -> Self {
        Scheduler { config, cards: BTreeMap::new() }
    }

    /// Rejoue un journal (trié par instant, puis par carte, pour un résultat déterministe).
    pub fn replay(config: SchedulerConfig, reviews: &[Review]) -> Self {
        let mut list = reviews.to_vec();
        list.sort_by(|a, b| a.at_ms.cmp(&b.at_ms).then(a.card.cmp(&b.card)).then(a.rating.cmp(&b.rating)));
        let mut s = Scheduler::new(config);
        for r in &list {
            s.apply(r);
        }
        s
    }

    /// Applique une révision.
    pub fn apply(&mut self, r: &Review) -> CardSchedule {
        let cur = self.cards.get(&r.card).copied().unwrap_or_default();
        let next = self.config.review(&cur, r.rating, r.at_ms);
        self.cards.insert(r.card, next);
        next
    }

    /// État d'une carte (nouvelle si jamais révisée).
    pub fn get(&self, card: EntityId) -> CardSchedule {
        self.cards.get(&card).copied().unwrap_or_default()
    }

    /// Oublie la progression (« Reset Progress ») des cartes données.
    pub fn reset(&mut self, cards: impl IntoIterator<Item = EntityId>) {
        for c in cards {
            self.cards.remove(&c);
        }
    }

    /// File de révision : cartes échues (apprentissage d'abord, puis par échéance), puis au
    /// plus `new_limit` cartes nouvelles dans l'ordre donné.
    pub fn queue(&self, cards: &[EntityId], now: i64, new_limit: usize) -> Vec<EntityId> {
        let mut due: Vec<(bool, i64, EntityId)> = Vec::new();
        let mut fresh = Vec::new();
        for c in cards {
            let s = self.get(*c);
            match s.phase {
                CardPhase::New => fresh.push(*c),
                CardPhase::Review if s.due_ms <= now => due.push((true, s.due_ms, *c)),
                CardPhase::Learning { .. } | CardPhase::Relearning { .. } if s.due_ms <= now => {
                    due.push((false, s.due_ms, *c))
                }
                _ => {}
            }
        }
        due.sort();
        due.into_iter().map(|(_, _, c)| c).chain(fresh.into_iter().take(new_limit)).collect()
    }

    /// Compteurs (nouvelles, en apprentissage, à réviser) pour un paquet.
    pub fn counts(&self, cards: &[EntityId], now: i64) -> DueCounts {
        let mut c = DueCounts::default();
        for id in cards {
            let s = self.get(*id);
            match s.phase {
                CardPhase::New => c.new += 1,
                CardPhase::Learning { .. } | CardPhase::Relearning { .. } if s.due_ms <= now => c.learning += 1,
                CardPhase::Review if s.due_ms <= now => c.review += 1,
                _ => {}
            }
        }
        c
    }
}

/// Compteurs d'un paquet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DueCounts {
    /// Nouvelles.
    pub new: usize,
    /// En apprentissage, échues.
    pub learning: usize,
    /// À réviser, échues.
    pub review: usize,
}

// ---------------------------------------------------------------------------------------------
// Lecture et édition

/// Paquet matérialisé (vue).
#[derive(Clone, Debug, PartialEq)]
pub struct DeckView<'a> {
    /// Identifiant.
    pub id: EntityId,
    /// Champs.
    pub state: &'a DeckState,
}

/// Carte matérialisée (vue).
#[derive(Clone, Debug, PartialEq)]
pub struct CardView<'a> {
    /// Identifiant.
    pub id: EntityId,
    /// Champs.
    pub state: &'a CardState,
}

fn order_key(order: Option<f64>, id: EntityId) -> (f64, EntityId) {
    (order.unwrap_or(f64::MAX), id)
}

impl crate::state::NoteState {
    /// Paquets vivants, par rang puis par création.
    pub fn decks(&self) -> Vec<DeckView<'_>> {
        let mut v: Vec<DeckView<'_>> = self
            .live_entities()
            .filter_map(|e| match &e.body {
                crate::entities::EntityBody::Deck(d) => Some(DeckView { id: e.id, state: d }),
                _ => None,
            })
            .collect();
        v.sort_by(|a, b| order_key(a.state.order.value, a.id).partial_cmp(&order_key(b.state.order.value, b.id)).unwrap_or(core::cmp::Ordering::Equal));
        v
    }

    /// Cartes vivantes d'un paquet (vivant), par rang puis par création.
    pub fn cards(&self, deck: EntityId) -> Vec<CardView<'_>> {
        if self.live_entity(deck).is_none() {
            return Vec::new();
        }
        let mut v: Vec<CardView<'_>> = self
            .live_entities()
            .filter_map(|e| match &e.body {
                crate::entities::EntityBody::Card(c) if c.deck.value == deck => Some(CardView { id: e.id, state: c }),
                _ => None,
            })
            .collect();
        v.sort_by(|a, b| order_key(a.state.order.value, a.id).partial_cmp(&order_key(b.state.order.value, b.id)).unwrap_or(core::cmp::Ordering::Equal));
        v
    }

    /// Nombre total de cartes vivantes de la note.
    pub fn card_count(&self) -> usize {
        self.decks().iter().map(|d| self.cards(d.id).len()).sum()
    }
}

impl crate::note::Note {
    fn study(&mut self, op: StudyOp) -> OpId {
        self.commit(crate::op::Payload::Study(Box::new(op)))
    }

    /// Crée un paquet.
    pub fn create_deck(&mut self, props: DeckProps) -> EntityId {
        self.study(StudyOp::CreateDeck(props))
    }

    /// Modifie un paquet.
    pub fn modify_deck(&mut self, deck: EntityId, patch: DeckPatch) -> OpId {
        self.study(StudyOp::ModifyDeck { deck, patch })
    }

    /// Crée une carte dans `props.deck`.
    pub fn create_card(&mut self, props: CardProps) -> EntityId {
        self.study(StudyOp::CreateCard(props))
    }

    /// Crée des cartes en une seule étape d'annulation (import).
    pub fn create_cards(&mut self, cards: impl IntoIterator<Item = CardProps>) -> Vec<EntityId> {
        self.commit_group(cards.into_iter().map(|c| crate::op::Payload::Study(Box::new(StudyOp::CreateCard(c)))))
    }

    /// Modifie une carte (déplacement vers un autre paquet compris).
    pub fn modify_card(&mut self, card: EntityId, patch: CardPatch) -> OpId {
        self.study(StudyOp::ModifyCard { card, patch })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::SiteId;

    const H: i64 = 3_600_000;

    #[test]
    fn learning_then_review_intervals_grow() {
        let cfg = SchedulerConfig::default();
        let mut s = CardSchedule::default();
        let mut now = 0;
        s = cfg.review(&s, Rating::Good, now);
        assert_eq!(s.phase, CardPhase::Learning { step: 1 });
        assert_eq!(s.due_ms, 10 * MINUTE);
        now += 10 * MINUTE;
        s = cfg.review(&s, Rating::Good, now);
        assert_eq!(s.phase, CardPhase::Review);
        assert_eq!(s.interval_days, 1.0);
        let mut last = s.interval_days;
        for _ in 0..5 {
            now = s.due_ms;
            s = cfg.review(&s, Rating::Good, now);
            assert!(s.interval_days > last, "{} > {last}", s.interval_days);
            last = s.interval_days;
        }
        // Easy > Good > Hard, Again repart en réapprentissage.
        let p = cfg.preview(&s, s.due_ms);
        assert!(p[0].1 < p[1].1 && p[1].1 < p[2].1 && p[2].1 < p[3].1, "{p:?}");
        let lapse = cfg.review(&s, Rating::Again, s.due_ms);
        assert_eq!(lapse.phase, CardPhase::Relearning { step: 0 });
        assert_eq!(lapse.lapses, 1);
        assert!(lapse.ease < s.ease);
        let back = cfg.review(&lapse, Rating::Good, lapse.due_ms);
        assert_eq!(back.phase, CardPhase::Review);
        assert_eq!(back.interval_days, 1.0);
    }

    #[test]
    fn ease_has_floor_and_queue_orders() {
        let cfg = SchedulerConfig::default();
        let mut s = CardSchedule { phase: CardPhase::Review, interval_days: 3.0, ..Default::default() };
        for _ in 0..20 {
            s = cfg.review(&s, Rating::Hard, s.due_ms);
        }
        assert_eq!(s.ease, cfg.min_ease);

        let a = OpId::new(SiteId(1), 1);
        let b = OpId::new(SiteId(1), 2);
        let c = OpId::new(SiteId(1), 3);
        let reviews = vec![
            Review { card: b, at_ms: 0, rating: Rating::Again },
            Review { card: a, at_ms: 0, rating: Rating::Easy },
        ];
        let sch = Scheduler::replay(SchedulerConfig::default(), &reviews);
        // b est en apprentissage (échue après 1 min), a dans 4 jours, c est nouvelle.
        assert_eq!(sch.queue(&[a, b, c], 2 * MINUTE, 10), vec![b, c]);
        assert_eq!(sch.queue(&[a, b, c], 5 * 24 * H, 0), vec![b, a]);
        assert_eq!(sch.counts(&[a, b, c], 2 * MINUTE), DueCounts { new: 1, learning: 1, review: 0 });
        // Rejouer dans un autre ordre donne le même état.
        let mut rev = reviews.clone();
        rev.reverse();
        assert_eq!(Scheduler::replay(SchedulerConfig::default(), &rev), sch);
    }
}
