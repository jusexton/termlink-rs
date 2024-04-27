use crate::event::Key;
use crate::game::{Dictionary, Difficulty, GameInitializer, GameInstance, Move};

pub enum Page {
    Home,
    Game,
}

pub struct App<'a> {
    pub game: Option<GameInstance<'a>>,
    initializer: GameInitializer<'a>,
    history: Vec<Page>,
}

impl<'a> App<'a> {
    pub fn new(dictionary: Dictionary<'a>) -> Self {
        App {
            game: None,
            initializer: GameInitializer::new(dictionary),
            history: vec![Page::Home],
        }
    }

    pub fn handle_keypress(&mut self, key: Key) {
        match self.current_page() {
            Page::Home => self.handle_home_keypress(key),
            Page::Game => self.handle_game_keypress(key),
        }
    }

    fn handle_home_keypress(&mut self, key: Key) {
        if let Key::Enter = key {
            let game = self.initializer.new_game(Difficulty::Novice);
            self.game = Some(game);

            self.history.push(Page::Game);
        }
    }

    fn handle_game_keypress(&mut self, key: Key) {
        let game = self.game.as_mut().unwrap();
        match key {
            Key::Enter => {}
            Key::Left | Key::Char('a') => {
                let _ = game.make_move(Move::Left);
            }
            Key::Right | Key::Char('d') => {
                let _ = game.make_move(Move::Right);
            }
            Key::Up | Key::Char('w') => {
                let _ = game.make_move(Move::Up);
            }
            Key::Down | Key::Char('s') => {
                let _ = game.make_move(Move::Down);
            }
            Key::Char('q') | Key::Escape => {
                let _ = self.history.pop();
            }
            _ => {}
        }
    }

    pub fn should_quit(&self, key: Key) -> bool {
        matches!(key, Key::Char('q')) && self.history.len() == 1
    }

    pub fn current_page(&self) -> &Page {
        self.history.last().unwrap()
    }
}
