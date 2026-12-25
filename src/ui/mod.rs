mod game;
mod home;
mod images;
mod settings;

use ratatui::{
    layout::{Constraint, Rect},
    Frame,
};

use crate::app::{App, Page};

pub fn draw(f: &mut Frame, app: &App) {
    match app.current_page() {
        Page::Home => home::draw(f, app),
        Page::Settings => settings::draw(f, app),
        Page::Game => game::draw(f, app),
    }
}

pub fn vertical_centered(rect: Rect, item_height: u16) -> [Constraint; 3] {
    let remaining = rect.height as i32 - item_height as i32;
    if remaining < 0 {
        [
            Constraint::Length(0),
            Constraint::Length(item_height),
            Constraint::Length(0),
        ]
    } else {
        let surrounding = (remaining / 2) as u16;
        [
            Constraint::Length(surrounding),
            Constraint::Length(item_height),
            Constraint::Length(surrounding),
        ]
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{backend::TestBackend, Terminal};

    use super::*;
    use crate::{event::Key, game::Difficulty};

    fn screen(app: &App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| draw(frame, app)).unwrap();
        let buffer = terminal.backend().buffer();
        buffer.content().iter().map(|cell| cell.symbol()).collect()
    }

    #[test]
    fn home_art_fits_a_standard_terminal() {
        let words = include_str!("../../data/words.txt").lines().collect();
        let app = App::new(words);

        let home = screen(&app, 80, 24);
        for art in [images::LOGO, images::TERMINAL] {
            assert!(art.lines().all(|line| home.contains(line)));
            let widths: Vec<usize> = art.lines().map(|line| line.chars().count()).collect();
            assert!(widths.iter().all(|&width| width == widths[0]));
        }
        assert!(home.contains("<Q> Quit"));
    }

    #[test]
    fn insane_words_are_not_cut_off_in_the_log() {
        let words = include_str!("../../data/words.txt").lines().collect();
        let mut app = App::new(words);
        app.difficulty = Difficulty::Insane;
        app.handle_keypress(Key::Enter);
        app.handle_keypress(Key::Tab);

        let game = app.game.as_ref().unwrap();
        let entry = format!("> {}", game.text(game.selection()));
        assert!(screen(&app, 104, 45).contains(&entry));
        assert!(screen(&app, 103, 45).contains("too narrow"));
    }

    #[test]
    fn every_page_renders_at_any_size() {
        let words = include_str!("../../data/words.txt").lines().collect();
        let mut app = App::new(words);
        let sizes = [(1, 1), (40, 10), (80, 24), (102, 45), (200, 80)];
        let render_all = |app: &App| {
            for (width, height) in sizes {
                screen(app, width, height);
            }
        };

        assert!(screen(&app, 80, 24).contains("Start Game"));
        render_all(&app);

        app.handle_keypress(Key::Char('s'));
        assert!(screen(&app, 80, 24).contains("Master"));
        render_all(&app);

        app.handle_keypress(Key::Enter);
        app.handle_keypress(Key::Enter);
        assert!(screen(&app, 102, 45).contains("Attempts Remaining: 4"));
        for _ in 0..50 {
            app.handle_keypress(Key::Down);
            app.handle_keypress(Key::Right);
            app.handle_keypress(Key::Enter);
            render_all(&app);
        }
    }
}
