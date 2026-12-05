use troff_script::domain::export::render_troff;
use troff_script::domain::model::{Element, ElementKind, Paper, Script, TitlePage};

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
    let s = Script {
        title_page: TitlePage {
            title: "Test".into(),
            written_by: "Written by".into(),
            author: "Me".into(),
            contact: vec!["a@b.com".into()],
        },
        elements: vec![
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
        ],
        ..Default::default()
    };
    let j = serde_json::to_string(&s).unwrap();
    let s2: Script = serde_json::from_str(&j).unwrap();
    assert_eq!(s, s2);
}

#[test]
fn troff_contains_macros_and_elements() {
    let s = Script {
        paper: Paper::A4,
        elements: vec![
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
        ],
        ..Default::default()
    };
    let t = render_troff(&s);
    assert!(t.contains(".de SH"));
    assert!(t.contains(".de HD"));
    assert!(t.contains("ATTOP 1"));
    assert!(t.contains("ATTOP 0"));
    assert!(t.contains(".vs 14"));
    assert!(t.contains(".pl 10.69i"));
    assert!(t.contains("2.4722i"));
    assert!(t.contains("4.4783i"));
    assert!(t.contains("INT. ROOM - DAY\t1"));
    assert!(t.contains("BOB"));
    assert!(t.contains("(quietly)"));
    assert!(t.contains(".TR"));
    assert!(t.contains("CUT TO:"));
    assert!(t.contains("A4"));
    assert!(!t.starts_with(".bp"));
    assert!(!t.trim_end().ends_with(".bp"));
}

#[test]
fn title_page_uses_template_positions_and_header_order() {
    let s = Script {
        paper: Paper::A4,
        title_page: TitlePage {
            title: "Test".into(),
            written_by: "Written by".into(),
            author: "Me".into(),
            contact: vec!["a@b.com".into()],
        },
        ..Default::default()
    };
    let t = render_troff(&s);
    assert!(t.contains(".sp 4.13i"));
    assert!(t.contains(".wh 0 HD"));
    assert!(t.contains(".sp |9.61i"));
    assert!(t.find(".wh 0 HD").unwrap() < t.find(".sp |9.61i").unwrap());
}

#[test]
fn scene_numbers_are_sequential_and_right_aligned() {
    let s = Script {
        paper: Paper::A4,
        elements: vec![
            Element {
                kind: ElementKind::SceneHeading,
                text: "INT. ONE - DAY".into(),
            },
            Element {
                kind: ElementKind::Action,
                text: "Action.".into(),
            },
            Element {
                kind: ElementKind::SceneHeading,
                text: "EXT. TWO - NIGHT".into(),
            },
        ],
        ..Default::default()
    };
    let t = render_troff(&s);
    assert!(t.contains("INT. ONE - DAY\t1"));
    assert!(t.contains("EXT. TWO - NIGHT\t2"));
    assert!(t.contains(".ta 5.70iR"));
}

#[test]
fn letter_layout_uses_letter_indents_and_page_length() {
    let s = Script {
        paper: Paper::Letter,
        elements: vec![Element {
            kind: ElementKind::SceneHeading,
            text: "INT. ROOM - DAY".into(),
        }],
        ..Default::default()
    };
    let t = render_troff(&s);
    assert!(t.contains(".pl 10i"));
    assert!(t.contains("2.6944i"));
    assert!(t.contains("4.6944i"));
    assert!(t.contains(".ta 5.93iR"));
}
