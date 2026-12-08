# Built-in PDF Renderer Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the `groff`/`gs` subprocess export with a pure-Rust renderer that interprets the app's own troff subset and writes PDF with the built-in Courier font, producing identical output on Windows, Linux, and macOS.

**Architecture:** `render_troff` stays the single layout source. `parse` turns that stream into a small `Item` list; `paginate` applies the page metrics and produces placed text lines; `write_pdf` emits them through `printpdf` using the Base-14 `Courier`.

**Tech Stack:** Rust 2021, `anyhow`, `printpdf` 0.13 (PDF), `lopdf` (dev-only, PDF assertions), existing `ratatui` app untouched.

**Spec:** design agreed in conversation (Approach A: mini troff interpreter; built-in Courier + WinAnsi).

## Global Constraints
- No external programs, fonts, or network at runtime.
- No native build dependencies; pure-Rust crates only.
- `export_pdf(&Script, &Path) -> Result<ExportResult>` signature unchanged.
- `.troff` artifact still written before the PDF.
- Type: Courier 12 pt, leading 14 pt, advance 0.6 em.
- Letter 8.5×11 in; A4 210×297 mm.
- Unknown troff request = hard error naming request and line.
- Existing `render_troff` tests must pass unchanged.

## Review Focus
- A single word longer than the line (URL, ID) must overflow, not loop or split mid-word.
- Empty script / title-only document must produce a valid one-page PDF with no header.
- A document longer than two pages must number pages 2, 3, … (physical 3 shows "2") and never number pages 1–2.
- Text outside WinAnsi (CJK, emoji) must export with replacements, never panic or emit invalid bytes.
- A4 must use its own media box and 57-char line width while Letter uses 60.
- Lines beginning with `.`, `'`, or containing `\` must survive round-trip unchanged.
- Scene numbers of 1–3+ digits must sit flush right and not wrap.

## File Structure
```
src/domain/layout.rs      PageMetrics, Courier metrics, width helpers
src/domain/pdf/mod.rs     pub render(); re-exports; ParseError
src/domain/pdf/parse.rs   Item/MacroKind model + troff-subset parser
src/domain/pdf/paginate.rs Page, PlacedLine, Segment; wrap + pagination
src/domain/pdf/write.rs   printpdf mapping + WinAnsi encoding
src/domain/export.rs      export_pdf wiring; delete groff/gs machinery
src/domain/mod.rs         add `pub mod layout; pub mod pdf;`
src/ui/mod.rs             remove "requires groff" copy
src/app/mod.rs            remove install-groff error copy
README.md                 requirements/limitations
Cargo.toml                printpdf; dev lopdf
tests/model_export.rs     unchanged + preamble-contract test
tests/pdf_export.rs       end-to-end export
```

---

### Task 1: Page metrics and Courier measurement

**Files:**
- Create: `src/domain/layout.rs`
- Modify: `src/domain/mod.rs`
- Test: inline `#[cfg(test)]` in `src/domain/layout.rs`

**Interfaces:**
- Produces: `PageMetrics { page_width_pt, page_height_pt, page_length_pt, page_offset_pt, line_length_pt, character_indent_pt, parenthetical_indent_pt, parenthetical_line_length_pt, dialogue_indent_pt, dialogue_line_length_pt, transition_indent_pt: f32 }`, `PageMetrics::for_paper(Paper) -> PageMetrics`, `PageMetrics::text_right_pt(&self) -> f32`, `chars_per_line(width_pt: f32) -> usize`, `text_width_pt(text: &str) -> f32`, constants `FONT_SIZE_PT`, `LEADING_PT`, `COURIER_ADVANCE_EM`.

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn letter_metrics_match_emitted_preamble() {
    let m = PageMetrics::for_paper(Paper::Letter);
    assert!((m.page_width_pt - 612.0).abs() < 0.01);
    assert!((m.page_height_pt - 792.0).abs() < 0.01);
    assert!((m.page_length_pt - 705.6).abs() < 0.01);   // .pl 9.8i
    assert!((m.page_offset_pt - 108.0).abs() < 0.01);   // .po 1.5i
    assert!((m.line_length_pt - 432.0).abs() < 0.01);   // .ll 6i
    assert!((m.character_indent_pt - 144.0).abs() < 0.01);
    assert!((m.parenthetical_indent_pt - 108.0).abs() < 0.01);
    assert!((m.parenthetical_line_length_pt - 288.0).abs() < 0.01);
    assert!((m.dialogue_indent_pt - 72.0).abs() < 0.01);
    assert!((m.dialogue_line_length_pt - 324.0).abs() < 0.01);
    assert!((m.transition_indent_pt - 288.0).abs() < 0.01);
    assert!((m.text_right_pt() - 540.0).abs() < 0.01);
}

