pub mod action;
pub mod content;
pub mod effects;
pub mod state;
pub mod undo;

use crate::domain::model::{Element, ElementKind, Paper, Script};
use crate::domain::store;
use crate::input::keymap;
use crate::support::term::{self, TerminalGuard};
use crate::support::text_input::TextInput;
use action::{command_items, command_to_action, Action, CommandId, CommandItem};
use anyhow::Result;
use crossterm::event::{self, Event, KeyEvent, KeyEventKind};
use effects::JobMsg;
use state::*;
use std::path::PathBuf;
use std::time::Duration;

pub(crate) fn open_external(url: &str) -> Result<(), String> {
    open::that(url).map_err(|e| e.to_string())
}

pub fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return Ok(());
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("troffscript {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let mut app = AppState::new();
    if let Some(path) = args.into_iter().next() {
        let p = PathBuf::from(path);
        if p.exists() {
            match store::load_script(&p) {
                Ok(s) => {
                    app.script = s;
                    app.path = Some(p.clone());
                    app.status = format!("Opened {}", p.display());
                    store::push_recent(&p);
                }
                Err(e) => {
                    app.status = format!("Open failed: {e}");
                    app.path = Some(p);
                }
            }
        } else {
            app.path = Some(p.clone());
            app.status = "New file (will be created on save).".into();
        }
    }
    clamp(&mut app);
    if !atty::is(atty::Stream::Stdout) {
        anyhow::bail!("troffscript requires a TTY (interactive terminal)");
    }
    term::install_panic_hook();
    let mut guard = TerminalGuard::enter()?;
    loop {
        poll_job(&mut app);
        let size = guard.terminal().size()?;
        app.term_w = size.width;
        app.term_h = size.height;
        guard.terminal().draw(|f| crate::ui::draw(f, &mut app))?;
        if app.should_quit {
            break;
        }
        if event::poll(Duration::from_millis(100))? {
            match event::read()? {
                Event::Key(k) if k.kind == KeyEventKind::Press => handle_key(&mut app, k),
                Event::Resize(_, _) => {}
                _ => {}
            }
        }
    }
    Ok(())
}

mod atty {
    pub enum Stream {
        Stdout,
    }
    pub fn is(_: Stream) -> bool {
        std::io::IsTerminal::is_terminal(&std::io::stdout())
    }
}

fn print_help() {
    println!("troffscript - terminal screenplay editor\n\nUsage:\n  troffscript [FILE.script.json]\n\nOptions:\n  -h, --help     Show help\n  -V, --version  Show version\n\nIn app: Ctrl+P commands, Ctrl+S save, Ctrl+O open, Ctrl+E export, ? help, Ctrl+Q quit.");
}

fn text_mode(app: &AppState) -> bool {
    match &app.overlay {
        Overlay::CommandPalette(_) | Overlay::Jump(_) | Overlay::FilePicker(_) => true,
        Overlay::Confirm(_) => true,
        Overlay::Details(d) => !matches!(
            d.field,
            DetailsField::Paper | DetailsField::Save | DetailsField::Cancel
        ),
        Overlay::Export(e) => matches!(e.field, ExportField::Output),
        Overlay::None => app.focus == Focus::Editor,
        _ => false,
    }
}

fn handle_key(app: &mut AppState, key: KeyEvent) {
    let action = keymap::map(key, text_mode(app));
    if matches!(app.overlay, Overlay::CommandPalette(_)) {
        handle_palette(app, action, key);
        return;
    }
    if matches!(app.overlay, Overlay::Jump(_)) {
        handle_jump(app, action, key);
        return;
    }
    if let Overlay::Details(_) = &app.overlay {
        handle_details(app, action, key);
        return;
    }
    if let Overlay::Export(_) = &app.overlay {
        handle_export(app, action, key);
        return;
    }
    if let Overlay::FilePicker(_) = &app.overlay {
        handle_picker(app, action, key);
        return;
    }
    if let Overlay::Confirm(_) = &app.overlay {
        handle_confirm(app, action);
        return;
    }
    if matches!(app.overlay, Overlay::About(_) | Overlay::Developer(_)) {
        handle_page(app, action);
        return;
    }
    if let Overlay::Help = app.overlay {
        handle_help(app, action);
        return;
    }
    if let Overlay::Message(_) = app.overlay {
        handle_message(app, action);
        return;
    }
    handle_editor(app, action, key);
}

fn toggle_scene_numbers(app: &mut AppState) {
    app.script.scene_numbers = !app.script.scene_numbers;
    app.dirty = true;
    app.status = if app.script.scene_numbers {
        "Scene numbers on (shooting script).".into()
    } else {
        "Scene numbers off (spec script).".into()
    };
}

fn clamp(app: &mut AppState) {
    undo::clamp(app);
}

fn push_undo(app: &mut AppState) {
    undo::push_undo(app);
}

fn current_kind(app: &AppState) -> ElementKind {
    app.script.elements[app.selected].kind
}
fn current_text(app: &AppState) -> &String {
    &app.script.elements[app.selected].text
}
fn current_text_mut(app: &mut AppState) -> &mut String {
    &mut app.script.elements[app.selected].text
}

fn handle_editor(app: &mut AppState, action: Action, key: KeyEvent) {
    match action {
        Action::Quit => request_quit(app),
        Action::Help => {
            app.help_scroll = 0;
            app.overlay = Overlay::Help;
        }
        Action::About => open_about(app),
        Action::Developer => open_developer(app),
        Action::OpenCommandPalette => {
            app.overlay = Overlay::CommandPalette(PaletteState {
                query: TextInput::default(),
                selected: 0,
            })
        }
        Action::ToggleOutline => {
            app.outline_open = !app.outline_open;
            app.status = if app.outline_open {
                "Outline shown.".into()
            } else {
                "Outline hidden.".into()
            };
        }
        Action::ToggleSceneNumbers => toggle_scene_numbers(app),
        Action::FocusOutline => {
            if app.outline_open {
                app.focus = Focus::Outline;
                app.status = "Outline focus. Enter jump, Esc back.".into();
            }
        }
        Action::FocusEditor => {
            app.focus = Focus::Editor;
        }
        Action::Save => save(app),
        Action::SaveAs => open_save_picker(app),
        Action::Open => request_open(app),
        Action::New => request_new(app),
        Action::OpenExport => open_export(app),
        Action::OpenDetails => open_details(app),
        Action::Jump => open_jump(app),
        Action::Undo => undo::undo(app),
        Action::Redo => undo::redo(app),
        Action::MoveUp => {
            if app.focus == Focus::Outline {
                outline_move(app, -1)
            } else {
                move_up(app)
            }
        }
        Action::MoveDown => {
            if app.focus == Focus::Outline {
                outline_move(app, 1)
            } else {
                move_down(app)
            }
        }
        Action::Enter if app.focus == Focus::Outline => {
            app.focus = Focus::Editor;
            app.status = "Jumped to scene.".into();
        }
        Action::Escape if app.focus == Focus::Outline => {
            app.focus = Focus::Editor;
            app.status = "Editor focus.".into();
        }
        Action::MoveLeft => {
            app.cursor = app.cursor.saturating_sub(1);
        }
        Action::MoveRight => {
            let len = current_text(app).chars().count();
            if app.cursor < len {
                app.cursor += 1;
            }
        }
        Action::LineStart => app.cursor = 0,
        Action::LineEnd => app.cursor = current_text(app).chars().count(),
        Action::PageUp => {
            for _ in 0..8 {
                move_up(app);
            }
        }
        Action::PageDown => {
            for _ in 0..8 {
                move_down(app);
            }
        }
        Action::Backspace => backspace(app),
        Action::Delete => delete(app),
        Action::Enter => split_block(app),
        Action::SoftEnter => {
            push_undo(app);
            insert_char(app, '\n');
        }
        Action::Tab => {
            let k = current_kind(app).next();
            set_kind(app, k);
        }
        Action::BackTab => {
            let k = current_kind(app).prev();
            set_kind(app, k);
        }
        Action::SetKind(i) => {
            let k = ElementKind::from_index(i);
            set_kind(app, k);
        }
        Action::Insert(c) => {
            push_undo(app);
            insert_char(app, c);
        }
        Action::Escape => {
            app.status = "Ready. Ctrl+P for commands.".into();
        }
        Action::Confirm => {}
        Action::None => {
            if app.focus == Focus::Outline {
                handle_outline_key(app, key);
            } else if let crossterm::event::KeyCode::Char(c) = key.code {
                if !key
                    .modifiers
                    .contains(crossterm::event::KeyModifiers::CONTROL)
                    && !key.modifiers.contains(crossterm::event::KeyModifiers::ALT)
                {
                    push_undo(app);
                    insert_char(app, c);
                }
            }
        }
    }
    clamp(app);
}

