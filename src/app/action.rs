use crate::domain::model::ElementKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Quit,
    Help,
    About,
    Developer,
    OpenCommandPalette,
    ToggleOutline,
    ToggleSceneNumbers,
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
    ToggleSceneNumbers,
    Help,
    About,
    Developer,
    Quit,
    SetScene,
    SetSubheader,
    SetAction,
    SetCharacter,
    SetParenthetical,
    SetDialogue,
    SetTransitionLeft,
    SetTransitionRight,
    SetShot,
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
            id: CommandId::ToggleSceneNumbers,
            label: "Toggle Scene Numbers",
            hint: "Ctrl+P",
            keywords: "scene numbers shooting script spec",
        },
        CommandItem {
            id: CommandId::Help,
            label: "Help",
            hint: "?",
            keywords: "help keys shortcuts",
        },
        CommandItem {
            id: CommandId::About,
            label: "About",
            hint: "Ctrl+P",
            keywords: "about version app troff",
        },
        CommandItem {
            id: CommandId::Developer,
            label: "Developer",
            hint: "Ctrl+P",
            keywords: "developer author contact andreas daskalopoulos",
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
            id: CommandId::SetSubheader,
            label: "Set Type: Subheader",
            hint: "Alt+2",
            keywords: "type subheader mini slug time jump",
        },
        CommandItem {
            id: CommandId::SetAction,
            label: "Set Type: Action",
            hint: "Alt+3",
            keywords: "type action description",
        },
        CommandItem {
            id: CommandId::SetCharacter,
            label: "Set Type: Character Name",
            hint: "Alt+4",
            keywords: "type character name",
        },
        CommandItem {
            id: CommandId::SetParenthetical,
            label: "Set Type: Parenthetical",
            hint: "Alt+5",
            keywords: "type parenthetical paren",
        },
        CommandItem {
            id: CommandId::SetDialogue,
            label: "Set Type: Dialogue",
            hint: "Alt+6",
            keywords: "type dialogue speech",
        },
        CommandItem {
            id: CommandId::SetTransitionLeft,
            label: "Set Type: Transition Left",
            hint: "Alt+7",
            keywords: "type transition left fade in",
        },
        CommandItem {
            id: CommandId::SetTransitionRight,
            label: "Set Type: Transition Right",
            hint: "Alt+8",
            keywords: "type transition right cut to",
        },
        CommandItem {
            id: CommandId::SetShot,
            label: "Set Type: Shot",
            hint: "Alt+9",
            keywords: "type shot close up angle insert",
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
        CommandId::ToggleSceneNumbers => Action::ToggleSceneNumbers,
        CommandId::Help => Action::Help,
        CommandId::About => Action::About,
        CommandId::Developer => Action::Developer,
        CommandId::Quit => Action::Quit,
        CommandId::SetScene => Action::SetKind(ElementKind::SceneHeading.index()),
        CommandId::SetSubheader => Action::SetKind(ElementKind::Subheader.index()),
        CommandId::SetAction => Action::SetKind(ElementKind::Action.index()),
        CommandId::SetCharacter => Action::SetKind(ElementKind::Character.index()),
        CommandId::SetParenthetical => Action::SetKind(ElementKind::Parenthetical.index()),
        CommandId::SetDialogue => Action::SetKind(ElementKind::Dialogue.index()),
        CommandId::SetTransitionLeft => Action::SetKind(ElementKind::TransitionLeft.index()),
        CommandId::SetTransitionRight => Action::SetKind(ElementKind::TransitionRight.index()),
        CommandId::SetShot => Action::SetKind(ElementKind::Shot.index()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_offers_shot_as_type_nine() {
        let item = command_items()
            .into_iter()
            .find(|item| item.id == CommandId::SetShot)
            .expect("SetShot command");
        assert_eq!(item.hint, "Alt+9");
        assert_eq!(
            command_to_action(item.id),
            Action::SetKind(ElementKind::Shot.index())
        );
    }
}