#[test]
fn a4_metrics_match_emitted_preamble() {
    let m = PageMetrics::for_paper(Paper::A4);
    assert!((m.page_width_pt - 595.28).abs() < 0.1);
    assert!((m.page_height_pt - 841.89).abs() < 0.1);
    assert!((m.page_length_pt - 755.28).abs() < 0.01);  // .pl 10.49i
    assert!((m.line_length_pt - 415.44).abs() < 0.01);  // .ll 5.77i
    assert!((m.character_indent_pt - 138.4776).abs() < 0.01);
    assert!((m.dialogue_line_length_pt - 311.58).abs() < 0.01);
    assert!((m.transition_indent_pt - 276.9624).abs() < 0.01);
}

#[test]
fn courier_fits_sixty_characters_in_six_inches() {
    assert_eq!(chars_per_line(432.0), 60);
    assert_eq!(chars_per_line(415.44), 57);
}

#[test]
fn courier_advance_is_six_tenths_em() {
    assert!((text_width_pt("ABC") - 21.6).abs() < 0.001);
}
```

- [ ] **Step 2: Run to verify failure**
Run: `cargo test --lib domain::layout`
Expected: compile error, `PageMetrics` not found.

- [ ] **Step 3: Implement `src/domain/layout.rs`**
Values in points; `chars_per_line` = `(width / (COURIER_ADVANCE_EM * FONT_SIZE_PT)).floor() as usize`. Add `pub mod layout;` to `src/domain/mod.rs`.

- [ ] **Step 4: Run to verify pass**
Run: `cargo test --lib domain::layout`
Expected: 4 passed.

- [ ] **Step 5: Commit**
```bash
git add src/domain/layout.rs src/domain/mod.rs
git commit -m "feat(pdf): add page metrics and Courier measurement"
```

---

### Task 2: Troff-subset parser

**Files:**
- Create: `src/domain/pdf/mod.rs`, `src/domain/pdf/parse.rs`
- Modify: `src/domain/mod.rs`
- Test: `src/domain/pdf/parse.rs` inline tests

**Interfaces:**
- Produces:
```rust
pub enum ElementMacro { SceneHeading, Action, Character, Parenthetical, Dialogue,
                        TransitionLeft, TransitionRight, FadeIn, TitleCenter, ContactLeft }
pub enum Align { Left, Right, Center }
pub enum Unit { Points, Lines, Absolute }
pub struct SpaceAmount { pub value: f32, pub unit: Unit }
pub enum Setting { PageLength(f32), PageOffset(f32), LineLength(f32), TypeSize(f32),
                   Leading(f32), RightTab(Option<f32>), Indent(f32), Align(Align) }
pub enum Item { Element(ElementMacro), Text(String), Break, Space(SpaceAmount),
                Keep(u32), PageBreak, Setting(Setting), HeaderTrap }
