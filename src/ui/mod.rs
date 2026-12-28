pub mod theme;

use crate::app::action::{command_items, CommandItem};
use crate::app::content;
use crate::app::state::*;
use crate::domain::model::{is_fade_in_text, ElementKind, Paper};
use crate::support::width::{
    char_count, display_col_at_char, display_width, truncate_to_width_ellipsis, wrap_by_width,
};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;
use theme::Theme;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn draw(f: &mut Frame, app: &mut AppState) {
    let t = Theme::detect();
    let area = f.area();
    if area.width < 60 || area.height < 16 {
        draw_too_small(f, area, &t);
        return;
    }

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(5),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(area);
    let header = root[0];
    let main = root[1];
    let status = root[2];
    let hint = root[3];
    let footer = root[4];

    draw_header(f, app, header, &t);

    let show_outline = app.outline_open && area.width >= 100;
    if show_outline {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(25), Constraint::Percentage(75)])
            .split(main);
        draw_outline(f, app, cols[0], &t);
        draw_editor(f, app, cols[1], &t);
    } else {
        draw_editor(f, app, main, &t);
    }

    draw_status(f, app, status, &t);
    draw_hint(f, app, hint, &t);
    draw_footer(f, app, footer, &t);

    if let Overlay::About(p) = &mut app.overlay {
        draw_page(f, &content::ABOUT, p, &t);
        return;
    }
    if let Overlay::Developer(p) = &mut app.overlay {
        draw_page(f, &content::DEVELOPER, p, &t);
        return;
    }
    if matches!(&app.overlay, Overlay::Help) {
        draw_help(f, app, &t);
    } else {
        match &app.overlay {
            Overlay::None => {}
            Overlay::CommandPalette(p) => draw_palette(f, app, p, &t),
            Overlay::Jump(j) => draw_jump(f, app, j, &t),
            Overlay::Details(d) => draw_details(f, d, &t),
            Overlay::Export(e) => draw_export(f, e, &t),
            Overlay::FilePicker(p) => draw_picker(f, p, &t),
            Overlay::Confirm(c) => draw_confirm(f, c, &t),
            Overlay::Help => {}
            Overlay::About(_) | Overlay::Developer(_) => {}
            Overlay::Message(m) => draw_message(f, m, &t),
        }
    }

    // narrow outline overlay
    if app.outline_open
        && area.width < 100
        && matches!(app.overlay, Overlay::None)
        && app.focus == Focus::Outline
    {
        let panel = centered(area, 70, 70);
        f.render_widget(Clear, panel);
        draw_outline(f, app, panel, &t);
    }
}

fn centered(area: Rect, pct_x: u16, pct_y: u16) -> Rect {
    let v = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - pct_y) / 2),
            Constraint::Percentage(pct_y),
            Constraint::Percentage((100 - pct_y) / 2),
        ])
        .split(area);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - pct_x) / 2),
            Constraint::Percentage(pct_x),
            Constraint::Percentage((100 - pct_x) / 2),
        ])
        .split(v[1])[1]
}

fn draw_too_small(f: &mut Frame, area: Rect, t: &Theme) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(t.border())
        .title(format!(" troffscript {VERSION} "));
    let inner = block.inner(area);
    f.render_widget(block, area);
    let msg = vec![
        Line::from(""),
        Line::from(Span::styled("Terminal too small", t.strong())),
        Line::from(""),
        Line::from(format!(
            "Current: {}x{}    Required: 60x16",
            area.width, area.height
        )),
        Line::from(""),
        Line::from(Span::styled("Resize the terminal to continue.", t.muted())),
        Line::from(Span::styled("Ctrl+Q quits.", t.muted())),
    ];
    f.render_widget(Paragraph::new(msg).alignment(Alignment::Center), inner);
}

fn draw_header(f: &mut Frame, app: &AppState, area: Rect, t: &Theme) {
    let name = app
        .path
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "untitled.script.json".into());
    let dirty = if app.dirty {
        " ● unsaved"
    } else {
        " ✓ saved"
    };
    let left = Line::from(vec![
        Span::raw("  "),
        Span::styled("troffscript", t.strong()),
        Span::styled(format!(" {VERSION}"), t.muted()),
        Span::styled(format!("  ·  {name}{dirty}"), t.strong()),
    ]);
    let right = format!(
        "{}  {}x{}  ",
        app.script.paper.label(),
        app.term_w,
        app.term_h
    );
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(1)])
        .split(area);
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(10),
            Constraint::Length(right.len() as u16 + 2),
        ])
        .split(rows[0]);
    f.render_widget(Paragraph::new(left), cols[0]);
    f.render_widget(
        Paragraph::new(right)
            .style(t.muted())
            .alignment(Alignment::Right),
        cols[1],
    );
    let rule = "─".repeat(area.width as usize);
    f.render_widget(Paragraph::new(rule).style(t.muted()), rows[1]);
}

fn draw_outline(f: &mut Frame, app: &AppState, area: Rect, t: &Theme) {
    let focused = app.focus == Focus::Outline && matches!(app.overlay, Overlay::None);
    let title = if focused { " OUTLINE " } else { " Outline " };
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(if focused {
            t.border_focus()
        } else {
            t.border()
        })
        .title(Span::styled(
            title,
            if focused { t.strong() } else { t.muted() },
        ));
    let inner = block.inner(area);
    f.render_widget(block, area);
    let scenes: Vec<(usize, String)> = app
        .script
        .elements
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind == ElementKind::SceneHeading)
        .map(|(i, e)| {
            let mut s = e.text.trim().replace('\n', " ");
            if s.is_empty() {
                s = "(untitled scene)".into();
            }
            (i, s)
        })
        .collect();
    if scenes.is_empty() {
        let msg = vec![
            Line::from(""),
            Line::from(Span::styled("  No scenes yet.", t.muted())),
            Line::from(""),
            Line::from(Span::styled("  Add a Scene Heading", t.muted())),
            Line::from(Span::styled("  (Alt+1 or Tab to type).", t.muted())),
        ];
        f.render_widget(Paragraph::new(msg).wrap(Wrap { trim: false }), inner);
        return;
    }
    let items: Vec<ListItem> = scenes
        .iter()
        .enumerate()
        .map(|(n, (idx, text))| {
            let selected = *idx == app.selected
                || (app.selected > *idx
                    && scenes
                        .get(n + 1)
                        .map(|(ni, _)| app.selected < *ni)
                        .unwrap_or(true)
                    && app.script.elements[app.selected].kind != ElementKind::SceneHeading);
            let current = *idx == app.selected;
            let marker = if current {
                "▸ "
            } else if selected {
                "• "
            } else {
                "  "
            };
            let label = truncate_to_width_ellipsis(text, inner.width.saturating_sub(6) as usize);
            let style = if current {
                t.strong()
            } else if selected {
                t.fg()
            } else {
                t.muted()
            };
            ListItem::new(Line::from(Span::styled(format!("{marker}{label}"), style)))
        })
        .collect();
    f.render_widget(List::new(items), inner);
}

