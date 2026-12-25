use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

use rand::seq::SliceRandom;
use rand::{rngs::ThreadRng, Rng};

pub const COLUMN_COUNT: usize = 4;
pub const ROW_COUNT: usize = 40;
pub const ARENA_ROW_WIDTH: usize = 12;
const ARENA_SIZE: usize = COLUMN_COUNT * ROW_COUNT * ARENA_ROW_WIDTH;

const MAX_ATTEMPTS: u16 = 4;
const BRACKET_PAIR_COUNT: usize = 10;
const REPLENISH_CHANCE: f64 = 0.2;
const BRACKETS: [(char, char); 4] = [('(', ')'), ('[', ']'), ('{', '}'), ('<', '>')];
// Closing brackets are left out so that matching pairs mostly appear where they
// are deliberately placed, keeping the number of bonuses under control.
const ARENA_PADDING_CHARS: [char; 24] = [
    '/', '?', '.', ',', '\'', '"', ';', ':', '!', '@', '#', '$', '%', '^', '*', '-', '_', '+', '=',
    '|', '(', '[', '{', '<',
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Difficulty {
    Novice,
    Advanced,
    Expert,
    Master,
    Insane,
}

impl Difficulty {
    pub const ALL: [Difficulty; 5] = [
        Difficulty::Novice,
        Difficulty::Advanced,
        Difficulty::Expert,
        Difficulty::Master,
        Difficulty::Insane,
    ];

    pub fn word_range(&self) -> Range<u8> {
        match self {
            Difficulty::Novice => 4..6,
            Difficulty::Advanced => 6..8,
            Difficulty::Expert => 8..10,
            Difficulty::Master => 10..12,
            Difficulty::Insane => 12..15,
        }
    }

    /// How many words are hidden in the memory dump.
    pub fn password_count(&self) -> usize {
        match self {
            Difficulty::Insane => 20,
            _ => 15,
        }
    }

    pub fn easier(&self) -> Difficulty {
        Self::ALL[(*self as usize).saturating_sub(1)]
    }

    pub fn harder(&self) -> Difficulty {
        Self::ALL[(*self as usize + 1).min(Self::ALL.len() - 1)]
    }
}

pub struct GameInitializer<'a> {
    dictionary: Dictionary<'a>,
    rng: ThreadRng,
}

impl<'a> GameInitializer<'a> {
    pub fn new(dictionary: Dictionary<'a>) -> Self {
        GameInitializer {
            dictionary,
            rng: rand::thread_rng(),
        }
    }

    pub fn new_game(&mut self, difficulty: Difficulty) -> GameInstance<'a> {
        let passwords = self.generate_passwords(&difficulty);
        let correct = passwords[self.rng.gen_range(0..passwords.len())];
        let mut arena = self.generate_arena_padding(ARENA_SIZE);
        let words = self.place_passwords(&mut arena, &passwords);
        self.place_brackets(&mut arena);

        GameInstance {
            difficulty,
            max_attempts: MAX_ATTEMPTS,
            attempts: vec![],
            cursor: (0, 0),
            log: vec![],
            start_address: self.rng.gen_range(0..100_000),
            correct,
            words,
            arena,
            used_brackets: HashSet::new(),
            rng: self.rng.clone(),
        }
    }

    fn generate_arena_padding(&mut self, length: usize) -> Vec<char> {
        (0..length)
            .map(|_| *ARENA_PADDING_CHARS.choose(&mut self.rng).unwrap())
            .collect()
    }

    /// Gives each password its own slice of the arena so that no two words can
    /// overlap or touch one another.
    fn place_passwords(
        &mut self,
        arena: &mut [char],
        passwords: &[&'a str],
    ) -> Vec<(usize, &'a str)> {
        let slot_size = arena.len() / passwords.len();

        passwords
            .iter()
            .enumerate()
            .map(|(slot, &word)| {
                let start = slot * slot_size + self.rng.gen_range(0..slot_size - word.len());
                for (offset, c) in word.chars().enumerate() {
                    arena[start + offset] = c.to_ascii_uppercase();
                }
                (start, word)
            })
            .collect()
    }

    fn place_brackets(&mut self, arena: &mut [char]) {
        let mut placed = 0;
        while placed < BRACKET_PAIR_COUNT {
            let row_start = self.rng.gen_range(0..arena.len() / ARENA_ROW_WIDTH) * ARENA_ROW_WIDTH;
            let row = &mut arena[row_start..row_start + ARENA_ROW_WIDTH];
            let open = self.rng.gen_range(0..ARENA_ROW_WIDTH - 1);
            let close = self.rng.gen_range(open + 1..ARENA_ROW_WIDTH);

            let has_pair = row.iter().any(|&c| BRACKETS.iter().any(|b| b.1 == c));
            if has_pair || row[open..=close].iter().any(char::is_ascii_alphabetic) {
                continue;
            }

            let (open_char, close_char) = *BRACKETS.choose(&mut self.rng).unwrap();
            row[open] = open_char;
            row[close] = close_char;
            placed += 1;
        }
    }

    /// The passwords of a game are unique and all share the same length.
    fn generate_passwords(&mut self, difficulty: &Difficulty) -> Vec<&'a str> {
        let mut passwords: Vec<&'a str> = self
            .dictionary
            .values
            .get(&self.rng.gen_range(difficulty.word_range()))
            .unwrap()
            .choose_multiple(&mut self.rng, difficulty.password_count())
            .copied()
            .collect();
        passwords.shuffle(&mut self.rng);
        passwords
    }
}

