//! Game state and rules, kept free of browser APIs so they can be unit tested.

use super::questions::{Category, Lang, QUESTIONS};
use std::collections::{HashMap, HashSet};

pub const MAX_PLAYERS: usize = 12;
pub const MAX_NAME_LEN: usize = 20;
pub const MAX_CUSTOM: usize = 100;
pub const MAX_CUSTOM_LEN: usize = 140;
pub const FINGER_OPTIONS: [u32; 3] = [3, 5, 10];

#[derive(Clone, PartialEq, Debug)]
pub struct Player {
    pub id: u32,
    pub name: String,
    /// How often this player has "done it".
    pub score: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Just count who has done the most.
    Points,
    /// Classic rules: everyone starts with this many fingers, last one standing wins.
    Fingers(u32),
}

impl Mode {
    /// Compact form used in storage and by the room server: `points` or `fingers:N`.
    pub fn code(self) -> String {
        match self {
            Mode::Points => "points".into(),
            Mode::Fingers(n) => format!("fingers:{n}"),
        }
    }

    pub fn from_code(code: &str) -> Option<Mode> {
        if code == "points" {
            return Some(Mode::Points);
        }
        code.strip_prefix("fingers:")
            .and_then(|n| n.parse().ok())
            .filter(|n| FINGER_OPTIONS.contains(n))
            .map(Mode::Fingers)
    }
}

/// A card in the deck: one of the built-in questions or one the players wrote.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Card {
    Builtin(usize),
    Custom(usize),
}

impl Card {
    /// Compact form used by the room server: `b12` or `c0`.
    pub fn code(self) -> String {
        match self {
            Card::Builtin(i) => format!("b{i}"),
            Card::Custom(i) => format!("c{i}"),
        }
    }

    pub fn from_code(code: &str) -> Option<Card> {
        let (kind, index) = code.split_at_checked(1)?;
        let index: usize = index.parse().ok()?;
        match kind {
            "b" if index < QUESTIONS.len() => Some(Card::Builtin(index)),
            "c" => Some(Card::Custom(index)),
            _ => None,
        }
    }
}

/// A game as the room server sends it, already decoded.
pub struct RoomSnapshot {
    pub mode: Mode,
    pub deck: Vec<Card>,
    pub custom: Vec<String>,
    pub pos: usize,
    pub players: Vec<Player>,
    pub answered: HashMap<usize, HashSet<u32>>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Game {
    pub lang: Lang,
    pub categories: HashSet<Category>,
    /// Whether the players' own questions are shuffled into the deck.
    pub custom_enabled: bool,
    pub deck: Vec<Card>,
    /// Position in the deck; `deck.len()` means "all cards played".
    pub pos: usize,
    pub players: Vec<Player>,
    pub mode: Mode,
    custom: Vec<String>,
    /// Which players answered "I have" on which deck position.
    answered: HashMap<usize, HashSet<u32>>,
    next_id: u32,
}

/// The selected built-in questions plus `custom_count` own questions,
/// shuffled with Fisher–Yates. `rand(n)` must return a value in `0..n`.
pub fn new_deck(
    categories: &HashSet<Category>,
    custom_count: usize,
    mut rand: impl FnMut(u32) -> u32,
) -> Vec<Card> {
    let mut deck: Vec<Card> = QUESTIONS
        .iter()
        .enumerate()
        .filter(|(_, q)| categories.contains(&q.category))
        .map(|(i, _)| Card::Builtin(i))
        .chain((0..custom_count).map(Card::Custom))
        .collect();
    for i in (1..deck.len()).rev() {
        let j = rand(i as u32 + 1) as usize;
        deck.swap(i, j);
    }
    deck
}

pub fn default_categories() -> HashSet<Category> {
    Category::ALL
        .into_iter()
        .filter(|c| *c != Category::Spicy)
        .collect()
}

/// Cleans up a question typed by a player: collapses whitespace, drops a typed
/// "Never have I ever" prefix, limits the length and ends it like a sentence.
pub fn normalize_custom(text: &str) -> Option<String> {
    let mut t = text.split_whitespace().collect::<Vec<_>>().join(" ");
    for prefix in ["ich hab noch nie", "ich habe noch nie", "never have i ever"] {
        if t.get(..prefix.len())
            .is_some_and(|s| s.eq_ignore_ascii_case(prefix))
        {
            t.drain(..prefix.len());
            break;
        }
    }
    let t = t.trim_start_matches(|c: char| {
        c.is_whitespace() || matches!(c, '…' | '.' | ',' | ':' | '-')
    });
    let mut t: String = t.chars().take(MAX_CUSTOM_LEN).collect();
    t = t.trim_end().to_owned();
    if t.is_empty() {
        return None;
    }
    if !t.ends_with(['.', '?', '!']) {
        t.push('.');
    }
    Some(t)
}

impl Game {
    pub fn new(
        lang: Lang,
        names: Vec<String>,
        mode: Mode,
        custom: Vec<String>,
        rand: impl FnMut(u32) -> u32,
    ) -> Self {
        let mut game = Self {
            lang,
            categories: default_categories(),
            custom_enabled: false,
            deck: Vec::new(),
            pos: 0,
            players: Vec::new(),
            mode,
            custom: Vec::new(),
            answered: HashMap::new(),
            next_id: 0,
        };
        for name in names {
            game.add_player(&name);
        }
        for text in custom {
            if let Some(text) = normalize_custom(&text) {
                if game.custom.len() < MAX_CUSTOM && !game.has_custom(&text) {
                    game.custom.push(text);
                }
            }
        }
        game.custom_enabled = !game.custom.is_empty();
        game.shuffle(rand);
        game
    }

