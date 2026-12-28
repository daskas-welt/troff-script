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
    Shot,
}

impl ElementKind {
    pub fn label(self) -> &'static str {
        match self {
            ElementKind::SceneHeading => "Scene Heading",
            ElementKind::Subheader => "Subheader",
            ElementKind::Action => "Action",
            ElementKind::Character => "Character Name",
            ElementKind::Parenthetical => "Parenthetical",
            ElementKind::Dialogue => "Dialogue",
            ElementKind::TransitionLeft => "Transition Left",
            ElementKind::TransitionRight => "Transition Right",
            ElementKind::Shot => "Shot",
        }
    }
    /// One-line purpose hint shown next to the selected block, to orient a
    /// novice writer. Guidance only; it never becomes script text.
    pub fn purpose_hint(self) -> &'static str {
        match self {
            ElementKind::SceneHeading => "where and when the scene takes place",
            ElementKind::Subheader => "a mini-slugline or time jump within a scene",
            ElementKind::Action => "what the audience sees or hears",
            ElementKind::Character => {
                "speaker cue, all caps — put the description in an Action line"
            }
            ElementKind::Parenthetical => "tone or direction for the dialogue",
            ElementKind::Dialogue => "what a character says",
            ElementKind::TransitionLeft | ElementKind::TransitionRight => {
                "how one scene leads into the next"
            }
            ElementKind::Shot => "a specific visual angle",
        }
    }
    pub fn all() -> [ElementKind; 9] {
        [
            ElementKind::SceneHeading,
            ElementKind::Subheader,
            ElementKind::Action,
            ElementKind::Character,
            ElementKind::Parenthetical,
            ElementKind::Dialogue,
            ElementKind::TransitionLeft,
            ElementKind::TransitionRight,
            ElementKind::Shot,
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
            ElementKind::Shot => 8,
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
            TransitionRight => Shot,
            Shot => SceneHeading,
        }
    }
    pub fn prev(self) -> Self {
        use ElementKind::*;
        match self {
            SceneHeading => Shot,
            Subheader => SceneHeading,
            Action => Subheader,
            Character => Action,
            Parenthetical => Character,
            Dialogue => Parenthetical,
            TransitionLeft => Dialogue,
            TransitionRight => TransitionLeft,
            Shot => TransitionRight,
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
            Shot => Action,
        }
    }
    pub fn from_index(i: usize) -> Self {
        Self::all().get(i).copied().unwrap_or(ElementKind::Action)
    }
    /// Element styles that are always set in capitals.
    pub fn uses_uppercase(self) -> bool {
        matches!(
            self,
            ElementKind::SceneHeading
                | ElementKind::Subheader
                | ElementKind::Character
                | ElementKind::TransitionLeft
                | ElementKind::TransitionRight
                | ElementKind::Shot
        )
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
            elements: vec![Element::new(ElementKind::SceneHeading)],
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

    /// Canonicalize the text of element kinds that the format sets in capitals.
    pub fn normalize_case(&mut self) {
        for element in &mut self.elements {
            if element.kind.uses_uppercase() {
                element.text = element.text.to_uppercase();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_script_starts_with_one_empty_scene_heading() {
        let script = Script::default();
        assert_eq!(script.elements.len(), 1);
        assert_eq!(script.elements[0].kind, ElementKind::SceneHeading);
        assert!(script.elements[0].text.is_empty());
    }

    #[test]
    fn character_label_reads_character_name() {
        assert_eq!(ElementKind::Character.label(), "Character Name");
    }

    #[test]
    fn every_element_kind_has_a_purpose_hint() {
        for kind in ElementKind::all() {
            assert!(
                !kind.purpose_hint().trim().is_empty(),
                "{kind:?} has no purpose hint"
            );
        }
    }

    #[test]
    fn character_purpose_hint_points_to_action() {
        assert!(ElementKind::Character.purpose_hint().contains("Action"));
    }

    #[test]
    fn uppercase_kinds_are_known() {
        for kind in [
            ElementKind::SceneHeading,
            ElementKind::Subheader,
            ElementKind::Character,
            ElementKind::TransitionLeft,
            ElementKind::TransitionRight,
            ElementKind::Shot,
        ] {
            assert!(kind.uses_uppercase(), "{kind:?} should be uppercase");
        }
        for kind in [
            ElementKind::Action,
            ElementKind::Parenthetical,
            ElementKind::Dialogue,
        ] {
            assert!(!kind.uses_uppercase(), "{kind:?} should keep case");
        }
    }

    #[test]
    fn normalize_case_only_touches_uppercase_kinds() {
        let mut script = Script {
            elements: vec![
                Element {
                    kind: ElementKind::Character,
                    text: "helen (v.o.)".into(),
                },
                Element {
                    kind: ElementKind::Action,
                    text: "Helen waves.".into(),
                },
                Element {
                    kind: ElementKind::SceneHeading,
                    text: "int. cafe - day".into(),
                },
                Element {
                    kind: ElementKind::Shot,
                    text: "close on the ticket".into(),
                },
            ],
            ..Default::default()
        };

        script.normalize_case();

        assert_eq!(script.elements[0].text, "HELEN (V.O.)");
        assert_eq!(script.elements[1].text, "Helen waves.");
        assert_eq!(script.elements[2].text, "INT. CAFE - DAY");
        assert_eq!(script.elements[3].text, "CLOSE ON THE TICKET");
    }

    #[test]
    fn shot_is_the_ninth_kind() {
        assert_eq!(ElementKind::all().len(), 9);
        assert_eq!(ElementKind::Shot.index(), 8);
        assert_eq!(ElementKind::from_index(8), ElementKind::Shot);
        assert_eq!(ElementKind::TransitionRight.next(), ElementKind::Shot);
        assert_eq!(ElementKind::Shot.next(), ElementKind::SceneHeading);
        assert_eq!(ElementKind::Shot.prev(), ElementKind::TransitionRight);
        assert_eq!(ElementKind::SceneHeading.prev(), ElementKind::Shot);
        assert_eq!(ElementKind::Shot.smart_next(), ElementKind::Action);
        assert!(ElementKind::Shot.uses_uppercase());
    }
}
