use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Quit,
    Help,
    Save,
    Open,
    New,
    Export,
    Jump,
    Goto,
    ToggleScenes,
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    LineStart,
    LineEnd,
    PageUp,
    PageDown,
    Backspace,
    Delete,
    Enter,
    Tab,
    BackTab,
    SetKind(usize),
    Insert(char),
    Escape,
    None,
}

pub fn map_key(key: KeyEvent, text_entry: bool) -> Action {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);

    if ctrl {
        return match key.code {
            KeyCode::Char('q') => Action::Quit,
            KeyCode::Char('s') => Action::Save,
            KeyCode::Char('o') => Action::Open,
            KeyCode::Char('n') => Action::New,
            KeyCode::Char('e') => Action::Export,
            KeyCode::Char('f') => Action::Jump,
            KeyCode::Char('g') => Action::Goto,
            KeyCode::Char('l') => Action::ToggleScenes,
            _ => Action::None,
        };
    }

    if alt {
        return match key.code {
            KeyCode::Char('1') => Action::SetKind(0),
            KeyCode::Char('2') => Action::SetKind(1),
            KeyCode::Char('3') => Action::SetKind(2),
            KeyCode::Char('4') => Action::SetKind(3),
            KeyCode::Char('5') => Action::SetKind(4),
            KeyCode::Char('6') => Action::SetKind(5),
            _ => Action::None,
        };
    }

    match key.code {
        KeyCode::Esc => Action::Escape,
        KeyCode::F(1) => Action::Help,
        KeyCode::Enter => Action::Enter,
        KeyCode::Tab => {
            if shift {
                Action::BackTab
            } else {
                Action::Tab
            }
        }
        KeyCode::BackTab => Action::BackTab,
        KeyCode::Backspace => Action::Backspace,
        KeyCode::Delete => Action::Delete,
        KeyCode::Up => Action::MoveUp,
        KeyCode::Down => Action::MoveDown,
        KeyCode::Left => Action::MoveLeft,
        KeyCode::Right => Action::MoveRight,
        KeyCode::Home => Action::LineStart,
        KeyCode::End => Action::LineEnd,
        KeyCode::PageUp => Action::PageUp,
        KeyCode::PageDown => Action::PageDown,
        KeyCode::Char(c) => {
            if text_entry {
                // suppress single-letter global commands in text entry; only ctrl/alt/fkeys handled above
                Action::Insert(c)
            } else {
                match c {
                    'q' => Action::Quit,
                    '?' => Action::Help,
                    '/' => Action::Jump,
                    _ => Action::None,
                }
            }
        }
        _ => Action::None,
    }
}
