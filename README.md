# troff-script

A keyboard-first Mono TUI screenplay editor (Rust + Ratatui) that exports to PDF via Troff/groff.

## Features (MVP)
- Movie screenplay editor with element types: Scene Heading, Action, Character, Parenthetical, Dialogue, Transition
- Modeless editing (Q5=A): `Tab/Shift+Tab` cycles element type, `Alt+1..6` sets type, `Enter` inserts smart next element
- Native JSON format (`.script.json`) with autosave/recovery and recent-files tracking
- Title page + export form (US Letter / A4)
- PDF export via custom Troff macros + `groff -Tpdf`
- Mono TUI editor archetype with scene jump overlay, export form, confirm modals

## Run
```bash
cargo run -- [path/to/script.script.json]
```

## Keys
- `Ctrl+S` Save, `Ctrl+O` Open, `Ctrl+N` New, `Ctrl+E` Export PDF
- `Ctrl+F` / `/` (in dialogs) Jump, `Ctrl+G` Goto, `Ctrl+L` Toggle scenes, `Ctrl+Q` Quit, `?`/`F1` Help
- `Tab/Shift+Tab` Cycle element type, `Alt+1..6` Set element type
- `Enter` New element (smart next), arrows/Home/End/PgUp/PgDn navigate

## PDF dependency
Requires `groff` installed:
```bash
sudo apt install groff
```

## Notes
- Terminal editor is semantic (not WYSIWYG). PDF is the layout-accurate output.
- v1 scope: movie scripts only; no Fountain/spellcheck/dual dialogue/revisions.
