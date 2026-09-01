use bevy::prelude::*;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};

use crate::panes::Panes;

pub struct Render<'a, 'f> {
    pub frame: &'a mut Frame<'f>,
    pub panes: ResMut<'a, Panes>,
}

impl<'a, 'f> Render<'a, 'f> {
    pub fn render(&mut self) {
        let [left, right] = Layout::new(
            Direction::Horizontal,
            [Constraint::Fill(1), Constraint::Fill(1)],
        )
        .areas(self.frame.area());
        let [list, filter] = Layout::new(
            Direction::Vertical,
            [Constraint::Fill(1), Constraint::Percentage(30)],
        )
        .areas(left);
        let [content, draft] = Layout::new(
            Direction::Vertical,
            [Constraint::Fill(1), Constraint::Fill(0)],
        )
        .areas(right);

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
