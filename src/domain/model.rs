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
    Action,
    Character,
    Parenthetical,
    Dialogue,
    Transition,
}

impl ElementKind {
    pub fn label(self) -> &'static str {
        match self {
            ElementKind::SceneHeading => "Scene Heading",
            ElementKind::Action => "Action",
            ElementKind::Character => "Character",
            ElementKind::Parenthetical => "Parenthetical",
            ElementKind::Dialogue => "Dialogue",
            ElementKind::Transition => "Transition",
        }
    }
    pub fn all() -> [ElementKind; 6] {
        [
            ElementKind::SceneHeading,
            ElementKind::Action,
            ElementKind::Character,
            ElementKind::Parenthetical,
            ElementKind::Dialogue,
            ElementKind::Transition,
        ]
    }
    pub fn index(self) -> usize {
        match self {
            ElementKind::SceneHeading => 0,
            ElementKind::Action => 1,
            ElementKind::Character => 2,
            ElementKind::Parenthetical => 3,
            ElementKind::Dialogue => 4,
            ElementKind::Transition => 5,
        }
    }
    pub fn next(self) -> Self {
        use ElementKind::*;
        match self {
            SceneHeading => Action,
            Action => Character,
            Character => Parenthetical,
            Parenthetical => Dialogue,
            Dialogue => Transition,
            Transition => SceneHeading,
        }
    }
    pub fn prev(self) -> Self {
        use ElementKind::*;
        match self {
            SceneHeading => Transition,
            Action => SceneHeading,
            Character => Action,
            Parenthetical => Character,
            Dialogue => Parenthetical,
            Transition => Dialogue,
        }
    }
    pub fn smart_next(self) -> Self {
        use ElementKind::*;
        match self {
            SceneHeading => Action,
            Character => Dialogue,
            Parenthetical => Dialogue,
            Dialogue => Action,
            Action => Action,
            Transition => SceneHeading,
        }
    }
    pub fn from_index(i: usize) -> Self {
        Self::all().get(i).copied().unwrap_or(ElementKind::Action)
    }
    pub fn hint(self) -> &'static str {
        match self {
            ElementKind::SceneHeading => "INT./EXT. LOCATION - TIME",
            ElementKind::Action => "Describe what is seen/heard.",
            ElementKind::Character => "CHARACTER NAME (ALL CAPS)",
            ElementKind::Parenthetical => "(tone or direction)",
            ElementKind::Dialogue => "Spoken words.",
            ElementKind::Transition => "CUT TO:",
        }
    }
    pub fn placeholder(self) -> &'static str {
        match self {
            ElementKind::SceneHeading => "INT. LOCATION - DAY",
            ElementKind::Action => "Write action...",
            ElementKind::Character => "CHARACTER NAME",
            ElementKind::Parenthetical => "(quietly)",
            ElementKind::Dialogue => "Dialogue...",
            ElementKind::Transition => "CUT TO:",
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
    pub title_page: TitlePage,
    pub elements: Vec<Element>,
}

impl Default for Script {
    fn default() -> Self {
        Self {
            version: 1,
            paper: Paper::Letter,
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