fn handle_outline_key(app: &mut AppState, key: KeyEvent) {
    use crossterm::event::KeyCode;
    let scenes = app.script.scene_indices();
    let pos = scenes.iter().position(|i| *i == app.selected).unwrap_or(0);
    match key.code {
        KeyCode::Up => {
            if !scenes.is_empty() {
                app.selected = scenes[pos.saturating_sub(1)];
                app.cursor = 0;
            }
        }
        KeyCode::Down => {
            if !scenes.is_empty() {
                app.selected = scenes[(pos + 1).min(scenes.len() - 1)];
                app.cursor = 0;
            }
        }
        KeyCode::Enter => {
            app.focus = Focus::Editor;
            app.status = "Jumped to scene.".into();
        }
        KeyCode::Esc => {
            app.focus = Focus::Editor;
        }
        _ => {}
    }
}

fn insert_char(app: &mut AppState, c: char) {
    let insertion = if current_kind(app).uses_uppercase() {
        c.to_uppercase().collect::<String>()
    } else {
        c.to_string()
    };
    let cursor = app.cursor;
    let s = current_text_mut(app);
    let byte = crate::support::width::byte_index_at_char(s, cursor);
    s.insert_str(byte, &insertion);
    app.cursor += insertion.chars().count();
    app.dirty = true;
}

fn set_kind(app: &mut AppState, kind: ElementKind) {
    push_undo(app);
    let cursor = app.cursor;
    let remapped_cursor = if kind.uses_uppercase() {
        current_text(app)
            .chars()
            .take(cursor)
            .collect::<String>()
            .to_uppercase()
            .chars()
            .count()
    } else {
        cursor
    };
    let element = &mut app.script.elements[app.selected];
    element.kind = kind;
    if kind.uses_uppercase() {
        element.text = element.text.to_uppercase();
    }
    app.cursor = remapped_cursor;
    app.dirty = true;
    app.status = format!("Type: {}", kind.label());
}

fn backspace(app: &mut AppState) {
    if app.cursor > 0 {
        push_undo(app);
        let cursor = app.cursor;
        let s = current_text_mut(app);
        let start = crate::support::width::byte_index_at_char(s, cursor - 1);
        let end = crate::support::width::byte_index_at_char(s, cursor);
        if start < end && end <= s.len() {
            s.replace_range(start..end, "");
            app.cursor -= 1;
            app.dirty = true;
        }
    } else if app.selected > 0 {
        push_undo(app);
        let cur = app.script.elements.remove(app.selected);
        app.selected -= 1;
        let prev_len = current_text(app).chars().count();
        let appended = if current_kind(app).uses_uppercase() {
            cur.text.to_uppercase()
        } else {
            cur.text
        };
        current_text_mut(app).push_str(&appended);
        app.cursor = prev_len;
        app.dirty = true;
    }
}

fn delete(app: &mut AppState) {
    let len = current_text(app).chars().count();
    if app.cursor < len {
        push_undo(app);
        let cursor = app.cursor;
        let s = current_text_mut(app);
        let start = crate::support::width::byte_index_at_char(s, cursor);
        let end = crate::support::width::byte_index_at_char(s, cursor + 1);
        if start < end && end <= s.len() {
            s.replace_range(start..end, "");
            app.dirty = true;
        }
    } else if app.selected + 1 < app.script.elements.len() {
        push_undo(app);
        let next = app.script.elements.remove(app.selected + 1);
        let appended = if current_kind(app).uses_uppercase() {
            next.text.to_uppercase()
        } else {
            next.text
        };
        current_text_mut(app).push_str(&appended);
        app.dirty = true;
    }
}

fn split_block(app: &mut AppState) {
    push_undo(app);
    let kind = current_kind(app).smart_next();
    let text = current_text(app).clone();
    let byte = crate::support::width::byte_index_at_char(&text, app.cursor);
    let left = text[..byte].to_string();
    let right = text[byte..].to_string();
    *current_text_mut(app) = left;
    let mut el = Element::new(kind);
    el.text = right;
    app.selected += 1;
    app.script.elements.insert(app.selected, el);
    app.cursor = 0;
    app.dirty = true;
    app.status = format!("New {} block.", kind.label());
}

fn move_up(app: &mut AppState) {
    let text = current_text(app).clone();
    if let Some(nc) = move_cursor_vertical(&text, app.cursor, -1) {
        app.cursor = nc;
        return;
    }
    if app.selected > 0 {
        app.selected -= 1;
        app.cursor = current_text(app).chars().count();
    } else {
        app.cursor = 0;
    }
}
fn move_down(app: &mut AppState) {
    let text = current_text(app).clone();
    let len = text.chars().count();
    if let Some(nc) = move_cursor_vertical(&text, app.cursor, 1) {
        app.cursor = nc;
        return;
    }
    if app.selected + 1 < app.script.elements.len() {
        app.selected += 1;
        app.cursor = 0;
    } else {
        app.cursor = len;
    }
}
fn move_cursor_vertical(text: &str, cursor: usize, dir: i32) -> Option<usize> {
    let chars: Vec<char> = text.chars().collect();
    let mut starts = vec![0usize];
    for (i, c) in chars.iter().enumerate() {
        if *c == '\n' {
            starts.push(i + 1);
        }
    }
    let line_idx = starts.iter().rposition(|s| *s <= cursor).unwrap_or(0);
    let col = cursor - starts[line_idx];
    let target = if dir < 0 {
        if line_idx == 0 {
            return None;
        }
        line_idx - 1
    } else {
        if line_idx + 1 >= starts.len() {
            return None;
        }
        line_idx + 1
    };
    let start = starts[target];
    let end = if target + 1 < starts.len() {
        starts[target + 1] - 1
    } else {
        chars.len()
    };
    Some(start + col.min(end.saturating_sub(start)))
}

