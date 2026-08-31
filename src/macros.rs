macro_rules! key_press {
    ($m:ident, $($c:pat => $b:block),*) => {
        use crossterm::event::{KeyEvent, KeyEventKind, KeyCode};
        for KeyMessage(message) in $m.read() {
            match message {
                $(KeyEvent {
                    code: $c,
                    kind: KeyEventKind::Press,
                    ..
                } => $b)*
                _ => {}
            };
        }
    };
}

macro_rules! block {
    ($s:ident,$f:expr,$t:expr) => {{
        use ratatui::widgets::Block;
        let mut block = Block::bordered().title($t);
        if $s.focus.as_ref() == &$f {
            block = block.style(Style::new().blue());
        }
        block
    }};
}
