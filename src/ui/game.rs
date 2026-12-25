use std::ops::Range;

use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
    Frame,
};

use crate::app::App;
use crate::game::{GameInstance, Status, ARENA_ROW_WIDTH, COLUMN_COUNT, ROW_COUNT};

const ADDRESS_WIDTH: u16 = 7;
const COLUMN_WIDTH: u16 = ADDRESS_WIDTH + 1 + ARENA_ROW_WIDTH as u16;
const COLUMN_GAP: u16 = 2;
const MIN_LOG_WIDTH: u16 = 14;
const HEADER_HEIGHT: u16 = 4;
const FOOTER_HEIGHT: u16 = 1;

pub fn draw(f: &mut Frame, app: &App) {
    let game = app.game.as_ref().unwrap();
    let area = f.size();

    // The log has to fit the longest password after its "> " prompt.
    let longest_word = u16::from(game.difficulty.word_range().end - 1);
    let log_width = MIN_LOG_WIDTH.max(longest_word + 2);
    let min_width = COLUMN_COUNT as u16 * (COLUMN_WIDTH + COLUMN_GAP) + log_width;

    if area.width < min_width {
        let message = format!(
            "Terminal too narrow. Widen it to at least {min_width} columns, or press Q for the menu."
        );
        f.render_widget(text(message).wrap(Wrap { trim: true }), area);
        return;
    }

    // Short terminals only show part of the arena and scroll with the cursor.
    let rows = area
        .height
        .saturating_sub(HEADER_HEIGHT + FOOTER_HEIGHT)
        .min(ROW_COUNT as u16);
    let game_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(HEADER_HEIGHT),
            Constraint::Length(rows),
            Constraint::Length(FOOTER_HEIGHT),
            Constraint::Min(0),
        ])
        .split(area);
    let rows = rows as usize;
    let first_row = game.cursor.0.saturating_sub(rows / 2).min(ROW_COUNT - rows);

    f.render_widget(header(game), game_layout[0]);

    let mut constraints = vec![Constraint::Length(COLUMN_WIDTH + COLUMN_GAP); COLUMN_COUNT];
    constraints.push(Constraint::Min(log_width));
    let column_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(constraints)
        .split(game_layout[1]);

    let selection = match game.status() {
        Status::Playing => game.selection(),
        _ => 0..0,
    };
    for column in 0..COLUMN_COUNT {
        let widget = arena_column(game, column, first_row..first_row + rows, &selection);
        f.render_widget(widget, column_layout[column]);
    }
    f.render_widget(log(game, rows), column_layout[COLUMN_COUNT]);

    let help = match game.status() {
        Status::Playing => {
            "<Arrows/WASD> Move  <Tab/Shift+Tab> Next/Prev Word  <Enter> Select  <Q> Menu"
        }
        _ => "<Enter> New Game  <Q> Menu",
    };
    f.render_widget(text(help), game_layout[2]);
}

fn header<'a>(game: &GameInstance) -> Paragraph<'a> {
    let prompt = match game.status() {
        Status::Playing => format!("Password Required ({:?})", game.difficulty),
        Status::Won => "ACCESS GRANTED".to_string(),
        Status::Lost => format!(
            "TERMINAL LOCKED - the password was {}",
            game.correct_password().to_ascii_uppercase()
        ),
    };
    let attempts = format!(
        "Attempts Remaining: {} {}",
        game.attempts_remaining(),
        "■ ".repeat(game.attempts_remaining() as usize)
    );

    text(vec![
        Line::from("RobCo Mainframe (TM)"),
        Line::from(prompt),
        Line::from(attempts),
    ])
}

fn arena_column<'a>(
    game: &GameInstance,
    column: usize,
    rows: Range<usize>,
    selection: &Range<usize>,
) -> Paragraph<'a> {
    let lines: Vec<Line> = rows
        .map(|row| {
            let start = GameInstance::row_start(column, row);
            let address = game.start_address as usize + start;
            let mut spans = vec![Span::raw(format!("0x{address:0>5X} "))];
            spans.extend((start..start + ARENA_ROW_WIDTH).map(|index| {
                let style = if selection.contains(&index) {
                    Style::default().add_modifier(Modifier::REVERSED)
                } else {
                    Style::default()
                };
                Span::styled(game.char_at(index).to_string(), style)
            }));
            Line::from(spans)
        })
        .collect();

    text(lines)
}

fn log<'a>(game: &GameInstance, height: usize) -> Paragraph<'a> {
    let mut entries = game.log.clone();
    if game.status() == Status::Playing {
        entries.push(format!("> {}", game.text(game.selection())));
    }

    let mut lines = vec![Line::default(); height.saturating_sub(entries.len())];
    let skipped = entries.len().saturating_sub(height);
    lines.extend(entries.into_iter().skip(skipped).map(Line::from));

    text(lines)
}

fn text<'a>(text: impl Into<ratatui::text::Text<'a>>) -> Paragraph<'a> {
    Paragraph::new(text).style(Style::default().fg(Color::Green))
}
