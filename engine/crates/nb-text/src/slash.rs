//! Modèles des menus « / » (commandes rapides) et « : » (émojis), `etats-ui.md` §1.8–1.9.

/// Commande du menu « / », dans l'ordre fixe du Web.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SlashCommand {
    /// Titre 1.
    Heading1,
    /// Titre 2.
    Heading2,
    /// Titre 3.
    Heading3,
    /// Liste de tâches.
    Check,
    /// Liste à puces.
    Bullet,
    /// Liste numérotée.
    Number,
    /// Citation.
    BlockQuote,
    /// Bloc de code.
    CodeBlock,
    /// Émoji (ouvre le sélecteur).
    Emoji,
}

/// Famille (séparateurs du menu).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlashGroup {
    /// Titres.
    Headings,
    /// Listes.
    Lists,
    /// Blocs.
    Blocks,
    /// Insertion.
    Insert,
}

impl SlashCommand {
    /// Toutes les commandes, dans l'ordre.
    pub const ALL: [SlashCommand; 9] = [
        SlashCommand::Heading1,
        SlashCommand::Heading2,
        SlashCommand::Heading3,
        SlashCommand::Check,
        SlashCommand::Bullet,
        SlashCommand::Number,
        SlashCommand::BlockQuote,
        SlashCommand::CodeBlock,
        SlashCommand::Emoji,
    ];

    /// Identifiant (slice `slash-command`).
    pub fn id(self) -> &'static str {
        match self {
            SlashCommand::Heading1 => "Heading 1",
            SlashCommand::Heading2 => "Heading 2",
            SlashCommand::Heading3 => "Heading 3",
            SlashCommand::Check => "check",
            SlashCommand::Bullet => "bullet",
            SlashCommand::Number => "number",
            SlashCommand::BlockQuote => "blockquote",
            SlashCommand::CodeBlock => "codeblock",
            SlashCommand::Emoji => "emoji",
        }
    }

    /// Libellé français (traduction Dowze Note).
    pub fn label_fr(self) -> &'static str {
        match self {
            SlashCommand::Heading1 => "Titre 1",
            SlashCommand::Heading2 => "Titre 2",
            SlashCommand::Heading3 => "Titre 3",
            SlashCommand::Check => "Liste de tâches",
            SlashCommand::Bullet => "Liste à puces",
            SlashCommand::Number => "Liste numérotée",
            SlashCommand::BlockQuote => "Citation",
            SlashCommand::CodeBlock => "Bloc de code",
            SlashCommand::Emoji => "Émoji",
        }
    }

    /// Libellé anglais.
    pub fn label_en(self) -> &'static str {
        match self {
            SlashCommand::Heading1 => "Heading 1",
            SlashCommand::Heading2 => "Heading 2",
            SlashCommand::Heading3 => "Heading 3",
            SlashCommand::Check => "Checklist",
            SlashCommand::Bullet => "Bulleted list",
            SlashCommand::Number => "Numbered list",
            SlashCommand::BlockQuote => "Quote",
            SlashCommand::CodeBlock => "Code block",
            SlashCommand::Emoji => "Emoji",
        }
    }

    /// Indice Markdown affiché à droite.
    pub fn markdown_hint(self) -> &'static str {
        match self {
            SlashCommand::Heading1 => "#",
            SlashCommand::Heading2 => "##",
            SlashCommand::Heading3 => "###",
            SlashCommand::Check => "[]-",
            SlashCommand::Bullet => "-",
            SlashCommand::Number => "1.",
            SlashCommand::BlockQuote => ">",
            SlashCommand::CodeBlock => "```",
            SlashCommand::Emoji => ":",
        }
    }

    /// Famille.
    pub fn group(self) -> SlashGroup {
        match self {
            SlashCommand::Heading1 | SlashCommand::Heading2 | SlashCommand::Heading3 => SlashGroup::Headings,
            SlashCommand::Check | SlashCommand::Bullet | SlashCommand::Number => SlashGroup::Lists,
            SlashCommand::BlockQuote | SlashCommand::CodeBlock => SlashGroup::Blocks,
            SlashCommand::Emoji => SlashGroup::Insert,
        }
    }
}

