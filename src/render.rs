use bevy::prelude::*;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::Style;
use ratatui::widgets::{Cell, Paragraph, Row, Table, TableState};
use ratatui::Frame;

use crate::panes::{Filter, List};

pub struct Render<'a, 'f> {
    pub frame: &'a mut Frame<'f>,
    pub focus: ResMut<'a, Focus>,
    pub list: ResMut<'a, List>,
    pub filter: ResMut<'a, Filter>,
}

impl<'a, 'f> Render<'a, 'f> {
    pub fn render(&mut self) {
        let [left, content, draft] = Layout::new(
            Direction::Horizontal,
            [
                Constraint::Fill(1),
                Constraint::Fill(1),
                Constraint::Fill(0),
            ],
        )
        .areas(self.frame.area());
        let [list, filter] = Layout::new(
            Direction::Vertical,
            [Constraint::Fill(1), Constraint::Percentage(30)],
        )
        .areas(left);

        self.list(list);
        self.content(content);
        self.draft(draft);
        self.filter(filter);
    }
}

#[derive(Resource, Default, PartialEq, Clone, Debug)]
pub enum Focus {
    #[default]
    List,
    Content,
    Draft,
    Filter,
}

impl Into<Focus> for usize {
    fn into(self) -> Focus {
        match self {
            0 => Focus::List,
            1 => Focus::Content,
            2 => Focus::Draft,
            3 => Focus::Filter,
            _ => (self % 4).into(),
        }
    }
}