fn layout_for(kind: ElementKind, content_w: usize) -> (usize, usize, bool) {
    let w = content_w.saturating_sub(10);
    match kind {
        ElementKind::SceneHeading | ElementKind::Subheader | ElementKind::Shot => (0, w, true),
        ElementKind::Action => (0, w, false),
        ElementKind::Character => ((w * 38 / 100).max(6), (w * 62 / 100).max(10), true),
        ElementKind::Parenthetical => ((w * 25 / 100).max(6), (w * 42 / 100).max(10), false),
        ElementKind::Dialogue => ((w * 17 / 100).max(4), (w * 58 / 100).max(10), false),
        ElementKind::TransitionLeft | ElementKind::TransitionRight => {
            (0, w.saturating_sub(2), true)
        }
    }
}

fn draw_editor(f: &mut Frame, app: &mut AppState, area: Rect, t: &Theme) {
    let focused = app.focus == Focus::Editor
        && matches!(
            app.overlay,
            Overlay::None
                | Overlay::CommandPalette(_)
                | Overlay::Jump(_)
                | Overlay::Details(_)
                | Overlay::Export(_)
                | Overlay::FilePicker(_)
                | Overlay::Confirm(_)
                | Overlay::Help
                | Overlay::Message(_)
        );
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(if focused && matches!(app.overlay, Overlay::None) {
            t.border_focus()
        } else {
            t.border()
        })
        .title(Span::styled(
            " SCREENPLAY ",
            if focused && matches!(app.overlay, Overlay::None) {
                t.strong()
            } else {
                t.muted()
            },
        ));
    let inner = block.inner(area);
    f.render_widget(block, area);

    // center content column
    let max_col: u16 = 96;
    let col_w = inner.width.min(max_col);
    let left_pad = (inner.width.saturating_sub(col_w)) / 2;
    let content = Rect {
        x: inner.x + left_pad,
        y: inner.y,
        width: col_w,
        height: inner.height,
    };

    // A fixed left gutter holds the selected block's type label, so the type is
    // always visible without shifting screenplay text out of its format column.
    let marker_w = 2usize;
    let label_w = 16usize;
    let prefix_w = marker_w + label_w + 1;
    let script_w = (content.width as usize).saturating_sub(prefix_w).max(1);

    let mut lines: Vec<Line> = Vec::new();
    let mut cursor_pos: Option<(u16, u16)> = None;
    let mut scene_no = 0usize;

    for (idx, el) in app.script.elements.iter().enumerate() {
        let is_scene_heading = el.kind == ElementKind::SceneHeading;
        if is_scene_heading {
            scene_no += 1;
        }
        let transition_right = el.kind == ElementKind::TransitionRight
            || (el.kind == ElementKind::TransitionLeft && el.text.is_empty());
        let (mut indent, mut max_w, caps) = layout_for(el.kind, script_w);
        if el.kind == ElementKind::TransitionLeft
            && !el.text.is_empty()
            && !is_fade_in_text(&el.text)
        {
            let w = script_w.saturating_sub(10);
            indent = (w * 67 / 100).max(6);
            max_w = (w * 33 / 100).max(10);
        }
        let raw = if caps {
            el.text.to_uppercase()
        } else {
            el.text.clone()
        };
        let wrapped = wrap_by_width(&raw, max_w.max(8));
        let is_sel = idx == app.selected;

        // Dialogue and parentheticals sit directly under their cue or preceding
        // line (no blank line before), matching the formatted page.
        let blank_before =
            idx > 0 && el.kind != ElementKind::Dialogue && el.kind != ElementKind::Parenthetical;
        if blank_before {
            lines.push(Line::from(""));
        }

        let mut last_text_gap = 0usize;
        for (wi, wline) in wrapped.iter().enumerate() {
            let mut spans: Vec<Span> = Vec::new();
            let marker = if is_sel && wi == 0 { "▸ " } else { "  " };
            spans.push(Span::styled(
                marker.to_string(),
                if is_sel { t.strong() } else { t.muted() },
            ));
            let label = if is_sel && wi == 0 {
                let name = el.kind.label().to_lowercase();
                let pad = label_w.saturating_sub(name.chars().count());
                format!("{}{name}", " ".repeat(pad))
            } else {
                " ".repeat(label_w)
            };
            spans.push(Span::styled(label, t.muted()));
            spans.push(Span::raw(" "));
            let pad = " ".repeat(indent);
            spans.push(Span::raw(pad.clone()));
            let text_gap = if transition_right {
                let used = indent + display_width(wline);
                script_w.saturating_sub(used).max(1)
            } else {
                0
            };
            last_text_gap = text_gap;
            if text_gap > 0 {
                spans.push(Span::raw(" ".repeat(text_gap)));
            }
            let style = if is_sel { t.strong() } else { t.fg() };
            spans.push(Span::styled(wline.clone(), style));
            if app.script.scene_numbers && is_scene_heading && wi == 0 {
                let number = scene_no.to_string();
                let used = indent + display_width(wline);
                let gap = script_w
                    .saturating_sub(used + display_width(&number))
                    .max(1);
                spans.push(Span::raw(" ".repeat(gap)));
                spans.push(Span::styled(
                    number,
                    if is_sel { t.strong() } else { t.fg() },
                ));
            }
            if is_sel {
                let line_index = lines.len();
                let before_chars: usize = if wi == 0 {
                    0
                } else {
                    wrapped
                        .iter()
                        .take(wi)
                        .map(|s| char_count(s))
                        .sum::<usize>()
                        + wi
                };
                let line_len_chars = char_count(wline);
                let cur = app.cursor.min(char_count(&raw));
                if cur >= before_chars && cur <= before_chars + line_len_chars {
                    let col_in_line = cur - before_chars;
                    let col_w = display_col_at_char(wline, col_in_line);
                    let x = prefix_w + indent + text_gap + col_w;
                    cursor_pos = Some((x as u16, line_index as u16));
                } else if wi == wrapped.len() - 1 && cursor_pos.is_none() {
                    let col_in_line = line_len_chars.min(cur.saturating_sub(before_chars));
                    let col_w = display_col_at_char(wline, col_in_line);
                    cursor_pos = Some((
                        (prefix_w + indent + text_gap + col_w) as u16,
                        line_index as u16,
                    ));
                }
            }
            lines.push(Line::from(spans));
        }
        if is_sel && cursor_pos.is_none() {
            cursor_pos = Some((
                (prefix_w + indent + last_text_gap) as u16,
                lines.len().saturating_sub(1) as u16,
            ));
        }
    }

    let visible_h = content.height as usize;
    let cursor_y = cursor_pos.map(|(_, y)| y as usize).unwrap_or(0);
    let mut scroll = app.scroll;
    if cursor_y < scroll {
        scroll = cursor_y;
    }
    if visible_h > 0 && cursor_y >= scroll + visible_h {
        scroll = cursor_y + 1 - visible_h;
    }
    app.scroll = scroll;

    f.render_widget(Paragraph::new(lines).scroll((scroll as u16, 0)), content);
    if let Some((cx, cy)) = cursor_pos {
        if cy >= scroll as u16 && cy < scroll as u16 + content.height {
            let x = content.x + cx.min(content.width.saturating_sub(1));
            let y = content.y + (cy - scroll as u16);
            f.set_cursor_position((x, y));
        }
    }
}