/// Repli des accents et de la casse (é → e) pour le filtrage.
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// Correspondance floue : chaque mot de la requête préfixe un mot du libellé (dans l'ordre),
/// ou la requête est contenue dans le libellé.
pub fn fuzzy_match(label: &str, query: &str) -> bool {
    let l = fold(label);
    let q = fold(query);
    if q.is_empty() {
        return true;
    }
    let words: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let mut wi = 0;
    let mut all = true;
    for token in q.split(' ').filter(|t| !t.is_empty()) {
        match words[wi..].iter().position(|w| w.starts_with(token)) {
            Some(k) => wi += k + 1,
            None => {
                all = false;
                break;
            }
        }
    }
    all || l.contains(&q)
}

/// Mode d'interaction (le survol au pointeur ne doit pas être écrasé par les flèches).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Interaction {
    /// Clavier.
    #[default]
    Keyboard,
    /// Pointeur.
    Pointer,
}

/// Menu « / ».
#[derive(Clone, Debug, PartialEq)]
pub struct SlashMenu {
    /// Rang du « / » déclencheur.
    pub trigger: usize,
    /// Requête (texte après « / »).
    pub query: String,
    /// Commandes filtrées.
    pub filtered: Vec<SlashCommand>,
    /// Indice actif.
    pub active: usize,
    /// Mode d'interaction.
    pub interaction: Interaction,
    /// Libellés utilisés pour filtrer (langue de l'interface).
    pub french: bool,
}

impl SlashMenu {
    /// Menu ouvert au rang `trigger`.
    pub fn new(trigger: usize) -> Self {
        SlashMenu { trigger, query: String::new(), filtered: SlashCommand::ALL.to_vec(), active: 0, interaction: Interaction::Keyboard, french: true }
    }

    /// Met à jour la requête ; renvoie `false` si le menu doit se fermer (requête rejetée ou
    /// sans résultat).
    pub fn set_query(&mut self, q: &str) -> bool {
        if q.contains("  ") || q.starts_with(' ') {
            return false;
        }
        if q != self.query {
            self.query = q.to_owned();
            let french = self.french;
            self.filtered = SlashCommand::ALL
                .into_iter()
                .filter(|c| fuzzy_match(if french { c.label_fr() } else { c.label_en() }, q) || fuzzy_match(c.label_en(), q))
                .collect();
            self.active = 0;
        }
        !self.filtered.is_empty()
    }

    /// Flèche haut / bas, circulaire.
    pub fn move_selection(&mut self, down: bool) {
        self.interaction = Interaction::Keyboard;
        let n = self.filtered.len();
        if n == 0 {
            return;
        }
        self.active = if down { (self.active + 1) % n } else { (self.active + n - 1) % n };
    }

    /// Survol d'une ligne au pointeur.
    pub fn hover(&mut self, index: usize) {
        if index < self.filtered.len() {
            self.interaction = Interaction::Pointer;
            self.active = index;
        }
    }

    /// Commande active.
    pub fn selected(&self) -> Option<SlashCommand> {
        self.filtered.get(self.active).copied()
    }
}

/// Émoji proposé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmojiEntry {
    /// Nom (`:nom:`).
    pub name: &'static str,
    /// Émoji.
    pub emoji: &'static str,
}