fn request_quit(app: &mut AppState) {
    if app.dirty {
        app.overlay = Overlay::Confirm(ConfirmState {
            title: "Unsaved changes".into(),
            body: "Save changes before quitting?".into(),
            kind: ConfirmKind::SaveBefore(PendingActionKind::Quit),
        });
    } else {
        app.should_quit = true;
    }
}
fn request_new(app: &mut AppState) {
    if app.dirty {
        app.overlay = Overlay::Confirm(ConfirmState {
            title: "Unsaved changes".into(),
            body: "Save changes before creating a new script?".into(),
            kind: ConfirmKind::SaveBefore(PendingActionKind::New),
        });
    } else {
        new_script(app);
    }
}
fn request_open(app: &mut AppState) {
    if app.dirty {
        app.overlay = Overlay::Confirm(ConfirmState {
            title: "Unsaved changes".into(),
            body: "Save changes before opening another script?".into(),
            kind: ConfirmKind::SaveBefore(PendingActionKind::Open),
        });
    } else {
        open_open_picker(app);
    }
}
fn new_script(app: &mut AppState) {
    app.script = Script::default();
    app.path = None;
    app.dirty = false;
    app.selected = 0;
    app.cursor = 0;
    app.scroll = 0;
    app.undo.clear();
    app.redo.clear();
    app.pending = None;
    app.overlay = Overlay::None;
    app.focus = Focus::Editor;
    app.status = "New script. Type to write, Tab changes type, Ctrl+P commands.".into();
}

fn save(app: &mut AppState) {
    if let Some(p) = app.path.clone() {
        do_save(app, p);
    } else {
        open_save_picker(app);
    }
}
fn do_save(app: &mut AppState, path: PathBuf) {
    let mut path = path;
    let s = path.to_string_lossy().to_string();
    if !s.ends_with(".script.json") {
        path = PathBuf::from(format!("{s}.script.json"));
    }
    match store::save_script(&path, &app.script) {
        Ok(()) => {
            store::push_recent(&path);
            let _ = store::autosave(&path, &app.script);
            app.path = Some(path.clone());
            app.dirty = false;
            app.status = format!("Saved {}", path.display());
            if let Some(pending) = app.pending.take() {
                perform_pending(app, pending);
            } else {
                app.overlay = Overlay::None;
            }
        }
        Err(e) => {
            app.pending = None;
            app.overlay = Overlay::Message(MessageState {
                title: "Save failed".into(),
                lines: vec![
                    format!("! {e}"),
                    "Next: choose a different path or check permissions.".into(),
                ],
                is_error: true,
            });
        }
    }
}

fn open_save_picker(app: &mut AppState) {
    open_picker(app, PickerKind::SaveScript);
}
fn open_open_picker(app: &mut AppState) {
    open_picker(app, PickerKind::OpenScript);
}
fn open_export_picker(app: &mut AppState) {
    open_picker(app, PickerKind::ExportPdf);
}

fn picker_dir(app: &AppState) -> PathBuf {
    app.path
        .as_ref()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."))
}
fn open_picker(app: &mut AppState, kind: PickerKind) {
    let dir = picker_dir(app);
    let name = match kind {
        PickerKind::OpenScript => String::new(),
        PickerKind::SaveScript => app
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "untitled.script.json".into()),
        PickerKind::ExportPdf => app
            .path
            .as_ref()
            .map(|p| {
                p.with_extension("pdf")
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string()
            })
            .unwrap_or_else(|| "untitled.pdf".into()),
    };
    let mut st = PickerState {
        kind,
        dir: dir.clone(),
        entries: Vec::new(),
        selected: 0,
        name: TextInput::new(name),
        error: None,
    };
    let _ = refresh_picker(&mut st);
    app.overlay = Overlay::FilePicker(st);
}

fn refresh_picker(st: &mut PickerState) -> std::io::Result<()> {
    st.entries.clear();
    st.error = None;
    let mut items: Vec<PickerEntry> = Vec::new();
    for ent in std::fs::read_dir(&st.dir)? {
        let ent = match ent {
            Ok(e) => e,
            Err(_) => continue,
        };
        let path = ent.path();
        let name = ent.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let is_dir = path.is_dir();
        let ok = match st.kind {
            PickerKind::OpenScript | PickerKind::SaveScript => {
                is_dir || name.ends_with(".script.json") || name.ends_with(".json")
            }
            PickerKind::ExportPdf => is_dir || name.ends_with(".pdf"),
        };
        if ok {
            items.push(PickerEntry { name, path, is_dir });
        }
    }
    items.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    if let Some(parent) = st.dir.parent() {
        items.insert(
            0,
            PickerEntry {
                name: "..".into(),
                path: parent.to_path_buf(),
                is_dir: true,
            },
        );
    }
    st.entries = items;
    if st.selected >= st.entries.len() {
        st.selected = st.entries.len().saturating_sub(1);
    }
    Ok(())
}

fn handle_picker(app: &mut AppState, action: Action, key: KeyEvent) {
    let Overlay::FilePicker(mut st) = app.overlay.clone() else {
        return;
    };
    match action {
        Action::Escape => {
            app.overlay = Overlay::None;
            app.pending = None;
            app.status = "Cancelled.".into();
        }
        Action::Quit => {
            app.overlay = Overlay::None;
            app.pending = None;
            request_quit(app);
        }
        Action::MoveUp => {
            st.selected = st.selected.saturating_sub(1);
            app.overlay = Overlay::FilePicker(st);
        }
        Action::MoveDown => {
            if st.selected + 1 < st.entries.len() {
                st.selected += 1;
            }
            app.overlay = Overlay::FilePicker(st);
        }
        Action::Backspace => {
            st.name.backspace();
            app.overlay = Overlay::FilePicker(st);
        }
        Action::Delete => {
            st.name.delete();
            app.overlay = Overlay::FilePicker(st);
        }
        Action::MoveLeft => {
            st.name.left();
            app.overlay = Overlay::FilePicker(st);
        }
        Action::MoveRight => {
            st.name.right();
            app.overlay = Overlay::FilePicker(st);
        }
        Action::LineStart => {
            st.name.home();
            app.overlay = Overlay::FilePicker(st);
        }
        Action::LineEnd => {
            st.name.end();
            app.overlay = Overlay::FilePicker(st);
        }
        Action::Insert(c) => {
            st.name.insert(c);
            app.overlay = Overlay::FilePicker(st);
        }
        Action::Tab => {
            /* no-op */
            app.overlay = Overlay::FilePicker(st);
        }
        Action::Enter => {
            let typed = st.name.value.trim().to_string();
            if !typed.is_empty() {
                let mut p = PathBuf::from(&typed);
                if p.is_relative() {
                    p = st.dir.join(p);
                }
                if p.is_dir() {
                    st.dir = p;
                    st.name.clear();
                    let _ = refresh_picker(&mut st);
                    app.overlay = Overlay::FilePicker(st);
                    return;
                }
                app.overlay = Overlay::None;
                accept_picker_path(app, st.kind, p);
                return;
            }
            if let Some(e) = st.entries.get(st.selected).cloned() {
                if e.is_dir {
                    st.dir = e.path;
                    st.selected = 0;
                    st.name.clear();
                    let _ = refresh_picker(&mut st);
                    app.overlay = Overlay::FilePicker(st);
                    return;
                }
                app.overlay = Overlay::None;
                accept_picker_path(app, st.kind, e.path);
                return;
            }
            st.error = Some("No selection.".into());
            app.overlay = Overlay::FilePicker(st);
        }
        Action::None => {
            if let crossterm::event::KeyCode::Char(c) = key.code {
                if !key
                    .modifiers
                    .contains(crossterm::event::KeyModifiers::CONTROL)
                    && !key.modifiers.contains(crossterm::event::KeyModifiers::ALT)
                {
                    st.name.insert(c);
                    app.overlay = Overlay::FilePicker(st);
                    return;
                }
            }
            app.overlay = Overlay::FilePicker(st);
        }
        _ => {
            app.overlay = Overlay::FilePicker(st);
        }
    }
}

