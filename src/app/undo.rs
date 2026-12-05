use crate::app::state::{AppState, Snapshot};

pub fn snapshot(s: &AppState) -> Snapshot {
    Snapshot {
        script: s.script.clone(),
        selected: s.selected,
        cursor: s.cursor,
        dirty: s.dirty,
        path: s.path.clone(),
    }
}

pub fn push_undo(s: &mut AppState) {
    s.undo.push(snapshot(s));
    if s.undo.len() > 300 {
        let d = s.undo.len() - 300;
        s.undo.drain(0..d);
    }
    s.redo.clear();
}

pub fn undo(s: &mut AppState) {
    if let Some(prev) = s.undo.pop() {
        s.redo.push(snapshot(s));
        restore(s, prev);
        s.status = "Undo.".into();
    } else {
        s.status = "Nothing to undo.".into();
    }
}

pub fn redo(s: &mut AppState) {
    if let Some(next) = s.redo.pop() {
        s.undo.push(snapshot(s));
        restore(s, next);
        s.status = "Redo.".into();
    } else {
        s.status = "Nothing to redo.".into();
    }
}

fn restore(s: &mut AppState, snap: Snapshot) {
    s.script = snap.script;
    s.selected = snap.selected;
    s.cursor = snap.cursor;
    s.dirty = snap.dirty;
    s.path = snap.path;
    clamp(s);
}

pub fn clamp(s: &mut AppState) {
    if s.script.elements.is_empty() {
        s.script.elements.push(crate::domain::model::Element::new(
            crate::domain::model::ElementKind::Action,
        ));
    }
    if s.selected >= s.script.elements.len() {
        s.selected = s.script.elements.len() - 1;
    }
    let len = s.script.elements[s.selected].text.chars().count();
    if s.cursor > len {
        s.cursor = len;
    }
}
