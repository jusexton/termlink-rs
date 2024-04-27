use ratatui::{
    layout::{Direction, Layout},
    style::{Color, Style},
    widgets::Paragraph,
    Frame,
};

use crate::app::App;

use super::{horizontal_centered, images, vertical_centered};

pub fn draw(f: &mut Frame, _: &App) {
    let vertical_constraints = vertical_centered(f.size(), 60);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vertical_constraints.as_ref())
        .split(f.size());

    let horizontal_constraints = horizontal_centered(f.size(), 70);
    let area = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(horizontal_constraints.as_ref())
        .split(chunks[1]);

    let banner = Paragraph::new(images::VAULT_BOY).style(Style::default().fg(Color::Green));
    f.render_widget(banner, area[1]);
}