fn draw_status(f: &mut Frame, app: &AppState, area: Rect, t: &Theme) {
    let el = &app.script.elements[app.selected];
    let scene_no = app.script.elements[..=app.selected]
        .iter()
        .filter(|e| e.kind == ElementKind::SceneHeading)
        .count()
        .max(1);
    let scene_total = app.script.scene_indices().len().max(1);
    let dirty = if app.dirty {
        "● unsaved"
    } else {
        "✓ saved"
    };
    let left = format!(
        "  {dirty}   {}   scene {scene_no}/{scene_total}   block {}/{}",
        el.kind.label().to_lowercase(),
        app.selected + 1,
        app.script.elements.len()
    );
    let right_col = (display_width(&app.status) + 2)
        .min(area.width.saturating_sub(10) as usize)
        .max(10) as u16;
    let left_col = area.width.saturating_sub(right_col);
    let left_text = truncate_to_width_ellipsis(&left, left_col as usize);
    let right_text = truncate_to_width_ellipsis(&app.status, right_col.saturating_sub(2) as usize);
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(10), Constraint::Length(right_col)])
        .split(area);
    f.render_widget(Paragraph::new(left_text).style(t.muted()), cols[0]);
    f.render_widget(
        Paragraph::new(format!("{right_text}  "))
            .style(t.muted())
            .alignment(Alignment::Right),
        cols[1],
    );
}

fn draw_hint(f: &mut Frame, app: &AppState, area: Rect, t: &Theme) {
    if !matches!(app.overlay, Overlay::None) || app.focus != Focus::Editor {
        return;
    }
    let el = &app.script.elements[app.selected];
    let text = format!("  › {}", el.kind.purpose_hint());
    f.render_widget(Paragraph::new(text).style(t.muted()), area);
}

fn draw_footer(f: &mut Frame, app: &AppState, area: Rect, t: &Theme) {
    let hint = match &app.overlay {
        Overlay::CommandPalette(_) => "  Type to filter   ↑↓ select   Enter run   Esc close",
        Overlay::Jump(_) => "  Type to filter   ↑↓ select   Enter jump   Esc close",
        Overlay::Details(_) => "  Tab next field   Enter select/save   Esc close",
        Overlay::Export(e) => {
            if e.busy {
                "  Exporting… please wait"
            } else {
                "  Tab next   Enter select/export   Esc close"
            }
        }
        Overlay::FilePicker(_) => {
            "  Type name or select   ↑↓ move   Enter open/select   Esc cancel"
        }
        Overlay::Confirm(c) => match c.kind {
            ConfirmKind::SaveBefore(_) => "  S/Enter save   D discard   C/Esc cancel",
            ConfirmKind::Overwrite => "  Y/Enter overwrite   N/Esc cancel",
        },
        Overlay::Help => "  ↑↓ scroll   PgUp/PgDn page   Enter/Esc close",
        Overlay::About(_) | Overlay::Developer(_) => {
            "  ↑↓ scroll   PgUp/PgDn page   Tab link   Enter open   Esc close"
        }
        Overlay::Message(_) => "  Enter/Esc close",
        Overlay::None => {
            if app.focus == Focus::Outline {
                "  ↑↓ select scene   Enter go   Esc editor   Ctrl+P commands"
            } else {
                "  Tab next type  Shift+Tab prev  Enter new block  Ctrl+P commands  ? help"
            }
        }
    };
    f.render_widget(Paragraph::new(hint).style(t.muted()), area);
}

fn overlay_block<'a>(title: &'a str, t: &Theme) -> Block<'a> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(t.border_focus())
        .title(Span::styled(format!(" {title} "), t.strong()))
}

fn draw_palette(f: &mut Frame, _app: &AppState, p: &PaletteState, t: &Theme) {
    let area = centered(f.area(), 70, 60);
    f.render_widget(Clear, area);
    let block = overlay_block("Commands", t);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(inner);
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("  › ", t.muted()),
            Span::raw(p.query.value.clone()),
        ])),
        rows[0],
    );
    f.render_widget(
        Paragraph::new("  ".to_string() + &"─".repeat(rows[1].width.saturating_sub(4) as usize))
            .style(t.muted()),
        rows[1],
    );
    let q = p.query.value.to_lowercase();
    let items: Vec<CommandItem> = command_items()
        .into_iter()
        .filter(|c| {
            q.is_empty()
                || c.label.to_lowercase().contains(&q)
                || c.keywords.to_lowercase().contains(&q)
                || c.hint.to_lowercase().contains(&q)
        })
        .collect();
    let list: Vec<ListItem> = if items.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            "  No matching commands.",
            t.muted(),
        )))]
    } else {
        items
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let sel = i == p.selected;
                let prefix = if sel { " ▸ " } else { "   " };
                let mut line = format!("{prefix}{:<28}", c.label);
                line.push_str(c.hint);
                ListItem::new(Line::from(Span::styled(
                    line,
                    if sel { t.strong() } else { t.muted() },
                )))
            })
            .collect()
    };
    f.render_widget(List::new(list), rows[2]);
}

