# No automatic FADE IN Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Export a script with exactly the blocks the writer wrote, so `FADE IN:`
appears only when the writer wrote it.

**Architecture:** The only automatic insert is in `render_troff`
(`src/domain/export.rs`), which writes `.FI` and `FADE IN:` before the first
block unless that block already reads `FADE IN`. Remove that branch and its
helper. A writer-authored `FADE IN:` keeps its existing path: `push_element`
picks the `.FI` macro through `is_fade_in_text`, and the built-in PDF renderer
lays `.FI` out at the left margin.

**Tech Stack:** Rust 2021, `cargo test`, lopdf (PDF text extraction in tests).

**Spec:** `docs/superpowers/specs/2026-12-10-no-automatic-fade-in-design.md`

## Global Constraints

- Do not commit. The working tree already holds the user's uncommitted work in
  progress, including edits to `README.md`, so a commit could not be limited
  cleanly to this change. Leave everything uncommitted and report the changed
  files.
- Do not edit or regenerate script files or their exports:
  `a_night_to_remember.script.json`, `a_night_to_remember.script.pdf`,
  `a_night_to_remember.script.troff`, `untitled.script.json`,
  `src/sample.script.json`.
- Keep the `.FI` macro in the preamble and the `is_fade_in_text` check in
  `push_element`.
- Leave the editor unchanged. `src/ui/mod.rs` already prints a writer's
  `FADE IN:` at the left margin.
- Baseline before this change: `cargo test` passes 96 tests, and
  `cargo clippy --all-targets` and `cargo fmt --check` are clean. All three
  must hold after it.

## Review Focus

- A brand-new script (`Script::default()`: one blank Scene Heading) exported
  untouched: no `FADE IN:`. Pinned in Task 1, Step 1.
- A title-only script (no blocks) exported: title page only, no `FADE IN:`,
  no `.bp`. Pinned in Task 1, Step 1.
- A writer's `FADE IN:` typed in lowercase without a colon as the first
  block: exported once, at the left margin. Pinned in Task 1, Step 4.
- A writer's `FADE IN:` written later in the script: exported once, where it
  was written. Pinned in Task 1, Step 4.
- A Transition Left that only begins with the words (`FADE IN FROM BLACK:`):
  an ordinary left transition through `.TL`, not the `FADE IN:` position.
  Pinned in Task 1, Step 4.

---

### Task 1: Stop inserting FADE IN at export

**Files:**
- Modify: `tests/model_export.rs:287-311` (replace
  `fade_in_is_inserted_before_the_first_element`)
- Modify: `tests/model_export.rs:217-247`
  (`transitions_support_left_and_right_alignment`)
- Modify: `tests/pdf_export.rs` (add one test after
  `realistic_script_reaches_the_pdf`)
- Modify: `src/domain/export.rs:29-47`
- Modify: `README.md:50`

**Interfaces:**
- Consumes: `pub fn render_troff(script: &Script) -> String` and
  `pub fn export_pdf(script: &Script, out_pdf: &Path) -> Result<ExportResult>`
  (`src/domain/export.rs`); `pub fn is_fade_in_text(text: &str) -> bool`
  (`src/domain/model.rs`). No signature changes.
- Produces: the output of `render_troff` contains `FADE IN` only where a
  Transition Left block reads `FADE IN` (any case, optional colon).

- [ ] **Step 1: Replace the insertion test with `fade_in_is_never_inserted` in `tests/model_export.rs`**

Delete `fade_in_is_inserted_before_the_first_element` and put this in its place:

```rust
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
```

- [ ] **Step 2: Add `fade_in_is_not_added_to_the_pdf` to `tests/pdf_export.rs`**

Add it after `realistic_script_reaches_the_pdf`:

```rust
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
```

- [ ] **Step 3: Run both tests to verify they fail**

Run: `cargo test --test model_export fade_in_is_never_inserted`
Expected: FAIL, and the printed troff contains `.FI` followed by `FADE IN:`.

Run: `cargo test --test pdf_export fade_in_is_not_added_to_the_pdf`
Expected: FAIL, and the printed page text contains `FADE IN:`. If this test
passes, PDF text extraction is not exposing the line: stop and tell the user
instead of weakening the assertion.

- [ ] **Step 4: Add regression tests for a writer's own `FADE IN:` in `tests/model_export.rs`**

Add after `fade_in_is_never_inserted`:

```rust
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
```

In `transitions_support_left_and_right_alignment`, add a fifth element after
`Smash cut:` and one assertion:

```rust
            Element {
                kind: ElementKind::TransitionLeft,
                text: "Fade in from black:".into(),
            },
```

```rust
    assert!(t.contains(".TL\nFADE IN FROM BLACK:"), "{t}");
```

- [ ] **Step 5: Run both regression tests to verify they pass**

They pin behavior that already exists, so they pass before the code changes.

Run: `cargo test --test model_export a_writers_fade_in`
Expected: PASS (1 test).

Run: `cargo test --test model_export transitions_support_left_and_right_alignment`
Expected: PASS (1 test).

- [ ] **Step 6: Remove the automatic insert from `src/domain/export.rs`**

In `render_troff`, delete the `if !starts_with_fade_in(script) { ... }`
statement (lines 31-33). Delete the `starts_with_fade_in` function
(lines 42-47). Keep the `is_fade_in_text` import, because `push_element`
still uses it.

- [ ] **Step 7: Run the full test suite**

Run: `cargo test`
Expected: PASS, 98 tests and 0 failed (77 unit, 16 in `model_export`, 5 in
`pdf_export`).

- [ ] **Step 8: Update `README.md` line 50**

Replace the line with:

```markdown
- The title page is unnumbered. The first screenplay page is unnumbered. Later pages are numbered `2.`, `3.`, ... in the header, flush right at the 7.5" text edge. `FADE IN:` is not added for you: write it as your first block, with type Transition Left.
```

Leave line 51 as it is. Its `(with FADE IN: at the left margin)` is still true
for a writer's own block.

- [ ] **Step 9: Confirm lint and formatting are clean**

Run: `cargo clippy --all-targets`
Expected: `Finished`, no warnings.

Run: `cargo fmt --check`
Expected: no output, exit code 0. If it reports a diff, run `cargo fmt` and
run the check again.

- [ ] **Step 10: Report**

List the changed files to the user: `src/domain/export.rs`,
`tests/model_export.rs`, `tests/pdf_export.rs`, `README.md`, the spec and this
plan. Say that nothing was committed, and that
`a_night_to_remember.script.pdf` and `a_night_to_remember.script.troff` in
the repo root are older exports that still open with `FADE IN:`.