/// Petite table intégrée (repli hors ligne) ; la coquille peut fournir la liste complète avec
/// [`EmojiMenu::set_results`].
pub const EMOJIS: &[EmojiEntry] = &[
    EmojiEntry { name: "smile", emoji: "😄" },
    EmojiEntry { name: "grin", emoji: "😁" },
    EmojiEntry { name: "joy", emoji: "😂" },
    EmojiEntry { name: "wink", emoji: "😉" },
    EmojiEntry { name: "blush", emoji: "😊" },
    EmojiEntry { name: "heart_eyes", emoji: "😍" },
    EmojiEntry { name: "thinking", emoji: "🤔" },
    EmojiEntry { name: "sweat_smile", emoji: "😅" },
    EmojiEntry { name: "cry", emoji: "😢" },
    EmojiEntry { name: "sob", emoji: "😭" },
    EmojiEntry { name: "sunglasses", emoji: "😎" },
    EmojiEntry { name: "nerd", emoji: "🤓" },
    EmojiEntry { name: "sleeping", emoji: "😴" },
    EmojiEntry { name: "scream", emoji: "😱" },
    EmojiEntry { name: "thumbsup", emoji: "👍" },
    EmojiEntry { name: "thumbsdown", emoji: "👎" },
    EmojiEntry { name: "clap", emoji: "👏" },
    EmojiEntry { name: "wave", emoji: "👋" },
    EmojiEntry { name: "pray", emoji: "🙏" },
    EmojiEntry { name: "muscle", emoji: "💪" },
    EmojiEntry { name: "point_right", emoji: "👉" },
    EmojiEntry { name: "eyes", emoji: "👀" },
    EmojiEntry { name: "brain", emoji: "🧠" },
    EmojiEntry { name: "heart", emoji: "❤️" },
    EmojiEntry { name: "star", emoji: "⭐" },
    EmojiEntry { name: "sparkles", emoji: "✨" },
    EmojiEntry { name: "fire", emoji: "🔥" },
    EmojiEntry { name: "zap", emoji: "⚡" },
    EmojiEntry { name: "tada", emoji: "🎉" },
    EmojiEntry { name: "rocket", emoji: "🚀" },
    EmojiEntry { name: "bulb", emoji: "💡" },
    EmojiEntry { name: "memo", emoji: "📝" },
    EmojiEntry { name: "pencil", emoji: "✏️" },
    EmojiEntry { name: "books", emoji: "📚" },
    EmojiEntry { name: "book", emoji: "📖" },
    EmojiEntry { name: "calendar", emoji: "📅" },
    EmojiEntry { name: "pushpin", emoji: "📌" },
    EmojiEntry { name: "paperclip", emoji: "📎" },
    EmojiEntry { name: "mag", emoji: "🔍" },
    EmojiEntry { name: "lock", emoji: "🔒" },
    EmojiEntry { name: "key", emoji: "🔑" },
    EmojiEntry { name: "bell", emoji: "🔔" },
    EmojiEntry { name: "warning", emoji: "⚠️" },
    EmojiEntry { name: "x", emoji: "❌" },
    EmojiEntry { name: "white_check_mark", emoji: "✅" },
    EmojiEntry { name: "question", emoji: "❓" },
    EmojiEntry { name: "exclamation", emoji: "❗" },
    EmojiEntry { name: "100", emoji: "💯" },
    EmojiEntry { name: "arrow_right", emoji: "➡️" },
    EmojiEntry { name: "arrow_left", emoji: "⬅️" },
    EmojiEntry { name: "hourglass", emoji: "⌛" },
    EmojiEntry { name: "alarm_clock", emoji: "⏰" },
    EmojiEntry { name: "coffee", emoji: "☕" },
    EmojiEntry { name: "pizza", emoji: "🍕" },
    EmojiEntry { name: "apple", emoji: "🍎" },
    EmojiEntry { name: "sun", emoji: "☀️" },
    EmojiEntry { name: "moon", emoji: "🌙" },
    EmojiEntry { name: "earth_africa", emoji: "🌍" },
    EmojiEntry { name: "seedling", emoji: "🌱" },
    EmojiEntry { name: "dog", emoji: "🐶" },
    EmojiEntry { name: "cat", emoji: "🐱" },
    EmojiEntry { name: "trophy", emoji: "🏆" },
    EmojiEntry { name: "dart", emoji: "🎯" },
    EmojiEntry { name: "art", emoji: "🎨" },
    EmojiEntry { name: "musical_note", emoji: "🎵" },
    EmojiEntry { name: "computer", emoji: "💻" },
    EmojiEntry { name: "iphone", emoji: "📱" },
    EmojiEntry { name: "chart_with_upwards_trend", emoji: "📈" },
    EmojiEntry { name: "flag_fr", emoji: "🇫🇷" },
    EmojiEntry { name: "family", emoji: "👨‍👩‍👧" },
];

