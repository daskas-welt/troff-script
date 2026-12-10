use troff_script::domain::export::export_pdf;
use troff_script::domain::model::{Element, ElementKind, Script};

#[test]
fn export_writes_troff_and_pdf_without_external_tools() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("script.pdf");
    let script = Script {
        elements: vec![Element {
            kind: ElementKind::Action,
            text: "A room.".into(),
        }],
        ..Default::default()
    };

    let result = export_pdf(&script, &out).unwrap();

    assert!(result.troff_path.is_file());
    let bytes = std::fs::read(&result.pdf_path).unwrap();
    assert!(bytes.starts_with(b"%PDF-1."));
    let doc = lopdf::Document::load_mem(&bytes).unwrap();
    assert_eq!(doc.get_pages().len(), 2); // title page + screenplay page
    let text = doc.extract_text(&[2]).unwrap();
    assert!(text.contains("A room."), "{text}");
}

#[test]
fn realistic_script_reaches_the_pdf() {
    use troff_script::domain::model::{Element, ElementKind};

    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("script.pdf");
    let script = Script {
        elements: vec![
            Element {
                kind: ElementKind::SceneHeading,
                text: "INT. ROOM - DAY".into(),
            },
            Element {
                kind: ElementKind::Action,
                text: "A room.".into(),
            },
            Element {
                kind: ElementKind::Character,
                text: "BOB".into(),
            },
            Element {
                kind: ElementKind::Parenthetical,
                text: "quietly".into(),
            },
            Element {
                kind: ElementKind::Dialogue,
                text: "Hello.".into(),
            },
        ],
        ..Default::default()
    };

    let result = export_pdf(&script, &out).unwrap();
    let bytes = std::fs::read(&result.pdf_path).unwrap();
    let doc = lopdf::Document::load_mem(&bytes).unwrap();
    let text = doc.extract_text(&[2]).unwrap();
    for expected in ["INT. ROOM - DAY", "A room.", "BOB", "(quietly)", "Hello."] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
}

#[test]
fn fade_in_is_not_added_to_the_pdf() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("script.pdf");
    let script = Script {
        elements: vec![Element {
            kind: ElementKind::Action,
            text: "A room.".into(),
        }],
        ..Default::default()
    };

    let result = export_pdf(&script, &out).unwrap();
    let bytes = std::fs::read(&result.pdf_path).unwrap();
    let doc = lopdf::Document::load_mem(&bytes).unwrap();
    let text = doc.extract_text(&[2]).unwrap();
    assert!(text.contains("A room."), "{text}");
    assert!(!text.contains("FADE IN"), "{text}");
}

#[test]
fn title_only_script_exports_one_page() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("title.pdf");
    let script = Script {
        elements: vec![],
        ..Default::default()
    };

    let result = export_pdf(&script, &out).unwrap();
    let bytes = std::fs::read(&result.pdf_path).unwrap();
    let doc = lopdf::Document::load_mem(&bytes).unwrap();
    assert_eq!(doc.get_pages().len(), 1);
}

#[test]
fn export_uses_the_requested_paper_size() {
    use troff_script::domain::model::Paper;

    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("a4.pdf");
    let script = Script {
        paper: Paper::A4,
        elements: vec![Element {
            kind: ElementKind::Action,
            text: "A room.".into(),
        }],
        ..Default::default()
    };

    let result = export_pdf(&script, &out).unwrap();
    let bytes = std::fs::read(&result.pdf_path).unwrap();
    let doc = lopdf::Document::load_mem(&bytes).unwrap();
    let page_id = *doc.get_pages().values().next().unwrap();
    let page = doc.get_object(page_id).unwrap().as_dict().unwrap();
    let media = page.get(b"MediaBox").unwrap().as_array().unwrap();
    let number = |object: &lopdf::Object| {
        object
            .as_float()
            .map(|value| value as f64)
            .or_else(|_| object.as_i64().map(|value| value as f64))
            .unwrap()
    };
    let width = number(&media[2]);
    let height = number(&media[3]);
    assert!((width - 595.28).abs() < 0.5, "width {width}");
    assert!((height - 841.89).abs() < 0.5, "height {height}");
}
