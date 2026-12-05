use crate::app::{jump_matches, App, ExportField, Mode};
use crate::model::{ElementKind, Paper};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;

pub fn draw(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(3),
            Constraint::Length(1),
            Constraint::Length(2),
        ])
        .split(f.area());

    let main = chunks[0];
    let status = chunks[1];
    let footer = chunks[2];

    if app.show_scenes {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(28), Constraint::Min(20)])
            .split(main);
        draw_scenes(f, app, cols[0]);
        draw_editor(f, app, cols[1]);
    } else {
        draw_editor(f, app, main);
    }
    draw_status(f, app, status);
    draw_footer(f, app, footer);

    match app.mode {
        Mode::Jump => draw_jump(f, app),
        Mode::ExportForm => draw_export(f, app),
        Mode::Help => draw_help(f, app),
        Mode::Message => draw_message(f, app),
        Mode::ConfirmQuit | Mode::ConfirmNew => draw_confirm(f, app),
        Mode::ConfirmOpen => draw_open(f, app),
        Mode::Editor => {}
    }
}

fn draw_scenes(f: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app
        .script
        .elements
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind == ElementKind::SceneHeading)
        .map(|(i, e)| {
            let selected = i == app.selected;
            let prefix = if selected { "▸ " } else { "  " };
            let mut text = e.text.trim().to_string();
            if text.is_empty() {
                text = "(untitled scene)".to_string();
            }
            let style = if selected {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            ListItem::new(Line::from(Span::styled(format!("{prefix}{text}"), style)))
        })
        .collect();
    let block = Block::default().borders(Borders::ALL).title(" Scenes ");
    let list = List::new(items).block(block);
    f.render_widget(list, area);
}

fn draw_editor(f: &mut Frame, app: &mut App, area: Rect) {
    let title = format!(
        " troff-script — {}{} — {} ",
        app.path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "untitled.script.json".to_string()),
        if app.dirty { " [*]" } else { "" },
        app.script.paper.label()
    );
    let block = Block::default().borders(Borders::ALL).title(title);
    let inner = block.inner(area);
    f.render_widget(block, area);

    // Render elements as lines with a simple screenplay-like layout.
    let mut lines: Vec<Line> = Vec::new();
    let mut cursor_pos: Option<(u16, u16)> = None;
    let width = inner.width as usize;

    for (idx, el) in app.script.elements.iter().enumerate() {
        let (indent, max_w, caps, right_align) = layout_for(el.kind, width);
        let display = if caps {
            el.text.to_uppercase()
        } else {
            el.text.clone()
        };
        let content = if display.is_empty() {
            " ".to_string()
        } else {
            display.clone()
        };
        let wrapped = wrap_chars(&content, max_w.max(10));
        let is_sel = idx == app.selected;

        // spacing before element
        if idx > 0 {
            let needs_space = matches!(
                el.kind,
                ElementKind::SceneHeading
                    | ElementKind::Character
                    | ElementKind::Transition
                    | ElementKind::Action
            );
            if needs_space {
                lines.push(Line::from(""));
            }
        }

        for (wi, wline) in wrapped.iter().enumerate() {
            let mut pad = indent;
            if right_align {
                let visible = wline.chars().count();
                if visible < max_w {
                    pad = indent + (max_w - visible);
                }
            }
            let prefix = " ".repeat(pad);
            let style = if is_sel {
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            };
            let marker = if is_sel && wi == 0 { "▸" } else { " " };
            let mut spans = vec![Span::styled(
                marker.to_string(),
                Style::default().fg(Color::DarkGray),
            )];
            spans.push(Span::styled(prefix, Style::default()));
            spans.push(Span::styled(wline.clone(), style));
            if is_sel && wi == 0 {
                spans.push(Span::styled(
                    format!("  [{}]", el.kind.label()),
                    Style::default().fg(Color::DarkGray),
                ));
            }
            // cursor
            if is_sel {
                let line_index = lines.len();
                // compute cursor on this wrapped line
                // approximate: cursor is in chars of original text
                let before: String = wrapped
                    .iter()
                    .take(wi)
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>()
                    .join("");
                let line_start = before.chars().count();
                let line_len = wline.chars().count();
                let cur = app.cursor;
                if cur >= line_start && (cur <= line_start + line_len) {
                    let col_in_line = cur - line_start;
                    let x = 1 + pad as u16 + col_in_line as u16; // +1 for marker
                    let y = line_index as u16;
                    cursor_pos = Some((x, y));
                } else if wi == wrapped.len() - 1 && cursor_pos.is_none() {
                    let col_in_line = line_len.min(cur.saturating_sub(line_start));
                    let x = 1 + pad as u16 + col_in_line as u16;
                    let y = line_index as u16;
                    cursor_pos = Some((x, y));
                }
            }
            lines.push(Line::from(spans));
        }
        if is_sel && cursor_pos.is_none() {
            let y = lines.len().saturating_sub(1) as u16;
            cursor_pos = Some((1 + indent as u16, y));
        }
    }

    // scroll to keep cursor visible
    let visible_h = inner.height as usize;
    let cursor_y = cursor_pos.map(|(_, y)| y as usize).unwrap_or(0);
    let mut scroll = app.scroll;
    if cursor_y < scroll {
        scroll = cursor_y;
    }
    if visible_h > 0 && cursor_y >= scroll + visible_h {
        scroll = cursor_y + 1 - visible_h;
    }
    app.scroll = scroll;

    let para = Paragraph::new(lines).scroll((scroll as u16, 0));
    f.render_widget(para, inner);

    if let Some((cx, cy)) = cursor_pos {
        if cy >= scroll as u16 && cy < scroll as u16 + inner.height {
            let x = inner.x + cx.min(inner.width.saturating_sub(1));
            let y = inner.y + (cy - scroll as u16);
            f.set_cursor_position((x, y));
        }
    }
}

