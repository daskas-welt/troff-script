use crate::export;
use crate::input::{self, Action};
use crate::model::{Element, ElementKind, Paper, Script};
use crate::store;
use anyhow::Result;
use crossterm::event::{self, Event, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::prelude::*;
use std::io::stdout;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Editor,
    Jump,
    ExportForm,
    ConfirmQuit,
    ConfirmOpen,
    ConfirmNew,
    Help,
    Message,
}

#[derive(Debug, Clone)]
pub struct MessageModal {
    pub title: String,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportField {
    Title,
    WrittenBy,
    Author,
    Contact1,
    Contact2,
    Paper,
    Output,
    ExportButton,
    CancelButton,
}

pub struct App {
    pub script: Script,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub mode: Mode,
    pub selected: usize,
    pub cursor: usize, // char index within element
    pub scroll: usize,
    pub show_scenes: bool,
    pub status: String,
    pub should_quit: bool,
    // jump
    pub jump_query: String,
    pub jump_selected: usize,
    // export form
    pub export_field: ExportField,
    pub export_output: String,
    // message
    pub message: Option<MessageModal>,
    pub pending_action: Option<PendingAction>,
    // open path buffer
    pub open_path_input: String,
}

#[derive(Debug, Clone)]
pub enum PendingAction {
    Quit,
    New,
    Open,
}

impl App {
    pub fn new() -> Self {
        let mut app = Self {
            script: Script::default(),
            path: None,
            dirty: false,
            mode: Mode::Editor,
            selected: 0,
            cursor: 0,
            scroll: 0,
            show_scenes: true,
            status: "New script. Ctrl+S save, Ctrl+E export, F1 help.".to_string(),
            should_quit: false,
            jump_query: String::new(),
            jump_selected: 0,
            export_field: ExportField::Title,
            export_output: "untitled.pdf".to_string(),
            message: None,
            pending_action: None,
            open_path_input: String::new(),
        };
        app.clamp();
        app
    }

    pub fn with_path(path: PathBuf) -> Result<Self> {
        let script = store::load_script(&path)?;
        let mut app = Self::new();
        app.export_output = path.with_extension("pdf").to_string_lossy().to_string();
        app.path = Some(path.clone());
        app.script = script;
        app.dirty = false;
        app.status = format!("Opened {}", path.display());
        store::push_recent(&path);
        app.clamp();
        Ok(app)
    }

    fn clamp(&mut self) {
        if self.script.elements.is_empty() {
            self.script.elements.push(Element::new(ElementKind::Action));
        }
        if self.selected >= self.script.elements.len() {
            self.selected = self.script.elements.len() - 1;
        }
        let len = self.current().text.chars().count();
        if self.cursor > len {
            self.cursor = len;
        }
    }

    pub fn current(&self) -> &Element {
        &self.script.elements[self.selected]
    }
    pub fn current_mut(&mut self) -> &mut Element {
        &mut self.script.elements[self.selected]
    }

    pub fn run_app() -> Result<()> {
        let mut app = if let Some(arg) = std::env::args().nth(1) {
            let p = PathBuf::from(arg);
            if p.exists() {
                Self::with_path(p).unwrap_or_else(|e| {
                    let mut a = Self::new();
                    a.status = format!("Open failed: {e}");
                    a
                })
            } else {
                let mut a = Self::new();
                a.path = Some(p);
                a.status = "New file (will be created on save).".to_string();
                a
            }
        } else {
            Self::new()
        };
        run_terminal(&mut app)
    }
}

pub fn run() -> Result<()> {
    App::run_app()
}

fn run_terminal(app: &mut App) -> Result<()> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let res = loop {
        terminal.draw(|f| crate::ui::draw(f, app))?;
        if app.should_quit {
            break Ok(());
        }
        if event::poll(Duration::from_millis(100))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => handle_key(app, key),
                Event::Resize(_, _) => {}
                _ => {}
            }
        }
    };
    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    res
}

