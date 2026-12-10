use troff_script::domain::export::render_troff;
use troff_script::domain::layout::PageMetrics;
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
    assert_eq!(ElementKind::Subheader.smart_next(), ElementKind::Action);
    assert_eq!(
        ElementKind::TransitionLeft.smart_next(),
        ElementKind::SceneHeading
    );
    assert_eq!(
        ElementKind::TransitionRight.smart_next(),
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
            Element {
                kind: ElementKind::TransitionLeft,
                text: "Fade in:".into(),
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
        scene_numbers: true,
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
                kind: ElementKind::TransitionRight,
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
    assert!(t.contains(".vs 12"));
    assert!(t.contains(".pl 10.6929i"));
    assert!(t.contains("2.2118i"));
    assert!(t.contains("4.3275i"));
    assert!(t.contains("PAGENO"));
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
        elements: vec![Element {
            kind: ElementKind::SceneHeading,
            text: "INT. ROOM - DAY".into(),
        }],
        ..Default::default()
    };
    let t = render_troff(&s);
    assert!(t.contains(".sp 4.13i"));
    assert!(t.contains(".wh 0 HD"));
    assert!(t.contains(".sp |8.5i"));
    assert!(t.find(".wh 0 HD").unwrap() < t.find(".sp |8.5i").unwrap());
    let first_break = t.find(".bp").unwrap();
    assert!(t.find("TEST").unwrap() < first_break);
    assert!(!t[..first_break].contains("INT. ROOM - DAY"));
}

#[test]
fn legacy_scripts_keep_scene_numbers() {
    let mut value = serde_json::to_value(Script::default()).unwrap();
    value.as_object_mut().unwrap().remove("scene_numbers");
    let s: Script = serde_json::from_value(value).unwrap();
    assert!(s.scene_numbers);
}

#[test]
fn spec_scripts_omit_scene_numbers_by_default() {
    let s = Script {
        elements: vec![Element {
            kind: ElementKind::SceneHeading,
            text: "INT. ROOM - DAY".into(),
        }],
        ..Default::default()
    };
    assert!(!s.scene_numbers);
    let t = render_troff(&s);
    assert!(t.contains(".SH\nINT. ROOM - DAY\n"), "{t}");
    assert!(!t.contains("INT. ROOM - DAY\t1"), "{t}");
}