fn draw_jump(f: &mut Frame, app: &AppState, j: &JumpState, t: &Theme) {
    let area = centered(f.area(), 75, 65);
    f.render_widget(Clear, area);
    let block = overlay_block("Jump to scene / block", t);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(inner);
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("  Filter: ", t.muted()),
            Span::raw(j.query.value.clone()),
        ])),
        rows[0],
    );
    f.render_widget(
        Paragraph::new("  Type to search scenes and blocks.").style(t.muted()),
        rows[1],
    );
    let q = j.query.value.to_lowercase();
    let matches: Vec<(usize, &crate::domain::model::Element)> = app
        .script
        .elements
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            let hay = format!("{} {}", e.kind.label(), e.text).to_lowercase();
            q.is_empty() || hay.contains(&q)
        })
        .collect();
    let items: Vec<ListItem> = if matches.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            "  No matches.",
            t.muted(),
        )))]
    } else {
        matches
            .iter()
            .enumerate()
            .map(|(i, (idx, el))| {
                let sel = i == j.selected;
                let prefix = if sel { " ▸ " } else { "   " };
                let text = truncate_to_width_ellipsis(
                    &el.text.trim().replace('\n', " "),
                    area.width.saturating_sub(28) as usize,
                );
                let line = format!("{prefix}{:>3}  {:<14} {}", idx + 1, el.kind.label(), text);
                ListItem::new(Line::from(Span::styled(
                    line,
                    if sel { t.strong() } else { t.muted() },
                )))
            })
            .collect()
    };
    f.render_widget(List::new(items), rows[2]);
    f.render_widget(
        Paragraph::new(format!("  {} matches", matches.len())).style(t.muted()),
        rows[3],
    );
}

fn draw_details(f: &mut Frame, d: &DetailsState, t: &Theme) {
    let area = centered(f.area(), 70, 80);
    f.render_widget(Clear, area);
    let block = overlay_block("Script details", t);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(inner);
    let field = |label: &str, val: &str, active: bool| {
        Line::from(vec![
            Span::styled(format!("  {label:<12} "), t.muted()),
            Span::styled(val.to_string(), if active { t.strong() } else { t.fg() }),
        ])
    };
    f.render_widget(
        Paragraph::new(field(
            "Title",
            &d.title.value,
            d.field == DetailsField::Title,
        )),
        rows[0],
    );
    f.render_widget(
        Paragraph::new(field(
            "Written by",
            &d.written_by.value,
            d.field == DetailsField::WrittenBy,
        )),
        rows[1],
    );
    f.render_widget(
        Paragraph::new(field(
            "Author",
            &d.author.value,
            d.field == DetailsField::Author,
        )),
        rows[2],
    );
    f.render_widget(
        Paragraph::new(field(
            "Contact 1",
            &d.contact1.value,
            d.field == DetailsField::Contact1,
        )),
        rows[3],
    );
    f.render_widget(
        Paragraph::new(field(
            "Contact 2",
            &d.contact2.value,
            d.field == DetailsField::Contact2,
        )),
        rows[4],
    );
    let paper = match d.paper {
        Paper::Letter => "US Letter (selected)   A4",
        Paper::A4 => "US Letter   A4 (selected)",
    };
    f.render_widget(
        Paragraph::new(field("Paper", paper, d.field == DetailsField::Paper)),
        rows[6],
    );
    let buttons = Line::from(vec![
        Span::raw("                "),
        Span::styled(
            "[ Save ]",
            if d.field == DetailsField::Save {
                t.strong()
            } else {
                t.muted()
            },
        ),
        Span::raw("   "),
        Span::styled(
            "[ Cancel ]",
            if d.field == DetailsField::Cancel {
                t.strong()
            } else {
                t.muted()
            },
        ),
    ]);
    f.render_widget(Paragraph::new(buttons), rows[7]);
    f.render_widget(
        Paragraph::new("  Used by title page and PDF export.").style(t.muted()),
        rows[8],
    );
}

fn draw_export(f: &mut Frame, e: &ExportState, t: &Theme) {
    let area = centered(f.area(), 72, 50);
    f.render_widget(Clear, area);
    let block = overlay_block("Export PDF", t);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(inner);
    let field = |label: &str, val: &str, active: bool| {
        Line::from(vec![
            Span::styled(format!("  {label:<12} "), t.muted()),
            Span::styled(val.to_string(), if active { t.strong() } else { t.fg() }),
        ])
    };
    f.render_widget(
        Paragraph::new(field(
            "Output",
            &e.output.value,
            e.field == ExportField::Output,
        )),
        rows[0],
    );
    let paper = match e.paper {
        Paper::Letter => "US Letter (selected)   A4",
        Paper::A4 => "US Letter   A4 (selected)",
    };
    f.render_widget(
        Paragraph::new(field("Paper", paper, e.field == ExportField::Paper)),
        rows[1],
    );
    let buttons = Line::from(vec![
        Span::raw("                "),
        Span::styled(
            if e.busy {
                "[ Exporting… ]"
            } else {
                "[ Export ]"
            },
            if e.field == ExportField::Export {
                t.strong()
            } else {
                t.muted()
            },
        ),
        Span::raw("   "),
        Span::styled(
            "[ Cancel ]",
            if e.field == ExportField::Cancel {
                t.strong()
            } else {
                t.muted()
            },
        ),
    ]);
    f.render_widget(Paragraph::new(buttons), rows[3]);
    let note = if e.busy {
        format!("  {}", e.progress)
    } else {
        "  Built-in PDF export. PDF is the layout-accurate output.".into()
    };
    f.render_widget(
        Paragraph::new(note).style(if e.busy { t.warn() } else { t.muted() }),
        rows[5],
    );
}