pub struct ParseError { pub line: usize, pub message: String }  // Display + Error
pub fn parse(troff: &str) -> Result<Vec<Item>, ParseError>;
pub fn render(troff: &str, paper: Paper) -> Result<Vec<u8>>; // stub in mod.rs until Task 5
```
- `.de NAME … ..` bodies are skipped (semantics live in the paginator); `.SH` maps to `SceneHeading` (subheaders share its layout); `.bp` → `PageBreak`; `.wh 0 HD` → `HeaderTrap`.

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn parses_settings_elements_and_braces() {
    let src = ".pl 9.8i\n.po 1.5i\n.ll 6i\n.ps 12\n.vs 14\n.ta 6iR\n\
               .de CH\n.  in 2i\n.  ll \\n[LL]u\n..\n\
               .SH\nINT. ROOM - DAY\t1\n.br\n.AC\nAction.\n.bp\n";
    let items = parse(src).unwrap();
    assert!(matches!(items[0], Item::Setting(Setting::PageLength(v)) if (v - 705.6).abs() < 0.01));
    assert!(matches!(items[5], Item::Setting(Setting::RightTab(Some(v))) if (v - 432.0).abs() < 0.01));
    assert!(items.contains(&Item::Element(ElementMacro::SceneHeading)));
    assert!(items.contains(&Item::Text("INT. ROOM - DAY\t1".into())));
    assert!(items.contains(&Item::Break));
    assert!(items.contains(&Item::Element(ElementMacro::Action)));
    assert_eq!(items.last(), Some(&Item::PageBreak));
}

#[test]
fn macro_body_contents_are_not_emitted_as_items() {
    let items = parse(".de CH\n.  in 2i\n..\n.AC\nX\n").unwrap();
    assert!(!items.iter().any(|i| matches!(i, Item::Setting(Setting::Indent(_)))));
}

#[test]
fn absolute_space_is_preserved() {
    let items = parse(".sp |8.5i\n").unwrap();
    assert_eq!(items[0], Item::Space(SpaceAmount { value: 612.0, unit: Unit::Absolute }));
}

#[test]
fn unknown_request_names_the_line() {
    let err = parse(".pl 9.8i\n.zz 1\n").unwrap_err();
    assert!(err.to_string().contains(".zz"), "{err}");
    assert!(err.to_string().contains("2"), "{err}");
}

#[test]
fn escapes_round_trip() {
    let items = parse("A\\\\B\n\\&.HELLO\n").unwrap();
    assert_eq!(items[0], Item::Text("A\\B".into()));
    assert_eq!(items[1], Item::Text(".HELLO".into()));
}
```

- [ ] **Step 2: Run to verify failure**
Run: `cargo test --lib domain::pdf::parse`
Expected: compile error.

- [ ] **Step 3: Implement parser**
One pass over `lines()`, 1-based line numbers. Length parsing: suffix `i`×72, `p`×1, `m`×12, none = points for settings; for `.sp`/`.ne` bare = `Unit::Lines`, `i`/`p` = `Points`, leading `|` = `Absolute`. Decode `\\` and `\&` in text; keep tabs. Ignore whitelisted: `.nr`, `.lt`, `.fam`, `.ft`, `.hy`, `.nh`, comments. Add `pub mod pdf;` to `src/domain/mod.rs`.

- [ ] **Step 4: Run to verify pass**
Run: `cargo test --lib domain::pdf::parse`
Expected: 5 passed.

- [ ] **Step 5: Commit**
```bash
git add src/domain/pdf src/domain/mod.rs
git commit -m "feat(pdf): parse the app's troff subset"
```

---

### Task 3: Wrapping, element layout, and pagination

**Files:**
- Create: `src/domain/pdf/paginate.rs`
- Modify: `src/domain/pdf/mod.rs`
- Test: inline tests in `paginate.rs`