fn accept_picker_path(app: &mut AppState, kind: PickerKind, path: PathBuf) {
    accept_picker_path_fixed(app, kind, path);
}

fn perform_pending(app: &mut AppState, pending: PendingAction) {
    match pending {
        PendingAction::Quit => app.should_quit = true,
        PendingAction::New => new_script(app),
        PendingAction::OpenPicker => open_open_picker(app),
        PendingAction::ExportWithPath(path) => start_export(app, path),
        PendingAction::SaveScriptPath(path) => do_save(app, path),
    }
}

fn accept_open_path(app: &mut AppState, path: PathBuf) {
    match store::load_script(&path) {
        Ok(script) => {
            app.script = script;
            app.path = Some(path.clone());
            app.dirty = false;
            app.selected = 0;
            app.cursor = 0;
            app.scroll = 0;
            clamp(app);
            app.undo.clear();
            app.redo.clear();
            store::push_recent(&path);
            app.status = format!("Opened {}", path.display());
            app.overlay = Overlay::None;
        }
        Err(e) => {
            app.overlay = Overlay::Message(MessageState {
                title: "Open failed".into(),
                lines: vec![format!("! {e}")],
                is_error: true,
            });
        }
    }
}

fn open_details(app: &mut AppState) {
    let tp = &app.script.title_page;
    app.overlay = Overlay::Details(DetailsState {
        field: DetailsField::Title,
        title: TextInput::new(tp.title.clone()),
        written_by: TextInput::new(tp.written_by.clone()),
        author: TextInput::new(tp.author.clone()),
        contact1: TextInput::new(tp.contact.first().cloned().unwrap_or_default()),
        contact2: TextInput::new(tp.contact.get(1).cloned().unwrap_or_default()),
        paper: app.script.paper,
    });
}
fn details_apply(app: &mut AppState, d: &DetailsState) {
    app.script.title_page.title = d.title.value.clone();
    app.script.title_page.written_by = d.written_by.value.clone();
    app.script.title_page.author = d.author.value.clone();
    app.script.title_page.contact = vec![d.contact1.value.clone(), d.contact2.value.clone()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();
    app.script.paper = d.paper;
    app.dirty = true;
}
fn handle_details(app: &mut AppState, action: Action, key: KeyEvent) {
    let Overlay::Details(mut d) = app.overlay.clone() else {
        return;
    };
    match action {
        Action::Escape => {
            app.overlay = Overlay::None;
        }
        Action::Quit => {
            app.overlay = Overlay::None;
            request_quit(app);
        }
        Action::Tab => {
            d.field = next_details(d.field);
            app.overlay = Overlay::Details(d);
        }
        Action::BackTab => {
            d.field = prev_details(d.field);
            app.overlay = Overlay::Details(d);
        }
        Action::Enter => match d.field {
            DetailsField::Save => {
                details_apply(app, &d);
                app.overlay = Overlay::None;
                app.status = "Script details updated.".into();
            }
            DetailsField::Cancel => {
                app.overlay = Overlay::None;
            }
            DetailsField::Paper => {
                d.paper = match d.paper {
                    Paper::Letter => Paper::A4,
                    Paper::A4 => Paper::Letter,
                };
                app.overlay = Overlay::Details(d);
            }
            _ => {
                d.field = next_details(d.field);
                app.overlay = Overlay::Details(d);
            }
        },
        Action::MoveLeft | Action::MoveRight if d.field == DetailsField::Paper => {
            d.paper = match d.paper {
                Paper::Letter => Paper::A4,
                Paper::A4 => Paper::Letter,
            };
            app.overlay = Overlay::Details(d);
        }
        Action::Backspace => {
            edit_details(&mut d, Edit::Backspace);
            app.overlay = Overlay::Details(d);
        }
        Action::Delete => {
            edit_details(&mut d, Edit::Delete);
            app.overlay = Overlay::Details(d);
        }
        Action::MoveLeft => {
            edit_details(&mut d, Edit::Left);
            app.overlay = Overlay::Details(d);
        }
        Action::MoveRight => {
            edit_details(&mut d, Edit::Right);
            app.overlay = Overlay::Details(d);
        }
        Action::LineStart => {
            edit_details(&mut d, Edit::Home);
            app.overlay = Overlay::Details(d);
        }
        Action::LineEnd => {
            edit_details(&mut d, Edit::End);
            app.overlay = Overlay::Details(d);
        }
        Action::Insert(c) => {
            edit_details(&mut d, Edit::Insert(c));
            app.overlay = Overlay::Details(d);
        }
        Action::None => {
            if let crossterm::event::KeyCode::Char(c) = key.code {
                if !key
                    .modifiers
                    .contains(crossterm::event::KeyModifiers::CONTROL)
                    && !key.modifiers.contains(crossterm::event::KeyModifiers::ALT)
                {
                    edit_details(&mut d, Edit::Insert(c));
                }
            }
            app.overlay = Overlay::Details(d);
        }
        _ => {
            app.overlay = Overlay::Details(d);
        }
    }
}
enum Edit {
    Insert(char),
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
}
fn edit_details(d: &mut DetailsState, e: Edit) {
    let t = match d.field {
        DetailsField::Title => &mut d.title,
        DetailsField::WrittenBy => &mut d.written_by,
        DetailsField::Author => &mut d.author,
        DetailsField::Contact1 => &mut d.contact1,
        DetailsField::Contact2 => &mut d.contact2,
        _ => return,
    };
    match e {
        Edit::Insert(c) => t.insert(c),
        Edit::Backspace => t.backspace(),
        Edit::Delete => t.delete(),
        Edit::Left => t.left(),
        Edit::Right => t.right(),
        Edit::Home => t.home(),
        Edit::End => t.end(),
    }
}
fn next_details(f: DetailsField) -> DetailsField {
    use DetailsField::*;
    match f {
        Title => WrittenBy,
        WrittenBy => Author,
        Author => Contact1,
        Contact1 => Contact2,
        Contact2 => Paper,
        Paper => Save,
        Save => Cancel,
        Cancel => Title,
    }
}
fn prev_details(f: DetailsField) -> DetailsField {
    use DetailsField::*;
    match f {
        Title => Cancel,
        WrittenBy => Title,
        Author => WrittenBy,
        Contact1 => Author,
        Contact2 => Contact1,
        Paper => Contact2,
        Save => Paper,
        Cancel => Save,
    }
}

fn open_export(app: &mut AppState) {
    let out = app
        .path
        .as_ref()
        .map(|p| p.with_extension("pdf").to_string_lossy().to_string())
        .unwrap_or_else(|| "untitled.pdf".into());
    app.overlay = Overlay::Export(ExportState {
        field: ExportField::Output,
        output: TextInput::new(out),
        paper: app.script.paper,
        busy: false,
        progress: String::new(),
    });
}
fn start_export(app: &mut AppState, mut out: PathBuf) {
    if out.extension().and_then(|s| s.to_str()) != Some("pdf") {
        out.set_extension("pdf");
    }
    let script = app.script.clone();
    let (job_tx, job_rx) = effects::channel();
    app.job_rx = Some(job_rx);
    app.overlay = Overlay::Export(ExportState {
        field: ExportField::Output,
        output: TextInput::new(out.to_string_lossy().to_string()),
        paper: app.script.paper,
        busy: true,
        progress: "Rendering PDF...".into(),
    });
    effects::spawn_export(script, out, job_tx);
}
fn poll_job(app: &mut AppState) {
    let Some(rx) = &app.job_rx else {
        return;
    };
    match rx.try_recv() {
        Ok(JobMsg::ExportDone(Ok(path))) => {
            app.job_rx = None;
            app.last_export = Some(path.clone());
            app.overlay = Overlay::Message(MessageState {
                title: "Exported PDF".into(),
                lines: vec![
                    format!("✓ Saved: {}", path.display()),
                    "Troff source saved alongside PDF.".into(),
                ],
                is_error: false,
            });
            app.status = "Export complete.".into();
        }
        Ok(JobMsg::ExportDone(Err(err))) => {
            app.job_rx = None;
            app.overlay = Overlay::Message(MessageState {
                title: "Export failed".into(),
                lines: vec![
                    format!("! {err}"),
                    "".into(),
                    "Next: check the output path and try again.".into(),
                ],
                is_error: true,
            });
            app.status = "Export failed.".into();
        }
        Err(std::sync::mpsc::TryRecvError::Empty) => {}
        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
            app.job_rx = None;
            app.overlay = Overlay::Message(MessageState {
                title: "Export failed".into(),
                lines: vec!["! Export worker disconnected.".into()],
                is_error: true,
            });
        }
    }
}
fn handle_export(app: &mut AppState, action: Action, key: KeyEvent) {
    let Overlay::Export(mut e) = app.overlay.clone() else {
        return;
    };
    if e.busy {
        if matches!(action, Action::Escape) {
            app.status = "Export in progress...".into();
        }
        return;
    }
    match action {
        Action::Escape => {
            app.overlay = Overlay::None;
        }
        Action::Quit => {
            app.overlay = Overlay::None;
            request_quit(app);
        }
        Action::Tab | Action::BackTab => {
            e.field = match e.field {
                ExportField::Output => ExportField::Paper,
                ExportField::Paper => ExportField::Export,
                ExportField::Export => ExportField::Cancel,
                ExportField::Cancel => ExportField::Output,
            };
            app.overlay = Overlay::Export(e);
        }
        Action::Enter => match e.field {
            ExportField::Output => {
                app.script.paper = e.paper;
                open_export_picker(app);
            }
            ExportField::Paper => {
                e.paper = match e.paper {
                    Paper::Letter => Paper::A4,
                    Paper::A4 => Paper::Letter,
                };
                app.script.paper = e.paper;
                app.dirty = true;
                app.overlay = Overlay::Export(e);
            }
            ExportField::Export => {
                let out = PathBuf::from(e.output.value.trim());
                if out.as_os_str().is_empty() {
                    app.status = "Output path required.".into();
                    app.overlay = Overlay::Export(e);
                } else {
                    app.script.paper = e.paper;
                    if out.exists() {
                        app.pending = Some(PendingAction::ExportWithPath(out.clone()));
                        app.overlay = Overlay::Confirm(ConfirmState {
                            title: "Overwrite file?".into(),
                            body: format!("{} already exists. Overwrite?", out.display()),
                            kind: ConfirmKind::Overwrite,
                        });
                    } else {
                        start_export(app, out);
                    }
                }
            }
            ExportField::Cancel => {
                app.overlay = Overlay::None;
            }
        },
        Action::MoveLeft | Action::MoveRight if e.field == ExportField::Paper => {
            e.paper = match e.paper {
                Paper::Letter => Paper::A4,
                Paper::A4 => Paper::Letter,
            };
            app.script.paper = e.paper;
            app.overlay = Overlay::Export(e);
        }
        Action::Backspace if e.field == ExportField::Output => {
            e.output.backspace();
            app.overlay = Overlay::Export(e);
        }
        Action::Delete if e.field == ExportField::Output => {
            e.output.delete();
            app.overlay = Overlay::Export(e);
        }
        Action::MoveLeft if e.field == ExportField::Output => {
            e.output.left();
            app.overlay = Overlay::Export(e);
        }
        Action::MoveRight if e.field == ExportField::Output => {
            e.output.right();
            app.overlay = Overlay::Export(e);
        }
        Action::LineStart if e.field == ExportField::Output => {
            e.output.home();
            app.overlay = Overlay::Export(e);
        }
        Action::LineEnd if e.field == ExportField::Output => {
            e.output.end();
            app.overlay = Overlay::Export(e);
        }
        Action::Insert(c) if e.field == ExportField::Output => {
            e.output.insert(c);
            app.overlay = Overlay::Export(e);
        }
        Action::None => {
            if e.field == ExportField::Output {
                if let crossterm::event::KeyCode::Char(c) = key.code {
                    if !key
                        .modifiers
                        .contains(crossterm::event::KeyModifiers::CONTROL)
                        && !key.modifiers.contains(crossterm::event::KeyModifiers::ALT)
                    {
                        e.output.insert(c);
                    }
                }
            }
            app.overlay = Overlay::Export(e);
        }
        _ => {
            app.overlay = Overlay::Export(e);
        }
    }
}

