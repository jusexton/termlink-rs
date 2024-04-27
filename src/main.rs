mod app;
mod event;
mod game;
mod ui;

use std::io;

use app::App;
use crossterm::{
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{backend::CrosstermBackend, Terminal};

static WORDS: &str = include_str!("../data/words.txt");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    io::stdout().execute(EnterAlternateScreen)?;
    enable_raw_mode()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    terminal.clear()?;

    let words = WORDS.lines().collect();
    let mut app = App::new(words);
    let events = event::TerminalEvents::listen();
    loop {
        terminal.draw(|frame| ui::draw(frame, &app))?;

        if let event::TerminalEvent::Input(key) = events.next()? {
            if app.should_quit(key) {
                break;
            }
            app.handle_keypress(key);
        }
    }

    io::stdout().execute(LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}
