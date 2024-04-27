use std::rc::Rc;

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Padding, Paragraph, Wrap},
    Frame,
};
use tui_textarea::{CursorMove, TextArea};

use crate::app::App;

pub fn draw(f: &mut Frame, app: &App) {
    let game = app.game.as_ref().unwrap();
    let game_layout = game_layout(f);
    f.render_widget(text("RobCo Mainframe (TM)"), game_layout[0]);
    f.render_widget(text("Password Required"), game_layout[1]);
    f.render_widget(
        text(&format!(
            "Attempts Remaining: {}",
            game.attempts_remaining()
        )),
        game_layout[2],
    );

    let column_layout = column_layout(game_layout[3]);
    f.render_widget(decorative_column(app, 0), column_layout[0]);
    f.render_widget(arena_column(app, 0).widget(), column_layout[1]);
    f.render_widget(decorative_column(app, 0), column_layout[2]);
    f.render_widget(arena_column(app, 0).widget(), column_layout[3]);
    f.render_widget(decorative_column(app, 0), column_layout[4]);
    f.render_widget(arena_column(app, 0).widget(), column_layout[5]);
    f.render_widget(decorative_column(app, 0), column_layout[6]);
    f.render_widget(arena_column(app, 0).widget(), column_layout[7]);

    let log_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(100), Constraint::Min(1)])
        .split(column_layout[8]);
    f.render_widget(text("> "), log_area[1])
}

fn game_layout(f: &mut Frame) -> Rc<[Rect]> {
    Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(2),
            Constraint::Min(2),
            Constraint::Min(2),
            Constraint::Percentage(100),
        ])
        .split(f.size())
}

fn column_layout(area: Rect) -> Rc<[Rect]> {
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(8),
            Constraint::Min(15),
            Constraint::Min(8),
            Constraint::Min(15),
            Constraint::Min(8),
            Constraint::Min(15),
            Constraint::Min(8),
            Constraint::Min(15),
            Constraint::Percentage(100),
        ])
        .split(area)
}

fn decorative_column<'a>(app: &'a App<'a>, column_index: u16) -> Paragraph {
    let text = app.game.as_ref().unwrap().decorative_column(column_index);
    let padded_block = Block::new().padding(Padding::right(1));
    Paragraph::new(text)
        .block(padded_block)
        .wrap(Wrap { trim: true })
        .style(Style::default().fg(Color::Green))
}

fn arena_column<'a>(app: &'a App<'a>, column_index: u16) -> TextArea<'a> {
    let game = app.game.as_ref().unwrap();

    let mut textarea = TextArea::new(game.arena_column_vec(column_index));
    textarea.set_style(Style::default().fg(Color::Green));
    textarea.set_cursor_line_style(Style::default());
    textarea.move_cursor(CursorMove::Jump(game.cursor.0, game.cursor.1));
    if column_index != game.active_column {
        textarea.set_cursor_style(Style::default());
    }

    textarea
}

fn text(text: &str) -> Paragraph {
    Paragraph::new(text).style(Style::default().fg(Color::Green))
}
