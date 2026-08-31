use bevy::prelude::*;
use bevy_ratatui::event::KeyMessage;

use crate::panes::{Filter, List};
use crate::render::Focus;

pub fn quit(mut messages: MessageReader<KeyMessage>, mut exit: MessageWriter<AppExit>) {
    key_press!(messages, KeyCode::Char('q') => { exit.write_default(); });
}

pub fn focus(mut messages: MessageReader<KeyMessage>, mut focus: ResMut<Focus>) {
    key_press!(messages, KeyCode::Tab => {
        *focus = (focus.clone() as usize + 1).into()
    });
}

pub fn list(
    mut messages: MessageReader<KeyMessage>,
    mut focus: ResMut<Focus>,
    mut list: ResMut<List>,
) {
    if focus.as_ref() == &Focus::List {
        key_press!(messages,
            KeyCode::Char('j') => {
                list.table.select_next();
            },
            KeyCode::Char('k') => {
                list.table.select_previous();
            }
        );
    }
}