#[test]
fn scene_numbers_are_sequential_and_right_aligned() {
    let s = Script {
        paper: Paper::A4,
        scene_numbers: true,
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
    assert!(t.contains(".ta 5.77iR"));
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
    assert!(t.contains("'  sp 30p"));
    assert!(t.contains("'  sp |1i"));
    assert!(t.contains(".sp |8.5i"));
    assert!(t.contains(".  in 2.3i"));
    assert!(t.contains(".  ll 4i"));
    assert!(t.contains(".  in 1i"));
    assert!(t.contains(".  in 1.5i"));
    assert!(t.contains(".  ll 4.5i"));
    assert!(t.contains(".  in 4i"));
    assert!(t.contains(".ta 6iR"));
}

#[test]
fn transitions_support_left_and_right_alignment() {
    let s = Script {
        paper: Paper::A4,
        elements: vec![
            Element {
                kind: ElementKind::TransitionLeft,
                text: "Fade in:".into(),
            },
            Element {
                kind: ElementKind::TransitionRight,
                text: "Cut to:".into(),
            },
            Element {
                kind: ElementKind::TransitionRight,
                text: "Dissolve to:".into(),
            },
            Element {
                kind: ElementKind::TransitionLeft,
                text: "Smash cut:".into(),
            },
            Element {
                kind: ElementKind::TransitionLeft,
                text: "Fade in from black:".into(),
            },
        ],
        ..Default::default()
    };
    let t = render_troff(&s);
    assert!(t.contains(".FI\nFADE IN:"), "{t}");
    assert!(t.contains(".TR\nCUT TO:"), "{t}");
    assert!(t.contains(".TR\nDISSOLVE TO:"), "{t}");
    assert!(t.contains(".TL\nSMASH CUT:"), "{t}");
    assert!(t.contains(".TL\nFADE IN FROM BLACK:"), "{t}");
    assert!(t.contains("in 3.8467i"), "{t}");
}

#[test]
fn subheader_uses_scene_heading_alignment_without_number() {
    let s = Script {
        paper: Paper::A4,
        scene_numbers: true,
        elements: vec![
            Element {
                kind: ElementKind::SceneHeading,
                text: "INT. ROOM - DAY".into(),
            },
            Element {
                kind: ElementKind::Subheader,
                text: "Later".into(),
            },
            Element {
                kind: ElementKind::SceneHeading,
                text: "EXT. STREET - NIGHT".into(),
            },
        ],
        ..Default::default()
    };
    let t = render_troff(&s);
    assert!(t.contains(".SH\nINT. ROOM - DAY\t1"), "{t}");
    assert!(t.contains(".SH\nLATER\n"), "{t}");
    assert!(t.contains("EXT. STREET - NIGHT\t2"), "{t}");
    assert!(!t.contains("LATER\t"), "{t}");
}

#[test]
fn first_script_page_is_unnumbered_and_later_pages_start_at_two() {
    let s = Script::default();
    let t = render_troff(&s);
    assert!(t.contains("nr PAGENO"));
    assert!(t.contains("%>2"));
    assert!(t.contains("'  sp |1i"));
    assert!(!t.contains("tl '''\\n%.'"));
}

#[test]
fn fade_in_is_never_inserted() {
    fn script(elements: Vec<Element>) -> Script {
        Script {
            elements,
            ..Default::default()
        }
    }

    // A script that does not open with FADE IN:.
    let t = render_troff(&script(vec![Element {
        kind: ElementKind::SceneHeading,
        text: "INT. ROOM - DAY".into(),
    }]));
    assert!(!t.contains("FADE IN"), "{t}");

    // A new script: one blank scene heading, nothing written yet.
    let t = render_troff(&script(vec![Element::new(ElementKind::SceneHeading)]));
    assert!(!t.contains("FADE IN"), "{t}");

    // A title-only script: no blocks at all.
    let t = render_troff(&script(vec![]));
    assert!(!t.contains("FADE IN"), "{t}");
    assert!(!t.contains(".bp\n"), "{t}");
}

#[test]
fn a_writers_fade_in_exports_once_where_written() {
    fn script(elements: Vec<Element>) -> Script {
        Script {
            elements,
            ..Default::default()
        }
    }
    let transition = |text: &str| Element {
        kind: ElementKind::TransitionLeft,
        text: text.into(),
    };

    // First block, typed in lowercase without a colon.
    let t = render_troff(&script(vec![
        transition("fade in"),
        Element {
            kind: ElementKind::SceneHeading,
            text: "INT. ROOM - DAY".into(),
        },
    ]));
    assert_eq!(t.matches("FADE IN").count(), 1, "{t}");
    let fade = t.find(".FI\nFADE IN\n").unwrap();
    assert!(fade < t.find("INT. ROOM - DAY").unwrap(), "{t}");

    // Written later in the script.
    let t = render_troff(&script(vec![
        Element {
            kind: ElementKind::SceneHeading,
            text: "INT. ROOM - DAY".into(),
        },
        transition("FADE IN:"),
    ]));
    assert_eq!(t.matches("FADE IN").count(), 1, "{t}");
    let heading = t.find("INT. ROOM - DAY").unwrap();
    assert!(heading < t.find(".FI\nFADE IN:\n").unwrap(), "{t}");
}

#[test]
fn legacy_transition_kind_loads_as_right() {
    let s = Script {
        elements: vec![Element {
            kind: ElementKind::TransitionRight,
            text: "CUT TO:".into(),
        }],
        ..Default::default()
    };
    let j = serde_json::to_string(&s)
        .unwrap()
        .replace("\"TransitionRight\"", "\"Transition\"");
    let parsed: Script = serde_json::from_str(&j).unwrap();
    assert_eq!(parsed.elements[0].kind, ElementKind::TransitionRight);
}

#[test]
fn preamble_macro_values_match_renderer_metrics() {
    let s = Script {
        paper: Paper::Letter,
        ..Default::default()
    };
    let t = render_troff(&s);
    for expected in [
        ".  in 2.3i",
        ".  ll 4.5i",
        ".  in 1.5i",
        ".  ll 4i",
        ".  in 4i",
    ] {
        assert!(t.contains(expected), "missing {expected}");
    }
    assert!(t.contains(".ta 6iR"));
    let m = PageMetrics::for_paper(Paper::Letter);
    assert!((m.character_indent_pt - 2.3 * 72.0).abs() < 0.01);
    assert!((m.dialogue_line_length_pt - 4.5 * 72.0).abs() < 0.01);
}

#[test]
fn title_lines_starting_with_control_characters_are_escaped() {
    let s = Script {
        title_page: TitlePage {
            title: "A\n.B".into(),
            written_by: "Written by".into(),
            author: "'Author".into(),
            contact: vec![],
        },
        ..Default::default()
    };
    let t = render_troff(&s);
    assert!(t.contains("\\&.B"), "{t}");
    assert!(t.contains("\\&'Author"), "{t}");
    assert!(troff_script::domain::pdf::parse(&t).is_ok(), "{t}");
}
