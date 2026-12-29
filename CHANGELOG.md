# Changelog

## 0.1.1 - Windows MSI installer

Adds a Windows MSI installer alongside the existing archives and script installers.

- Download `troffscript-x86_64-pc-windows-msvc.msi` from the Releases page to install troffscript with a setup wizard.
- The MSI installs `troffscript.exe`, adds it to PATH, appears in Add or Remove Programs, and supports uninstalling and upgrades.

## 0.1.0 - A screenplay editor for the terminal

troffscript is a keyboard-first, monochrome screenplay editor that runs in the terminal. Write your script as semantic blocks and export a layout-accurate PDF with the built-in renderer, with the troff source saved alongside.

- Semantic screenplay blocks: Scene Heading, Subheader, Action, Character, Parenthetical, Dialogue, Transition Left/Right, and Shot.
- Smart Enter flow, Tab/Shift+Tab cycling, and Alt+1..9 direct type selection.
- Built-in PDF export for US Letter and A4 following the Screenplay.com basic screenplay format — no groff or Ghostscript required. Saves a `.troff` source file next to the PDF.
- Command palette (`Ctrl+P`), outline (`Ctrl+B`), scene/block jump (`Ctrl+J`), and in-app help (`?`/`F1`).
- Save/open `.script.json` files, undo/redo, script details for the title page, and a scene-number toggle for shooting scripts.
- Monochrome TUI that respects `NO_COLOR`/`TERM=dumb`, adapts down to 60x16 terminals, and restores the terminal on exit or panic.
- About and Developer pages, with the app version shown in the UI.
