use ratatui::{
    layout::{Alignment, Direction, Layout},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::Paragraph,
    Frame,
};

use crate::app::App;
use crate::game::Difficulty;

use super::vertical_centered;

pub fn draw(f: &mut Frame, app: &App) {
    let mut lines = vec![Line::from("Difficulty"), Line::default()];
    lines.extend(Difficulty::ALL.iter().map(|&difficulty| {
        let range = difficulty.word_range();
        let label = format!(
            " {difficulty:?} ({}-{} letters) ",
            range.start,
            range.end - 1
        );
        if difficulty == app.difficulty {
            Line::styled(label, Style::default().add_modifier(Modifier::REVERSED))
        } else {
            Line::from(label)
        }
    }));
    lines.push(Line::default());
    lines.push(Line::from("<Up/Down> Change  <Enter> Back"));

    let vertical_constraints = vertical_centered(f.size(), lines.len() as u16);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vertical_constraints.as_ref())
        .split(f.size());

    let settings = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Green));
    f.render_widget(settings, chunks[1]);
}
