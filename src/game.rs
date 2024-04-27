use std::{collections::HashMap, ops::Range};

use rand::distributions::Slice;
use rand::seq::SliceRandom;
use rand::{rngs::ThreadRng, Rng};

const COLUMN_COUNT: usize = 4;
const ROW_COUNT: usize = 40;
const DECORATIVE_ROW_WIDTH: usize = 7;
const DECORATIVE_SIZE: usize = ROW_COUNT * DECORATIVE_ROW_WIDTH;
const ARENA_ROW_WIDTH: usize = 12;
const ARENA_SIZE: usize = ROW_COUNT * ARENA_ROW_WIDTH;
const ARENA_PADDING_CHARS: [char; 10] = ['/', '?', '.', '>', ',', '<', '\'', '"', ';', ':'];

pub enum Difficulty {
    Novice,
    Advanced,
    Expert,
    Master,
}

impl Difficulty {
    pub fn word_range(&self) -> Range<u8> {
        match self {
            Difficulty::Novice => 4..6,
            Difficulty::Advanced => 6..8,
            Difficulty::Expert => 8..10,
            Difficulty::Master => 10..12,
        }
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
        let correct = self.rng.gen_range(0..passwords.len());
        GameInstance {
            difficulty,
            arena_text: self.generate_arena_text(&passwords),
            decorative_text: self.generate_decorative_text(),
            correct: passwords[correct],
            passwords,
            max_attempts: 4,
            attempts: vec![],
            cursor: (0, 0),
            active_column: 0,
        }
    }

    fn generate_arena_text(&mut self, passwords: &[&str]) -> String {
        let mut passwords = passwords.to_owned();
        passwords.shuffle(&mut self.rng);

        let count = passwords.len() / COLUMN_COUNT;
        let entry_size = ARENA_SIZE / count;

        passwords
            .iter()
            .fold(String::with_capacity(ARENA_SIZE), |mut acc, curr| {
                let padding_len = entry_size - curr.len();
                let padding = self.generate_arena_padding(padding_len);
                let padding_offset = self.rng.gen_range(5..padding_len / 4);
                let entry = format!(
                    "{}{}{}",
                    &padding[0..padding_offset],
                    curr,
                    &padding[padding_offset..]
                );
                acc.push_str(&entry);
                acc
            })
    }

    fn generate_arena_padding(&self, length: usize) -> String {
        self.rng
            .to_owned()
            .sample_iter(Slice::new(&ARENA_PADDING_CHARS).unwrap())
            .take(length)
            .collect()
    }

    fn generate_decorative_text(&mut self) -> String {
        let mut text = String::with_capacity(DECORATIVE_SIZE);
        let start = self.rng.gen_range(0..100_000);
        for number in (start..).take(ROW_COUNT) {
            text.push_str(&format!("0x{:0>5X}", number));
        }
        text
    }

    fn generate_passwords(&mut self, difficulty: &Difficulty) -> Vec<&'a str> {
        self.dictionary
            .values
            .get(&self.rng.gen_range(difficulty.word_range()))
            .unwrap()
            .choose_multiple(&mut self.rng, 15)
            .copied()
            .collect()
    }
}

pub enum Move {
    Up,
    Down,
    Left,
    Right,
}

pub struct GameInstance<'a> {
    pub difficulty: Difficulty,
    pub correct: &'a str,
    pub max_attempts: u16,
    pub attempts: Vec<&'a str>,
    pub passwords: Vec<&'a str>,
    pub arena_text: String,
    pub decorative_text: String,
    pub active_column: u16,
    pub cursor: (u16, u16),
}

impl<'a> GameInstance<'a> {
    pub fn make_move(&mut self, m: Move) -> Option<(u16, u16)> {
        let cursor = match m {
            Move::Up => {
                let row = self.cursor.0.checked_sub(1)?;
                (row, self.cursor.1)
            }
            Move::Down => {
                // TODO: Allow down to be functional
                if self.cursor.0 + 1 == ROW_COUNT as u16 {
                    None?
                } else {
                    (self.cursor.0 + 1, self.cursor.1)
                }
            }
            Move::Left => (self.cursor.0, self.cursor.1 - 1),
            Move::Right => (self.cursor.0, self.cursor.1 + 1),
        };
        self.cursor = cursor;
        Some(cursor)
    }

    pub fn decorative_column(&'a self, index: u16) -> &'a str {
        let range = self.column_range(index, DECORATIVE_SIZE);
        &self.decorative_text[range]
    }

    pub fn arena_column(&'a self, index: u16) -> &'a str {
        let range = self.column_range(index, ARENA_SIZE);
        &self.arena_text[range]
    }

    pub fn arena_column_vec(&'a self, index: u16) -> Vec<String> {
        let arena_column = self.arena_column(index);
        (0..ROW_COUNT)
            .map(|row| {
                let start = ARENA_ROW_WIDTH * row;
                let end = start + ARENA_ROW_WIDTH;
                arena_column[start..end].to_string()
            })
            .collect()
    }

    fn column_range(&'a self, index: u16, size: usize) -> Range<usize> {
        let start = size * index as usize;
        let end = start + size;
        start..end
    }

    pub fn attempts_remaining(&self) -> u16 {
        self.max_attempts - self.attempts.len() as u16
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
