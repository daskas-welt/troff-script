# About and Developer Views Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add two palette-opened overlay views — **About** (the application) and **Developer** (Andreas) — whose addresses open from the keyboard.

**Architecture:** Content lives as data in `src/app/content.rs` (`Page`, `Block`, `Link`). Each view is an `Overlay` variant holding `PageState { scroll, link, reveal }`. `src/app/mod.rs` handles keys and opens links through `AppState.open_url` (default `open::that`). `src/ui/mod.rs` has one shared renderer that pre-wraps lines so link positions are exact for scroll-into-view.

**Tech Stack:** Rust, ratatui 0.29 (`TestBackend`), crossterm, `open` 5.

**Spec:** `docs/superpowers/specs/2026-12-28-about-developer-views-design.md`

## Global Constraints

- Product name is `troffscript`; version always `env!("CARGO_PKG_VERSION")`, never a literal.
- Exact text comes from the spec's Behavior section, including these URLs:
  `https://troff.org/`, `https://www.linkedin.com/in/andreas-daskalopoulos-b65815425/`, `https://daskas-welt.github.io/`, `mailto:mcaibad2@gmail.com`.
- Monochrome-safe: selected link label bold (`t.strong()`), addresses and version dim (`t.muted()`), headings bold.
- No new key bindings; no change to Help, header, status row, file format, or export.
- Working tree carries unrelated uncommitted edits; do not commit.

## Review Focus

1. 60x16 minimum: both views render, wrap, and scroll without panicking or clipping the box title.
2. 80x24 Developer view: the Contact section starts below the fold; selecting Contact Andreas must scroll it into view, and `End` must reveal it.
3. A failed opener must close the view and keep the address copyable in the message box.
4. A terminal with no mail handler: Enter on Contact must surface the error, not crash or hang.
5. Long LinkedIn URL at 60 columns: hard-wraps inside the box instead of overflowing the border.

---

### Task 1: Content, state and palette commands

**Files:**
- Create: `src/app/content.rs`
- Modify: `src/app/state.rs`, `src/app/action.rs`, `src/app/mod.rs`, `Cargo.toml`

**Interfaces:**
- Produces: `content::{Link, Page, Block, ABOUT, DEVELOPER}`, `PageState { scroll: u16, link: usize, reveal: bool }` (Default), `Overlay::{About(PageState), Developer(PageState)}`, `Action::{About, Developer}`, `CommandId::{About, Developer}`, `AppState.open_url: fn(&str) -> Result<(), String>`.

- [x] **Step 1:** Write failing tests in `src/app/mod.rs` tests: palette lists About and Developer with labels; `dispatch_command` opens `Overlay::About` / `Overlay::Developer`; `Esc` closes both; `Tab` cycles Developer link 0→1→2→0 and `BackTab` 0→2; About `Tab` stays on link 0; scroll keys (`Down` +1, `PageDown` +8, `Up` −1, `PageUp` −8, `End` u16::MAX, `Home` 0).
- [x] **Step 2:** Run `cargo test --lib` — expect compile failure on missing variants/fields.
- [x] **Step 3:** Add `open = "5"` to `Cargo.toml`, `src/app/content.rs`, `PageState`, overlay variants, action/command entries, `open_about`/`open_developer`, `handle_page`, `open_url` default `open::that(...).map_err(|e| e.to_string())`.
- [x] **Step 4:** `cargo test --lib` — all pass.

### Task 2: Link opening and failures

**Files:** `src/app/mod.rs` (tests + `handle_page`)

- [x] **Step 1:** Failing tests with a thread-local recording `open_url`: Enter on Developer link 0 records the LinkedIn URL; after two Tabs, Enter records `mailto:mcaibad2@gmail.com`; Enter on About records `https://troff.org/`; a failing opener yields `Overlay::Message` with `is_error` and the address in its lines; view stays open on success.
- [x] **Step 2:** Run tests — fail. Implement Enter handling in `handle_page`; pass.

### Task 3: Rendering

**Files:** `src/ui/mod.rs` (+ tests)

- [x] **Step 1:** Failing UI tests: About at 80x24 shows description, troff sentence, address, credit, and `troffscript {VERSION}`; Developer at 80x24 shows name, Background, Technical focus, Beyond code; Developer with `link: 2, reveal: true` scrolls Contact Andreas + email into view and `scroll > 0`; Developer scrolled to end shows Contact links; selected link label is bold, unselected not; footer hint has `Tab link`, `Enter open`, `Esc close`; both views render at 60x16 with title visible.
- [x] **Step 2:** Run tests — fail. Implement `page_lines`, `draw_page`, draw arms, footer hints; pass.
- [x] **Step 3:** `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`; fix anything reported.