fn draw_picker(f: &mut Frame, p: &PickerState, t: &Theme) {
    let area = centered(f.area(), 84, 78);
    f.render_widget(Clear, area);
    let title = match p.kind {
        PickerKind::OpenScript => "Open script",
        PickerKind::SaveScript => "Save script as",
        PickerKind::ExportPdf => "Export PDF",
    };
    let block = overlay_block(title, t);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(3),
            Constraint::Length(1),
        ])
        .split(inner);
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("  Folder: ", t.muted()),
            Span::raw(p.dir.display().to_string()),
        ])),
        rows[0],
    );
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("  Name:   ", t.muted()),
            Span::raw(p.name.value.clone()),
        ])),
        rows[1],
    );
    f.render_widget(
        Paragraph::new("  ".to_string() + &"─".repeat(rows[2].width.saturating_sub(4) as usize))
            .style(t.muted()),
        rows[2],
    );
    let items: Vec<ListItem> = p
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let sel = i == p.selected;
            let prefix = if sel { " ▸ " } else { "   " };
            let icon = if e.is_dir { "▸ " } else { "  " };
            let style = if sel {
                t.strong()
            } else if e.is_dir {
                t.fg()
            } else {
                t.muted()
            };
            ListItem::new(Line::from(Span::styled(
                format!("{prefix}{icon}{}", e.name),
                style,
            )))
        })
        .collect();
    f.render_widget(List::new(items), rows[3]);
    let msg = p
        .error
        .clone()
        .unwrap_or_else(|| "  Enter name or pick a file. Directories open on Enter.".into());
    f.render_widget(
        Paragraph::new(msg).style(if p.error.is_some() {
            t.err()
        } else {
            t.muted()
        }),
        rows[4],
    );
    // cursor in name field
    let cx = rows[1].x + 10 + p.name.cursor_display_col() as u16;
    let cy = rows[1].y;
    f.set_cursor_position((cx.min(rows[1].x + rows[1].width.saturating_sub(1)), cy));
}