pub enum Move {
    Up,
    Down,
    Left,
    Right,
    NextWord,
    PreviousWord,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Playing,
    Won,
    Lost,
}

pub struct GameInstance<'a> {
    pub difficulty: Difficulty,
    pub max_attempts: u16,
    pub attempts: Vec<&'a str>,
    /// Row and column of the cursor. The column spans all arena columns.
    pub cursor: (usize, usize),
    pub log: Vec<String>,
    pub start_address: u32,
    correct: &'a str,
    /// Start index within the arena of every password still on screen.
    words: Vec<(usize, &'a str)>,
    arena: Vec<char>,
    used_brackets: HashSet<usize>,
    rng: ThreadRng,
}

impl<'a> GameInstance<'a> {
    pub fn make_move(&mut self, m: Move) -> Option<(usize, usize)> {
        let (row, column) = self.cursor;
        let cursor = match m {
            Move::Up => (row.checked_sub(1)?, column),
            Move::Down => (Some(row + 1).filter(|&r| r < ROW_COUNT)?, column),
            Move::Left => (row, column.checked_sub(1)?),
            Move::Right => (
                row,
                Some(column + 1).filter(|&c| c < COLUMN_COUNT * ARENA_ROW_WIDTH)?,
            ),
            Move::NextWord => Self::cursor_at(self.next_word()?),
            Move::PreviousWord => Self::cursor_at(self.previous_word()?),
        };
        self.cursor = cursor;
        Some(cursor)
    }

    /// Selects whatever is currently under the cursor.
    pub fn select(&mut self) {
        if self.status() != Status::Playing {
            return;
        }

        let selection = self.selection();
        self.log.push(format!("> {}", self.text(selection.clone())));

        if let Some((_, word)) = self.word_at(selection.start) {
            self.guess(word);
        } else if selection.len() > 1 {
            self.use_bracket(selection.start);
        } else {
            self.log.push("> Error".to_string());
        }
    }

    /// The arena indices highlighted by the cursor: a whole password, a pair of
    /// brackets with its contents, or otherwise a single character.
    pub fn selection(&self) -> Range<usize> {
        let index = self.cursor_index();

        if let Some((start, word)) = self.word_at(index) {
            start..start + word.len()
        } else if let Some(end) = self.bracket_end(index) {
            index..end + 1
        } else {
            index..index + 1
        }
    }

    /// Arena index of the first character of a row within a column.
    pub fn row_start(column: usize, row: usize) -> usize {
        (column * ROW_COUNT + row) * ARENA_ROW_WIDTH
    }

    fn cursor_index(&self) -> usize {
        let (row, column) = self.cursor;
        Self::row_start(column / ARENA_ROW_WIDTH, row) + column % ARENA_ROW_WIDTH
    }

    fn cursor_at(index: usize) -> (usize, usize) {
        let row = index / ARENA_ROW_WIDTH;
        (
            row % ROW_COUNT,
            row / ROW_COUNT * ARENA_ROW_WIDTH + index % ARENA_ROW_WIDTH,
        )
    }

    fn next_word(&self) -> Option<usize> {
        let index = self.cursor_index();
        self.words
            .iter()
            .find(|(start, _)| *start > index)
            .or(self.words.first())
            .map(|&(start, _)| start)
    }

