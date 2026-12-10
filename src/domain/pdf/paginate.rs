use crate::domain::layout::{chars_per_line, text_width_pt, PageMetrics, LEADING_PT};

use super::parse::{Align, ElementMacro, Item, Setting, Unit};

#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub x_pt: f32,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlacedLine {
    /// Baseline measured from the top of the page.
    pub y_pt: f32,
    pub segments: Vec<Segment>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub number: usize,
    pub header: Option<Segment>,
    pub lines: Vec<PlacedLine>,
}

pub fn paginate(items: &[Item], metrics: &PageMetrics) -> Vec<Page> {
    let mut paginator = Paginator::new(metrics);
    for item in items {
        paginator.handle(item);
    }
    paginator.flush();
    paginator.pages
}

struct Paginator<'a> {
    metrics: &'a PageMetrics,
    page_length: f32,
    page_offset: f32,
    base_ll: f32,
    leading: f32,
    tab_stop: Option<f32>,
    pages: Vec<Page>,
    y: f32,
    at_top: bool,
    indent: f32,
    right: f32,
    align: Align,
    paragraph: Vec<String>,
}

impl<'a> Paginator<'a> {
    fn new(metrics: &'a PageMetrics) -> Self {
        Self {
            metrics,
            page_length: metrics.page_length_pt,
            page_offset: metrics.page_offset_pt,
            base_ll: metrics.line_length_pt,
            leading: LEADING_PT,
            tab_stop: None,
            pages: vec![Page {
                number: 1,
                header: None,
                lines: Vec::new(),
            }],
            y: 0.0,
            at_top: true,
            indent: 0.0,
            right: metrics.page_offset_pt + metrics.line_length_pt,
            align: Align::Left,
            paragraph: Vec::new(),
        }
    }

    fn handle(&mut self, item: &Item) {
        match item {
            Item::Element(kind) => self.element(*kind),
            Item::Text(text) => self.paragraph.push(text.clone()),
            Item::Break => self.flush(),
            Item::Space(space) => {
                self.flush();
                match space.unit {
                    Unit::Points => self.y += space.value,
                    Unit::Lines => self.y += space.value * self.leading,
                    Unit::Absolute => self.y = space.value,
                }
            }
            Item::Keep(lines) => {
                self.flush();
                let needed = *lines as f32 * self.leading;
                let has_content = !self.pages.last().unwrap().lines.is_empty();
                if has_content && self.y + needed > self.page_length {
                    self.start_next_page();
                }
            }
            Item::PageBreak => {
                self.flush();
                self.start_next_page();
            }
            Item::Setting(setting) => self.apply_setting(*setting),
            Item::HeaderTrap => {}
        }
    }

    fn apply_setting(&mut self, setting: Setting) {
        match setting {
            Setting::PageLength(value) => self.page_length = value,
            Setting::PageOffset(value) => {
                self.page_offset = value;
                self.right = value + self.base_ll;
            }
            Setting::LineLength(value) => {
                self.base_ll = value;
                self.right = self.page_offset + value;
            }
            Setting::TypeSize(_) => {}
            Setting::Leading(value) => self.leading = value,
            Setting::RightTab(value) => self.tab_stop = value,
            Setting::Indent(value) => self.indent = value,
            Setting::Align(value) => self.align = value,
        }
    }

    fn element(&mut self, kind: ElementMacro) {
        self.flush();
        let metrics = self.metrics;
        let base_ll = self.base_ll;
        let (indent, line_length, align, space_before) = match kind {
            ElementMacro::SceneHeading | ElementMacro::Action | ElementMacro::Shot => {
                (0.0, base_ll, Align::Left, true)
            }
            ElementMacro::Character => (metrics.character_indent_pt, base_ll, Align::Left, true),
            ElementMacro::Parenthetical => (
                metrics.parenthetical_indent_pt,
                metrics.parenthetical_line_length_pt,
                Align::Left,
                false,
            ),
            ElementMacro::Dialogue => (
                metrics.dialogue_indent_pt,
                metrics.dialogue_line_length_pt,
                Align::Left,
                false,
            ),
            ElementMacro::TransitionRight => {
                (metrics.transition_indent_pt, base_ll, Align::Right, true)
            }
            ElementMacro::TransitionLeft => {
                (metrics.transition_indent_pt, base_ll, Align::Left, true)
            }
            ElementMacro::FadeIn => (0.0, base_ll, Align::Left, true),
            ElementMacro::TitleCenter => (0.0, base_ll, Align::Center, false),
            ElementMacro::ContactLeft => (0.0, base_ll, Align::Left, false),
        };

        // `.SH` and `.CH` carry `.ne 2` in the preamble: keep the heading with
        // the following line *and* the blank line that line's macro adds.
        let keep_with_next = matches!(
            kind,
            ElementMacro::SceneHeading | ElementMacro::Character | ElementMacro::Shot
        );
        if keep_with_next && !self.pages.last().unwrap().lines.is_empty() {
            let lines = 2.0 + if space_before { 1.0 } else { 0.0 };
            if self.y + lines * self.leading > self.page_length {
                self.start_next_page();
            }
        }

        if space_before && !self.at_top {
            self.y += self.leading;
        }
        self.at_top = false;
        self.indent = indent;
        self.right = self.page_offset + line_length;
        self.align = align;
    }