    /// A read-only view of an online room, rendered like a local game.
    pub fn from_room(lang: Lang, room: RoomSnapshot) -> Self {
        let custom_count = room.custom.len();
        let deck = room
            .deck
            .into_iter()
            .filter(|c| !matches!(c, Card::Custom(i) if *i >= custom_count))
            .collect::<Vec<_>>();
        Self {
            lang,
            categories: default_categories(),
            custom_enabled: custom_count > 0,
            pos: room.pos.min(deck.len()),
            deck,
            next_id: room.players.iter().map(|p| p.id + 1).max().unwrap_or(0),
            players: room.players,
            mode: room.mode,
            custom: room.custom,
            answered: room.answered,
        }
    }

    /// A fresh deck from the current selection, encoded for the room server,
    /// together with the own questions it refers to.
    pub fn deal_codes(&self, rand: impl FnMut(u32) -> u32) -> (Vec<String>, Vec<String>) {
        let custom = if self.custom_enabled {
            self.custom.clone()
        } else {
            Vec::new()
        };
        let deck = new_deck(&self.categories, custom.len(), rand);
        (deck.into_iter().map(Card::code).collect(), custom)
    }

    /// Deals a fresh deck from the current selection; scores are kept.
    pub fn shuffle(&mut self, rand: impl FnMut(u32) -> u32) {
        let custom = if self.custom_enabled {
            self.custom.len()
        } else {
            0
        };
        self.deck = new_deck(&self.categories, custom, rand);
        self.pos = 0;
        self.answered.clear();
    }

    pub fn finished(&self) -> bool {
        self.pos >= self.deck.len()
    }

    pub fn current(&self) -> Option<Card> {
        self.deck.get(self.pos).copied()
    }

    /// The question of a card and its category (`None` for own questions).
    pub fn card_text(&self, card: Card, lang: Lang) -> (Option<Category>, &str) {
        match card {
            Card::Builtin(i) => (Some(QUESTIONS[i].category), QUESTIONS[i].text(lang)),
            Card::Custom(i) => (None, self.custom.get(i).map_or("", String::as_str)),
        }
    }

    pub fn next(&mut self) {
        if !self.deck.is_empty() {
            self.pos = (self.pos + 1).min(self.deck.len());
        }
    }

    pub fn prev(&mut self) {
        self.pos = self.pos.saturating_sub(1);
    }

    pub fn custom(&self) -> &[String] {
        &self.custom
    }

    fn has_custom(&self, text: &str) -> bool {
        self.custom
            .iter()
            .any(|c| c.to_lowercase() == text.to_lowercase())
    }