**Interfaces:**
- Produces:
```rust
pub struct Segment { pub x_pt: f32, pub text: String }
pub struct PlacedLine { pub y_pt: f32, pub segments: Vec<Segment> } // y from page top, baseline
pub struct Page { pub number: usize, pub header: Option<Segment>, pub lines: Vec<PlacedLine> }
pub fn paginate(items: &[Item], metrics: &PageMetrics) -> Vec<Page>;
```
- Content top: page 1 = 0 (title uses `.sp`), page 2 = 44 pt, page ≥ 3 = 52 pt. Header rule: `number > 2` shows `number - 1` at `(metrics.text_right_pt() - text_width_pt(label), 30.0)`.
- Element indents/line lengths come from `PageMetrics`; spacing 14 pt before `.SH/.AC/.TL/.TR/.FI` unless at page top; `.bp` starts a new page.

- [ ] **Step 1: Write failing tests**

```rust
fn metrics() -> PageMetrics { PageMetrics::for_paper(Paper::Letter) }

#[test]
fn action_wraps_at_sixty_characters() {
    let words = "word ".repeat(20); // 100 chars
    let items = vec![Item::Element(ElementMacro::Action), Item::Text(words.trim().into())];
    let pages = paginate(&items, &metrics());
    let texts: Vec<_> = pages[0].lines.iter().flat_map(|l| l.segments.iter().map(|s| s.text.clone())).collect();
    assert!(texts.iter().all(|t| t.chars().count() <= 60), "{texts:?}");
    assert_eq!(texts.join(" "), "word ".repeat(20).trim());
}

#[test]
fn dialogue_uses_narrower_width() {
    let words = "word ".repeat(20);
    let items = vec![Item::Element(ElementMacro::Dialogue), Item::Text(words.trim().into())];
    let pages = paginate(&items, &metrics());
    let first = &pages[0].lines[0].segments[0];
    assert!((first.x_pt - 72.0).abs() < 0.01);
    assert!(first.text.chars().count() <= 45);
}

#[test]
fn long_word_overflows_instead_of_splitting() {
    let token = "x".repeat(80);
    let items = vec![Item::Element(ElementMacro::Action), Item::Text(token.clone())];
    let pages = paginate(&items, &metrics());
    assert_eq!(pages[0].lines[0].segments[0].text, token);
}

#[test]
fn elements_are_fourteen_points_apart() {
    let items = vec![Item::Element(ElementMacro::Action), Item::Text("A".into()),
                     Item::Break, Item::Element(ElementMacro::Action), Item::Text("B".into())];
    let pages = paginate(&items, &metrics());
    assert!((pages[0].lines[1].y_pt - pages[0].lines[0].y_pt - 14.0).abs() < 0.01);
}

#[test]
fn content_breaks_before_passing_page_length() {
    let mut items = vec![Item::Element(ElementMacro::Action)];
    for i in 0..120 { items.push(Item::Text(format!("line {i}"))); items.push(Item::Break); }
    let pages = paginate(&items, &metrics());
    assert!(pages.len() > 1);
    assert!(pages.iter().all(|p| p.lines.iter().all(|l| l.y_pt <= 705.6)));
}

#[test]
fn keep_two_moves_a_heading_to_the_next_page() {
    let mut items = vec![Item::Element(ElementMacro::Action)];
    for i in 0..48 { items.push(Item::Text(format!("line {i}"))); items.push(Item::Break); }
    items.push(Item::Keep(2));
    items.push(Item::Element(ElementMacro::SceneHeading));
    items.push(Item::Text("INT. END - DAY".into()));
    let pages = paginate(&items, &metrics());
    let last = pages.last().unwrap();
    assert!(last.lines.iter().any(|l| l.segments.iter().any(|s| s.text.contains("INT. END"))));
}
```

- [ ] **Step 2: Run to verify failure**
Run: `cargo test --lib domain::pdf::paginate`
Expected: compile error.

- [ ] **Step 3: Implement paginator**
Paragraph buffer → greedy wrap; `\t` splits a line into left and right segments placed at indent and `text_right - width(right)`; first page starts at 0 with no header; `.bp` and overflow advance the page and set header/top offset. Empty script yields one page.

- [ ] **Step 4: Run to verify pass**
Run: `cargo test --lib domain::pdf::paginate`
Expected: 6 passed.

