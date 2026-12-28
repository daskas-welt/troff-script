# Show the version in the UI — design

Date: 2026-12-28

## Intent

A running troffscript shows its name but not its version. The version is only
reachable by leaving the app (`troffscript --version`). Show it on the main
screen so a writer can tell at a glance which build is running — for a
screenshot or a bug report — and give it a documented home in Help.

## Goals

- The header shows the version beside the app name on every screen.
- The name stays the visual anchor: the version is dimmed, the name bold.
- Help lists the version under Notes.
- The version string has one source: `Cargo.toml`, read with
  `env!("CARGO_PKG_VERSION")`, the same value `--version` prints.

## Non-goals

- Writing the version into PDF metadata or the `.troff` source.
- An "About" command in the command palette.
- Any change to the footer, the status row, or the hint row.

## Approaches considered

1. **Header, beside the name (chosen).** `troffscript 0.1.0  ·  file ● unsaved`.
   Always visible, no keystroke, and the header already carries the name. It
   costs six columns; at the 60-column minimum a long file name clips six
   characters sooner than today, which is the same clipping behavior as now.
2. **Header, far right with paper and terminal size.** Groups the version with
   other environment facts, but the right block grows and squeezes the file
   name at narrow widths. Rejected for that.
3. **Help only.** Zero clutter, but invisible unless the writer opens Help.
   Kept as a complement to approach 1, not a replacement.

The footer was ruled out because its hint already overflows at 60 columns, and
the status row because it is reserved for transient messages.

## Behavior

- Header, left side: `  troffscript 0.1.0  ·  {file name}{dirty}`. `troffscript`
  and the file name are bold as today; `0.1.0` is dimmed.
- The "Terminal too small" screen titles its box ` troffscript 0.1.0 `.
- Help: a dimmed line `  troffscript 0.1.0` closes the Notes section.
- Help already scrolls at 80x24, so at that size the new line is below the
  fold until the writer scrolls. The header covers the at-a-glance case.

## Implementation

- `src/ui/mod.rs`: add `const VERSION: &str = env!("CARGO_PKG_VERSION");`.
  - `draw_header`: build the left line from spans so the version can be dimmed
    while the name stays bold.
  - `draw_too_small`: title the box with the name and version.
  - `draw_help`: append the version line to Notes.
- `src/ui/mod.rs` tests: the header shows the version at 80x24 and at 60x16,
  with the name bold and the version dimmed; the too-small screen shows it;
  Help shows it without scrolling on a tall terminal and after scrolling at
  80x24.

## Consequence

Tests reference `env!("CARGO_PKG_VERSION")` rather than a literal so a version
bump does not break them. No file format, key binding, or export output
changes.