fn open_jump(app: &mut AppState) {
    app.overlay = Overlay::Jump(JumpState {
        query: TextInput::default(),
        selected: 0,
    });
}
fn jump_matches(app: &AppState, q: &str) -> Vec<usize> {
    let q = q.to_lowercase();
    app.script
        .elements
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let hay = format!("{} {}", e.kind.label(), e.text).to_lowercase();
            if q.is_empty() || hay.contains(&q) {
                Some(i)
            } else {
                None
            }
        })
        .collect()
}
fn handle_jump(app: &mut AppState, action: Action, key: KeyEvent) {
    let Overlay::Jump(mut st) = app.overlay.clone() else {
        return;
    };
    let matches = jump_matches(app, &st.query.value);
    match action {
        Action::Escape => {
            app.overlay = Overlay::None;
        }
        Action::Quit => {
            app.overlay = Overlay::None;
            request_quit(app);
        }
        Action::MoveUp => {
            st.selected = st.selected.saturating_sub(1);
            app.overlay = Overlay::Jump(st);
        }
        Action::MoveDown => {
            if st.selected + 1 < matches.len() {
                st.selected += 1;
            }
            app.overlay = Overlay::Jump(st);
        }
        Action::Enter => {
            if let Some(&idx) = matches.get(st.selected) {
                app.selected = idx;
                app.cursor = 0;
                app.focus = Focus::Editor;
                app.overlay = Overlay::None;
                app.status = format!("Jumped to block {}.", idx + 1);
            } else {
                app.overlay = Overlay::None;
            }
        }
        Action::Backspace => {
            st.query.backspace();
            st.selected = 0;
            app.overlay = Overlay::Jump(st);
        }
        Action::Delete => {
            st.query.delete();
            st.selected = 0;
            app.overlay = Overlay::Jump(st);
        }
        Action::MoveLeft => {
            st.query.left();
            app.overlay = Overlay::Jump(st);
        }
        Action::MoveRight => {
            st.query.right();
            app.overlay = Overlay::Jump(st);
        }
        Action::LineStart => {
            st.query.home();
            app.overlay = Overlay::Jump(st);
        }
        Action::LineEnd => {
            st.query.end();
            app.overlay = Overlay::Jump(st);
        }
        Action::Insert(c) => {
            st.query.insert(c);
            st.selected = 0;
            app.overlay = Overlay::Jump(st);
        }
        Action::None => {
            if let crossterm::event::KeyCode::Char(c) = key.code {
                if !key
                    .modifiers
                    .contains(crossterm::event::KeyModifiers::CONTROL)
                    && !key.modifiers.contains(crossterm::event::KeyModifiers::ALT)
                {
                    st.query.insert(c);
                    st.selected = 0;
                }
            }
            app.overlay = Overlay::Jump(st);
        }
        _ => {
            app.overlay = Overlay::Jump(st);
        }
    }
}