fn layout_for(kind: ElementKind, width: usize) -> (usize, usize, bool, bool) {
    // Approximate screenplay indents within the editor pane.
    // Full margins are applied in PDF; editor shows relative layout.
    let w = width.saturating_sub(4);
    match kind {
        ElementKind::SceneHeading => (1, w.saturating_sub(2), true, false),
        ElementKind::Action => (1, w.saturating_sub(2), false, false),
        ElementKind::Character => ((w / 3).max(4), (w * 2 / 3).max(10), true, false),
        ElementKind::Parenthetical => ((w / 4).max(4), (w / 2).max(10), false, false),
        ElementKind::Dialogue => ((w / 5).max(3), (w * 3 / 5).max(10), false, false),
        ElementKind::Transition => (1, w.saturating_sub(2), true, true),
    }
}

fn wrap_chars(s: &str, max_w: usize) -> Vec<String> {
    if s.is_empty() {
        return vec![String::new()];
    }
    let mut out = Vec::new();
    for raw_line in s.split('\n') {
        if raw_line.is_empty() {
            out.push(String::new());
            continue;
        }
        let mut cur = String::new();
        let mut count = 0usize;
        for ch in raw_line.chars() {
            cur.push(ch);
            count += 1;
            if count >= max_w && ch == ' ' {
                out.push(cur.trim_end().to_string());
                cur = String::new();
                count = 0;
            } else if count >= max_w {
                out.push(cur.clone());
                cur.clear();
                count = 0;
            }
        }
        out.push(cur);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

fn draw_status(f: &mut Frame, app: &App, area: Rect) {
    let el = &app.script.elements[app.selected];
    let scene_no = app.script.elements[..=app.selected]
        .iter()
        .filter(|e| e.kind == ElementKind::SceneHeading)
        .count()
        .max(1);
    let scene_total = app.script.scene_indices().len().max(1);
    let msg = format!(
        " ELEMENT: {} │ El {}/{} │ Scene {}/{} │ {} │ {} ",
        el.kind.label(),
        app.selected + 1,
        app.script.elements.len(),
        scene_no,
        scene_total,
        if app.dirty { "[*] Unsaved" } else { "Saved" },
        app.status
    );
    let p = Paragraph::new(msg).style(Style::default().bg(Color::DarkGray).fg(Color::White));
    f.render_widget(p, area);
}

fn draw_footer(f: &mut Frame, _app: &App, area: Rect) {
    let keys =
        " ^S Save ^O Open ^N New ^E Export ^F Jump ^G Goto Tab Type ^L Scenes ^Q Quit  F1 Help ";
    let p = Paragraph::new(keys).style(Style::default().bg(Color::Black).fg(Color::Cyan));
    f.render_widget(p, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn draw_jump(f: &mut Frame, app: &App) {
    let area = centered_rect(70, 60, f.area());
    f.render_widget(Clear, area);
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Jump to scene / element ");
    let inner = block.inner(area);
    f.render_widget(block, area);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(inner);
    f.render_widget(
        Paragraph::new(format!("> {}", app.jump_query)).style(Style::default().fg(Color::Yellow)),
        rows[0],
    );
    let matches = jump_matches(app);
    let items: Vec<ListItem> = matches
        .iter()
        .enumerate()
        .map(|(i, idx)| {
            let el = &app.script.elements[*idx];
            let prefix = if i == app.jump_selected { "▸ " } else { "  " };
            let mut text = el.text.trim().replace('\n', " ");
            if text.is_empty() {
                text = "(empty)".to_string();
            }
            if text.len() > 50 {
                text.truncate(50);
                text.push_str("...");
            }
            let style = if i == app.jump_selected {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            ListItem::new(Line::from(Span::styled(
                format!("{prefix}{:>3} {:<40} [{}]", idx + 1, text, el.kind.label()),
                style,
            )))
        })
        .collect();
    f.render_widget(List::new(items), rows[1]);
    f.render_widget(
        Paragraph::new(format!(
            " Enter Jump  Esc Close  ↑/↓ Select  {} matches",
            matches.len()
        ))
        .style(Style::default().fg(Color::DarkGray)),
        rows[2],
    );
}

fn draw_export(f: &mut Frame, app: &App) {
    let area = centered_rect(75, 70, f.area());
    f.render_widget(Clear, area);
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Title Page & Export ");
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
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(inner);

    let field_style = |f: ExportField| {
        if app.export_field == f {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        }
    };
    let tp = &app.script.title_page;
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" Title      : "),
            Span::styled(&tp.title, field_style(ExportField::Title)),
        ])),
        rows[0],
    );
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" Written by : "),
            Span::styled(&tp.written_by, field_style(ExportField::WrittenBy)),
        ])),
        rows[1],
    );
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" Author     : "),
            Span::styled(&tp.author, field_style(ExportField::Author)),
        ])),
        rows[2],
    );
    let c1 = tp.contact.first().map(|s| s.as_str()).unwrap_or("");
    let c2 = tp.contact.get(1).map(|s| s.as_str()).unwrap_or("");
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" Contact 1  : "),
            Span::styled(c1, field_style(ExportField::Contact1)),
        ])),
        rows[3],
    );
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" Contact 2  : "),
            Span::styled(c2, field_style(ExportField::Contact2)),
        ])),
        rows[4],
    );
    let paper = match app.script.paper {
        Paper::Letter => "(●) US Letter  ( ) A4",
        Paper::A4 => "( ) US Letter  (●) A4",
    };
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" Paper      : "),
            Span::styled(paper, field_style(ExportField::Paper)),
        ])),
        rows[6],
    );
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" Output PDF : "),
            Span::styled(&app.export_output, field_style(ExportField::Output)),
        ])),
        rows[7],
    );
    let export_style = field_style(ExportField::ExportButton);
    let cancel_style = field_style(ExportField::CancelButton);
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw("               "),
            Span::styled("[ Export PDF ]", export_style),
            Span::raw("   "),
            Span::styled("[ Cancel ]", cancel_style),
        ])),
        rows[9],
    );
    f.render_widget(
        Paragraph::new(" Tab Next  Shift+Tab Prev  Enter Select  Ctrl+E Export  Esc Close")
            .style(Style::default().fg(Color::DarkGray)),
        rows[10],
    );
}

