# troff-script

A keyboard-first, monochrome TUI screenplay editor (Rust + Ratatui). Write semantic screenplay blocks; export layout-accurate PDF via Troff/groff.

## Requirements
- Rust toolchain (stable)
- UTF-8 terminal, minimum **60x16** (responsive; outline auto-hides on narrow widths)
- `groff` for PDF export (`sudo apt install groff`)
- `ghostscript` plus Courier New for exact font embedding (`sudo apt install ghostscript ttf-mscorefonts-installer`); falls back to groff Courier if unavailable

## Run
```bash
cargo run -- [path/to/script.script.json]
```

## CLI
```bash
troff-script --help
troff-script --version
troff-script path/to/file.script.json
```

## Interaction model
- **Write:** type in the centered screenplay canvas. `Enter` creates the next smart block. `Shift+Enter` inserts a line break.
- **Type:** `Tab` / `Shift+Tab` cycles element type. `Alt+1..8` sets type directly.
- **Command palette:** `Ctrl+P` shows all actions with key hints (primary discovery).
- **Navigate:** arrows, `PgUp/PgDn`, `Ctrl+J` jump, `Ctrl+B` outline.

## Keys
- `Ctrl+S` Save · `Ctrl+O` Open · `Ctrl+N` New · `Ctrl+E` Export PDF · `Ctrl+D` Script details
- `Ctrl+P` Command palette · `Ctrl+J` Jump · `Ctrl+B` Outline · `?`/`F1` Help · `Ctrl+Q` Quit
- `Ctrl+Z` Undo · `Ctrl+Y` Redo
- `Alt+1..8` Scene Heading/Subheader/Action/Character/Parenthetical/Dialogue/Transition Left/Transition Right
- `Alt+Left` / `Alt+Right` picks Transition Left/Right
- Subheaders are left-aligned mini-sluglines and do not receive scene numbers.

## Design notes
- Monochrome by default; respects `NO_COLOR` / `TERM=dumb`.
- No color-only status (`● unsaved`, `✓ saved`, `! error`).
- Generous spacing, centered writing column, overlay-driven flows (palette/jump/export/details/confirm/help).
- Terminal state restored on exit/panic (raw mode + alt screen + cursor).
- Non-blocking export worker with progress/error states.
- Unicode display-width cursor/wrapping; BiDi shaping depends on terminal emulator.

## Screenplay format
PDF export follows the standard layout described in Natasha Likimani's "Basics on format and starting to write your screenplay":
- US Letter 8.5x11, Courier 12pt, single-spaced.
- 1.5" left margin; 1" top, bottom, and right margins.
- The title page is unnumbered. The first screenplay page is unnumbered and begins with `FADE IN:` (inserted automatically if missing). Later pages are numbered in the top-right corner, 0.5" from the top.
- Indents: scene heading/subheader/action 0" (6" wide); character 2" (4" wide); dialogue 1" (3.5" wide, 1.5" right margin); parenthetical 1.5" (2.5" wide, 2" right margin); transition 4" (2" wide, right-aligned). `FADE IN:` stays at the left margin.
- A4 uses the same proportions.
- New scripts default to spec mode: scene numbers are off. Toggle them with `Ctrl+P` → **Toggle Scene Numbers** when preparing a shooting script. Existing scripts without the setting keep their scene numbers for backward compatibility.
- Scene numbers, transitions, and shot-like camera directions are shooting-script features. The editor supports transitions, but a spec script should omit them.

## Notes / limitations
- Semantic editor (not WYSIWYG). PDF is the layout-accurate output.
- Movie scripts only (v1). No Fountain, spellcheck, dual dialogue, revisions.
- No dedicated Shot element; write shots as Action. The 90-120 page length guideline is not enforced.
- Keyboard-first (no mouse in v1).
- Export requires `groff` installed on PATH. Courier New embedding uses Ghostscript when available; otherwise the PDF falls back to groff Courier.
