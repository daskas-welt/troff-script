# Element example ghosts — design

Date: 2026-12-09

## Intent

An empty screenplay block currently shows a generic label (`Write action...`,
`CHARACTER NAME`, `Dialogue...`). A beginner cannot see what the element should
look like, and an experienced writer starts from nothing. Show a realistic,
type-appropriate example in the empty block instead, so the writer can learn the
shape of the element and type over it immediately.

## Goals

- Every element type has a realistic example shown while the block is empty.
- The first typed character replaces the example; no extra keystroke is needed.
- Switching type on an empty block swaps the example.
- Existing text is never overwritten.
- The example is display only: it is never saved, exported, numbered, or counted.

## Non-goals

- An insert-element menu or picker.
- Multiple or rotating examples per type.
- Per-writer example libraries.
- Editable example text stored as block content.
- A visible "example" label or badge.

## Approaches considered

1. **Example as placeholder (chosen).** Paint the example when `text` is empty,
   exactly where the real text will appear. The first keystroke makes `text`
   non-empty, so the example disappears. No model or persistence change.
2. **Seeded draft.** Put the example in `text` with a draft flag, ignore it in
   save/export until edited. Literal editing, but needs a flag, filtering, and
   edge-case handling. Rejected because the writer wanted the example to vanish
   on typing.
3. **Plain seeded text.** Insert the example as ordinary content. Least code,
   but untouched examples save and export, and the script becomes dirty.
   Rejected.

## Behavior

- Empty block: show the example in muted italics.
- First printable character: example disappears, typed text becomes the block.
- Arrow keys, Backspace, and Delete while empty leave the example visible.
- Switching type on an empty block shows that type's example.
- Clearing a block brings the example back, matching existing placeholder
  behavior.
- An empty Transition Left is laid out like a right-aligned transition while
  the example is showing, so the list fits on one line. The narrow split layout
  applies only once real text exists.
- No label is added. The inline chip and status bar keep their current text.
- Jump list shows the example for empty blocks, as it already does for the old
  placeholder labels.

## Examples

| Type | Example |
|---|---|
| Scene Heading | `INT. COFFEE SHOP - DAY` |
| Subheader | `LATER` |
| Action | `HELEN (30s) — Tired eyes, ink-stained fingers, holding a folded paper ticket like a lifeline.` |
| Character | `HELEN` |
| Parenthetical | `(not looking up)` |
| Dialogue | `I thought you weren't coming.` |
| Transition Left | `FADE IN:, CUT TO:, DISSOLVE TO:, FADE OUT.` |
| Transition Right | `FADE IN:, CUT TO:, DISSOLVE TO:, FADE OUT.` |
| Shot | `CLOSE ON THE TICKET` |

The transition example is a comma-separated list of common transitions. It is
42 characters and fits on one line at the 60-column minimum.

The Action example carries the first-mention character introduction: name in
capitals, then a normal-case description. The Character example is only the
speaker cue. The selected Character block does not show a type chip; the cue
reads as just the name. Typed text may use any case, but uppercase element
kinds are normalized as the writer types and when a file opens.

## Implementation

- `ElementKind::placeholder` in `src/domain/model.rs` returns the examples above.
- `src/ui/mod.rs` renders `placeholder()` for empty blocks and in the Jump list.
- `README.md` documents the behavior under Interaction model.
- Page geometry follows <https://screenplay.com/pages/basic-screenplay-format>
  and its example page.

## Tests

- Model: every kind has a non-empty example that does not end in `...`.
- Model: both transition kinds list `CUT TO:`, `DISSOLVE TO:`, and `FADE OUT.`
  separated by commas.
- Model: the Character example is `HELEN`; the Action example carries the full
  first-mention introduction.
- Model: Shot is the ninth kind and normalizes to uppercase.
- App: typing and kind switches uppercase Scene Heading, Subheader, Character,
  Transition, and Shot text; Action keeps its case.
- Store: loading a file uppercases only the uppercase element kinds.
- UI: an empty transition block renders the comma-separated list.
- UI: an empty Transition Left keeps the list on one line at 60 columns.
- UI: an empty action block renders the action example, and typed text replaces
  it.
- UI: an empty Shot block renders its example and type.
- UI: a selected Character block shows no type chip; a selected Action does.
- Export: the preamble carries the source metrics and the `.ST` macro.
- Pagination: dialogue wraps at 3.5", parenthetical at 2.5", the cue starts at
  2.3", the first text line is at 1", and page headers read `2.`, `3.`, ...
