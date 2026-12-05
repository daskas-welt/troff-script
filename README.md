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
- **Type:** `Tab` / `Shift+Tab` cycles element type. `Alt+1..6` sets type directly.
- **Command palette:** `Ctrl+P` shows all actions with key hints (primary discovery).
- **Navigate:** arrows, `PgUp/PgDn`, `Ctrl+J` jump, `Ctrl+B` outline.

## Keys
- `Ctrl+S` Save · `Ctrl+O` Open · `Ctrl+N` New · `Ctrl+E` Export PDF · `Ctrl+D` Script details
- `Ctrl+P` Command palette · `Ctrl+J` Jump · `Ctrl+B` Outline · `?`/`F1` Help · `Ctrl+Q` Quit
- `Ctrl+Z` Undo · `Ctrl+Y` Redo
- `Alt+1..6` Scene/Action/Character/Parenthetical/Dialogue/Transition

## Design notes
- Monochrome by default; respects `NO_COLOR` / `TERM=dumb`.
- No color-only status (`● unsaved`, `✓ saved`, `! error`).
- Generous spacing, centered writing column, overlay-driven flows (palette/jump/export/details/confirm/help).
- Terminal state restored on exit/panic (raw mode + alt screen + cursor).
- Non-blocking export worker with progress/error states.
- Unicode display-width cursor/wrapping; BiDi shaping depends on terminal emulator.

## Notes / limitations
- Semantic editor (not WYSIWYG). PDF is the layout-accurate output.
- Movie scripts only (v1). No Fountain, spellcheck, dual dialogue, revisions.
- Keyboard-first (no mouse in v1).
- Export requires `groff` installed on PATH. Courier New embedding uses Ghostscript when available; otherwise the PDF falls back to groff Courier.
