mod app;
mod event;
mod game;
mod ui;

use std::{io, panic};

use app::App;
use crossterm::{
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{backend::CrosstermBackend, Terminal};

static WORDS: &str = include_str!("../data/words.txt");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = restore_terminal();
        default_hook(info);
    }));

    io::stdout().execute(EnterAlternateScreen)?;
    enable_raw_mode()?;
    let result = run();
    restore_terminal()?;
    result
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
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

    Ok(())
}

fn restore_terminal() -> io::Result<()> {
    disable_raw_mode()?;
    io::stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}
