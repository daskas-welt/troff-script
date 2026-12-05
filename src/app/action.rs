use crate::domain::model::ElementKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Quit,
    Help,
    OpenCommandPalette,
    ToggleOutline,
    FocusOutline,
    FocusEditor,
    Save,
    SaveAs,
    Open,
    New,
    OpenExport,
    OpenDetails,
    Jump,
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    PageUp,
    PageDown,
    LineStart,
    LineEnd,
    Backspace,
    Delete,
    Enter,
    SoftEnter,
    Tab,
    BackTab,
    SetKind(usize),
    Insert(char),
    Escape,
    Confirm,
    Undo,
    Redo,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandId {
    Save,
    SaveAs,
    Open,
    New,
    Export,
    Details,
    Jump,
    ToggleOutline,
    Help,
    Quit,
    SetScene,
    SetAction,
    SetCharacter,
    SetParenthetical,
    SetDialogue,
    SetTransition,
}

#[derive(Debug, Clone)]
pub struct CommandItem {
    pub id: CommandId,
    pub label: &'static str,
    pub hint: &'static str,
    pub keywords: &'static str,
}

pub fn command_items() -> Vec<CommandItem> {
    vec![
        CommandItem {
            id: CommandId::Save,
            label: "Save",
            hint: "Ctrl+S",
            keywords: "save write",
        },
        CommandItem {
            id: CommandId::SaveAs,
            label: "Save As",
            hint: "Ctrl+Shift+S",
            keywords: "save as rename",
        },
        CommandItem {
            id: CommandId::Open,
            label: "Open Script",
            hint: "Ctrl+O",
            keywords: "open file load",
        },
        CommandItem {
            id: CommandId::New,
            label: "New Script",
            hint: "Ctrl+N",
            keywords: "new blank",
        },
        CommandItem {
            id: CommandId::Export,
            label: "Export PDF",
            hint: "Ctrl+E",
            keywords: "export pdf groff print",
        },
        CommandItem {
            id: CommandId::Details,
            label: "Script Details",
            hint: "Ctrl+D",
            keywords: "title author contact paper details metadata",
        },
        CommandItem {
            id: CommandId::Jump,
            label: "Jump to Scene / Block",
            hint: "Ctrl+J",
            keywords: "jump go to scene find",
        },
        CommandItem {
            id: CommandId::ToggleOutline,
            label: "Toggle Outline",
            hint: "Ctrl+B",
            keywords: "outline scenes sidebar drawer",
        },
        CommandItem {
            id: CommandId::Help,
            label: "Help",
            hint: "?",
            keywords: "help keys shortcuts",
        },
        CommandItem {
            id: CommandId::Quit,
            label: "Quit",
            hint: "Ctrl+Q",
            keywords: "quit exit",
        },
        CommandItem {
            id: CommandId::SetScene,
            label: "Set Type: Scene Heading",
            hint: "Alt+1",
            keywords: "type scene heading slugline",
        },
        CommandItem {
            id: CommandId::SetAction,
            label: "Set Type: Action",
            hint: "Alt+2",
            keywords: "type action description",
        },
        CommandItem {
            id: CommandId::SetCharacter,
            label: "Set Type: Character",
            hint: "Alt+3",
            keywords: "type character name",
        },
        CommandItem {
            id: CommandId::SetParenthetical,
            label: "Set Type: Parenthetical",
            hint: "Alt+4",
            keywords: "type parenthetical paren",
        },
        CommandItem {
            id: CommandId::SetDialogue,
            label: "Set Type: Dialogue",
            hint: "Alt+5",
            keywords: "type dialogue speech",
        },
        CommandItem {
            id: CommandId::SetTransition,
            label: "Set Type: Transition",
            hint: "Alt+6",
            keywords: "type transition cut",
        },
    ]
}

pub fn command_to_action(id: CommandId) -> Action {
    match id {
        CommandId::Save => Action::Save,
        CommandId::SaveAs => Action::SaveAs,
        CommandId::Open => Action::Open,
        CommandId::New => Action::New,
        CommandId::Export => Action::OpenExport,
        CommandId::Details => Action::OpenDetails,
        CommandId::Jump => Action::Jump,
        CommandId::ToggleOutline => Action::ToggleOutline,
        CommandId::Help => Action::Help,
        CommandId::Quit => Action::Quit,
        CommandId::SetScene => Action::SetKind(ElementKind::SceneHeading.index()),
        CommandId::SetAction => Action::SetKind(ElementKind::Action.index()),
        CommandId::SetCharacter => Action::SetKind(ElementKind::Character.index()),
        CommandId::SetParenthetical => Action::SetKind(ElementKind::Parenthetical.index()),
        CommandId::SetDialogue => Action::SetKind(ElementKind::Dialogue.index()),
        CommandId::SetTransition => Action::SetKind(ElementKind::Transition.index()),
    }
}