fn handle_confirm(app: &mut AppState, action: Action) {
    let Overlay::Confirm(c) = app.overlay.clone() else {
        return;
    };
    match c.kind {
        ConfirmKind::SaveBefore(kind) => match action {
            Action::Insert('s') | Action::Insert('S') | Action::Enter => {
                app.overlay = Overlay::None;
                let pending = match kind {
                    PendingActionKind::Quit => PendingAction::Quit,
                    PendingActionKind::New => PendingAction::New,
                    PendingActionKind::Open => PendingAction::OpenPicker,
                    PendingActionKind::Export => PendingAction::OpenPicker,
                };
                app.pending = Some(pending);
                if app.path.is_none() {
                    open_save_picker(app);
                } else {
                    save(app);
                }
            }
            Action::Insert('d') | Action::Insert('D') => {
                app.pending = None;
                app.overlay = Overlay::None;
                match kind {
                    PendingActionKind::Quit => app.should_quit = true,
                    PendingActionKind::New => new_script(app),
                    PendingActionKind::Open => open_open_picker(app),
                    PendingActionKind::Export => open_export(app),
                };
            }
            Action::Escape | Action::Insert('c') | Action::Insert('C') => {
                app.pending = None;
                app.overlay = Overlay::None;
                app.status = "Cancelled.".into();
            }
            _ => {}
        },
        ConfirmKind::Overwrite => match action {
            Action::Insert('y') | Action::Insert('Y') | Action::Enter => {
                let pending = app.pending.take();
                app.overlay = Overlay::None;
                match pending {
                    Some(PendingAction::ExportWithPath(p)) => start_export(app, p),
                    Some(PendingAction::SaveScriptPath(p)) => do_save(app, p),
                    _ => {}
                }
            }
            Action::Escape | Action::Insert('n') | Action::Insert('N') => {
                app.pending = None;
                app.overlay = Overlay::None;
                app.status = "Cancelled.".into();
            }
            _ => {}
        },
    }
}

fn handle_help(app: &mut AppState, action: Action) {
    match action {
        Action::Escape | Action::Help | Action::Enter => app.overlay = Overlay::None,
        Action::Quit => request_quit(app),
        Action::MoveUp => app.help_scroll = app.help_scroll.saturating_sub(1),
        Action::MoveDown => app.help_scroll = app.help_scroll.saturating_add(1),
        Action::PageUp => app.help_scroll = app.help_scroll.saturating_sub(8),
        Action::PageDown => app.help_scroll = app.help_scroll.saturating_add(8),
        Action::LineStart => app.help_scroll = 0,
        Action::LineEnd => app.help_scroll = u16::MAX,
        _ => {}
    }
}

fn open_about(app: &mut AppState) {
    app.overlay = Overlay::About(PageState::default());
}

fn open_developer(app: &mut AppState) {
    app.overlay = Overlay::Developer(PageState::default());
}

fn handle_page(app: &mut AppState, action: Action) {
    let (page, about, mut st) = match &app.overlay {
        Overlay::About(st) => (&content::ABOUT, true, *st),
        Overlay::Developer(st) => (&content::DEVELOPER, false, *st),
        _ => return,
    };
    let restore = |app: &mut AppState, st: PageState| {
        app.overlay = if about {
            Overlay::About(st)
        } else {
            Overlay::Developer(st)
        };
    };
    match action {
        Action::Escape => app.overlay = Overlay::None,
        Action::Quit => request_quit(app),
        Action::MoveUp => {
            st.scroll = st.scroll.saturating_sub(1);
            st.reveal = false;
            restore(app, st);
        }
        Action::MoveDown => {
            st.scroll = st.scroll.saturating_add(1);
            st.reveal = false;
            restore(app, st);
        }
        Action::PageUp => {
            st.scroll = st.scroll.saturating_sub(8);
            st.reveal = false;
            restore(app, st);
        }
        Action::PageDown => {
            st.scroll = st.scroll.saturating_add(8);
            st.reveal = false;
            restore(app, st);
        }
        Action::LineStart => {
            st.scroll = 0;
            st.reveal = false;
            restore(app, st);
        }
        Action::LineEnd => {
            st.scroll = u16::MAX;
            st.reveal = false;
            restore(app, st);
        }
        Action::Tab => {
            let n = page.link_count();
            if n > 0 {
                st.link = (st.link + 1) % n;
            }
            st.reveal = true;
            restore(app, st);
        }
        Action::BackTab => {
            let n = page.link_count();
            if n > 0 {
                st.link = (st.link + n - 1) % n;
            }
            st.reveal = true;
            restore(app, st);
        }
        Action::Enter => {
            if let Some(link) = page.link_at(st.link) {
                if let Err(e) = (app.open_url)(link.target) {
                    app.overlay = Overlay::Message(MessageState {
                        title: "Could not open link".into(),
                        lines: vec![
                            format!("! {e}"),
                            format!("Address: {}", link.address),
                            "Next: copy the address into a browser or mail app.".into(),
                        ],
                        is_error: true,
                    });
                }
            }
        }
        _ => {}
    }
}
fn handle_message(app: &mut AppState, action: Action) {
    match action {
        Action::Escape | Action::Enter | Action::Help => app.overlay = Overlay::None,
        Action::Quit => request_quit(app),
        _ => {}
    }
}