    /// Adds an own question and deals it as the very next card.
    /// Returns `false` if it is empty, a duplicate or the list is full.
    pub fn add_custom(&mut self, text: &str) -> bool {
        let Some(text) = normalize_custom(text) else {
            return false;
        };
        if self.custom.len() >= MAX_CUSTOM || self.has_custom(&text) {
            return false;
        }
        self.custom.push(text);
        self.custom_enabled = true;
        let at = if self.finished() {
            self.deck.len()
        } else {
            self.pos + 1
        };
        self.deck.insert(at, Card::Custom(self.custom.len() - 1));
        self.answered = std::mem::take(&mut self.answered)
            .into_iter()
            .map(|(k, v)| (if k >= at { k + 1 } else { k }, v))
            .collect();
        true
    }

    /// Deletes an own question, also from the deck if it is still in there.
    pub fn remove_custom(&mut self, index: usize) {
        if index >= self.custom.len() {
            return;
        }
        self.custom.remove(index);
        if let Some(at) = self.deck.iter().position(|c| *c == Card::Custom(index)) {
            self.deck.remove(at);
            self.answered = std::mem::take(&mut self.answered)
                .into_iter()
                .filter(|(k, _)| *k != at)
                .map(|(k, v)| (if k > at { k - 1 } else { k }, v))
                .collect();
            if at < self.pos {
                self.pos -= 1;
            }
        }
        for card in &mut self.deck {
            if let Card::Custom(i) = card {
                if *i > index {
                    *i -= 1;
                }
            }
        }
        if self.custom.is_empty() {
            self.custom_enabled = false;
        }
    }

    /// Adds a player; returns `false` if the name is empty, taken or the table is full.
    pub fn add_player(&mut self, name: &str) -> bool {
        let name: String = name.trim().chars().take(MAX_NAME_LEN).collect();
        let taken = self
            .players
            .iter()
            .any(|p| p.name.to_lowercase() == name.to_lowercase());
        if name.is_empty() || taken || self.players.len() >= MAX_PLAYERS {
            return false;
        }
        self.players.push(Player {
            id: self.next_id,
            name,
            score: 0,
        });
        self.next_id += 1;
        true
    }

    pub fn remove_player(&mut self, id: u32) {
        self.players.retain(|p| p.id != id);
        for set in self.answered.values_mut() {
            set.remove(&id);
        }
    }

    pub fn has_answered(&self, id: u32) -> bool {
        self.answered
            .get(&self.pos)
            .is_some_and(|s| s.contains(&id))
    }

    /// How many players said "I have" on the current card.
    pub fn answered_count(&self) -> usize {
        self.answered.get(&self.pos).map_or(0, HashSet::len)
    }

    pub fn is_out(&self, player: &Player) -> bool {
        matches!(self.mode, Mode::Fingers(lives) if player.score >= lives)
    }