    fn flush(&mut self) {
        if self.paragraph.is_empty() {
            return;
        }
        let text = self.paragraph.join(" ");
        self.paragraph.clear();

        let (left, tail) = match text.split_once('\t') {
            Some((left, right)) => (left, Some(right)),
            None => (text.as_str(), None),
        };
        let width_pt = (self.right - (self.page_offset + self.indent)).max(0.0);
        let width = chars_per_line(width_pt);
        let lines = wrap(left, width);
        let last = lines.len().saturating_sub(1);
        for (index, line) in lines.iter().enumerate() {
            let tail = if index == last { tail } else { None };
            self.emit(line, tail);
        }
    }

    fn emit(&mut self, text: &str, tail: Option<&str>) {
        if self.y > self.page_length && !self.pages.last().unwrap().lines.is_empty() {
            self.start_next_page();
        }

        let filled_tail = tail.filter(|value| !value.is_empty());
        let mut segments = Vec::new();
        if let Some(tail) = filled_tail {
            let tab_x = self
                .tab_stop
                .map(|value| self.page_offset + value)
                .unwrap_or(self.right);
            segments.push(Segment {
                x_pt: self.page_offset + self.indent,
                text: text.to_string(),
            });
            segments.push(Segment {
                x_pt: tab_x - text_width_pt(tail),
                text: tail.to_string(),
            });
        } else {
            let width = text_width_pt(text);
            let x = match self.align {
                Align::Left => self.page_offset + self.indent,
                Align::Right => self.right - width,
                Align::Center => self.page_offset + (self.base_ll - width) / 2.0,
            };
            segments.push(Segment {
                x_pt: x,
                text: text.to_string(),
            });
        }

        self.pages.last_mut().unwrap().lines.push(PlacedLine {
            y_pt: self.y,
            segments,
        });
        self.y += self.leading;
        self.at_top = false;
    }