fn palette_filtered(q: &str) -> Vec<CommandItem> {
    let q = q.to_lowercase();
    command_items()
        .into_iter()
        .filter(|c| {
            q.is_empty()
                || c.label.to_lowercase().contains(&q)
                || c.keywords.to_lowercase().contains(&q)
        })
        .collect()
}
fn handle_palette(app: &mut AppState, action: Action, key: KeyEvent) {
    let Overlay::CommandPalette(mut p) = app.overlay.clone() else {
        return;
    };
    let items = palette_filtered(&p.query.value);
    match action {
        Action::Escape => {
            app.overlay = Overlay::None;
        }
        Action::Quit => {
            app.overlay = Overlay::None;
            request_quit(app);
        }
        Action::MoveUp => {
            p.selected = p.selected.saturating_sub(1);
            app.overlay = Overlay::CommandPalette(p);
        }
        Action::MoveDown => {
            if p.selected + 1 < items.len() {
                p.selected += 1;
            }
            app.overlay = Overlay::CommandPalette(p);
        }
        Action::Enter => {
            if let Some(item) = items.get(p.selected) {
                let id = item.id;
                app.overlay = Overlay::None;
                dispatch_command(app, id);
            } else {
                app.overlay = Overlay::None;
            }
        }
        Action::Backspace => {
            p.query.backspace();
            p.selected = 0;
            app.overlay = Overlay::CommandPalette(p);
        }
        Action::Delete => {
            p.query.delete();
            p.selected = 0;
            app.overlay = Overlay::CommandPalette(p);
        }
        Action::MoveLeft => {
            p.query.left();
            app.overlay = Overlay::CommandPalette(p);
        }
        Action::MoveRight => {
            p.query.right();
            app.overlay = Overlay::CommandPalette(p);
        }
        Action::LineStart => {
            p.query.home();
            app.overlay = Overlay::CommandPalette(p);
        }
        Action::LineEnd => {
            p.query.end();
            app.overlay = Overlay::CommandPalette(p);
        }
        Action::Insert(c) => {
            p.query.insert(c);
            p.selected = 0;
            app.overlay = Overlay::CommandPalette(p);
        }
        Action::None => {
            if let crossterm::event::KeyCode::Char(c) = key.code {
                if !key
                    .modifiers
                    .contains(crossterm::event::KeyModifiers::CONTROL)
                    && !key.modifiers.contains(crossterm::event::KeyModifiers::ALT)
                {
                    p.query.insert(c);
                    p.selected = 0;
                }
            }
            app.overlay = Overlay::CommandPalette(p);
        }
        _ => {
            app.overlay = Overlay::CommandPalette(p);
        }
    }
}

fn dispatch_command(app: &mut AppState, id: CommandId) {
    let a = command_to_action(id);
    // dispatch directly; command palette already closed
    match a {
        Action::Save => save(app),
        Action::SaveAs => open_save_picker(app),
        Action::Open => request_open(app),
        Action::New => request_new(app),
        Action::OpenExport => open_export(app),
        Action::OpenDetails => open_details(app),
        Action::Jump => open_jump(app),
        Action::ToggleOutline => {
            app.outline_open = !app.outline_open;
        }
        Action::ToggleSceneNumbers => toggle_scene_numbers(app),
        Action::Help => {
            app.help_scroll = 0;
            app.overlay = Overlay::Help;
        }
        Action::About => open_about(app),
        Action::Developer => open_developer(app),
        Action::Quit => request_quit(app),
        Action::SetKind(i) => {
            let k = ElementKind::from_index(i);
            set_kind(app, k);
        }
        _ => {}
    }
}

// fix picker accept for save overwrite path kind
fn accept_picker_path_fixed(app: &mut AppState, kind: PickerKind, path: PathBuf) {
    match kind {
        PickerKind::OpenScript => {
            accept_open_path(app, path);
        }
        PickerKind::SaveScript => {
            let mut p = path;
            let s = p.to_string_lossy().to_string();
            if !s.ends_with(".script.json") {
                p = PathBuf::from(format!("{s}.script.json"));
            }
            if p.exists() {
                app.pending = Some(PendingAction::SaveScriptPath(p.clone()));
                app.overlay = Overlay::Confirm(ConfirmState {
                    title: "Overwrite file?".into(),
                    body: format!("{} already exists. Overwrite?", p.display()),
                    kind: ConfirmKind::Overwrite,
                });
            } else {
                do_save(app, p);
            }
        }
        PickerKind::ExportPdf => {
            let mut p = path;
            if p.extension().and_then(|s| s.to_str()) != Some("pdf") {
                p.set_extension("pdf");
            }
            if p.exists() {
                app.pending = Some(PendingAction::ExportWithPath(p.clone()));
                app.overlay = Overlay::Confirm(ConfirmState {
                    title: "Overwrite file?".into(),
                    body: format!("{} already exists. Overwrite?", p.display()),
                    kind: ConfirmKind::Overwrite,
                });
            } else {
                start_export(app, p);
            }
        }
    }
}

