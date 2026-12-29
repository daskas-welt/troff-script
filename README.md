# troffscript

A keyboard-first, monochrome TUI screenplay editor (Rust + Ratatui). Write semantic screenplay blocks; export layout-accurate PDF with a built-in renderer (troff source saved alongside).

## Requirements
- Rust toolchain (stable)
- UTF-8 terminal, minimum **60x16** (responsive; outline auto-hides on narrow widths)
- PDF export is built in (no groff or Ghostscript needed)

## Install

Prebuilt binaries are published on the [Releases page](https://github.com/daskas-welt/troff-script/releases). No Rust toolchain is needed.

**Windows (PowerShell):**
```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/daskas-welt/troff-script/releases/latest/download/troffscript-installer.ps1 | iex"
```

**macOS / Linux:**
```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/daskas-welt/troff-script/releases/latest/download/troffscript-installer.sh | sh
```

Or download the `.msi` installer (Windows) or the `.zip` / `.tar.xz` archive for your platform manually from the Releases page; checksums are attached next to each file.

Binaries are unsigned. On Windows, SmartScreen may show "Unknown publisher" (choose **More info** → **Run anyway**). On macOS, manually downloaded archives may be blocked by Gatekeeper; choose **System Settings → Privacy & Security → Open Anyway**. The `curl` installer is not quarantined, so it usually launches without a prompt.

## Run from source
```bash
cargo run -- [path/to/script.script.json]
```

## CLI
```bash
troffscript --help
troffscript --version
troffscript path/to/file.script.json
```

## Interaction model
- **Write:** type in the centered screenplay canvas. `Enter` creates the next smart block. `Shift+Enter` inserts a line break.
- **Blank blocks:** every block starts empty. The selected block's type is shown in the left gutter; typing fills the block. Nothing is seeded into your script.
- **Type:** `Tab` / `Shift+Tab` cycles element type. `Alt+1..9` sets type directly.
- **Command palette:** `Ctrl+P` shows all actions with key hints (primary discovery).
- **Navigate:** arrows, `PgUp/PgDn`, `Ctrl+J` jump, `Ctrl+B` outline.

## Keys
- `Ctrl+S` Save · `Ctrl+O` Open · `Ctrl+N` New · `Ctrl+E` Export PDF · `Ctrl+D` Script details
- `Ctrl+P` Command palette · `Ctrl+J` Jump · `Ctrl+B` Outline · `?`/`F1` Help · `Ctrl+Q` Quit
- `Ctrl+Z` Undo · `Ctrl+Y` Redo
- `Alt+1..9` Scene Heading/Subheader/Action/Character/Parenthetical/Dialogue/Transition Left/Transition Right/Shot
- `Alt+Left` / `Alt+Right` picks Transition Left/Right
- Subheaders are left-aligned mini-sluglines and do not receive scene numbers.
- Scene Heading, Subheader, Character, Transition, and Shot blocks are set in capitals as you type and when a file is opened.

## Design notes
- Monochrome by default; respects `NO_COLOR` / `TERM=dumb`.
- No color-only status (`● unsaved`, `✓ saved`, `! error`).
- Generous spacing, centered writing column, overlay-driven flows (palette/jump/export/details/confirm/help).
- Terminal state restored on exit/panic (raw mode + alt screen + cursor).
- Non-blocking export worker with progress/error states.
- Unicode display-width cursor/wrapping; BiDi shaping depends on terminal emulator.

## Screenplay format
PDF export follows [Screenplay.com's Basic Screenplay Format](https://screenplay.com/pages/basic-screenplay-format) and its [example script page](https://cdn.shopify.com/s/files/1/0616/9765/4952/files/example-script-page.pdf?v=1666110128):
- US Letter 8.5x11, Courier 12pt, 12pt leading (6 lines per inch, single-spaced).
- 1.5" left margin; 1" top, bottom, and right margins.
- The title page is unnumbered. The first screenplay page is unnumbered. Later pages are numbered `2.`, `3.`, ... in the header, flush right at the 7.5" text edge. `FADE IN:` is not added for you: write it as your first block, with type Transition Left.
- Indents: scene heading/subheader/action 0" (6" wide); shot 0" (6" wide); character 2.3"; dialogue 1" (3.5" wide); parenthetical 1.5" (2.5" wide); transition right flush right at the 6" text edge; transition left 4" (with `FADE IN:` at the left margin).
- Character names are cues only, in capitals. Put a first-mention description in an Action line: `HELEN (30s) — Tired eyes, ink-stained fingers, holding a folded paper ticket like a lifeline.`
- A4 uses the same proportions.
- New scripts default to spec mode: scene numbers are off. Toggle them with `Ctrl+P` → **Toggle Scene Numbers** when preparing a shooting script. Existing scripts without the setting keep their scene numbers for backward compatibility.
- Scene numbers, transitions, and shots are shooting-script features. The editor supports all three; a spec script should omit transitions and camera shots.

## Notes / limitations
- Semantic editor (not WYSIWYG). PDF is the layout-accurate output.
- Movie scripts only (v1). No Fountain, spellcheck, dual dialogue, revisions.
- The 90-120 page length guideline is not enforced.
- Keyboard-first (no mouse in v1).
- PDF export is built in and renders with the built-in Courier font; no groff or Ghostscript install. A `.troff` source file is saved alongside.
