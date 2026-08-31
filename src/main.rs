#![allow(unused)]
#[macro_use]

mod macros;
mod inputs;
mod panes;
mod render;

use bevy::prelude::*;
use bevy_ratatui::{event::KeyMessage, RatatuiContext, RatatuiPlugins};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::Style;
use ratatui::widgets::{Block, Cell, Paragraph, Row, Table, TableState, TitlePosition};
use ratatui::Frame;

use crate::inputs::{focus, list, quit};
use crate::panes::{Filter, List};
use crate::render::{Focus, Render};

fn main() -> Result {
    App::new()
        .add_plugins((MinimalPlugins, RatatuiPlugins::default()))
        .init_resource::<Focus>()
        .init_resource::<List>()
        .init_resource::<Filter>()
        .add_systems(Startup, setup)
        .add_systems(Update, draw_main)
        .add_systems(Update, (quit, focus, list))
        .run();
    Ok(())
}

fn draw_main(
    mut context: ResMut<RatatuiContext>,
    list: ResMut<List>,
    focus: ResMut<Focus>,
    filter: ResMut<Filter>,
) -> Result {
    context.draw(|frame| {
        Render {
            frame,
            focus,
            list,
            filter,
        }
        .render();
    })?;

    Ok(())
}

fn setup(mut list: ResMut<List>, mut filter: ResMut<Filter>, focus: Res<Focus>) {
    list.emails.push(Email::default().set_sub("Hello"));
    list.emails.push(Email::default().set_sub("World"));
    list.table.select_first();
}

#[derive(Clone, Default)]
struct Email {
    subject: String,
    content: String,
    sender: String,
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
        Row::new(vec![Cell::new(self.subject)])
    }
}