    fn previous_word(&self) -> Option<usize> {
        let index = self.cursor_index();
        self.words
            .iter()
            .rfind(|(start, word)| start + word.len() <= index)
            .or(self.words.last())
            .map(|&(start, _)| start)
    }

    pub fn char_at(&self, index: usize) -> char {
        self.arena[index]
    }

    pub fn text(&self, range: Range<usize>) -> String {
        self.arena[range].iter().collect()
    }

    pub fn status(&self) -> Status {
        if self.attempts.last() == Some(&self.correct) {
            Status::Won
        } else if self.attempts_remaining() == 0 {
            Status::Lost
        } else {
            Status::Playing
        }
    }

    pub fn correct_password(&self) -> &'a str {
        self.correct
    }

    pub fn attempts_remaining(&self) -> u16 {
        self.max_attempts - self.attempts.len() as u16
    }

    fn word_at(&self, index: usize) -> Option<(usize, &'a str)> {
        self.words
            .iter()
            .copied()
            .find(|(start, word)| (*start..start + word.len()).contains(&index))
    }

    /// A bracket pair is an opening bracket followed on the same row by its
    /// closing bracket, without any letters in between.
    fn bracket_end(&self, start: usize) -> Option<usize> {
        if self.used_brackets.contains(&start) {
            return None;
        }

        let (_, close) = BRACKETS
            .iter()
            .find(|(open, _)| *open == self.arena[start])?;
        let row_end = (start / ARENA_ROW_WIDTH + 1) * ARENA_ROW_WIDTH;
        let end = start
            + 1
            + self.arena[start + 1..row_end]
                .iter()
                .position(|c| c == close)?;

        (!self.arena[start..end].iter().any(char::is_ascii_alphabetic)).then_some(end)
    }

    fn guess(&mut self, word: &'a str) {
        self.attempts.push(word);

        if word == self.correct {
            self.log.push("> Exact match!".to_string());
            return;
        }

        let likeness = word
            .chars()
            .zip(self.correct.chars())
            .filter(|(a, b)| a == b)
            .count();
        self.log.push("> Entry denied".to_string());
        self.log.push(format!("> Likeness={likeness}"));

        if self.attempts_remaining() == 0 {
            self.log.push("> Locked out".to_string());
        }
    }

    /// Each bracket pair can be used once, either to remove a wrong password or
    /// to restore all attempts.
    fn use_bracket(&mut self, start: usize) {
        self.used_brackets.insert(start);

        let duds: Vec<usize> = (0..self.words.len())
            .filter(|&i| {
                let word = self.words[i].1;
                word != self.correct && !self.attempts.contains(&word)
            })
            .collect();
        let replenish =
            !self.attempts.is_empty() && (duds.is_empty() || self.rng.gen_bool(REPLENISH_CHANCE));

        let message = if replenish {
            self.attempts.clear();
            "> Tries reset"
        } else if let Some(&dud) = duds.choose(&mut self.rng) {
            let (start, word) = self.words.remove(dud);
            self.arena[start..start + word.len()].fill('.');
            "> Dud removed"
        } else {
            "> No effect"
        };
        self.log.push(message.to_string());
    }
}

pub struct Dictionary<'a> {
    values: HashMap<u8, Vec<&'a str>>,
}

