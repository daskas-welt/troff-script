# About and Developer views — design

Date: 2026-12-28

## Intent

Let a writer find out what troffscript is, and who made it, without leaving
the app. Two distinct views: **About** covers the application and **Developer**
covers its author.

## Goals

- Two overlays in the style of Help: centered monochrome box, scrollable,
  `Esc` closes, `Ctrl+Q` quits as everywhere else.
- About shows: what troffscript is, that its typesetting engine is troff
  (with `https://troff.org/`), a plain credit line "Developed by Andreas
  Daskalopoulos.", and the version stamp `troffscript {VERSION}`.
- Developer shows: the name as a heading, Background, Technical focus and
  Beyond code paragraphs, then a Contact section with three links: LinkedIn,
  developer website, email.
- Each view opens from its own command palette entry (`About`, `Developer`);
  no new key bindings and no change to Help.
- Addresses are shown in full and can be opened from the keyboard: `Tab` /
  `Shift+Tab` move the selected link (first selected on open), `Enter` opens
  it in the system default browser or mail program.

## Non-goals

- Renaming the product (it stays troffscript).
- A cross-link between the two views, or a separate key for the Developer
  view.
- Changing the header, status row, script file format, export output, or
  Help text.

## Constraints

- Monochrome by default: selection is bold, addresses and the version stamp
  are dim, headings are bold; no color-only state.
- Version always comes from `env!("CARGO_PKG_VERSION")`.
- Works at the 60x16 terminal minimum (scrolls; long URLs may wrap there).

## Approaches considered

1. **Read-only views, addresses as plain text.** Simplest, no dependency;
   rejected because troffscript is keyboard-first and the links would need a
   mouse or copy-paste to follow.
2. **Open from the keyboard (chosen).** Addresses remain visible in full for
   copying, and `Tab` + `Enter` open the selected one through the OS default
   handler via the `open` crate (5.4.5, MIT; `open::that(url)` is
   non-blocking and returns `io::Result`). The only new dependency.
3. **Reusing the generic message box.** Rejected: it does not scroll, so the
   text would be cut off at 80x24 with no way to reach the rest, and it has
   no headings or links.

## Behavior

- Command palette entries, listed after Help: **About**, **Developer**.
  Box titles are ` About ` and ` Developer `.
- Keys in either view: `↑↓` scroll by 1, `PgUp`/`PgDn` by 8, `Home`/`End`
  jump to start/end, `Tab`/`Shift+Tab` cycle the selection, `Enter` opens
  the selected link, `Esc` closes.
- Footer hint: `  ↑↓ scroll   PgUp/PgDn page   Tab link   Enter open   Esc close`.
- The view opens at the top. Moving the selection with `Tab`/`Shift+Tab`
  scrolls to keep the selected link (label and address) visible; manual
  scrolling is not snapped back. `End` reveals the bottom of the page.
- About has one link (`https://troff.org/`); Developer has three:
  - Visit LinkedIn — `https://www.linkedin.com/in/andreas-daskalopoulos-b65815425/`
  - Visit developer website — `https://daskas-welt.github.io/`
  - Contact Andreas — `mailto:mcaibad2@gmail.com` (shown as `mcaibad2@gmail.com`)
- Opening a link leaves the view open. If opening fails, the view closes and
  the existing message box shows the error, the address (so it can be copied
  by hand), and a next step.
- Opening a link never changes the script or its unsaved state.

## Implementation

- `Cargo.toml`: add `open = "5"`.
- `src/app/content.rs` (new): `Page`, `Block` (`Blank`, `Heading`, `Para`,
  `Link(Link)`, `Version`), `Link { label, address, target }`, and the
  `ABOUT` / `DEVELOPER` constants.
- `src/app/state.rs`: `PageState { scroll: u16, link: usize, reveal: bool }`,
  `Overlay::About(PageState)`, `Overlay::Developer(PageState)`, and
  `AppState.open_url: fn(&str) -> Result<(), String>` (default `open::that`)
  as the test seam.
- `src/app/action.rs`: `Action::{About, Developer}`,
  `CommandId::{About, Developer}`, palette items.
- `src/app/mod.rs`: palette dispatch, `open_about` / `open_developer`,
  shared `handle_page` key handler.
- `src/ui/mod.rs`: shared page renderer `draw_page` + `page_lines` (wraps to
  the box width itself so link line indices are exact; 90% height leaves the
  footer hint visible), About/Developer draw arms, footer hints.

## Consequences

One new dependency (`open`). No key binding, file format, or export change.
Existing tests are untouched; new tests cover content, palette dispatch, key
handling, opener targets and failures, scroll-into-view, selection styling,
and 60x16 rendering.
