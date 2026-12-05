use troff_script::export::render_troff;
use troff_script::model::{Element, ElementKind, Paper, Script, TitlePage};

#[test]
fn smart_next_transitions() {
    assert_eq!(ElementKind::SceneHeading.smart_next(), ElementKind::Action);
    assert_eq!(ElementKind::Character.smart_next(), ElementKind::Dialogue);
    assert_eq!(
        ElementKind::Parenthetical.smart_next(),
        ElementKind::Dialogue
    );
    assert_eq!(ElementKind::Dialogue.smart_next(), ElementKind::Action);
    assert_eq!(ElementKind::Action.smart_next(), ElementKind::Action);
    assert_eq!(
        ElementKind::Transition.smart_next(),
        ElementKind::SceneHeading
    );
}

#[test]
fn json_roundtrip() {
    let mut s = Script::default();
    s.title_page = TitlePage {
        title: "Test".into(),
        written_by: "Written by".into(),
        author: "Me".into(),
        contact: vec!["a@b.com".into()],
    };
    s.elements = vec![
        Element {
            kind: ElementKind::SceneHeading,
            text: "INT. ROOM - DAY".into(),
        },
        Element {
            kind: ElementKind::Action,
            text: "A thing happens.".into(),
        },
        Element {
            kind: ElementKind::Character,
            text: "BOB".into(),
        },
        Element {
            kind: ElementKind::Dialogue,
            text: "Hello.".into(),
        },
    ];
    let j = serde_json::to_string(&s).unwrap();
    let s2: Script = serde_json::from_str(&j).unwrap();
    assert_eq!(s, s2);
}

#[test]
fn troff_contains_macros_and_elements() {
    let mut s = Script::default();
    s.paper = Paper::A4;
    s.elements = vec![
        Element {
            kind: ElementKind::SceneHeading,
            text: "INT. ROOM - DAY".into(),
        },
        Element {
            kind: ElementKind::Action,
            text: "Action.".into(),
        },
        Element {
            kind: ElementKind::Character,
            text: "Bob".into(),
        },
        Element {
            kind: ElementKind::Parenthetical,
            text: "quietly".into(),
        },
        Element {
            kind: ElementKind::Dialogue,
            text: "Hello.".into(),
        },
        Element {
            kind: ElementKind::Transition,
            text: "Cut to:".into(),
        },
    ];
    let t = render_troff(&s);
    assert!(t.contains(".de SH"));
    assert!(t.contains("INT. ROOM - DAY"));
    assert!(t.contains("BOB"));
    assert!(t.contains("(quietly)"));
    assert!(t.contains(".TR"));
    assert!(t.contains("CUT TO:"));
    assert!(t.contains("A4"));
}
