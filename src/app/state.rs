use crate::domain::model::{Paper, Script};
use crate::support::text_input::TextInput;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Editor,
    Outline,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Overlay {
    None,
    CommandPalette(PaletteState),
    Jump(JumpState),
    Details(DetailsState),
    Export(ExportState),
    FilePicker(PickerState),
    Confirm(ConfirmState),
    Help,
    About(PageState),
    Developer(PageState),
    Message(MessageState),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PageState {
    pub scroll: u16,
    pub link: usize,
    pub reveal: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteState {
    pub query: TextInput,
    pub selected: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JumpState {
    pub query: TextInput,
    pub selected: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailsField {
    Title,
    WrittenBy,
    Author,
    Contact1,
    Contact2,
    Paper,
    Save,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailsState {
    pub field: DetailsField,
    pub title: TextInput,
    pub written_by: TextInput,
    pub author: TextInput,
    pub contact1: TextInput,
    pub contact2: TextInput,
    pub paper: Paper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportField {
    Output,
    Paper,
    Export,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportState {
    pub field: ExportField,
    pub output: TextInput,
    pub paper: Paper,
    pub busy: bool,
    pub progress: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerKind {
    OpenScript,
    SaveScript,
    ExportPdf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickerEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickerState {
    pub kind: PickerKind,
    pub dir: PathBuf,
    pub entries: Vec<PickerEntry>,
    pub selected: usize,
    pub name: TextInput,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmKind {
    SaveBefore(PendingActionKind),
    Overwrite,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingActionKind {
    Quit,
    New,
    Open,
    Export,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmState {
    pub title: String,
    pub body: String,
    pub kind: ConfirmKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageState {
    pub title: String,
    pub lines: Vec<String>,
    pub is_error: bool,
}

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub script: Script,
    pub selected: usize,
    pub cursor: usize,
    pub dirty: bool,
    pub path: Option<PathBuf>,
}

pub struct AppState {
    pub script: Script,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub selected: usize,
    pub cursor: usize,
    pub scroll: usize,
    pub focus: Focus,
    pub outline_open: bool,
    pub overlay: Overlay,
    pub status: String,
    pub help_scroll: u16,
    pub should_quit: bool,
    pub term_w: u16,
    pub term_h: u16,
    pub undo: Vec<Snapshot>,
    pub redo: Vec<Snapshot>,
    pub pending: Option<PendingAction>,
    pub last_export: Option<PathBuf>,
    pub job_rx: Option<std::sync::mpsc::Receiver<crate::app::effects::JobMsg>>,
    pub open_url: fn(&str) -> Result<(), String>,
}

#[derive(Debug, Clone)]
pub enum PendingAction {
    Quit,
    New,
    OpenPicker,
    ExportWithPath(PathBuf),
    SaveScriptPath(PathBuf),
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        Self {
            script: Script::default(),
            path: None,
            dirty: false,
            selected: 0,
            cursor: 0,
            scroll: 0,
            focus: Focus::Editor,
            outline_open: true,
            overlay: Overlay::None,
            status: "Ready. Ctrl+P for commands.".to_string(),
            help_scroll: 0,
            should_quit: false,
            term_w: 80,
            term_h: 24,
            undo: Vec::new(),
            redo: Vec::new(),
            pending: None,
            last_export: None,
            job_rx: None,
            open_url: crate::app::open_external,
        }
    }
}
