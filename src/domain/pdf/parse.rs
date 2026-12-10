use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementMacro {
    SceneHeading,
    Action,
    Character,
    Parenthetical,
    Dialogue,
    TransitionLeft,
    TransitionRight,
    Shot,
    FadeIn,
    TitleCenter,
    ContactLeft,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Right,
    Center,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    Points,
    Lines,
    Absolute,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceAmount {
    pub value: f32,
    pub unit: Unit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Setting {
    PageLength(f32),
    PageOffset(f32),
    LineLength(f32),
    TypeSize(f32),
    Leading(f32),
    RightTab(Option<f32>),
    Indent(f32),
    Align(Align),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Element(ElementMacro),
    Text(String),
    Break,
    Space(SpaceAmount),
    Keep(u32),
    PageBreak,
    Setting(Setting),
    HeaderTrap,
}

#[derive(Debug)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

/// Parse the bounded troff subset emitted by `render_troff`.
///
/// Macro definitions are skipped: their layout semantics are implemented by
/// the paginator. Unknown requests are an error so an emitter change cannot
/// silently produce a wrong PDF.
pub fn parse(troff: &str) -> Result<Vec<Item>, ParseError> {
    let mut items = Vec::new();
    let mut in_definition = false;

    for (index, raw) in troff.lines().enumerate() {
        let line_no = index + 1;

        if in_definition {
            if raw.trim_end() == ".." {
                in_definition = false;
            }
            continue;
        }

        if raw.starts_with(".\\\"") || raw.starts_with(".\"") {
            continue;
        }

        if let Some(rest) = raw.strip_prefix('.') {
            let name_len = rest
                .char_indices()
                .take_while(|(_, c)| c.is_ascii_alphabetic())
                .last()
                .map(|(i, c)| i + c.len_utf8())
                .unwrap_or(0);
            let (name, args) = rest.split_at(name_len);
            let args = args.trim_start();

            if name.is_empty() {
                return Err(ParseError {
                    line: line_no,
                    message: format!("malformed control line: {raw}"),
                });
            }

            match name {
                "de" => in_definition = true,
                "br" => items.push(Item::Break),
                "bp" => items.push(Item::PageBreak),
                "wh" => items.push(Item::HeaderTrap),
                "sp" => items.push(Item::Space(parse_space(args).ok_or_else(|| {
                    ParseError {
                        line: line_no,
                        message: format!("bad .sp argument: {args}"),
                    }
                })?)),
                "ne" => items.push(Item::Keep(parse_number(args).unwrap_or(0.0) as u32)),
                "pl" => items.push(Item::Setting(Setting::PageLength(measure(
                    args, line_no, name,
                )?))),
                "po" => items.push(Item::Setting(Setting::PageOffset(measure(
                    args, line_no, name,
                )?))),
                "ll" => items.push(Item::Setting(Setting::LineLength(measure(
                    args, line_no, name,
                )?))),
                "in" => items.push(Item::Setting(Setting::Indent(measure(
                    args, line_no, name,
                )?))),
                "ps" => items.push(Item::Setting(Setting::TypeSize(measure(
                    args, line_no, name,
                )?))),
                "vs" => items.push(Item::Setting(Setting::Leading(measure(
                    args, line_no, name,
                )?))),
                "ta" => items.push(Item::Setting(Setting::RightTab(parse_tab(args)))),
                "ad" => items.push(Item::Setting(Setting::Align(match args.trim() {
                    "r" => Align::Right,
                    "c" => Align::Center,
                    _ => Align::Left,
                }))),
                // Accepted but irrelevant to this renderer.
                "nr" | "lt" | "ti" | "fam" | "ft" | "hy" | "nh" => {}
                "SH" => items.push(Item::Element(ElementMacro::SceneHeading)),
                "AC" => items.push(Item::Element(ElementMacro::Action)),
                "CH" => items.push(Item::Element(ElementMacro::Character)),
                "PA" => items.push(Item::Element(ElementMacro::Parenthetical)),
                "DL" => items.push(Item::Element(ElementMacro::Dialogue)),
                "TR" => items.push(Item::Element(ElementMacro::TransitionRight)),
                "TL" => items.push(Item::Element(ElementMacro::TransitionLeft)),
                "ST" => items.push(Item::Element(ElementMacro::Shot)),
                "FI" => items.push(Item::Element(ElementMacro::FadeIn)),
                "CT" => items.push(Item::Element(ElementMacro::TitleCenter)),
                "CL" => items.push(Item::Element(ElementMacro::ContactLeft)),
                other => {
                    return Err(ParseError {
                        line: line_no,
                        message: format!("unknown request .{other}"),
                    })
                }
            }
            continue;
        }

        items.push(Item::Text(decode_escapes(raw)));
    }

    Ok(items)
}

fn measure(arg: &str, line: usize, request: &str) -> Result<f32, ParseError> {
    parse_measure(arg).ok_or_else(|| ParseError {
        line,
        message: format!("bad .{request} argument: {arg}"),
    })
}

fn parse_measure(arg: &str) -> Option<f32> {
    let text = arg.trim();
    if text.is_empty() {
        return None;
    }
    let (number, scale) = if let Some(rest) = text.strip_suffix('i') {
        (rest, 72.0)
    } else if let Some(rest) = text.strip_suffix('p') {
        (rest, 1.0)
    } else if let Some(rest) = text.strip_suffix('c') {
        (rest, 72.0 / 2.54)
    } else if let Some(rest) = text.strip_suffix('P') {
        (rest, 12.0)
    } else if let Some(rest) = text.strip_suffix('m') {
        (rest, 12.0)
    } else {
        (text, 1.0)
    };
    number.trim().parse::<f32>().ok().map(|n| n * scale)
}

fn parse_number(arg: &str) -> Option<f32> {
    arg.split_whitespace().next()?.parse::<f32>().ok()
}

fn parse_space(arg: &str) -> Option<SpaceAmount> {
    let text = arg.trim();
    if let Some(absolute) = text.strip_prefix('|') {
        return Some(SpaceAmount {
            value: parse_measure(absolute)?,
            unit: Unit::Absolute,
        });
    }
    let has_unit = text
        .chars()
        .last()
        .is_some_and(|c| matches!(c, 'i' | 'p' | 'c' | 'P' | 'm'));
    Some(SpaceAmount {
        value: if has_unit {
            parse_measure(text)?
        } else {
            parse_number(text)?
        },
        unit: if has_unit { Unit::Points } else { Unit::Lines },
    })
}

fn parse_tab(arg: &str) -> Option<f32> {
    let mut text = arg.trim();
    if text.ends_with('R') || text.ends_with('C') || text.ends_with('L') {
        text = &text[..text.len() - 1];
    }
    parse_measure(text)
}

fn decode_escapes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('\\') => out.push('\\'),
            Some('&') => {}
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_settings_elements_and_braces() {
        let src = ".pl 9.8i\n.po 1.5i\n.ll 6i\n.ps 12\n.vs 14\n.ta 6iR\n\
                   .de CH\n.  in 2i\n.  ll \\n[LL]u\n..\n\
                   .SH\nINT. ROOM - DAY\t1\n.br\n.AC\nAction.\n.bp\n";
        let items = parse(src).unwrap();
        assert!(
            matches!(items[0], Item::Setting(Setting::PageLength(v)) if (v - 705.6).abs() < 0.01)
        );
        assert!(
            matches!(items[5], Item::Setting(Setting::RightTab(Some(v))) if (v - 432.0).abs() < 0.01)
        );
        assert!(items.contains(&Item::Element(ElementMacro::SceneHeading)));
        assert!(items.contains(&Item::Text("INT. ROOM - DAY\t1".into())));
        assert!(items.contains(&Item::Break));
        assert!(items.contains(&Item::Element(ElementMacro::Action)));
        assert_eq!(items.last(), Some(&Item::PageBreak));
    }

    #[test]
    fn macro_body_contents_are_not_emitted_as_items() {
        let items = parse(".de CH\n.  in 2i\n..\n.AC\nX\n").unwrap();
        assert!(!items
            .iter()
            .any(|i| matches!(i, Item::Setting(Setting::Indent(_)))));
    }

    #[test]
    fn absolute_space_is_preserved() {
        let items = parse(".sp |8.5i\n").unwrap();
        assert_eq!(
            items[0],
            Item::Space(SpaceAmount {
                value: 612.0,
                unit: Unit::Absolute
            })
        );
    }

    #[test]
    fn unknown_request_names_the_line() {
        let err = parse(".pl 9.8i\n.zz 1\n").unwrap_err();
        assert!(err.to_string().contains(".zz"), "{err}");
        assert!(err.to_string().contains("2"), "{err}");
    }

    #[test]
    fn escapes_round_trip() {
        let items = parse("A\\\\B\n\\&.HELLO\n").unwrap();
        assert_eq!(items[0], Item::Text("A\\B".into()));
        assert_eq!(items[1], Item::Text(".HELLO".into()));
    }

    #[test]
    fn parses_a_full_emitted_document() {
        use crate::domain::export::render_troff;
        use crate::domain::model::{Element, ElementKind, Script};

        let script = Script {
            scene_numbers: true,
            elements: vec![
                Element {
                    kind: ElementKind::SceneHeading,
                    text: "INT. ROOM - DAY".into(),
                },
                Element {
                    kind: ElementKind::Action,
                    text: "Action.".into(),
                },
            ],
            ..Default::default()
        };
        let items = parse(&render_troff(&script)).unwrap();
        assert!(items
            .iter()
            .any(|i| matches!(i, Item::Element(ElementMacro::SceneHeading))));
        assert!(items
            .iter()
            .any(|i| matches!(i, Item::Text(text) if text.contains("INT. ROOM - DAY"))));
    }

    #[test]
    fn parses_the_shot_macro() {
        let items = parse(".ST\nCLOSE ON THE TICKET\n").unwrap();
        assert_eq!(items[0], Item::Element(ElementMacro::Shot));
    }
}