/// Menu « : ».
#[derive(Clone, Debug, PartialEq)]
pub struct EmojiMenu {
    /// Rang du « : » déclencheur.
    pub trigger: usize,
    /// Requête.
    pub query: String,
    /// Résultats.
    pub results: Vec<EmojiEntry>,
    /// Indice actif.
    pub active: usize,
    /// Recherche asynchrone en cours (pas de « aucun résultat » pendant ce temps).
    pub search_pending: bool,
}

impl EmojiMenu {
    /// Menu ouvert au rang `trigger`.
    pub fn new(trigger: usize) -> Self {
        EmojiMenu { trigger, query: String::new(), results: Vec::new(), active: 0, search_pending: false }
    }

    /// Le menu s'affiche dès qu'au moins un caractère suit « : ».
    pub fn visible(&self) -> bool {
        !self.query.is_empty()
    }

    /// Met à jour la requête (recherche dans la table intégrée) ; `false` = fermer.
    pub fn set_query(&mut self, q: &str) -> bool {
        if q.contains(char::is_whitespace) {
            return false;
        }
        if q != self.query {
            self.query = q.to_owned();
            let f = fold(q);
            let mut prefix: Vec<EmojiEntry> = EMOJIS.iter().copied().filter(|e| e.name.starts_with(&f)).collect();
            let contains = EMOJIS.iter().copied().filter(|e| !e.name.starts_with(&f) && e.name.contains(&f));
            prefix.extend(contains);
            prefix.truncate(20);
            self.set_results(prefix);
        }
        true
    }

    /// Remplace les résultats (recherche fournie par la coquille) ; l'indice revient à 0.
    pub fn set_results(&mut self, results: Vec<EmojiEntry>) {
        self.results = results;
        self.active = 0;
        self.search_pending = false;
    }

    /// Navigation circulaire (seulement s'il y a des résultats).
    pub fn move_selection(&mut self, down: bool) {
        let n = self.results.len();
        if n > 0 {
            self.active = if down { (self.active + 1) % n } else { (self.active + n - 1) % n };
        }
    }

    /// Entrée active.
    pub fn selected(&self) -> Option<EmojiEntry> {
        self.results.get(self.active).copied()
    }

    /// Message « Aucun émoji trouvé » à afficher.
    pub fn shows_no_results(&self) -> bool {
        self.visible() && self.results.is_empty() && !self.search_pending
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slash_filtering() {
        let mut m = SlashMenu::new(0);
        assert_eq!(m.filtered.len(), 9);
        assert!(m.set_query("tit"));
        assert_eq!(m.filtered, [SlashCommand::Heading1, SlashCommand::Heading2, SlashCommand::Heading3]);
        assert!(m.set_query("liste num"));
        assert_eq!(m.filtered, [SlashCommand::Number]);
        assert!(m.set_query("code"));
        assert_eq!(m.selected(), Some(SlashCommand::CodeBlock));
        assert!(!m.set_query("zzz"));
        assert!(!m.set_query("a  b"));
        assert!(m.set_query("cit"));
        assert_eq!(m.selected(), Some(SlashCommand::BlockQuote));
        let mut m = SlashMenu::new(0);
        m.move_selection(false);
        assert_eq!(m.selected(), Some(SlashCommand::Emoji));
        m.move_selection(true);
        assert_eq!(m.selected(), Some(SlashCommand::Heading1));
    }

    #[test]
    fn emoji_search() {
        let mut m = EmojiMenu::new(3);
        assert!(!m.visible());
        assert!(m.set_query("fi"));
        assert_eq!(m.selected().map(|e| e.emoji), Some("🔥"));
        assert!(m.set_query("qqq"));
        assert!(m.shows_no_results());
        assert!(!m.set_query("a b"));
    }
}
