//! Game state and rules, kept free of browser APIs so they can be unit tested.

use super::questions::{Category, Lang, QUESTIONS};
use std::collections::{HashMap, HashSet};

pub const MAX_PLAYERS: usize = 12;
pub const MAX_NAME_LEN: usize = 20;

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

#[derive(Clone, PartialEq, Debug)]
pub struct Game {
    pub lang: Lang,
    pub categories: HashSet<Category>,
    pub deck: Vec<usize>,
    /// Position in the deck; `deck.len()` means "all cards played".
    pub pos: usize,
    pub players: Vec<Player>,
    pub mode: Mode,
    /// Which players answered "I have" on which deck position.
    answered: HashMap<usize, HashSet<u32>>,
    next_id: u32,
}

/// Indices into `QUESTIONS` for the selected categories, shuffled with
/// Fisher–Yates. `rand(n)` must return a value in `0..n`.
pub fn new_deck(categories: &HashSet<Category>, mut rand: impl FnMut(u32) -> u32) -> Vec<usize> {
    let mut deck: Vec<usize> = QUESTIONS
        .iter()
        .enumerate()
        .filter(|(_, q)| categories.contains(&q.category))
        .map(|(i, _)| i)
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

impl Game {
    pub fn new(lang: Lang, names: Vec<String>, mode: Mode, deck: Vec<usize>) -> Self {
        let mut game = Self {
            lang,
            categories: default_categories(),
            deck,
            pos: 0,
            players: Vec::new(),
            mode,
            answered: HashMap::new(),
            next_id: 0,
        };
        for name in names {
            game.add_player(&name);
        }
        game
    }

    pub fn finished(&self) -> bool {
        self.pos >= self.deck.len()
    }

    pub fn next(&mut self) {
        if !self.deck.is_empty() {
            self.pos = (self.pos + 1).min(self.deck.len());
        }
    }

    pub fn prev(&mut self) {
        self.pos = self.pos.saturating_sub(1);
    }

    /// Start over with a new deck; scores are kept.
    pub fn set_deck(&mut self, deck: Vec<usize>) {
        self.deck = deck;
        self.pos = 0;
        self.answered.clear();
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

    fn game(names: &[&str], mode: Mode) -> Game {
        let deck = new_deck(&default_categories(), |n| n - 1);
        Game::new(
            Lang::En,
            names.iter().map(|s| s.to_string()).collect(),
            mode,
            deck,
        )
    }

    #[test]
    fn deck_contains_each_selected_question_once() {
        let cats = default_categories();
        let mut deck = new_deck(&cats, |n| n / 2);
        deck.sort();
        deck.dedup();
        let expected = QUESTIONS
            .iter()
            .filter(|q| cats.contains(&q.category))
            .count();
        assert_eq!(deck.len(), expected);
        assert!(
            deck.iter()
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
}