    /// Toggles "I have done it" for the current card.
    pub fn toggle_answer(&mut self, id: u32) {
        if self.finished() || self.winner().is_some() {
            return;
        }
        let already = self.has_answered(id);
        let mode = self.mode;
        let Some(player) = self.players.iter_mut().find(|p| p.id == id) else {
            return;
        };
        if already {
            player.score = player.score.saturating_sub(1);
            if let Some(set) = self.answered.get_mut(&self.pos) {
                set.remove(&id);
            }
        } else {
            if matches!(mode, Mode::Fingers(lives) if player.score >= lives) {
                return;
            }
            player.score += 1;
            self.answered.entry(self.pos).or_default().insert(id);
        }
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    /// Resets all scores for a new round.
    pub fn reset_scores(&mut self) {
        for p in &mut self.players {
            p.score = 0;
        }
        self.answered.clear();
    }

    /// Players with their place (ties share a place): most "I have"s first in
    /// points mode, most fingers left first in finger mode.
    pub fn ranking(&self) -> Vec<(usize, &Player)> {
        let mut sorted: Vec<&Player> = self.players.iter().collect();
        match self.mode {
            Mode::Points => sorted.sort_by_key(|p| std::cmp::Reverse(p.score)),
            Mode::Fingers(_) => sorted.sort_by_key(|p| p.score),
        }
        let mut place = 0;
        sorted
            .iter()
            .enumerate()
            .map(|(i, p)| {
                if i == 0 || sorted[i - 1].score != p.score {
                    place = i + 1;
                }
                (place, *p)
            })
            .collect()
    }

    /// Last player standing in finger mode (needs at least two players).
    pub fn winner(&self) -> Option<&Player> {
        if !matches!(self.mode, Mode::Fingers(_)) || self.players.len() < 2 {
            return None;
        }
        let mut alive = self.players.iter().filter(|p| !self.is_out(p));
        match (alive.next(), alive.next()) {
            (Some(p), None) => Some(p),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic "shuffle" that keeps the deck order.
    fn keep(n: u32) -> u32 {
        n - 1
    }

    fn game(names: &[&str], mode: Mode) -> Game {
        let names = names.iter().map(|s| s.to_string()).collect();
        Game::new(Lang::En, names, mode, Vec::new(), keep)
    }

    #[test]
    fn deck_contains_each_selected_question_once() {
        let cats = default_categories();
        let mut deck = new_deck(&cats, 3, |n| n / 2);
        let customs = deck.iter().filter(|c| matches!(c, Card::Custom(_))).count();
        assert_eq!(customs, 3);
        deck.retain(|c| matches!(c, Card::Builtin(_)));
        let mut ids: Vec<usize> = deck
            .iter()
            .map(|c| match c {
                Card::Builtin(i) => *i,
                Card::Custom(_) => unreachable!(),
            })
            .collect();
        ids.sort();
        ids.dedup();
        let expected = QUESTIONS
            .iter()
            .filter(|q| cats.contains(&q.category))
            .count();
        assert_eq!(ids.len(), expected);
        assert!(
            ids.iter()
                .all(|&i| QUESTIONS[i].category != Category::Spicy)
        );
    }

    #[test]
    fn player_names_are_validated() {
        let mut g = game(&[], Mode::Points);
        assert!(g.add_player("  Lev  "));
        assert_eq!(g.players[0].name, "Lev");
        assert!(!g.add_player("lev"), "duplicates are case-insensitive");
        assert!(!g.add_player("   "));
        assert!(g.add_player(&"x".repeat(50)));
        assert_eq!(g.players[1].name.len(), MAX_NAME_LEN);
        for i in 0..20 {
            g.add_player(&format!("P{i}"));
        }
        assert_eq!(g.players.len(), MAX_PLAYERS);
    }

    #[test]
    fn answers_toggle_per_card() {
        let mut g = game(&["A", "B"], Mode::Points);
        let a = g.players[0].id;
        g.toggle_answer(a);
        assert_eq!(g.players[0].score, 1);
        g.toggle_answer(a);
        assert_eq!(g.players[0].score, 0, "second tap undoes");
        g.toggle_answer(a);
        g.next();
        assert!(!g.has_answered(a));
        g.toggle_answer(a);
        assert_eq!(g.players[0].score, 2);
        g.prev();
        assert!(g.has_answered(a));
    }

    #[test]
    fn finger_mode_knocks_players_out_and_finds_a_winner() {
        let mut g = game(&["A", "B", "C"], Mode::Fingers(2));
        let [a, b, _] = [0, 1, 2].map(|i| g.players[i].id);
        for _ in 0..3 {
            g.toggle_answer(a);
            g.next();
        }
        assert_eq!(
            g.players[0].score, 2,
            "cannot lose more fingers than you have"
        );
        assert!(g.is_out(&g.players[0]));
        assert!(g.winner().is_none());
        g.toggle_answer(b);
        g.next();
        g.toggle_answer(b);
        assert_eq!(g.winner().map(|p| p.name.as_str()), Some("C"));
        g.reset_scores();
        assert!(g.winner().is_none());
    }

    #[test]
    fn removing_a_player_clears_their_answers() {
        let mut g = game(&["A", "B"], Mode::Points);
        let a = g.players[0].id;
        g.toggle_answer(a);
        g.remove_player(a);
        assert_eq!(g.players.len(), 1);
        assert!(!g.has_answered(a));
    }

    #[test]
    fn custom_questions_are_cleaned_up() {
        assert_eq!(
            normalize_custom("  Ich hab noch nie …  im   Regen getanzt ").as_deref(),
            Some("im Regen getanzt.")
        );
        assert_eq!(
            normalize_custom("never have I ever: been to Rome?").as_deref(),
            Some("been to Rome?")
        );
        assert_eq!(normalize_custom("Ich hab noch nie ..."), None);
        assert_eq!(
            normalize_custom(&"ä".repeat(500)).map(|s| s.chars().count()),
            Some(MAX_CUSTOM_LEN + 1)
        );
    }

    #[test]
    fn a_new_custom_question_is_the_next_card() {
        let mut g = game(&["A"], Mode::Points);
        let a = g.players[0].id;
        g.next();
        g.toggle_answer(a);
        assert!(g.add_custom("im Regen getanzt"));
        assert!(
            !g.add_custom("Im regen getanzt."),
            "duplicates are rejected"
        );
        assert!(g.has_answered(a), "answers stay on their card");
        g.next();
        assert_eq!(g.current(), Some(Card::Custom(0)));
        assert_eq!(
            g.card_text(Card::Custom(0), Lang::De),
            (None, "im Regen getanzt.")
        );
        assert!(!g.has_answered(a));
    }

    #[test]
    fn removing_a_custom_question_keeps_the_deck_consistent() {
        let mut g = game(&["A"], Mode::Points);
        let a = g.players[0].id;
        g.add_custom("eins");
        g.add_custom("zwei");
        // Deck now starts: builtin, zwei, eins, ...
        g.next();
        g.next();
        assert_eq!(g.current(), Some(Card::Custom(0)));
        g.toggle_answer(a);
        g.remove_custom(1);
        assert_eq!(g.current(), Some(Card::Custom(0)), "still on the same card");
        assert!(g.has_answered(a));
        assert_eq!(g.custom(), ["eins."]);
        g.remove_custom(0);
        assert!(!g.custom_enabled);
        assert!(g.deck.iter().all(|c| matches!(c, Card::Builtin(_))));
    }

    #[test]
    fn ranking_shares_places_and_depends_on_mode() {
        let mut g = game(&["A", "B", "C"], Mode::Points);
        let [a, b, _] = [0, 1, 2].map(|i| g.players[i].id);
        g.toggle_answer(a);
        g.toggle_answer(b);
        g.next();
        g.toggle_answer(a);
        let places = |g: &Game| {
            g.ranking()
                .iter()
                .map(|(p, pl)| format!("{p}{}", pl.name))
                .collect::<Vec<_>>()
        };
        assert_eq!(places(&g), ["1A", "2B", "3C"]);
        g.next();
        g.toggle_answer(b);
        assert_eq!(places(&g), ["1A", "1B", "3C"]);
        g.set_mode(Mode::Fingers(5));
        assert_eq!(places(&g), ["1C", "2A", "2B"]);
    }

    #[test]
    fn codes_round_trip() {
        for mode in [Mode::Points, Mode::Fingers(3), Mode::Fingers(10)] {
            assert_eq!(Mode::from_code(&mode.code()), Some(mode));
        }
        assert_eq!(Mode::from_code("fingers:4"), None);
        for card in [
            Card::Builtin(0),
            Card::Builtin(QUESTIONS.len() - 1),
            Card::Custom(7),
        ] {
            assert_eq!(Card::from_code(&card.code()), Some(card));
        }
        for bad in ["", "b", "x1", "b-1", &format!("b{}", QUESTIONS.len()), "ä1"] {
            assert_eq!(Card::from_code(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_room_snapshot_becomes_a_playable_view() {
        let players = vec![
            Player {
                id: 3,
                name: "A".into(),
                score: 1,
            },
            Player {
                id: 7,
                name: "B".into(),
                score: 0,
            },
        ];
        let answered = HashMap::from([(1, HashSet::from([3]))]);
        let g = Game::from_room(
            Lang::De,
            RoomSnapshot {
                mode: Mode::Points,
                deck: vec![Card::Builtin(0), Card::Custom(0), Card::Custom(5)],
                custom: vec!["eigene Frage.".into()],
                pos: 1,
                players,
                answered,
            },
        );
        assert_eq!(g.deck.len(), 2, "cards without text are dropped");
        assert_eq!(
            g.card_text(g.current().unwrap(), Lang::De).1,
            "eigene Frage."
        );
        assert!(g.has_answered(3));
        assert_eq!(g.answered_count(), 1);
        let (deck, custom) = g.deal_codes(keep);
        assert_eq!(custom.len(), 1);
        assert!(deck.contains(&"c0".to_string()));
    }
}