fn draw_confirm(f: &mut Frame, c: &ConfirmState, t: &Theme) {
    let area = centered(f.area(), 58, 50);
    f.render_widget(Clear, area);
    let block = overlay_block(&c.title, t);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let keys = match c.kind {
        ConfirmKind::SaveBefore(_) => "  [S/Enter] Save    [D] Don't save    [C/Esc] Cancel",
        ConfirmKind::Overwrite => "  [Y/Enter] Overwrite    [N/Esc] Cancel",
    };
    let lines = vec![
        Line::from(""),
        Line::from(format!("  {}", c.body)),
        Line::from(""),
        Line::from(Span::styled(keys, t.muted())),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn draw_message(f: &mut Frame, m: &MessageState, t: &Theme) {
    let area = centered(f.area(), 64, 60);
    f.render_widget(Clear, area);
    let block = overlay_block(&m.title, t);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let mut lines: Vec<Line> = vec![Line::from("")];
    for l in &m.lines {
        lines.push(Line::from(format!("  {l}")));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled("  [Enter/Esc] Close", t.muted())));
    let style = if m.is_error { t.err() } else { t.fg() };
    f.render_widget(
        Paragraph::new(lines)
            .style(style)
            .wrap(Wrap { trim: false }),
        inner,
    );
}

struct RenderedPage {
    lines: Vec<Line<'static>>,
    link_ranges: Vec<(usize, usize)>,
}

fn push_wrapped(
    lines: &mut Vec<Line<'static>>,
    text: &str,
    max_width: usize,
    prefix: &'static str,
    style: ratatui::style::Style,
) {
    for part in wrap_by_width(text, max_width) {
        lines.push(Line::from(vec![
            Span::raw(prefix),
            Span::styled(part, style),
        ]));
    }
}

fn page_lines(page: &content::Page, width: usize, selected_link: usize, t: &Theme) -> RenderedPage {
    let width = width.max(1);
    let body_w = width.saturating_sub(2).max(1);
    let address_w = width.saturating_sub(6).max(1);
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut link_ranges = vec![(usize::MAX, 0usize); page.link_count()];
    let mut link_index = 0usize;

    for block in page.blocks {
        match block {
            content::Block::Blank => lines.push(Line::from("")),
            content::Block::Heading(text) => {
                push_wrapped(&mut lines, text, body_w, "  ", t.strong());
            }
            content::Block::Para(text) => {
                push_wrapped(&mut lines, text, body_w, "  ", t.fg());
            }
            content::Block::Version => {
                let version = format!("troffscript {}", env!("CARGO_PKG_VERSION"));
                push_wrapped(&mut lines, &version, body_w, "  ", t.muted());
            }
            content::Block::Link(link) => {
                let start = lines.len();
                if !link.label.is_empty() {
                    let style = if link_index == selected_link {
                        t.strong()
                    } else {
                        t.fg()
                    };
                    push_wrapped(&mut lines, link.label, body_w, "  ", style);
                }
                let address_style = if link.label.is_empty() && link_index == selected_link {
                    t.strong()
                } else {
                    t.muted()
                };
                for part in wrap_by_width(link.address, address_w) {
                    lines.push(Line::from(vec![
                        Span::raw("      "),
                        Span::styled(part, address_style),
                    ]));
                }
                if link_index < link_ranges.len() {
                    link_ranges[link_index] = (start, lines.len());
                }
                link_index += 1;
            }
        }
    }

    RenderedPage { lines, link_ranges }
}

fn draw_page(f: &mut Frame, page: &content::Page, state: &mut PageState, t: &Theme) {
    let area = centered(f.area(), 95, 90);
    f.render_widget(Clear, area);
    let block = overlay_block(page.title, t);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let rendered = page_lines(page, inner.width as usize, state.link, t);
    let visible = inner.height as usize;
    let max_scroll = rendered.lines.len().saturating_sub(visible);
    if state.reveal {
        if let Some((start, end)) = rendered.link_ranges.get(state.link).copied() {
            let mut scroll = (state.scroll as usize).min(max_scroll);
            if start < scroll {
                scroll = start;
            }
            if end > scroll + visible {
                scroll = if end.saturating_sub(start) >= visible {
                    start
                } else {
                    end - visible
                };
            }
            state.scroll = scroll.min(max_scroll) as u16;
        }
        state.reveal = false;
    }
    state.scroll = (state.scroll as usize).min(max_scroll) as u16;
    f.render_widget(
        Paragraph::new(rendered.lines).scroll((state.scroll, 0)),
        inner,
    );
}

fn draw_help(f: &mut Frame, app: &mut AppState, t: &Theme) {
    let area = centered(f.area(), 95, 96);
    f.render_widget(Clear, area);
    let block = overlay_block("Help", t);
    let inner = block.inner(area);
    f.render_widget(block, area);
    let lines = vec![
        Line::from(Span::styled("  Write", t.strong())),
        Line::from("  Type to write. The left gutter shows the selected block's type."),
        Line::from("  Enter makes the next block (smart type). Shift+Enter adds a line break."),
        Line::from("  Tab cycles type; Shift+Tab cycles back. Alt+1..9 sets type directly."),
        Line::from("  Alt+Left/Right picks the transition side."),
        Line::from(""),
        Line::from(Span::styled("  Navigate", t.strong())),
        Line::from("  Arrows move.  Ctrl+J jumps.  Ctrl+B toggles outline.  PgUp/PgDn scroll."),
        Line::from(""),
        Line::from(Span::styled("  Commands", t.strong())),
        Line::from("  Ctrl+P  Command palette (all actions)"),
        Line::from("  Ctrl+S  Save            Ctrl+O  Open            Ctrl+N  New"),
        Line::from("  Ctrl+E  Export PDF      Ctrl+D  Script details  Ctrl+Q  Quit"),
        Line::from("  Ctrl+Z  Undo            Ctrl+Y  Redo            ?       Help"),
        Line::from(""),
        Line::from(Span::styled("  Element types", t.strong())),
        Line::from("  1 Scene Heading   2 Subheader   3 Action   4 Character Name"),
        Line::from("  5 Parenthetical   6 Dialogue    7 Transition Left   8 Transition Right"),
        Line::from("  9 Shot"),
        Line::from(""),
        Line::from(Span::styled("  Notes", t.muted())),
        Line::from(Span::styled(
            "  Export is built in; no external tools required.",
            t.muted(),
        )),
        Line::from(Span::styled(
            "  Terminal: UTF-8, min 60x16. NO_COLOR supported.",
            t.muted(),
        )),
        Line::from(Span::styled(format!("  troffscript {VERSION}"), t.muted())),
    ];
    let total_lines: usize = lines
        .iter()
        .map(|line| {
            let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
            wrap_by_width(&text, inner.width.max(1) as usize).len()
        })
        .sum();
    let max_scroll = total_lines.saturating_sub(inner.height as usize) as u16;
    app.help_scroll = app.help_scroll.min(max_scroll);
    f.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((app.help_scroll, 0)),
        inner,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::Element;
    use ratatui::backend::TestBackend;
    use ratatui::style::Modifier;
    use ratatui::Terminal;
    use std::path::PathBuf;

    #[test]
    fn scene_number_is_rendered_at_the_right_edge() {
        let mut app = AppState::new();
        app.term_w = 80;
        app.term_h = 24;
        app.script.scene_numbers = true;
        app.script.elements = vec![Element {
            kind: ElementKind::SceneHeading,
            text: "INT. ROOM - DAY".into(),
        }];

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let buffer = terminal.backend().buffer();
        let width = buffer.area().width;
        let mut found = false;
        for y in 0..buffer.area().height {
            let row: String = (0..width)
                .map(|x| buffer.cell((x, y)).unwrap().symbol())
                .collect();
            if row.contains("INT. ROOM - DAY") {
                let visible = row.trim_end_matches('│').trim_end();
                assert!(visible.ends_with('1'), "row: {row:?}");
                found = true;
            }
        }
        assert!(found, "scene heading row not rendered");
    }

    #[test]
    fn outline_uses_quarter_width() {
        let mut app = AppState::new();
        app.term_w = 120;
        app.term_h = 24;
        app.script.elements = vec![Element {
            kind: ElementKind::SceneHeading,
            text: "INT. ROOM - DAY".into(),
        }];

        let backend = TestBackend::new(120, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let buffer = terminal.backend().buffer();
        assert_eq!(buffer.cell((29, 2)).unwrap().symbol(), "┐");
        assert_eq!(buffer.cell((30, 2)).unwrap().symbol(), "┌");
    }

    #[test]
    fn transition_types_control_horizontal_edge() {
        let mut app = AppState::new();
        app.term_w = 80;
        app.term_h = 24;
        app.script.elements = vec![
            Element {
                kind: ElementKind::Action,
                text: "Action.".into(),
            },
            Element {
                kind: ElementKind::TransitionRight,
                text: "CUT TO:".into(),
            },
        ];
        app.selected = 1;

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let row = transition_row(&mut terminal);
        let visible = row.trim_matches('│').trim_end();
        assert!(visible.ends_with("CUT TO:"), "row: {row:?}");
        let text_start = visible.find("CUT TO:").unwrap();
        assert!(text_start > 40, "row: {row:?}");

        app.script.elements[1].kind = ElementKind::TransitionLeft;
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let row = transition_row(&mut terminal);
        let visible = row.trim_matches('│').trim_end();
        let text_start = visible.find("CUT TO:").unwrap();
        assert!(text_start > 40 && text_start < 60, "row: {row:?}");
    }

    #[test]
    fn empty_block_shows_type_label_and_typing_fills_it() {
        let mut app = AppState::new();
        app.term_w = 80;
        app.term_h = 24;
        app.script.elements = vec![Element {
            kind: ElementKind::Action,
            text: String::new(),
        }];
        app.selected = 0;

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        let row = screen
            .lines()
            .find(|l| l.contains('▸'))
            .expect("selected row");
        assert!(row.contains("action"), "{row:?}");
        assert!(!screen.contains("HELEN"), "{screen}");

        app.script.elements[0].text = "The rain hasn't stopped.".into();
        terminal.draw(|f| draw(f, &mut app)).unwrap();
        let screen = screen_text(&mut terminal);
        assert!(screen.contains("The rain hasn't stopped."), "{screen}");
    }

    #[test]
    fn character_column_is_thirty_eight_percent() {
        assert_eq!(layout_for(ElementKind::Character, 80).0, 26);
    }

    #[test]
    fn transition_right_label_visible_at_minimum_width() {
        let mut app = AppState::new();
        app.term_w = 60;
        app.term_h = 16;
        app.script.elements = vec![Element {
            kind: ElementKind::TransitionRight,
            text: "CUT TO:".into(),
        }];
        app.status = "Type: Transition Right".into();

        let backend = TestBackend::new(60, 16);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        assert!(screen.contains("transition right"), "{screen}");
        assert!(screen.contains("Transition Right"), "{screen}");
    }

    #[test]
    fn help_shows_full_transition_labels_at_default_size() {
        let mut app = AppState::new();
        app.overlay = Overlay::Help;

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        assert!(screen.contains("Transition Left"), "{screen}");
        assert!(screen.contains("Transition Right"), "{screen}");
    }

    #[test]
    fn help_scroll_reveals_transition_labels_at_minimum_height() {
        let mut app = AppState::new();
        app.term_w = 60;
        app.term_h = 16;
        app.overlay = Overlay::Help;
        app.help_scroll = 20;

        let backend = TestBackend::new(60, 16);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        assert!(screen.contains("Transition Left"), "{screen}");
        assert!(screen.contains("Transition Right"), "{screen}");
    }

    #[test]
    fn empty_shot_block_shows_type_label() {
        let mut app = AppState::new();
        app.term_w = 80;
        app.term_h = 24;
        app.script.elements = vec![Element {
            kind: ElementKind::Shot,
            text: String::new(),
        }];
        app.selected = 0;

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        assert!(screen.contains("shot"), "{screen}");
    }

    #[test]
    fn help_lists_shot_as_type_nine() {
        let mut app = AppState::new();
        app.overlay = Overlay::Help;

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        assert!(screen.contains("9 Shot"), "{screen}");
    }

    #[test]
    fn character_block_shows_type_label() {
        let mut app = AppState::new();
        app.term_w = 80;
        app.term_h = 24;
        app.script.elements = vec![Element {
            kind: ElementKind::Character,
            text: "HELEN".into(),
        }];
        app.selected = 0;

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();
        let screen = screen_text(&mut terminal);
        let row = screen
            .lines()
            .find(|line| line.contains("HELEN"))
            .expect("character row");
        assert!(row.contains("character name"), "{row:?}");
    }

    #[test]
    fn hint_line_shows_the_selected_types_purpose() {
        let mut app = AppState::new();
        app.term_w = 80;
        app.term_h = 24;
        app.script.elements = vec![Element {
            kind: ElementKind::Character,
            text: "HELEN".into(),
        }];
        app.selected = 0;

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        assert!(
            screen.contains("speaker cue, all caps — put the description in an Action line"),
            "{screen}"
        );
    }

    #[test]
    fn dialogue_sits_directly_under_its_character_cue() {
        let mut app = AppState::new();
        app.term_w = 80;
        app.term_h = 24;
        app.script.elements = vec![
            Element {
                kind: ElementKind::Character,
                text: "HELEN".into(),
            },
            Element {
                kind: ElementKind::Dialogue,
                text: "Hello.".into(),
            },
        ];
        app.selected = 1;

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        let lines: Vec<&str> = screen.lines().collect();
        let cue = lines
            .iter()
            .position(|l| l.contains("HELEN"))
            .expect("character line");
        let speech = lines
            .iter()
            .position(|l| l.contains("Hello."))
            .expect("dialogue line");
        assert_eq!(speech, cue + 1, "{screen}");
    }

    #[test]
    fn header_shows_version_beside_the_name() {
        let mut app = AppState::new();
        app.term_w = 80;
        app.term_h = 24;
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let buffer = terminal.backend().buffer();
        let row: String = (0..80)
            .map(|x| buffer.cell((x, 0)).unwrap().symbol())
            .collect();
        let name = row.find("troffscript").expect("name");
        let version = row
            .find(&format!("troffscript {}", env!("CARGO_PKG_VERSION")))
            .expect("version beside name");
        assert_eq!(version, name);
        let name_x = row.find("troffscript").expect("name") as u16;
        let version_x = row.find(env!("CARGO_PKG_VERSION")).expect("version digits") as u16;
        assert!(
            buffer
                .cell((name_x, 0))
                .unwrap()
                .modifier
                .contains(Modifier::BOLD),
            "name is bold"
        );
        assert!(
            buffer
                .cell((version_x, 0))
                .unwrap()
                .modifier
                .contains(Modifier::DIM),
            "version digits are dimmed"
        );
    }

    #[test]
    fn header_shows_version_at_minimum_width() {
        let mut app = AppState::new();
        app.term_w = 60;
        app.term_h = 16;
        app.path = Some(PathBuf::from(
            "a/very/long/path/to/a_night_to_remember.script.json",
        ));
        let backend = TestBackend::new(60, 16);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        let row = screen.lines().next().expect("header row");
        assert!(
            row.contains(&format!("troffscript {}", env!("CARGO_PKG_VERSION"))),
            "{row:?}"
        );
        assert!(row.contains("60x16"), "right side pushed off: {row:?}");
    }

    #[test]
    fn too_small_screen_title_shows_version() {
        let mut app = AppState::new();
        let backend = TestBackend::new(59, 15);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        assert!(
            screen.contains(&format!("troffscript {}", env!("CARGO_PKG_VERSION"))),
            "{screen}"
        );
    }

    #[test]
    fn help_notes_list_the_version() {
        let mut app = AppState::new();
        app.overlay = Overlay::Help;

        let backend = TestBackend::new(80, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        let version_line = format!("troffscript {}", env!("CARGO_PKG_VERSION"));
        let lines: Vec<&str> = screen.lines().collect();
        let notes = lines
            .iter()
            .position(|l| l.contains("Notes"))
            .expect("notes");
        let version = lines
            .iter()
            .position(|l| inside_box(l) == version_line)
            .expect("version line");
        assert!(version > notes, "version must follow Notes: {screen}");
    }

    #[test]
    fn help_scroll_reveals_version_at_default_size() {
        let mut app = AppState::new();
        app.overlay = Overlay::Help;
        app.help_scroll = u16::MAX;

        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        let version_line = format!("troffscript {}", env!("CARGO_PKG_VERSION"));
        assert!(
            screen.lines().any(|l| inside_box(l) == version_line),
            "{screen}"
        );
    }

    #[test]
    fn about_view_shows_application_facts_and_version() {
        let mut app = AppState::new();
        app.overlay = Overlay::About(PageState::default());
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        assert!(
            screen.contains("troffscript is a keyboard-first screenplay editor for the terminal."),
            "{screen}"
        );
        assert!(
            screen.contains("Its typesetting engine is troff."),
            "{screen}"
        );
        assert!(screen.contains("https://troff.org/"), "{screen}");
        assert!(
            screen.contains("Developed by Andreas Daskalopoulos."),
            "{screen}"
        );
        assert!(
            screen.contains(&format!("troffscript {}", env!("CARGO_PKG_VERSION"))),
            "{screen}"
        );
        assert!(screen.contains(" About "), "{screen}");
    }

    #[test]
    fn developer_view_shows_bio_sections_at_default_size() {
        let mut app = AppState::new();
        app.overlay = Overlay::Developer(PageState::default());
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        assert!(screen.contains(" Developer "), "{screen}");
        assert!(screen.contains("Andreas Daskalopoulos"), "{screen}");
        assert!(screen.contains("Background"), "{screen}");
        assert!(screen.contains("Technical focus"), "{screen}");
        assert!(screen.contains("Beyond code"), "{screen}");
        assert!(
            screen.contains("I have been working as a software engineer for over 20 years"),
            "{screen}"
        );
        assert!(
            screen.contains("I studied Mechanical Engineering"),
            "{screen}"
        );
        assert!(
            screen.contains("My favorite music artist is Aphex Twin"),
            "{screen}"
        );
    }

    #[test]
    fn developer_at_tall_size_shows_contact_links_and_addresses() {
        let mut app = AppState::new();
        app.overlay = Overlay::Developer(PageState::default());
        let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        assert!(screen.contains("Contact"), "{screen}");
        assert!(screen.contains("Visit LinkedIn"), "{screen}");
        assert!(
            screen.contains("https://www.linkedin.com/in/andreas-daskalopoulos-b65815425/"),
            "{screen}"
        );
        assert!(screen.contains("Visit developer website"), "{screen}");
        assert!(
            screen.contains("https://daskas-welt.github.io/"),
            "{screen}"
        );
        assert!(screen.contains("Contact Andreas"), "{screen}");
        assert!(screen.contains("mcaibad2@gmail.com"), "{screen}");
        assert!(!screen.contains("mailto:"), "{screen}");
    }

    #[test]
    fn selecting_a_contact_link_scrolls_it_into_view() {
        let mut app = AppState::new();
        app.overlay = Overlay::Developer(PageState {
            scroll: 0,
            link: 2,
            reveal: true,
        });
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        assert!(screen.contains("Contact Andreas"), "{screen}");
        assert!(screen.contains("mcaibad2@gmail.com"), "{screen}");
        match &app.overlay {
            Overlay::Developer(p) => {
                assert!(p.scroll > 0, "expected scroll, got {}", p.scroll);
                assert!(!p.reveal);
            }
            other => panic!("developer overlay expected, got {other:?}"),
        }
    }

    #[test]
    fn end_of_developer_view_reveals_contact_links() {
        let mut app = AppState::new();
        app.overlay = Overlay::Developer(PageState {
            scroll: u16::MAX,
            link: 0,
            reveal: false,
        });
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let screen = screen_text(&mut terminal);
        assert!(screen.contains("Contact Andreas"), "{screen}");
        assert!(screen.contains("mcaibad2@gmail.com"), "{screen}");
    }

    #[test]
    fn developer_selected_label_is_bold_and_addresses_are_dim() {
        let mut app = AppState::new();
        app.overlay = Overlay::Developer(PageState {
            scroll: 0,
            link: 1,
            reveal: true,
        });
        let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        let (x, y) = find_text(&mut terminal, "Visit developer website").expect("selected label");
        let buffer = terminal.backend().buffer();
        assert!(
            buffer
                .cell((x, y))
                .unwrap()
                .modifier
                .contains(Modifier::BOLD),
            "selected link label must be bold"
        );

        let (x, y) = find_text(&mut terminal, "Visit LinkedIn").expect("unselected label");
        let buffer = terminal.backend().buffer();
        assert!(
            !buffer
                .cell((x, y))
                .unwrap()
                .modifier
                .contains(Modifier::BOLD),
            "unselected link label must not be bold"
        );

        let (x, y) = find_text(&mut terminal, "https://www.linkedin.com").expect("address");
        let buffer = terminal.backend().buffer();
        assert!(
            buffer
                .cell((x, y))
                .unwrap()
                .modifier
                .contains(Modifier::DIM),
            "address must be dimmed"
        );
    }

    #[test]
    fn page_views_show_link_controls_in_the_footer() {
        for overlay in [
            Overlay::About(PageState::default()),
            Overlay::Developer(PageState::default()),
        ] {
            let mut app = AppState::new();
            app.overlay = overlay;
            let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
            terminal.draw(|f| draw(f, &mut app)).unwrap();

            let screen = screen_text(&mut terminal);
            assert!(screen.contains("↑↓ scroll"), "{screen}");
            assert!(screen.contains("Tab link"), "{screen}");
            assert!(screen.contains("Enter open"), "{screen}");
            assert!(screen.contains("Esc close"), "{screen}");
        }
    }

    #[test]
    fn page_views_render_at_minimum_size_with_titles() {
        for (overlay, title) in [
            (Overlay::About(PageState::default()), " About "),
            (Overlay::Developer(PageState::default()), " Developer "),
        ] {
            let mut app = AppState::new();
            app.overlay = overlay;
            let mut terminal = Terminal::new(TestBackend::new(60, 16)).unwrap();
            terminal.draw(|f| draw(f, &mut app)).unwrap();

            let screen = screen_text(&mut terminal);
            assert!(screen.contains(title), "{screen}");
        }
    }

    /// The text inside an overlay row, with the box border and padding removed.
    fn inside_box(line: &str) -> &str {
        line.trim_matches(|c: char| c == '│' || c == ' ')
    }

    fn screen_text(terminal: &mut Terminal<TestBackend>) -> String {
        let buffer = terminal.backend().buffer();
        let width = buffer.area().width;
        let mut out = String::new();
        for y in 0..buffer.area().height {
            for x in 0..width {
                out.push_str(buffer.cell((x, y)).unwrap().symbol());
            }
            out.push('\n');
        }
        out
    }

    fn transition_row(terminal: &mut Terminal<TestBackend>) -> String {
        let buffer = terminal.backend().buffer();
        let width = buffer.area().width;
        for y in 0..buffer.area().height {
            let row: String = (0..width)
                .map(|x| buffer.cell((x, y)).unwrap().symbol())
                .collect();
            if row.contains("CUT TO:") {
                return row;
            }
        }
        panic!("transition row not rendered");
    }

    fn find_text(terminal: &mut Terminal<TestBackend>, needle: &str) -> Option<(u16, u16)> {
        let buffer = terminal.backend().buffer();
        let width = buffer.area().width;
        for y in 0..buffer.area().height {
            let row: String = (0..width)
                .map(|x| buffer.cell((x, y)).unwrap().symbol())
                .collect();
            if let Some(byte_idx) = row.find(needle) {
                return Some((row[..byte_idx].chars().count() as u16, y));
            }
        }
        None
    }
}
