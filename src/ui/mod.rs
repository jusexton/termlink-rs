mod game;
mod home;
mod images;

use ratatui::{
    layout::{Constraint, Rect},
    Frame,
};

use crate::app::{App, Page};

pub fn draw(f: &mut Frame, app: &App) {
    match app.current_page() {
        Page::Home => home::draw(f, app),
        Page::Game => game::draw(f, app),
    }
}

pub fn horizontal_centered(rect: Rect, item_width: u16) -> [Constraint; 3] {
    centered(rect.width, item_width)
}

pub fn vertical_centered(rect: Rect, item_height: u16) -> [Constraint; 3] {
    centered(rect.height, item_height)
}

fn centered(block_size: u16, item_size: u16) -> [Constraint; 3] {
    let remaining = block_size as i32 - item_size as i32;
    if remaining < 0 {
        [
            Constraint::Length(0),
            Constraint::Length(item_size),
            Constraint::Length(0),
        ]
    } else {
        let surrounding = (remaining / 2) as u16;
        [
            Constraint::Length(surrounding),
            Constraint::Length(item_size),
            Constraint::Length(surrounding),
        ]
    }
}
