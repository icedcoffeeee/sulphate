use bevy::prelude::*;
use bevy_ratatui::event::KeyMessage;

use crate::panes::Panes;
use crate::render::Focus;

pub fn quit(mut messages: MessageReader<KeyMessage>, mut exit: MessageWriter<AppExit>) {
    key_press!(messages, KeyCode::Char('q') => { exit.write_default(); });
}

pub fn list(mut messages: MessageReader<KeyMessage>, mut panes: ResMut<Panes>) {
    if panes.focus != Focus::List {
        return;
    }

    key_press!(messages,
        KeyCode::Char('j') => {
            panes.list.table.select_next();
        },
        KeyCode::Char('k') => {
            panes.list.table.select_previous();
        }
    );
}