fn handle_key(app: &mut App, key: crossterm::event::KeyEvent) {
    let text_entry = matches!(
        app.mode,
        Mode::Editor | Mode::Jump | Mode::ExportForm | Mode::ConfirmOpen
    );
    let action = input::map_key(key, text_entry);
    match app.mode {
        Mode::Editor => handle_editor(app, action, key),
        Mode::Jump => handle_jump(app, action, key),
        Mode::ExportForm => handle_export(app, action, key),
        Mode::Help => handle_help(app, action),
        Mode::Message => handle_message(app, action),
        Mode::ConfirmQuit | Mode::ConfirmNew => {
            let pending = app.pending_action.clone().unwrap_or(PendingAction::Quit);
            handle_confirm(app, action, pending);
        }
        Mode::ConfirmOpen => handle_confirm_open(app, action, key),
    }
}

fn handle_editor(app: &mut App, action: Action, key: crossterm::event::KeyEvent) {
    match action {
        Action::Quit => try_quit(app),
        Action::Help => app.mode = Mode::Help,
        Action::Save => save(app),
        Action::Open => {
            if app.dirty {
                app.pending_action = Some(PendingAction::Open);
                app.mode = Mode::ConfirmQuit;
                app.status = "Unsaved changes: save before opening? (S/D/C)".into();
            } else {
                app.mode = Mode::ConfirmOpen;
                app.open_path_input.clear();
            }
        }
        Action::New => {
            if app.dirty {
                app.pending_action = Some(PendingAction::New);
                app.mode = Mode::ConfirmNew;
                app.status = "Unsaved changes: save before new script? (S/D/C)".into();
            } else {
                new_script(app);
            }
        }
        Action::Export => open_export(app),
        Action::Jump => {
            app.jump_query.clear();
            app.jump_selected = 0;
            app.mode = Mode::Jump;
        }
        Action::Goto => {
            app.jump_query.clear();
            app.jump_selected = 0;
            app.mode = Mode::Jump;
        }
        Action::ToggleScenes => {
            app.show_scenes = !app.show_scenes;
        }
        Action::MoveUp => move_up(app),
        Action::MoveDown => move_down(app),
        Action::MoveLeft => {
            if app.cursor > 0 {
                app.cursor -= 1;
            }
        }
        Action::MoveRight => {
            let len = app.current().text.chars().count();
            if app.cursor < len {
                app.cursor += 1;
            }
        }
        Action::LineStart => app.cursor = 0,
        Action::LineEnd => app.cursor = app.current().text.chars().count(),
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
        Action::Delete => delete_char(app),
        Action::Enter => enter(app),
        Action::Tab => {
            let k = app.current().kind.next();
            app.current_mut().kind = k;
            app.dirty = true;
        }
        Action::BackTab => {
            let k = app.current().kind.prev();
            app.current_mut().kind = k;
            app.dirty = true;
        }
        Action::SetKind(i) => {
            app.current_mut().kind = ElementKind::from_index(i);
            app.dirty = true;
        }
        Action::Insert(c) => insert_char(app, c),
        Action::Escape => {
            app.status = "Ready. (F1 help, Ctrl+Q quit)".to_string();
        }
        Action::None => {
            // allow printable chars from key event if mapped none but is char (fallback)
            if let crossterm::event::KeyCode::Char(c) = key.code {
                if !key
                    .modifiers
                    .contains(crossterm::event::KeyModifiers::CONTROL)
                    && !key.modifiers.contains(crossterm::event::KeyModifiers::ALT)
                {
                    insert_char(app, c);
                }
            }
        }
    }
    app.clamp();
}

fn insert_char(app: &mut App, c: char) {
    let cursor = app.cursor;
    let s = &mut app.current_mut().text;
    let byte = s
        .char_indices()
        .nth(cursor)
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    s.insert(byte, c);
    app.cursor += 1;
    app.dirty = true;
}

fn backspace(app: &mut App) {
    if app.cursor > 0 {
        let cursor = app.cursor;
        let s = &mut app.current_mut().text;
        if let Some((byte, ch)) = s.char_indices().nth(cursor - 1) {
            s.replace_range(byte..byte + ch.len_utf8(), "");
            app.cursor -= 1;
            app.dirty = true;
        }
    } else if app.selected > 0 {
        // merge with previous
        let cur = app.script.elements.remove(app.selected);
        app.selected -= 1;
        let prev_len = app.current().text.chars().count();
        app.current_mut().text.push_str(&cur.text);
        app.cursor = prev_len;
        app.dirty = true;
    }
}