- [ ] **Step 5: Commit**
```bash
git add src/domain/pdf/paginate.rs src/domain/pdf/mod.rs
git commit -m "feat(pdf): paginate screenplay elements and page headers"
```

---

### Task 4: Alignment, scene numbers, and the title page

**Files:**
- Modify: `src/domain/pdf/paginate.rs`
- Test: inline tests

**Interfaces:**
- Consumes the `PageMetrics` fields and `text_width_pt`.
- Produces: right-aligned segment x = `metrics.text_right_pt() - text_width_pt(text)`; centered x = `po + (ll - width)/2`; contact left at `po`.

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn scene_number_is_flush_right() {
    let items = vec![Item::Element(ElementMacro::SceneHeading), Item::Text("INT. ROOM - DAY\t1".into())];
    let pages = paginate(&items, &metrics());
    let segs = &pages[0].lines[0].segments;
    assert_eq!(segs.len(), 2);
    assert!((segs[1].x_pt - (540.0 - 7.2)).abs() < 0.01, "{:?}", segs);
    assert_eq!(segs[1].text, "1");
}

#[test]
fn transition_right_aligns_to_right_edge() {
    let items = vec![Item::Element(ElementMacro::TransitionRight), Item::Text("CUT TO:".into())];
    let pages = paginate(&items, &metrics());
    let seg = &pages[0].lines[0].segments[0];
    assert!((seg.x_pt - (540.0 - text_width_pt("CUT TO:"))).abs() < 0.01);
}

#[test]
fn title_and_author_are_centered() {
    let items = vec![
        Item::Space(SpaceAmount { value: 297.36, unit: Unit::Points }), // .sp 4.13i
        Item::Element(ElementMacro::TitleCenter), Item::Text("A NIGHT".into()),
    ];
    let pages = paginate(&items, &metrics());
    let line = &pages[0].lines[0];
    assert!((line.y_pt - 297.36).abs() < 0.01);
    let expected = 108.0 + (432.0 - text_width_pt("A NIGHT")) / 2.0;
    assert!((line.segments[0].x_pt - expected).abs() < 0.01);
}

#[test]
fn title_contact_uses_absolute_position() {
    let items = vec![Item::Space(SpaceAmount { value: 612.0, unit: Unit::Absolute }),
                     Item::Element(ElementMacro::ContactLeft), Item::Text("a@b.com".into())];
    let pages = paginate(&items, &metrics());
    assert!((pages[0].lines[0].y_pt - 612.0).abs() < 0.01);
    assert!((pages[0].lines[0].segments[0].x_pt - 108.0).abs() < 0.01);
}

#[test]
fn headers_skip_title_and_first_screenplay_page() {
    let mut items = vec![Item::Element(ElementMacro::Action)];
    for i in 0..120 { items.push(Item::Text(format!("line {i}"))); items.push(Item::Break); }
    let pages = paginate(&items, &metrics());
    assert!(pages.len() >= 4);
    assert!(pages[0].header.is_none());
    assert!(pages[1].header.is_none());
    assert_eq!(pages[2].header.as_ref().map(|s| s.text.as_str()), Some("2"));
    assert_eq!(pages[3].header.as_ref().map(|s| s.text.as_str()), Some("3"));
    assert!((pages[1].lines[0].y_pt - 44.0).abs() < 0.01);
    assert!((pages[2].lines[0].y_pt - 52.0).abs() < 0.01);
}
```

- [ ] **Step 2: Run to verify failure**
Run: `cargo test --lib domain::pdf::paginate`
Expected: new tests fail on x/y values.

- [ ] **Step 3: Implement**
Alignment carried per element; tab lines split into segments; absolute space sets `y` directly.

- [ ] **Step 4: Run to verify pass**
Run: `cargo test --lib domain::pdf::paginate`
Expected: all paginate tests pass.

- [ ] **Step 5: Commit**
```bash
git add src/domain/pdf/paginate.rs
git commit -m "feat(pdf): align transitions, scene numbers, and title page"
```

---

### Task 5: PDF writer and WinAnsi encoding

**Files:**
- Create: `src/domain/pdf/write.rs`
- Modify: `src/domain/pdf/mod.rs`, `Cargo.toml`
- Test: inline tests in `write.rs`

**Interfaces:**
- Produces: `write_pdf(pages: &[Page], metrics: &PageMetrics) -> Result<Vec<u8>>`; `render(troff, paper)` = parse → paginate → write.
- Adds dependency: `printpdf = "0.13"`.

- [ ] **Step 1: Spike the built-in font encoding**
Write a temporary `#[test]` that renders `"café — “quote”"`, saves it, and asserts with `lopdf` that extracted text contains `café` and `—`. Record whether `printpdf` accepts Unicode directly or expects code-point-per-byte. Remove the spike after the decision; the real tests below encode that decision.

