# No automatic FADE IN — design

Date: 2026-12-10

## Intent

The exporter adds `FADE IN:` to the start of every script whose first block is
not `FADE IN`. The writer never typed that line, yet it appears in the PDF.
`FADE IN:` is the writer's choice: export exactly the blocks the writer wrote,
and leave adding `FADE IN:` to them.

## Goals

- A script exports with exactly the blocks it contains. Nothing is added at
  export.
- A writer's own `FADE IN:` (a Transition Left block) still prints at the left
  margin.
- The README describes the new behavior.

## Non-goals

- Seeding a `FADE IN:` block into new or existing scripts.
- Changing any other element's layout, the title page, or the page-number
  rules.
- Editing the writer's script files (`a_night_to_remember.script.json`,
  `src/sample.script.json`).

## Approaches considered

1. **Remove the export-time insert (chosen).** Delete the
   `if !starts_with_fade_in` branch in `render_troff` and its helper. A
   writer-authored `FADE IN:` keeps its existing path (`.FI`, left margin).
   It is the smallest change, and nothing else depends on the inserted line.
2. **Seed a `FADE IN:` block into new scripts** instead of inserting it at
   export. Rejected: the editor's rule is "Nothing is seeded into your script",
   and the writer is responsible for adding it.
3. **Keep the insert behind a setting.** Rejected: the writer is responsible
   either way, and a setting adds UI and file-format surface for a line the
   writer can type as one block.

## Behavior

- A script whose first block is a scene heading exports that scene heading as
  its first line. Previously `FADE IN:` came before it.
- A script whose first block is a Transition Left reading `FADE IN:` (any
  case, optional colon) exports as it does today: at the left margin, followed
  by the rest of the script.
- A `FADE IN:` block elsewhere in a script exports where the writer put it.
- New scripts (`Ctrl+N`) still start with one blank Scene Heading.

## Implementation

- `src/domain/export.rs`: remove the automatic insert in `render_troff` and
  the `starts_with_fade_in` helper. Keep the `.FI` macro and the
  `is_fade_in_text` check in `push_element`.
- `tests/model_export.rs`: replace `fade_in_is_inserted_before_the_first_element`
  with `fade_in_is_never_inserted`.
- `README.md` (Screenplay format): drop "(inserted automatically if missing)"
  and say the writer adds `FADE IN:` as a Transition Left block.

## Consequence

`a_night_to_remember.script.json` has no `FADE IN:` block, so its next export
starts with the scene heading. `src/sample.script.json` carries `FADE IN:` as
a real block and is unchanged.

## Tests

- Export: a script with no `FADE IN:` block renders no `FADE IN:` text.
- Export: a script whose first block is `FADE IN:` renders it exactly once,
  through `.FI`, before the first scene heading.
- The existing `transitions_support_left_and_right_alignment` still pins
  `.FI` followed by `FADE IN:`.
