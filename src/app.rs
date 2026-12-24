use crate::event::Key;
use crate::game::{Dictionary, Difficulty, GameInitializer, GameInstance, Move, Status};

pub enum Page {
    Home,
    Settings,
    Game,
}

pub struct App<'a> {
    pub game: Option<GameInstance<'a>>,
    pub difficulty: Difficulty,
    initializer: GameInitializer<'a>,
    history: Vec<Page>,
}

impl<'a> App<'a> {
    pub fn new(dictionary: Dictionary<'a>) -> Self {
        App {
            game: None,
            difficulty: Difficulty::Novice,
            initializer: GameInitializer::new(dictionary),
            history: vec![Page::Home],
        }
    }

    pub fn handle_keypress(&mut self, key: Key) {
        match self.current_page() {
            Page::Home => self.handle_home_keypress(key),
            Page::Settings => self.handle_settings_keypress(key),
            Page::Game => self.handle_game_keypress(key),
        }
    }

    fn handle_home_keypress(&mut self, key: Key) {
        match key {
            Key::Enter => {
                self.start_game();
                self.history.push(Page::Game);
            }
            Key::Char('s') | Key::Char('S') => self.history.push(Page::Settings),
            _ => {}
        }
    }

    fn handle_settings_keypress(&mut self, key: Key) {
        match key {
            Key::Up | Key::Char('w') => self.difficulty = self.difficulty.easier(),
            Key::Down | Key::Char('s') => self.difficulty = self.difficulty.harder(),
            Key::Enter | Key::Char('q') | Key::Escape => {
                let _ = self.history.pop();
            }
            _ => {}
        }
    }

    fn handle_game_keypress(&mut self, key: Key) {
        let game = self.game.as_mut().unwrap();
        match key {
            Key::Enter if game.status() == Status::Playing => game.select(),
            Key::Enter => self.start_game(),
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
            Key::Tab => {
                let _ = game.make_move(Move::NextWord);
            }
            Key::BackTab => {
                let _ = game.make_move(Move::PreviousWord);
            }
            Key::Char('q') | Key::Escape => {
                let _ = self.history.pop();
            }
            _ => {}
        }
    }

    fn start_game(&mut self) {
        self.game = Some(self.initializer.new_game(self.difficulty));
    }

    pub fn should_quit(&self, key: Key) -> bool {
        match key {
            Key::Ctrl('c') => true,
            Key::Char('q') => self.history.len() == 1,
            _ => false,
        }
    }

    pub fn current_page(&self) -> &Page {
        self.history.last().unwrap()
    }
}