fn draw_help(f: &mut Frame, _app: &App) {
    let area = centered_rect(70, 75, f.area());
    f.render_widget(Clear, area);
    let block = Block::default().borders(Borders::ALL).title(" Help ");
    let text = vec![
        Line::from("troff-script — screenplay editor (Mono TUI / editor archetype)"),
        Line::from(""),
        Line::from("Ctrl+S Save   Ctrl+O Open   Ctrl+N New   Ctrl+E Export PDF"),
        Line::from("Ctrl+F Jump   Ctrl+G Goto   Ctrl+L Toggle scenes   Ctrl+Q Quit"),
        Line::from("F1 Help   Esc Close dialog"),
        Line::from(""),
        Line::from("Writing (Q5=A):"),
        Line::from("  Tab / Shift+Tab   Cycle element type"),
        Line::from("  Alt+1..6          Scene/Action/Character/Paren/Dialogue/Transition"),
        Line::from("  Enter             Commit block + smart next element"),
        Line::from("  Arrows/Home/End   Move cursor   PgUp/PgDn scroll"),
        Line::from("  Backspace/Delete  Edit / merge elements"),
        Line::from(""),
        Line::from("Export uses Troff/groff: groff -Tpdf (US Letter or A4)."),
        Line::from("Press Esc/Enter to close."),
    ];
    f.render_widget(
        Paragraph::new(text)
            .block(block)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn draw_message(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 35, f.area());
    f.render_widget(Clear, area);
    let title = app
        .message
        .as_ref()
        .map(|m| m.title.clone())
        .unwrap_or_else(|| "Message".to_string());
    let block = Block::default()
        .borders(Borders::ALL)
        .title(format!(" {title} "));
    let lines = app
        .message
        .as_ref()
        .map(|m| m.lines.clone())
        .unwrap_or_default();
    let mut text: Vec<Line> = lines.into_iter().map(Line::from).collect();
    text.push(Line::from(""));
    text.push(Line::from("[ OK ]").style(Style::default().fg(Color::Yellow)));
    f.render_widget(
        Paragraph::new(text).block(block).wrap(Wrap { trim: false }),
        area,
    );
}

fn draw_confirm(f: &mut Frame, app: &App) {
    let area = centered_rect(55, 25, f.area());
    f.render_widget(Clear, area);
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Unsaved Changes ");
    let action = match app.pending_action {
        Some(crate::app::PendingAction::Quit) => "quitting",
        Some(crate::app::PendingAction::New) => "creating a new script",
        Some(crate::app::PendingAction::Open) => "opening another script",
        None => "continuing",
    };
    let text = vec![
        Line::from(format!("Save changes before {action}?")),
        Line::from(""),
        Line::from("[S] Save   [D] Don't Save   [C]/Esc Cancel"),
    ];
    f.render_widget(Paragraph::new(text).block(block), area);
}

fn draw_open(f: &mut Frame, app: &App) {
    let area = centered_rect(70, 25, f.area());
    f.render_widget(Clear, area);
    let block = Block::default().borders(Borders::ALL).title(" Open Script ");
    let text = vec![
        Line::from("Path to .script.json:"),
        Line::from(format!("> {}", app.open_path_input)),
        Line::from(""),
        Line::from("Enter Open   Esc Cancel"),
    ];
    f.render_widget(Paragraph::new(text).block(block), area);
}
