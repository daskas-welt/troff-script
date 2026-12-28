# Show the version in the UI Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Show `troffscript 0.1.0` in the header, on the too-small screen, and under Notes in Help.

**Architecture:** One `VERSION` constant in `src/ui/mod.rs`, read from `env!("CARGO_PKG_VERSION")`. `draw_header` switches from a single styled string to a `Line` of spans so the version can be dimmed while the name stays bold. `draw_too_small` and `draw_help` each add the same string.

**Tech Stack:** Rust, Ratatui 0.29 (`Line`, `Span`, `TestBackend`).

**Spec:** `docs/superpowers/specs/2026-12-28-version-in-ui-design.md`

## Global Constraints

- Version text is always `env!("CARGO_PKG_VERSION")`, never a literal, in code and tests.
- Header text is exactly `  troffscript {VERSION}  ·  {name}{dirty}`; the name and file name are `t.strong()`, the version is `t.muted()`.
- Too-small title is exactly ` troffscript {VERSION} `.
- Help line is exactly `  troffscript {VERSION}` in `t.muted()`, last line of Notes.
- No change to the footer, status row, hint row, key bindings, or export output.
- The working tree carries unrelated uncommitted edits (including `src/ui/mod.rs`). Do not commit; leave the change for the maintainer to commit.

## Review Focus

1. 60x16 minimum: adding the version must not push the paper/terminal-size text off the header's right edge. Pinned by `header_shows_version_at_minimum_width`.
2. 60x16 with a long file path: the left side clips, the right side stays intact, nothing panics. Pinned by `header_shows_version_at_minimum_width`.
3. Help at 80x24: Notes sit below the fold; scrolling to the bottom must reveal the version. Pinned by `help_scroll_reveals_version_at_default_size`.
4. Help on a tall terminal: the version is visible without scrolling. Pinned by `help_notes_list_the_version`.
5. `NO_COLOR` / `TERM=dumb`: the version must still be distinguishable from the name. Both styles use only `Modifier`, and `Theme::detect()` is called inside `draw`, so `header_shows_version_beside_the_name` asserts the modifiers regardless of environment.

---

### Task 1: Header and too-small screen show the version

**Files:**
- Modify: `src/ui/mod.rs` (module top, `draw_too_small`, `draw_header`, test module)
- Test: `src/ui/mod.rs` (test module)

**Interfaces:**
- Consumes: nothing from earlier tasks.
- Produces: `const VERSION: &str` (module-private, `src/ui/mod.rs`), used by Task 2.

- [ ] **Step 1: Write the failing tests**

Add to the `tests` module. Each draws with `TestBackend` and `screen_text` like the existing tests.

```rust
#[test]
fn header_shows_version_beside_the_name() {
    let mut app = AppState::new();
    app.term_w = 80;
    app.term_h = 24;
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| draw(f, &mut app)).unwrap();

    let buffer = terminal.backend().buffer();
    let row: String = (0..80).map(|x| buffer.cell((x, 0)).unwrap().symbol()).collect();
    let name = row.find("troffscript").expect("name");
    let version = row.find(&format!("troffscript {}", env!("CARGO_PKG_VERSION"))).expect("version beside name");
    assert_eq!(version, name);
    assert!(buffer.cell((2, 0)).unwrap().modifier.contains(Modifier::BOLD), "name is bold");
    assert!(buffer.cell((13, 0)).unwrap().modifier.contains(Modifier::DIM), "version is dimmed");
}

#[test]
fn header_shows_version_at_minimum_width() {
    let mut app = AppState::new();
    app.term_w = 60;
    app.term_h = 16;
    app.path = Some(PathBuf::from("a/very/long/path/to/a_night_to_remember.script.json"));
    let backend = TestBackend::new(60, 16);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| draw(f, &mut app)).unwrap();

    let screen = screen_text(&mut terminal);
    let row = screen.lines().next().expect("header row");
    assert!(row.contains(&format!("troffscript {}", env!("CARGO_PKG_VERSION"))), "{row:?}");
    assert!(row.contains("60x16"), "right side pushed off: {row:?}");
}

#[test]
fn too_small_screen_title_shows_version() {
    let mut app = AppState::new();
    let backend = TestBackend::new(59, 15);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| draw(f, &mut app)).unwrap();

    let screen = screen_text(&mut terminal);
    assert!(screen.contains(&format!("troffscript {}", env!("CARGO_PKG_VERSION"))), "{screen}");
}
```

The test module's `use` line gains `ratatui::style::Modifier` and `std::path::PathBuf`.

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test --lib header_shows_version too_small_screen_title`
Expected: FAIL — the header and title do not contain the version yet.

- [ ] **Step 3: Add `VERSION` and update `draw_too_small` and `draw_header`**

Add at module top, after the `use` lines:

```rust
const VERSION: &str = env!("CARGO_PKG_VERSION");
```

`draw_too_small`: change the title to `format!(" troffscript {VERSION} ")`.

`draw_header`: replace the `left` string and its single-style `Paragraph` with a `Line` of four spans in order: `"  "` raw, `"troffscript"` strong, `format!(" {VERSION}")` muted, `format!("  ·  {name}{dirty}")` strong. Keep the layout, right-side text, and rule unchanged.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test --lib header_shows_version too_small_screen_title`
Expected: PASS (3 tests).

- [ ] **Step 5: Commit**

Skip per Global Constraints; leave uncommitted.

---

### Task 2: Help lists the version under Notes

**Files:**
- Modify: `src/ui/mod.rs` (`draw_help`, test module)

**Interfaces:**
- Consumes: `VERSION` from Task 1.
- Produces: nothing later tasks rely on.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn help_notes_list_the_version() {
    let mut app = AppState::new();
    app.overlay = Overlay::Help;

    let backend = TestBackend::new(80, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| draw(f, &mut app)).unwrap();

    let screen = screen_text(&mut terminal);
    let lines: Vec<&str> = screen.lines().collect();
    let notes = lines.iter().position(|l| l.contains("Notes")).expect("notes");
    let version = lines
        .iter()
        .position(|l| l.trim() == format!("troffscript {}", env!("CARGO_PKG_VERSION")))
        .expect("version line");
    assert!(version > notes, "version must follow Notes: {screen}");
}

#[test]
fn help_scroll_reveals_version_at_default_size() {
    let mut app = AppState::new();
    app.overlay = Overlay::Help;
    app.help_scroll = u16::MAX;

    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| draw(f, &mut app)).unwrap();

    let screen = screen_text(&mut terminal);
    assert!(
        screen.lines().any(|l| l.trim() == format!("troffscript {}", env!("CARGO_PKG_VERSION"))),
        "{screen}"
    );
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test --lib help_notes_list help_scroll_reveals_version`
Expected: FAIL — no line equals `troffscript {VERSION}`.

- [ ] **Step 3: Add the version line to `draw_help`**

Append to `lines`, after the `Terminal: UTF-8, min 60x16. NO_COLOR supported.` entry:

```rust
Line::from(Span::styled(format!("  troffscript {VERSION}"), t.muted())),
```

- [ ] **Step 4: Run the full test suite**

Run: `cargo test`
Expected: all tests pass, 0 failed.

- [ ] **Step 5: Lint and format**

Run: `cargo clippy --all-targets -- -D warnings` then `cargo fmt --check`
Expected: no warnings, no formatting diff. If `cargo fmt --check` reports the new code, run `cargo fmt` on `src/ui/mod.rs` only.

- [ ] **Step 6: Commit**

Skip per Global Constraints; leave uncommitted.