fn delete_char(app: &mut App) {
    let len = app.current().text.chars().count();
    if app.cursor < len {
        let cursor = app.cursor;
        let s = &mut app.current_mut().text;
        if let Some((byte, ch)) = s.char_indices().nth(cursor) {
            s.replace_range(byte..byte + ch.len_utf8(), "");
            app.dirty = true;
        }
    } else if app.selected + 1 < app.script.elements.len() {
        let next = app.script.elements.remove(app.selected + 1);
        app.current_mut().text.push_str(&next.text);
        app.dirty = true;
    }
}

fn enter(app: &mut App) {
    let kind = app.current().kind.smart_next();
    let text = app.current().text.clone();
    let cursor = app.cursor;
    let byte = text
        .char_indices()
        .nth(cursor)
        .map(|(i, _)| i)
        .unwrap_or(text.len());
    let left = text[..byte].to_string();
    let right = text[byte..].to_string();
    app.current_mut().text = left;
    let mut new_el = Element::new(kind);
    new_el.text = right;
    app.selected += 1;
    app.script.elements.insert(app.selected, new_el);
    app.cursor = 0;
    app.dirty = true;
}

fn move_up(app: &mut App) {
    if app.selected > 0 {
        app.selected -= 1;
        let len = app.current().text.chars().count();
        if app.cursor > len {
            app.cursor = len;
        }
    } else {
        app.cursor = 0;
    }
}
fn move_down(app: &mut App) {
    if app.selected + 1 < app.script.elements.len() {
        app.selected += 1;
        let len = app.current().text.chars().count();
        if app.cursor > len {
            app.cursor = len;
        }
    } else {
        app.cursor = app.current().text.chars().count();
    }
}

fn save(app: &mut App) {
    let path = app.path.clone().unwrap_or_else(store::default_script_path);
    match store::save_script(&path, &app.script) {
        Ok(()) => {
            store::push_recent(&path);
            let _ = store::autosave(&path, &app.script);
            app.path = Some(path.clone());
            app.dirty = false;
            app.status = format!("Saved {}", path.display());
            app.export_output = path.with_extension("pdf").to_string_lossy().to_string();
        }
        Err(e) => app.status = format!("Save failed: {e}"),
    }
}

fn new_script(app: &mut App) {
    app.script = Script::default();
    app.path = None;
    app.dirty = false;
    app.selected = 0;
    app.cursor = 0;
    app.status = "New script.".to_string();
    app.export_output = "untitled.pdf".to_string();
    app.mode = Mode::Editor;
}

fn try_quit(app: &mut App) {
    if app.dirty {
        app.pending_action = Some(PendingAction::Quit);
        app.mode = Mode::ConfirmQuit;
    } else {
        app.should_quit = true;
    }
}

fn open_export(app: &mut App) {
    app.export_field = ExportField::Title;
    if let Some(p) = &app.path {
        app.export_output = p.with_extension("pdf").to_string_lossy().to_string();
    }
    app.mode = Mode::ExportForm;
}

fn do_export(app: &mut App) {
    let out = PathBuf::from(app.export_output.trim());
    match export::export_pdf(&app.script, &out) {
        Ok(res) => {
            app.mode = Mode::Message;
            app.message = Some(MessageModal {
                title: "Exported PDF".to_string(),
                lines: vec![
                    format!("PDF: {}", res.pdf_path.display()),
                    format!("Troff: {}", res.troff_path.display()),
                ],
            });
            app.status = "Export complete.".to_string();
        }
        Err(e) => {
            app.mode = Mode::Message;
            app.message = Some(MessageModal {
                title: "Export Error".to_string(),
                lines: wrap_text(&e.to_string(), 60),
            });
            app.status = "Export failed.".to_string();
        }
    }
}