fn outline_move(app: &mut AppState, dir: i32) {
    let scenes = app.script.scene_indices();
    if scenes.is_empty() {
        return;
    }
    let pos = scenes
        .iter()
        .position(|i| *i == app.selected)
        .unwrap_or_else(|| scenes.iter().rposition(|i| *i < app.selected).unwrap_or(0));
    let next = if dir < 0 {
        pos.saturating_sub(1)
    } else {
        (pos + 1).min(scenes.len() - 1)
    };
    app.selected = scenes[next];
    app.cursor = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirm_overlay_allows_letter_shortcuts() {
        let mut app = AppState::new();
        app.overlay = Overlay::Confirm(ConfirmState {
            title: "Unsaved".into(),
            body: "Save?".into(),
            kind: ConfirmKind::SaveBefore(PendingActionKind::Quit),
        });
        assert!(text_mode(&app));
    }

    fn key(code: crossterm::event::KeyCode) -> KeyEvent {
        KeyEvent::new(code, crossterm::event::KeyModifiers::NONE)
    }

    fn single(kind: ElementKind, text: &str) -> AppState {
        let mut app = AppState::new();
        app.script.elements = vec![Element {
            kind,
            text: text.into(),
        }];
        app.selected = 0;
        app
    }

    #[test]
    fn typing_into_character_block_uppercases_letters() {
        let mut app = single(ElementKind::Character, "");

        handle_key(&mut app, key(crossterm::event::KeyCode::Char('h')));
        handle_key(&mut app, key(crossterm::event::KeyCode::Char('i')));
        handle_key(&mut app, key(crossterm::event::KeyCode::Char('.')));

        assert_eq!(app.script.elements[0].text, "HI.");
        assert_eq!(app.cursor, 3);
    }

    #[test]
    fn typing_into_action_block_keeps_case() {
        let mut app = single(ElementKind::Action, "");

        handle_key(&mut app, key(crossterm::event::KeyCode::Char('h')));
        handle_key(&mut app, key(crossterm::event::KeyCode::Char('i')));

        assert_eq!(app.script.elements[0].text, "hi");
    }

    #[test]
    fn switching_a_block_to_character_uppercases_its_text() {
        let mut app = single(ElementKind::Action, "helen");

        handle_key(&mut app, key(crossterm::event::KeyCode::Tab));

        assert_eq!(app.script.elements[0].kind, ElementKind::Character);
        assert_eq!(app.script.elements[0].text, "HELEN");
    }

    #[test]
    fn switching_a_block_to_action_does_not_change_case() {
        let mut app = single(ElementKind::Character, "HELEN");

        handle_key(
            &mut app,
            KeyEvent::new(
                crossterm::event::KeyCode::Char('3'),
                crossterm::event::KeyModifiers::ALT,
            ),
        );

        assert_eq!(app.script.elements[0].kind, ElementKind::Action);
        assert_eq!(app.script.elements[0].text, "HELEN");
    }

    #[test]
    fn palette_type_change_uppercases_uppercase_kinds() {
        let mut app = single(ElementKind::Action, "helen");

        dispatch_command(&mut app, CommandId::SetCharacter);

        assert_eq!(app.script.elements[0].kind, ElementKind::Character);
        assert_eq!(app.script.elements[0].text, "HELEN");
    }

    #[test]
    fn switching_to_character_remaps_cursor_when_uppercase_expands() {
        let mut app = single(ElementKind::Action, "aßb");
        app.cursor = 2;

        handle_key(&mut app, key(crossterm::event::KeyCode::Tab));

        assert_eq!(app.script.elements[0].text, "ASSB");
        assert_eq!(app.cursor, 3);
    }

    #[test]
    fn backspace_merge_into_character_uppercases_neighbor_text() {
        let mut app = AppState::new();
        app.script.elements = vec![
            Element {
                kind: ElementKind::Character,
                text: "HELEN".into(),
            },
            Element {
                kind: ElementKind::Dialogue,
                text: "hello".into(),
            },
        ];
        app.selected = 1;
        app.cursor = 0;

        handle_key(&mut app, key(crossterm::event::KeyCode::Backspace));

        assert_eq!(app.script.elements.len(), 1);
        assert_eq!(app.script.elements[0].text, "HELENHELLO");
    }

    #[test]
    fn delete_merge_into_character_uppercases_neighbor_text() {
        let mut app = AppState::new();
        app.script.elements = vec![
            Element {
                kind: ElementKind::Character,
                text: "HELEN".into(),
            },
            Element {
                kind: ElementKind::Dialogue,
                text: "hello".into(),
            },
        ];
        app.selected = 0;
        app.cursor = 5;

        handle_key(&mut app, key(crossterm::event::KeyCode::Delete));

        assert_eq!(app.script.elements.len(), 1);
        assert_eq!(app.script.elements[0].text, "HELENHELLO");
    }

    thread_local! {
        static OPENED: std::cell::RefCell<Vec<String>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }

    fn record_open(url: &str) -> Result<(), String> {
        OPENED.with(|o| o.borrow_mut().push(url.to_string()));
        Ok(())
    }

    fn fail_open(_url: &str) -> Result<(), String> {
        Err("no handler".into())
    }

    fn opened() -> Vec<String> {
        OPENED.with(|o| o.borrow().clone())
    }

    fn reset_opened() {
        OPENED.with(|o| o.borrow_mut().clear());
    }

    fn developer_state(app: &AppState) -> PageState {
        match &app.overlay {
            Overlay::Developer(p) => *p,
            _ => panic!("developer overlay expected"),
        }
    }

    fn about_state(app: &AppState) -> PageState {
        match &app.overlay {
            Overlay::About(p) => *p,
            _ => panic!("about overlay expected"),
        }
    }

    #[test]
    fn palette_lists_about_and_developer_after_help() {
        let items = command_items();
        let labels: Vec<&str> = items.iter().map(|i| i.label).collect();
        let help = labels.iter().position(|l| *l == "Help").expect("Help item");
        assert_eq!(labels.get(help + 1), Some(&"About"));
        assert_eq!(labels.get(help + 2), Some(&"Developer"));
        assert!(items.iter().any(|i| i.id == CommandId::About));
        assert!(items.iter().any(|i| i.id == CommandId::Developer));
    }

    #[test]
    fn palette_commands_open_about_and_developer_views() {
        let mut app = AppState::new();
        dispatch_command(&mut app, CommandId::About);
        assert!(matches!(app.overlay, Overlay::About(_)));

        dispatch_command(&mut app, CommandId::Developer);
        assert!(matches!(app.overlay, Overlay::Developer(_)));
    }

    #[test]
    fn escape_closes_about_and_developer_views() {
        for id in [CommandId::About, CommandId::Developer] {
            let mut app = AppState::new();
            dispatch_command(&mut app, id);
            handle_key(&mut app, key(crossterm::event::KeyCode::Esc));
            assert_eq!(app.overlay, Overlay::None);
        }
    }

    #[test]
    fn developer_tab_cycles_links_and_marks_selection_for_reveal() {
        let mut app = AppState::new();
        dispatch_command(&mut app, CommandId::Developer);

        handle_key(&mut app, key(crossterm::event::KeyCode::Tab));
        let p = developer_state(&app);
        assert_eq!(p.link, 1);
        assert!(p.reveal);

        handle_key(&mut app, key(crossterm::event::KeyCode::Tab));
        assert_eq!(developer_state(&app).link, 2);

        handle_key(&mut app, key(crossterm::event::KeyCode::Tab));
        assert_eq!(developer_state(&app).link, 0);

        handle_key(&mut app, key(crossterm::event::KeyCode::BackTab));
        assert_eq!(developer_state(&app).link, 2);
    }

    #[test]
    fn about_tab_stays_on_its_only_link() {
        let mut app = AppState::new();
        dispatch_command(&mut app, CommandId::About);

        handle_key(&mut app, key(crossterm::event::KeyCode::Tab));
        assert_eq!(about_state(&app).link, 0);

        handle_key(&mut app, key(crossterm::event::KeyCode::BackTab));
        assert_eq!(about_state(&app).link, 0);
    }

    #[test]
    fn page_scroll_keys_scroll_the_view() {
        use crossterm::event::KeyCode;
        let mut app = AppState::new();
        dispatch_command(&mut app, CommandId::Developer);

        handle_key(&mut app, key(KeyCode::Down));
        assert_eq!(developer_state(&app).scroll, 1);

        handle_key(&mut app, key(KeyCode::PageDown));
        assert_eq!(developer_state(&app).scroll, 9);

        handle_key(&mut app, key(KeyCode::Up));
        assert_eq!(developer_state(&app).scroll, 8);

        handle_key(&mut app, key(KeyCode::PageUp));
        assert_eq!(developer_state(&app).scroll, 0);

        handle_key(&mut app, key(KeyCode::End));
        assert_eq!(developer_state(&app).scroll, u16::MAX);

        handle_key(&mut app, key(KeyCode::Home));
        assert_eq!(developer_state(&app).scroll, 0);
    }

    #[test]
    fn enter_opens_links_with_expected_targets() {
        use crossterm::event::KeyCode;
        reset_opened();
        let mut app = AppState::new();
        app.open_url = record_open;

        dispatch_command(&mut app, CommandId::About);
        handle_key(&mut app, key(KeyCode::Enter));
        assert_eq!(opened(), vec!["https://troff.org/".to_string()]);
        assert!(matches!(app.overlay, Overlay::About(_)));

        reset_opened();
        dispatch_command(&mut app, CommandId::Developer);
        handle_key(&mut app, key(KeyCode::Enter));
        assert_eq!(
            opened(),
            vec!["https://www.linkedin.com/in/andreas-daskalopoulos-b65815425/".to_string()]
        );

        reset_opened();
        handle_key(&mut app, key(KeyCode::Tab));
        handle_key(&mut app, key(KeyCode::Enter));
        assert_eq!(opened(), vec!["https://daskas-welt.github.io/".to_string()]);

        reset_opened();
        handle_key(&mut app, key(KeyCode::Tab));
        handle_key(&mut app, key(KeyCode::Enter));
        assert_eq!(opened(), vec!["mailto:mcaibad2@gmail.com".to_string()]);
        assert!(matches!(app.overlay, Overlay::Developer(_)));
    }

    #[test]
    fn failed_open_shows_message_with_address_and_closes_view() {
        use crossterm::event::KeyCode;
        let mut app = AppState::new();
        app.open_url = fail_open;
        dispatch_command(&mut app, CommandId::Developer);
        handle_key(&mut app, key(KeyCode::Tab));
        handle_key(&mut app, key(KeyCode::Tab));
        handle_key(&mut app, key(KeyCode::Enter));

        match &app.overlay {
            Overlay::Message(m) => {
                assert!(m.is_error);
                assert!(m.lines.iter().any(|l| l.contains("no handler")));
                assert!(m.lines.iter().any(|l| l.contains("mcaibad2@gmail.com")));
            }
            other => panic!("message overlay expected, got {other:?}"),
        }
    }
}
