# troff-script

A fast, monochrome, keyboard-first screenplay editor for your terminal. Write your script using semantic blocks and export layout-accurate PDFs (alongside `.troff` source files) with zero external dependencies.

---

## Quick Start

### Install Prebuilt Binaries
No Rust toolchain required. Grab the latest release from the **Releases** page on GitHub or use the quick installers below:

**Windows (MSI setup installer):**
Download `troffscript-x86_64-pc-windows-msvc.msi` from the [latest release](https://github.com/daskas-welt/troff-script/releases/latest) and run it. The setup wizard installs `troffscript.exe`, adds it to your PATH, and appears in Add or Remove Programs for uninstalling and upgrades.

**macOS & Linux:**
```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/daskas-welt/troff-script/releases/latest/download/troffscript-installer.sh | sh
```

**Windows (PowerShell):**
```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/daskas-welt/troff-script/releases/latest/download/troffscript-installer.ps1 | iex"
```
*(Note: Binaries are unsigned. You may need to click **More info → Run anyway** on Windows or **Open Anyway** in macOS Privacy & Security settings.)*

### Run from Source
Requires a stable Rust toolchain and a UTF-8 terminal (minimum `60x16`):
```bash
cargo run -- [path/to/script.script.json]
```

---

## How It Works

* **Semantic Blocks:** Every block starts blank. Type directly into the centered canvas, press `Enter` to move to the next logical block, and press `Shift+Enter` for a line break.
* **Auto-Formatting:** Scene Headings, Subheaders, Characters, Transitions, and Shots automatically capitalize as you type.
* **Built-In PDF Export:** Exports to US Letter or A4 following standard industry formatting (Courier 12pt, 1.5" left margin, unnumbered title/first page) with no need for `groff` or Ghostscript.

---

## Keyboard Shortcuts

Press `Ctrl+P` at any time to open the **Command Palette** and search all available actions.

### Essential Controls

| Shortcut | Action |
| :--- | :--- |
| `Tab` / `Shift+Tab` | Cycle block type |
| `Alt+1` – `Alt+9` | Set block type directly |
| `Alt+Left` / `Alt+Right` | Set Transition Left / Right |
| `Ctrl+B` | Toggle outline view |
| `Ctrl+J` | Jump to scene or block |
| `?` or `F1` | Open help menu |

### File & Project Management

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+N` | New script |
| `Ctrl+O` | Open `.script.json` |
| `Ctrl+S` | Save script |
| `Ctrl+E` | Export PDF & `.troff` |
| `Ctrl+D` | Edit script & title page details |
| `Ctrl+Z` / `Ctrl+Y` | Undo / Redo |
| `Ctrl+Q` | Quit |

### Block Types (`Alt+1` to `Alt+9`)
1. Scene Heading
2. Subheader *(unnumbered mini-slugline)*
3. Action
4. Character
5. Parenthetical
6. Dialogue
7. Transition Left *(use for `FADE IN:`)*
8. Transition Right
9. Shot

---

## Good to Know

* **Spec vs. Shooting Mode:** Scripts start in spec mode (scene numbers off). Enable scene numbers anytime via `Ctrl+P` → **Toggle Scene Numbers**.
* **Terminal Friendly:** Runs in pure monochrome and respects `NO_COLOR` and `TERM=dumb`.
* **Current Scope (v1):** Built strictly for feature screenplays using keyboard navigation (no mouse support, Fountain import, dual dialogue, or spellcheck).
