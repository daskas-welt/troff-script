use crate::app::action::Action;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub fn map(key: KeyEvent, text_mode: bool) -> Action {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);
    if ctrl {
        return match key.code {
            KeyCode::Char('q') => Action::Quit,
            KeyCode::Char('s' | 'S') if shift => Action::SaveAs,
            KeyCode::Char('s' | 'S') => Action::Save,
            KeyCode::Char('o') => Action::Open,
            KeyCode::Char('n') => Action::New,
            KeyCode::Char('e') => Action::OpenExport,
            KeyCode::Char('d') => Action::OpenDetails,
            KeyCode::Char('j') => Action::Jump,
            KeyCode::Char('f') => Action::Jump,
            KeyCode::Char('b') => Action::ToggleOutline,
            KeyCode::Char('p') => Action::OpenCommandPalette,
            KeyCode::Char('z' | 'Z') if shift => Action::Redo,
            KeyCode::Char('z' | 'Z') => Action::Undo,
            KeyCode::Char('y') => Action::Redo,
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
            KeyCode::Char('7') => Action::SetKind(6),
            KeyCode::Char('8') => Action::SetKind(7),
            KeyCode::Char('9') => Action::SetKind(8),
            KeyCode::Enter => Action::SoftEnter,
            KeyCode::Left => Action::SetKind(6),
            KeyCode::Right => Action::SetKind(7),
            _ => Action::None,
        };
    }
    match key.code {
        KeyCode::Esc => Action::Escape,
        KeyCode::F(1) => Action::Help,
        KeyCode::F(2) => Action::SaveAs,
        KeyCode::Enter if shift => Action::SoftEnter,
        KeyCode::Enter => Action::Enter,
        KeyCode::Tab if shift => Action::BackTab,
        KeyCode::BackTab => Action::BackTab,
        KeyCode::Tab => Action::Tab,
        KeyCode::Backspace => Action::Backspace,
        KeyCode::Delete => Action::Delete,
        KeyCode::Up => Action::MoveUp,
        KeyCode::Down => Action::MoveDown,
        KeyCode::Left => Action::MoveLeft,
        KeyCode::Right => Action::MoveRight,
        KeyCode::PageUp => Action::PageUp,
        KeyCode::PageDown => Action::PageDown,
        KeyCode::Home => Action::LineStart,
        KeyCode::End => Action::LineEnd,
        KeyCode::Char('?') if !text_mode => Action::Help,
        KeyCode::Char('/') if !text_mode => Action::Jump,
        KeyCode::Char(c) => {
            if text_mode {
                Action::Insert(c)
            } else {
                Action::None
            }
        }
        _ => Action::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    #[test]
    fn alt_arrows_and_numbers_set_transition_side() {
        let left = KeyEvent::new(KeyCode::Left, KeyModifiers::ALT);
        let right = KeyEvent::new(KeyCode::Right, KeyModifiers::ALT);
        let seven = KeyEvent::new(KeyCode::Char('7'), KeyModifiers::ALT);
        let eight = KeyEvent::new(KeyCode::Char('8'), KeyModifiers::ALT);
        assert_eq!(map(left, false), Action::SetKind(6));
        assert_eq!(map(right, false), Action::SetKind(7));
        assert_eq!(map(seven, false), Action::SetKind(6));
        assert_eq!(map(eight, false), Action::SetKind(7));
    }

    #[test]
    fn ctrl_shift_s_is_save_as() {
        let key = KeyEvent::new(
            KeyCode::Char('S'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        );
        assert_eq!(map(key, false), Action::SaveAs);
    }

    #[test]
    fn ctrl_shift_z_is_redo() {
        let key = KeyEvent::new(
            KeyCode::Char('Z'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        );
        assert_eq!(map(key, false), Action::Redo);
    }

    #[test]
    fn alt_nine_sets_shot() {
        let key = KeyEvent::new(KeyCode::Char('9'), KeyModifiers::ALT);
        assert_eq!(
            map(key, false),
            Action::SetKind(crate::domain::model::ElementKind::Shot.index())
        );
    }
}