- [ ] **Step 2: Write failing tests**

```rust
#[test]
fn pdf_has_expected_header_and_page_count() {
    let pages = vec![Page { number: 1, header: None, lines: vec![] },
                     Page { number: 2, header: None, lines: vec![] }];
    let bytes = write_pdf(&pages, &metrics()).unwrap();
    assert!(bytes.starts_with(b"%PDF-1."));
    let doc = lopdf::Document::load_mem(&bytes).unwrap();
    assert_eq!(doc.get_pages().len(), 2);
}

#[test]
fn text_is_extractable() {
    let pages = vec![Page { number: 1, header: None, lines: vec![PlacedLine {
        y_pt: 100.0,
        segments: vec![Segment { x_pt: 108.0, text: "INT. ROOM - DAY".into() }],
    }] }];
    let bytes = write_pdf(&pages, &metrics()).unwrap();
    let doc = lopdf::Document::load_mem(&bytes).unwrap();
    let text = doc.extract_text(&[1]).unwrap();
    assert!(text.contains("INT. ROOM - DAY"), "{text}");
}

#[test]
fn unsupported_characters_are_replaced() {
    let pages = vec![Page { number: 1, header: None, lines: vec![PlacedLine {
        y_pt: 100.0,
        segments: vec![Segment { x_pt: 108.0, text: "名前 😀".into() }],
    }] }];
    let bytes = write_pdf(&pages, &metrics()).unwrap();
    let doc = lopdf::Document::load_mem(&bytes).unwrap();
    let text = doc.extract_text(&[1]).unwrap();
    assert!(!text.contains('名'));
    assert!(!text.contains('😀'));
}
```

- [ ] **Step 3: Run to verify failure**
Run: `cargo test --lib domain::pdf::write`
Expected: compile error (`write_pdf` missing, `lopdf` missing).

- [ ] **Step 4: Implement writer**
Add `[dev-dependencies] lopdf = "0.3x"` (current version). One `PdfPage` per `Page` with `Pt` media size; for each segment set `SetFont { BuiltinFont::Courier, Pt(12) }`, `SetTextCursor { Point::new(Pt(x), Pt(page_height - y)) }`, `ShowText`. `to_winansi(&str) -> String` maps by the spike's contract, `?` fallback.

- [ ] **Step 5: Run to verify pass**
Run: `cargo test --lib domain::pdf`
Expected: all PDF unit tests pass.

- [ ] **Step 6: Commit**
```bash
git add Cargo.toml Cargo.lock src/domain/pdf/write.rs src/domain/pdf/mod.rs
git commit -m "feat(pdf): write PDF with built-in Courier and WinAnsi"
```

---

### Task 6: Wire into export and remove groff/Ghostscript

**Files:**
- Modify: `src/domain/export.rs`
- Modify: `src/ui/mod.rs:809,966`
- Modify: `src/app/mod.rs:1022`
- Modify: `README.md`
- Test: `tests/pdf_export.rs`

