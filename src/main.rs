#![allow(unused)]
#[macro_use]

mod macros;
mod inputs;
mod panes;
mod render;

use bevy::prelude::*;
use bevy_ratatui::{RatatuiContext, RatatuiPlugins};
use chrono::{DateTime, Local};
use ratatui::widgets::{Cell, Row};

use crate::inputs::{list, quit};
use crate::panes::Panes;
use crate::render::Render;

fn main() -> Result {
    App::new()
        .add_plugins((MinimalPlugins, RatatuiPlugins::default()))
        .init_resource::<Panes>()
        .add_systems(Startup, setup)
        .add_systems(Update, draw_main)
        .add_systems(Update, (quit, list))
        .run();
    Ok(())
}

fn draw_main(mut context: ResMut<RatatuiContext>, panes: ResMut<Panes>) -> Result {
    context.draw(|frame| {
        Render { frame, panes }.render();
    })?;

    Ok(())
}

fn setup(mut panes: ResMut<Panes>) {
    panes.list.emails.push(Email::default().set_sub("Hello"));
    panes.list.emails.push(Email::default().set_sub("World"));
    panes.list.table.select_first();
}

#[derive(Clone, Default)]
struct Email {
    subject: String,
    content: String,
    sender: String,
    time: DateTime<Local>,
    recipients: Vec<String>,
    ccs: Vec<String>,
    folder: Option<String>,
    attachments: Vec<Vec<u8>>,
}

impl Email {
    fn set_sub<T: ToString>(mut self, sub: T) -> Self {
        self.subject = sub.to_string();
        self
    }
}

impl<'a> Into<Row<'a>> for Email {
    fn into(self) -> Row<'a> {
        Row::new(vec![
            Cell::new(self.subject),
            Cell::new(self.sender),
            Cell::new(self.time.to_rfc2822()),
        ])
    }
}