    fn start_next_page(&mut self) {
        let number = self.pages.len() + 1;
        let top = match number {
            1 => 0.0,
            _ => 72.0,
        };
        let header = if number > 2 {
            let label = format!("{}.", number - 1);
            Some(Segment {
                x_pt: self.page_offset + self.base_ll - text_width_pt(&label),
                text: label,
            })
        } else {
            None
        };
        self.pages.push(Page {
            number,
            header,
            lines: Vec::new(),
        });
        self.y = top;
        self.at_top = true;
    }
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return vec![text.to_string()];
    }
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
        let word_len = word.chars().count();
        if current.is_empty() {
            current.push_str(word);
            if word_len > width {
                lines.push(std::mem::take(&mut current));
            }
        } else if current.chars().count() + 1 + word_len <= width {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(std::mem::take(&mut current));
            current.push_str(word);
            if word_len > width {
                lines.push(std::mem::take(&mut current));
            }
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::Paper;
    use crate::domain::pdf::parse;
    use crate::domain::pdf::parse::SpaceAmount;

    fn metrics() -> PageMetrics {
        PageMetrics::for_paper(Paper::Letter)
    }

    #[test]
    fn action_wraps_at_sixty_characters() {
        let words = "word ".repeat(20); // 99 chars
        let items = vec![
            Item::Element(ElementMacro::Action),
            Item::Text(words.trim().into()),
        ];
        let pages = paginate(&items, &metrics());
        let texts: Vec<_> = pages[0]
            .lines
            .iter()
            .flat_map(|l| l.segments.iter().map(|s| s.text.clone()))
            .collect();
        assert!(texts.iter().all(|t| t.chars().count() <= 60), "{texts:?}");
        assert_eq!(texts.join(" "), "word ".repeat(20).trim());
    }

    #[test]
    fn dialogue_starts_at_page_offset_plus_one_inch() {
        let words = "word ".repeat(20);
        let items = vec![
            Item::Element(ElementMacro::Dialogue),
            Item::Text(words.trim().into()),
        ];
        let pages = paginate(&items, &metrics());
        let first = &pages[0].lines[0].segments[0];
        assert!((first.x_pt - 180.0).abs() < 0.01, "{first:?}");
        assert!(first.text.chars().count() <= 35);
    }

    #[test]
    fn character_cue_starts_at_two_point_three_inches() {
        let items = vec![
            Item::Element(ElementMacro::Character),
            Item::Text("BOB".into()),
        ];
        let pages = paginate(&items, &metrics());
        let first = &pages[0].lines[0].segments[0];
        assert!((first.x_pt - (108.0 + 165.6)).abs() < 0.01, "{first:?}");
    }

    #[test]
    fn dialogue_wraps_at_three_point_five_inches() {
        let items = vec![
            Item::Element(ElementMacro::Dialogue),
            Item::Text("12345 ".repeat(8).trim().into()),
        ];
        let pages = paginate(&items, &metrics());
        let first = &pages[0].lines[0].segments[0];
        assert_eq!(first.text.chars().count(), 35, "{first:?}");
    }

    #[test]
    fn parenthetical_wraps_at_two_point_five_inches() {
        let items = vec![
            Item::Element(ElementMacro::Parenthetical),
            Item::Text("12345 ".repeat(6).trim().into()),
        ];
        let pages = paginate(&items, &metrics());
        let first = &pages[0].lines[0].segments[0];
        assert_eq!(first.text.chars().count(), 23, "{first:?}");
    }

    #[test]
    fn long_word_overflows_instead_of_splitting() {
        let token = "x".repeat(80);
        let items = vec![
            Item::Element(ElementMacro::Action),
            Item::Text(token.clone()),
        ];
        let pages = paginate(&items, &metrics());
        assert_eq!(pages[0].lines[0].segments[0].text, token);
    }

    #[test]
    fn elements_have_one_blank_line_between() {
        let items = vec![
            Item::Element(ElementMacro::Action),
            Item::Text("A".into()),
            Item::Break,
            Item::Element(ElementMacro::Action),
            Item::Text("B".into()),
        ];
        let pages = paginate(&items, &metrics());
        assert!(
            (pages[0].lines[1].y_pt - pages[0].lines[0].y_pt - 24.0).abs() < 0.01,
            "{:?}",
            pages[0].lines
        );
    }

    #[test]
    fn content_breaks_before_passing_page_length() {
        let mut items = vec![Item::Element(ElementMacro::Action)];
        for i in 0..120 {
            items.push(Item::Text(format!("line {i}")));
            items.push(Item::Break);
        }
        let pages = paginate(&items, &metrics());
        assert!(pages.len() > 1);
        assert!(pages
            .iter()
            .all(|p| p.lines.iter().all(|l| l.y_pt <= 720.0)));
    }

    #[test]
    fn keep_two_moves_a_heading_to_the_next_page() {
        let mut items = vec![Item::Element(ElementMacro::Action)];
        for i in 0..49 {
            items.push(Item::Text(format!("line {i}")));
            items.push(Item::Break);
        }
        items.push(Item::Keep(2));
        items.push(Item::Element(ElementMacro::SceneHeading));
        items.push(Item::Text("INT. END - DAY".into()));
        let pages = paginate(&items, &metrics());
        let last = pages.last().unwrap();
        assert!(last
            .lines
            .iter()
            .any(|l| l.segments.iter().any(|s| s.text.contains("INT. END"))));
    }

    #[test]
    fn scene_number_is_flush_right() {
        let items = vec![
            Item::Element(ElementMacro::SceneHeading),
            Item::Text("INT. ROOM - DAY\t1".into()),
        ];
        let pages = paginate(&items, &metrics());
        let segs = &pages[0].lines[0].segments;
        assert_eq!(segs.len(), 2);
        assert!((segs[1].x_pt - (540.0 - 7.2)).abs() < 0.01, "{segs:?}");
        assert_eq!(segs[1].text, "1");
    }

    #[test]
    fn transition_right_aligns_to_right_edge() {
        let items = vec![
            Item::Element(ElementMacro::TransitionRight),
            Item::Text("CUT TO:".into()),
        ];
        let pages = paginate(&items, &metrics());
        let seg = &pages[0].lines[0].segments[0];
        assert!((seg.x_pt - (540.0 - text_width_pt("CUT TO:"))).abs() < 0.01);
    }

    #[test]
    fn title_and_author_are_centered() {
        let items = vec![
            Item::Space(SpaceAmount {
                value: 297.36,
                unit: Unit::Points,
            }),
            Item::Element(ElementMacro::TitleCenter),
            Item::Text("A NIGHT".into()),
        ];
        let pages = paginate(&items, &metrics());
        let line = &pages[0].lines[0];
        assert!((line.y_pt - 297.36).abs() < 0.01);
        let expected = 108.0 + (432.0 - text_width_pt("A NIGHT")) / 2.0;
        assert!((line.segments[0].x_pt - expected).abs() < 0.01);
    }

    #[test]
    fn title_contact_uses_absolute_position() {
        let items = vec![
            Item::Space(SpaceAmount {
                value: 612.0,
                unit: Unit::Absolute,
            }),
            Item::Element(ElementMacro::ContactLeft),
            Item::Text("a@b.com".into()),
        ];
        let pages = paginate(&items, &metrics());
        assert!((pages[0].lines[0].y_pt - 612.0).abs() < 0.01);
        assert!((pages[0].lines[0].segments[0].x_pt - 108.0).abs() < 0.01);
    }

    #[test]
    fn headers_skip_title_and_first_screenplay_page() {
        let mut items = vec![Item::Element(ElementMacro::Action)];
        for i in 0..220 {
            items.push(Item::Text(format!("line {i}")));
            items.push(Item::Break);
        }
        let pages = paginate(&items, &metrics());
        assert!(pages.len() >= 4);
        assert!(pages[0].header.is_none());
        assert!(pages[1].header.is_none());
        assert_eq!(
            pages[2].header.as_ref().map(|s| s.text.as_str()),
            Some("2.")
        );
        assert_eq!(
            pages[3].header.as_ref().map(|s| s.text.as_str()),
            Some("3.")
        );
        assert!((pages[1].lines[0].y_pt - 72.0).abs() < 0.01);
        assert!((pages[2].lines[0].y_pt - 72.0).abs() < 0.01);
    }

    #[test]
    fn character_cue_has_a_blank_line_before_it() {
        let items = vec![
            Item::Element(ElementMacro::Action),
            Item::Text("Action.".into()),
            Item::Break,
            Item::Element(ElementMacro::Character),
            Item::Text("BOB".into()),
            Item::Break,
            Item::Element(ElementMacro::Dialogue),
            Item::Text("Hi.".into()),
        ];
        let pages = paginate(&items, &metrics());
        let lines = &pages[0].lines;
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert!(
            (lines[1].y_pt - lines[0].y_pt - 24.0).abs() < 0.01,
            "{lines:?}"
        );
        assert!(
            (lines[2].y_pt - lines[1].y_pt - 12.0).abs() < 0.01,
            "{lines:?}"
        );
    }

    #[test]
    fn shot_starts_at_the_left_edge_with_a_blank_line_before() {
        let items = vec![
            Item::Element(ElementMacro::Action),
            Item::Text("Action.".into()),
            Item::Break,
            Item::Element(ElementMacro::Shot),
            Item::Text("CLOSE ON THE TICKET".into()),
        ];
        let pages = paginate(&items, &metrics());
        let lines = &pages[0].lines;
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(
            (lines[1].segments[0].x_pt - 108.0).abs() < 0.01,
            "{lines:?}"
        );
        assert!(
            (lines[1].y_pt - lines[0].y_pt - 24.0).abs() < 0.01,
            "{lines:?}"
        );
    }

    #[test]
    fn shot_moves_with_its_action_at_page_bottom() {
        let mut items = vec![Item::Element(ElementMacro::Action)];
        for i in 0..58 {
            items.push(Item::Text(format!("line {i}")));
            items.push(Item::Break);
        }
        items.push(Item::Element(ElementMacro::Shot));
        items.push(Item::Text("CLOSE ON THE TICKET".into()));
        items.push(Item::Break);
        items.push(Item::Element(ElementMacro::Action));
        items.push(Item::Text("The ticket.".into()));

        let pages = paginate(&items, &metrics());
        let last = pages.last().unwrap();
        let has_shot = last.lines.iter().any(|line| {
            line.segments
                .iter()
                .any(|s| s.text.contains("CLOSE ON THE TICKET"))
        });
        let has_action = last
            .lines
            .iter()
            .any(|line| line.segments.iter().any(|s| s.text == "The ticket."));
        assert!(has_shot, "shot not on the last page: {last:?}");
        assert!(has_action, "shot stranded without its action: {last:?}");
    }

    #[test]
    fn scene_heading_moves_with_its_action_at_page_bottom() {
        use crate::domain::export::render_troff;
        use crate::domain::model::{Element, ElementKind, Script};

        let mut elements = Vec::new();
        for i in 0..22 {
            elements.push(Element {
                kind: ElementKind::Action,
                text: format!("Action {i}."),
            });
        }
        elements.push(Element {
            kind: ElementKind::SceneHeading,
            text: "INT. END - DAY".into(),
        });
        elements.push(Element {
            kind: ElementKind::Action,
            text: "Last.".into(),
        });

        let script = Script {
            elements,
            ..Default::default()
        };
        let items = parse(&render_troff(&script)).unwrap();
        let pages = paginate(&items, &metrics());

        for page in &pages {
            let has_heading = page
                .lines
                .iter()
                .any(|line| line.segments.iter().any(|s| s.text.contains("INT. END")));
            if has_heading {
                let has_action = page
                    .lines
                    .iter()
                    .any(|line| line.segments.iter().any(|s| s.text == "Last."));
                assert!(has_action, "heading stranded without its action: {page:?}");
            }
        }
    }
}
