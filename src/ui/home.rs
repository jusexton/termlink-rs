use ratatui::{
    layout::{Alignment, Direction, Layout},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::Paragraph,
    Frame,
};

use crate::app::App;

use super::{images, vertical_centered};

pub fn draw(f: &mut Frame, app: &App) {
    let menu = [
        Line::from("Terminal Hacking Minigame"),
        Line::default(),
        Line::from("<Enter> Start Game"),
        Line::from(format!("<S> Settings ({:?})", app.difficulty)),
        Line::from("<Q> Quit"),
    ];

    let size = f.size();
    let mut lines: Vec<Line> = vec![];
    let logo_style = Style::default()
        .fg(Color::LightGreen)
        .add_modifier(Modifier::BOLD);

    for (art, style) in [
        (images::LOGO, logo_style),
        (images::TERMINAL, Style::default()),
    ] {
        let height = lines.len() + art.lines().count() + 1 + menu.len();
        let width = art.lines().map(|line| Line::from(line).width()).max();
        if height > size.height as usize || width > Some(size.width as usize) {
            break;
        }
        lines.extend(art.lines().map(|line| Line::styled(line, style)));
        lines.push(Line::default());
    }
    lines.extend(menu);

    let vertical_constraints = vertical_centered(size, lines.len() as u16);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vertical_constraints.as_ref())
        .split(size);

    let home = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Green));
    f.render_widget(home, chunks[1]);
}
