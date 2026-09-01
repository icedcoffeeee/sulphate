use bevy::prelude::*;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Style, Stylize};
use ratatui::widgets::{Cell, Paragraph, Row, Table, TableState};

use crate::Email;
use crate::render::{Focus, Render};

impl<'a, 'f> Render<'a, 'f> {
    pub fn list(&mut self, area: Rect) {
        let block = block!(self, Focus::List, "Emails");
        let table = Table::new(self.list.emails.clone(), List::widths())
            .header(List::header())
            .block(block)
            .row_highlight_style(Style::new().black().on_blue());
        self.frame
            .render_stateful_widget(table, area, &mut self.list.table);
    }

    pub fn content(&mut self, area: Rect) {
        let block = block!(self, Focus::Content, "Content");
        let content = Paragraph::new("").block(block);
        self.frame.render_widget(content, area);
    }

    pub fn draft(&mut self, area: Rect) {
        let block = block!(self, Focus::Draft, "Draft");
        let draft = Paragraph::new("").block(block);
        self.frame.render_widget(draft, area);
    }

    pub fn filter(&mut self, area: Rect) {
        let block = block!(self, Focus::Filter, "Filters");
        let table = Table::new([Row::new(Vec::<Cell>::new())], [Constraint::Fill(1)]).block(block);
        self.frame
            .render_stateful_widget(table, area, &mut self.filter.table);
    }
}

#[derive(Resource, Default)]
pub struct List {
    pub table: TableState,
    pub emails: Vec<Email>,
}

impl List {
    pub fn header<'a>() -> Row<'a> {
        Row::new(vec![Cell::new("Subject"), Cell::new("From")]).underlined()
    }
    pub fn widths() -> [Constraint; 2] {
        [Constraint::Fill(3), Constraint::Fill(1)]
    }
}

#[derive(Resource, Default)]
pub struct Content {
    pub email: Email,
}

#[derive(Resource, Default)]
pub struct Draft {
    pub email: Email,
}

#[derive(Resource, Default)]
pub struct Filter {
    pub table: TableState,
}

impl Filter {
    pub fn widths() -> [Constraint; 2] {
        [Constraint::Fill(1), Constraint::Fill(4)]
    }
}