**Interfaces:**
- Consumes `domain::pdf::render(&str, Paper)`.
- Produces unchanged `export_pdf` signature and `ExportResult { troff_path, pdf_path }`.

- [ ] **Step 1: Write failing end-to-end test**

```rust
#[test]
fn export_writes_troff_and_pdf_without_external_tools() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("script.pdf");
    let script = Script { elements: vec![Element {
        kind: ElementKind::Action, text: "A room.".into(),
    }], ..Default::default() };
    let result = export_pdf(&script, &out).unwrap();
    assert!(result.troff_path.is_file());
    let bytes = std::fs::read(&result.pdf_path).unwrap();
    assert!(bytes.starts_with(b"%PDF-1."));
    let doc = lopdf::Document::load_mem(&bytes).unwrap();
    assert_eq!(doc.get_pages().len(), 2); // title + screenplay
}
```

- [ ] **Step 2: Run to verify failure**
Run: `cargo test --test pdf_export`
Expected: export fails with the current `groff not found` path.

- [ ] **Step 3: Replace export internals**
In `export_pdf`, replace the `CourierNewSetup` branch with:
```rust
let pdf = crate::domain::pdf::render(&troff, script.paper)?;
fs::write(out_pdf, pdf).with_context(|| format!("write {}", out_pdf.display()))?;
```
Delete `export_with_gropdf`, `export_with_courier_new`, `CourierNewSetup`, `command_available`, `find_groff_devps`, `courier_new_font_path`, `set_internalname`, `temp_font_dir`. Remove now-unused `Command`, `OsString`, `env`, `SystemTime` imports. Update UI/README copy to say export is built in.

- [ ] **Step 4: Run to verify pass**
Run: `cargo test`
Expected: all tests pass, including unchanged `render_troff` tests.

- [ ] **Step 5: Commit**
```bash
git add src/domain/export.rs src/ui/mod.rs src/app/mod.rs README.md tests/pdf_export.rs
git commit -m "feat: export PDF in-process, drop groff and Ghostscript"
```

---

### Task 7: Preamble contract test

**Files:**
- Modify: `tests/model_export.rs`
- Test: same file

**Interfaces:**
- Guards Task 1's metrics against changes to `push_preamble`.

- [ ] **Step 1: Write the test**

```rust
#[test]
fn preamble_macro_values_match_renderer_metrics() {
    let s = Script { paper: Paper::Letter, ..Default::default() };
    let t = render_troff(&s);
    for expected in [".  in 2i", ".  ll 4.5i", ".  in 1.5i", ".  ll 4i", ".  in 4i"] {
        assert!(t.contains(expected), "missing {expected}");
    }
    assert!(t.contains(".ta 6iR"));
    let m = PageMetrics::for_paper(Paper::Letter);
    assert!((m.character_indent_pt - 2.0 * 72.0).abs() < 0.01);
    assert!((m.dialogue_line_length_pt - 4.5 * 72.0).abs() < 0.01);
}
```

- [ ] **Step 2: Run to verify failure**
Run: `cargo test --test model_export preamble_macro_values_match_renderer_metrics`
Expected: FAIL until `PageMetrics` is imported.

- [ ] **Step 3: Import and run**
Add `use troff_script::domain::layout::PageMetrics;`; confirm it passes.

- [ ] **Step 4: Full verification**
Run: `cargo test` and `cargo build --release`
Expected: all pass; release binary builds.

- [ ] **Step 5: Commit**
```bash
git add tests/model_export.rs
git commit -m "test(pdf): pin renderer metrics to emitted preamble"
```

---

## Execution notes

- Tasks 1–2 are independent of 3–5; 3 depends on 1+2; 4 on 3; 5 on 3+4; 6 on 5; 7 on 1+6.
- Windows specifics: `Pt` coordinates avoid platform APIs entirely; no `Command`.
- Verify at the end by exporting a real script on Windows and opening the PDF, then compare page count and line breaks against a Linux build.
- Use `superpowers:using-git-worktrees` before starting if you want isolation.