fn wrap_text(s: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        if cur.len() + word.len() + 1 > width && !cur.is_empty() {
            lines.push(cur.clone());
            cur.clear();
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(word);
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn handle_help(app: &mut App, action: Action) {
    match action {
        Action::Escape | Action::Help | Action::Enter => app.mode = Mode::Editor,
        Action::Quit => try_quit(app),
        _ => {}
    }
}
fn handle_message(app: &mut App, action: Action) {
    match action {
        Action::Escape | Action::Enter | Action::Help => {
            app.mode = Mode::Editor;
            app.message = None;
        }
        Action::Quit => try_quit(app),
        _ => {}
    }
}

fn confirm_save_then(app: &mut App, next: PendingAction) {
    save(app);
    if !app.dirty {
        // save succeeded
        match next {
            PendingAction::Quit => app.should_quit = true,
            PendingAction::New => new_script(app),
            PendingAction::Open => {
                app.mode = Mode::ConfirmOpen;
                app.open_path_input.clear();
                app.pending_action = None;
            }
        }
    } else {
        app.pending_action = None;
        app.mode = Mode::Editor;
    }
}

fn handle_confirm(app: &mut App, action: Action, pending: PendingAction) {
    match action {
        Action::Insert('s') | Action::Insert('S') => confirm_save_then(app, pending),
        Action::Insert('d') | Action::Insert('D') => match pending {
            PendingAction::Quit => app.should_quit = true,
            PendingAction::New => new_script(app),
            PendingAction::Open => {
                app.mode = Mode::ConfirmOpen;
                app.open_path_input.clear();
                app.pending_action = None;
            }
        },
        Action::Escape | Action::Insert('c') | Action::Insert('C') => {
            app.mode = Mode::Editor;
            app.pending_action = None;
            app.status = "Cancelled.".into();
        }
        _ => {}
    }
}

fn handle_confirm_open(app: &mut App, action: Action, key: crossterm::event::KeyEvent) {
    match action {
        Action::Escape => {
            app.mode = Mode::Editor;
        }
        Action::Quit => try_quit(app),
        Action::Enter => {
            let p = PathBuf::from(app.open_path_input.trim());
            if p.as_os_str().is_empty() {
                app.status = "Open cancelled.".to_string();
                app.mode = Mode::Editor;
                return;
            }
            match store::load_script(&p) {
                Ok(script) => {
                    store::push_recent(&p);
                    app.script = script;
                    app.path = Some(p.clone());
                    app.export_output = p.with_extension("pdf").to_string_lossy().to_string();
                    app.dirty = false;
                    app.selected = 0;
                    app.cursor = 0;
                    app.scroll = 0;
                    app.status = format!("Opened {}", p.display());
                    app.mode = Mode::Editor;
                }
                Err(e) => {
                    app.status = format!("Open failed: {e}");
                    app.mode = Mode::Editor;
                }
            }
        }
        Action::Backspace => {
            app.open_path_input.pop();
        }
        Action::Insert(c) => app.open_path_input.push(c),
        Action::None => {
            if let crossterm::event::KeyCode::Char(c) = key.code {
                if !key
                    .modifiers
                    .contains(crossterm::event::KeyModifiers::CONTROL)
                    && !key.modifiers.contains(crossterm::event::KeyModifiers::ALT)
                {
                    app.open_path_input.push(c);
                }
            }
        }
        _ => {}
    }
}

fn handle_jump(app: &mut App, action: Action, key: crossterm::event::KeyEvent) {
    let matches = jump_matches(app);
    match action {
        Action::Escape => {
            app.mode = Mode::Editor;
        }
        Action::Enter => {
            if let Some(idx) = matches.get(app.jump_selected).copied() {
                app.selected = idx;
                let len = app.current().text.chars().count();
                if app.cursor > len {
                    app.cursor = len;
                }
                app.mode = Mode::Editor;
                app.status = format!("Jumped to element {}", idx + 1);
            } else {
                app.mode = Mode::Editor;
            }
        }
        Action::MoveDown => {
            if !matches.is_empty() && app.jump_selected + 1 < matches.len() {
                app.jump_selected += 1;
            }
        }
        Action::MoveUp => {
            if app.jump_selected > 0 {
                app.jump_selected -= 1;
            }
        }
        Action::Backspace => {
            app.jump_query.pop();
            app.jump_selected = 0;
        }
        Action::Insert(c) => {
            app.jump_query.push(c);
            app.jump_selected = 0;
        }
        Action::None => {
            if let crossterm::event::KeyCode::Char(c) = key.code {
                if !key
                    .modifiers
                    .contains(crossterm::event::KeyModifiers::CONTROL)
                    && !key.modifiers.contains(crossterm::event::KeyModifiers::ALT)
                {
                    app.jump_query.push(c);
                    app.jump_selected = 0;
                }
            }
        }
        _ => {}
    }
}

pub fn jump_matches(app: &App) -> Vec<usize> {
    let q = app.jump_query.to_lowercase();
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

fn handle_export(app: &mut App, action: Action, key: crossterm::event::KeyEvent) {
    match action {
        Action::Escape => {
            app.mode = Mode::Editor;
        }
        Action::Tab => {
            app.export_field = next_export_field(app.export_field);
        }
        Action::BackTab => {
            app.export_field = prev_export_field(app.export_field);
        }
        Action::Enter => match app.export_field {
            ExportField::ExportButton => do_export(app),
            ExportField::CancelButton => {
                app.mode = Mode::Editor;
            }
            ExportField::Paper => toggle_paper(app),
            _ => {
                app.export_field = next_export_field(app.export_field);
            }
        },
        Action::MoveLeft | Action::MoveRight => {
            if app.export_field == ExportField::Paper {
                toggle_paper(app);
            }
        }
        Action::Backspace => match app.export_field {
            ExportField::Title => {
                app.script.title_page.title.pop();
            }
            ExportField::WrittenBy => {
                app.script.title_page.written_by.pop();
            }
            ExportField::Author => {
                app.script.title_page.author.pop();
            }
            ExportField::Contact1 => {
                if let Some(s) = app.script.title_page.contact.get_mut(0) {
                    s.pop();
                }
            }
            ExportField::Contact2 => {
                if let Some(s) = app.script.title_page.contact.get_mut(1) {
                    s.pop();
                }
            }
            ExportField::Output => {
                app.export_output.pop();
            }
            _ => {}
        },
        Action::Insert(c) => match app.export_field {
            ExportField::Title => {
                app.script.title_page.title.push(c);
                app.dirty = true;
            }
            ExportField::WrittenBy => {
                app.script.title_page.written_by.push(c);
                app.dirty = true;
            }
            ExportField::Author => {
                app.script.title_page.author.push(c);
                app.dirty = true;
            }
            ExportField::Contact1 => {
                ensure_contact(app);
                app.script.title_page.contact[0].push(c);
                app.dirty = true;
            }
            ExportField::Contact2 => {
                ensure_contact(app);
                app.script.title_page.contact[1].push(c);
                app.dirty = true;
            }
            ExportField::Output => app.export_output.push(c),
            _ => {}
        },
        Action::None => {
            if let crossterm::event::KeyCode::Char(c) = key.code {
                if !key
                    .modifiers
                    .contains(crossterm::event::KeyModifiers::CONTROL)
                    && !key.modifiers.contains(crossterm::event::KeyModifiers::ALT)
                {
                    // reuse insert path
                    handle_export(app, Action::Insert(c), key);
                }
            }
        }
        Action::Save => save(app),
        Action::Export => do_export(app),
        _ => {}
    }
}

fn ensure_contact(app: &mut App) {
    while app.script.title_page.contact.len() < 2 {
        app.script.title_page.contact.push(String::new());
    }
}
fn toggle_paper(app: &mut App) {
    app.script.paper = match app.script.paper {
        Paper::Letter => Paper::A4,
        Paper::A4 => Paper::Letter,
    };
    app.dirty = true;
}
fn next_export_field(f: ExportField) -> ExportField {
    use ExportField::*;
    match f {
        Title => WrittenBy,
        WrittenBy => Author,
        Author => Contact1,
        Contact1 => Contact2,
        Contact2 => Paper,
        Paper => Output,
        Output => ExportButton,
        ExportButton => CancelButton,
        CancelButton => Title,
    }
}
fn prev_export_field(f: ExportField) -> ExportField {
    use ExportField::*;
    match f {
        Title => CancelButton,
        WrittenBy => Title,
        Author => WrittenBy,
        Contact1 => Author,
        Contact2 => Contact1,
        Paper => Contact2,
        Output => Paper,
        ExportButton => Output,
        CancelButton => ExportButton,
    }
}
