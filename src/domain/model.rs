use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Paper {
    Letter,
    A4,
}

impl Paper {
    pub fn label(self) -> &'static str {
        match self {
            Paper::Letter => "US Letter",
            Paper::A4 => "A4",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ElementKind {
    SceneHeading,
    Subheader,
    Action,
    Character,
    Parenthetical,
    Dialogue,
    TransitionLeft,
    #[serde(alias = "Transition")]
    TransitionRight,
}

impl ElementKind {
    pub fn label(self) -> &'static str {
        match self {
            ElementKind::SceneHeading => "Scene Heading",
            ElementKind::Subheader => "Subheader",
            ElementKind::Action => "Action",
            ElementKind::Character => "Character",
            ElementKind::Parenthetical => "Parenthetical",
            ElementKind::Dialogue => "Dialogue",
            ElementKind::TransitionLeft => "Transition Left",
            ElementKind::TransitionRight => "Transition Right",
        }
    }
    pub fn all() -> [ElementKind; 8] {
        [
            ElementKind::SceneHeading,
            ElementKind::Subheader,
            ElementKind::Action,
            ElementKind::Character,
            ElementKind::Parenthetical,
            ElementKind::Dialogue,
            ElementKind::TransitionLeft,
            ElementKind::TransitionRight,
        ]
    }
    pub fn index(self) -> usize {
        match self {
            ElementKind::SceneHeading => 0,
            ElementKind::Subheader => 1,
            ElementKind::Action => 2,
            ElementKind::Character => 3,
            ElementKind::Parenthetical => 4,
            ElementKind::Dialogue => 5,
            ElementKind::TransitionLeft => 6,
            ElementKind::TransitionRight => 7,
        }
    }
    pub fn next(self) -> Self {
        use ElementKind::*;
        match self {
            SceneHeading => Subheader,
            Subheader => Action,
            Action => Character,
            Character => Parenthetical,
            Parenthetical => Dialogue,
            Dialogue => TransitionLeft,
            TransitionLeft => TransitionRight,
            TransitionRight => SceneHeading,
        }
    }
    pub fn prev(self) -> Self {
        use ElementKind::*;
        match self {
            SceneHeading => TransitionRight,
            Subheader => SceneHeading,
            Action => Subheader,
            Character => Action,
            Parenthetical => Character,
            Dialogue => Parenthetical,
            TransitionLeft => Dialogue,
            TransitionRight => TransitionLeft,
        }
    }
    pub fn smart_next(self) -> Self {
        use ElementKind::*;
        match self {
            SceneHeading => Action,
            Subheader => Action,
            Character => Dialogue,
            Parenthetical => Dialogue,
            Dialogue => Action,
            Action => Action,
            TransitionLeft | TransitionRight => SceneHeading,
        }
    }
    pub fn from_index(i: usize) -> Self {
        Self::all().get(i).copied().unwrap_or(ElementKind::Action)
    }
    pub fn hint(self) -> &'static str {
        match self {
            ElementKind::SceneHeading => "INT./EXT. LOCATION - TIME",
            ElementKind::Subheader => "MINI-SLUG OR TIME JUMP",
            ElementKind::Action => "Describe what is seen/heard.",
            ElementKind::Character => "CHARACTER NAME (ALL CAPS)",
            ElementKind::Parenthetical => "(tone or direction)",
            ElementKind::Dialogue => "Spoken words.",
            ElementKind::TransitionLeft => "FADE IN:",
            ElementKind::TransitionRight => "CUT TO:",
        }
    }
    pub fn placeholder(self) -> &'static str {
        match self {
            ElementKind::SceneHeading => "INT. LOCATION - DAY",
            ElementKind::Subheader => "LATER",
            ElementKind::Action => "Write action...",
            ElementKind::Character => "CHARACTER NAME",
            ElementKind::Parenthetical => "(quietly)",
            ElementKind::Dialogue => "Dialogue...",
            ElementKind::TransitionLeft => "FADE IN:",
            ElementKind::TransitionRight => "CUT TO:",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Element {
    pub kind: ElementKind,
    pub text: String,
}

impl Element {
    pub fn new(kind: ElementKind) -> Self {
        Self {
            kind,
            text: String::new(),
        }
    }
}

fn scene_numbers_default() -> bool {
    true
}

pub fn is_fade_in_text(text: &str) -> bool {
    text.trim()
        .trim_end_matches(':')
        .eq_ignore_ascii_case("FADE IN")
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TitlePage {
    pub title: String,
    pub written_by: String,
    pub author: String,
    pub contact: Vec<String>,
}

impl Default for TitlePage {
    fn default() -> Self {
        Self {
            title: "Untitled".to_string(),
            written_by: "Written by".to_string(),
            author: String::new(),
            contact: vec![String::new(), String::new()],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Script {
    pub version: u32,
    pub paper: Paper,
    #[serde(default = "scene_numbers_default")]
    pub scene_numbers: bool,
    pub title_page: TitlePage,
    pub elements: Vec<Element>,
}

impl Default for Script {
    fn default() -> Self {
        Self {
            version: 1,
            paper: Paper::Letter,
            scene_numbers: false,
            title_page: TitlePage::default(),
            elements: vec![
                Element {
                    kind: ElementKind::SceneHeading,
                    text: "INT. LOCATION - DAY".to_string(),
                },
                Element::new(ElementKind::Action),
            ],
        }
    }
}

impl Script {
    pub fn scene_indices(&self) -> Vec<usize> {
        self.elements
            .iter()
            .enumerate()
            .filter_map(|(i, e)| (e.kind == ElementKind::SceneHeading).then_some(i))
            .collect()
    }
}