impl<'a> FromIterator<&'a str> for Dictionary<'a> {
    fn from_iter<T: IntoIterator<Item = &'a str>>(iter: T) -> Self {
        let values = iter.into_iter().fold(HashMap::new(), |mut acc, curr| {
            let bucket: &mut Vec<&str> = acc.entry(curr.len() as u8).or_default();
            bucket.push(curr);
            acc
        });
        Dictionary { values }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORDS: &str = include_str!("../data/words.txt");

    fn new_game(difficulty: Difficulty) -> GameInstance<'static> {
        GameInitializer::new(WORDS.lines().collect()).new_game(difficulty)
    }

    fn move_to(game: &mut GameInstance, index: usize) {
        game.cursor = GameInstance::cursor_at(index);
    }

    fn select_word(game: &mut GameInstance, correct: bool) {
        let (start, _) = *game
            .words
            .iter()
            .find(|(_, word)| (*word == game.correct) == correct)
            .unwrap();
        move_to(game, start);
        game.select();
    }

    fn bracket_positions(game: &GameInstance) -> Vec<usize> {
        (0..ARENA_SIZE)
            .filter(|&i| game.bracket_end(i).is_some())
            .collect()
    }

    #[test]
    fn dictionary_words_are_unique() {
        let unique: HashSet<&str> = WORDS.lines().collect();
        assert_eq!(unique.len(), WORDS.lines().count());
    }

    #[test]
    fn every_difficulty_has_enough_words() {
        let dictionary: Dictionary = WORDS.lines().collect();
        for difficulty in Difficulty::ALL {
            for length in difficulty.word_range() {
                assert!(dictionary.values[&length].len() >= difficulty.password_count());
            }
        }
    }

    #[test]
    fn every_password_is_on_screen() {
        for difficulty in Difficulty::ALL {
            for _ in 0..100 {
                let game = new_game(difficulty);
                assert_eq!(game.arena.len(), ARENA_SIZE);
                assert_eq!(game.words.len(), difficulty.password_count());
                assert!(game.words.iter().any(|(_, word)| *word == game.correct));
                for &(start, word) in &game.words {
                    assert_eq!(
                        game.text(start..start + word.len()),
                        word.to_ascii_uppercase()
                    );
                }
                assert!(bracket_positions(&game).len() >= BRACKET_PAIR_COUNT);
            }
        }
    }

    #[test]
    fn cursor_stays_inside_the_arena() {
        let mut game = new_game(Difficulty::Novice);
        assert!(game.make_move(Move::Left).is_none());
        assert!(game.make_move(Move::Up).is_none());

        for _ in 0..100 {
            game.make_move(Move::Right);
            game.make_move(Move::Down);
        }
        assert_eq!(game.cursor, (39, 47));
        assert!(game.selection().end <= ARENA_SIZE);
    }

    #[test]
    fn jumping_visits_every_word_in_order_and_wraps() {
        let mut game = new_game(Difficulty::Novice);
        let starts: Vec<usize> = game.words.iter().map(|&(start, _)| start).collect();
        move_to(&mut game, 0);
        // A word may sit at the very start, in which case it is already selected.
        let skipped = usize::from(starts[0] == 0);

        for &start in starts.iter().cycle().skip(skipped).take(starts.len() + 1) {
            game.make_move(Move::NextWord);
            assert_eq!(game.cursor_index(), start);
        }

        move_to(&mut game, starts[1] + 1);
        game.make_move(Move::PreviousWord);
        assert_eq!(game.cursor_index(), starts[0]);
        game.make_move(Move::PreviousWord);
        assert_eq!(game.cursor_index(), starts[starts.len() - 1]);
    }

    #[test]
    fn correct_password_wins() {
        let mut game = new_game(Difficulty::Novice);
        select_word(&mut game, true);
        assert_eq!(game.status(), Status::Won);
    }

    #[test]
    fn four_wrong_passwords_lock_the_terminal() {
        let mut game = new_game(Difficulty::Master);
        for _ in 0..MAX_ATTEMPTS {
            assert_eq!(game.status(), Status::Playing);
            select_word(&mut game, false);
        }
        assert_eq!(game.status(), Status::Lost);

        select_word(&mut game, true);
        assert_eq!(game.status(), Status::Lost);
    }

    #[test]
    fn single_characters_cost_nothing() {
        let mut game = new_game(Difficulty::Novice);
        let index = (0..ARENA_SIZE)
            .find(|&i| game.word_at(i).is_none() && game.bracket_end(i).is_none())
            .unwrap();
        move_to(&mut game, index);
        game.select();
        assert_eq!(game.attempts_remaining(), MAX_ATTEMPTS);
        assert_eq!(game.log.last().unwrap(), "> Error");
    }

    #[test]
    fn bracket_pairs_work_once_and_never_remove_the_password() {
        let mut game = new_game(Difficulty::Novice);
        while let Some(&index) = bracket_positions(&game).first() {
            move_to(&mut game, index);
            // The pair may sit under a word boundary, but never on a letter.
            assert!(game.selection().len() > 1);
            game.select();
            assert!(game.bracket_end(index).is_none());
        }
        assert!(game.words.iter().any(|(_, word)| *word == game.correct));
        assert!(game.words.len() < game.difficulty.password_count());
        assert_eq!(game.attempts_remaining(), MAX_ATTEMPTS);
    }
}
