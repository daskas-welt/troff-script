use unicode_width::UnicodeWidthChar;

pub fn display_width(s: &str) -> usize {
    s.chars()
        .map(|c| UnicodeWidthChar::width(c).unwrap_or(0))
        .sum()
}

pub fn char_count(s: &str) -> usize {
    s.chars().count()
}

pub fn byte_index_at_char(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map(|(i, _)| i)
        .unwrap_or(s.len())
}

#[allow(dead_code)]
pub fn slice_chars(s: &str, start: usize, end: usize) -> String {
    s.chars()
        .skip(start)
        .take(end.saturating_sub(start))
        .collect()
}

pub fn truncate_to_width(s: &str, max_width: usize) -> String {
    if max_width == 0 {
        return String::new();
    }
    let mut out = String::new();
    let mut w = 0usize;
    for ch in s.chars() {
        let cw = UnicodeWidthChar::width(ch).unwrap_or(0);
        if w + cw > max_width {
            break;
        }
        out.push(ch);
        w += cw;
    }
    out
}

pub fn truncate_to_width_ellipsis(s: &str, max_width: usize) -> String {
    let width = display_width(s);
    if width <= max_width {
        return s.to_string();
    }
    if max_width <= 3 {
        return truncate_to_width(s, max_width);
    }
    let mut out = truncate_to_width(s, max_width - 3);
    out.push_str("...");
    out
}

pub fn display_col_at_char(s: &str, char_idx: usize) -> usize {
    s.chars()
        .take(char_idx)
        .map(|c| UnicodeWidthChar::width(c).unwrap_or(0))
        .sum()
}

pub fn wrap_by_width(s: &str, max_width: usize) -> Vec<String> {
    let max_width = max_width.max(1);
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
        let mut cur_w = 0usize;
        let mut last_space: Option<usize> = None; // byte index in cur
        for ch in raw_line.chars() {
            let ch_w = UnicodeWidthChar::width(ch).unwrap_or(0);
            if cur_w + ch_w > max_width && !cur.is_empty() {
                if let Some(space_byte) = last_space {
                    let line = cur[..space_byte].trim_end().to_string();
                    let rest = cur[space_byte..].trim_start().to_string();
                    out.push(line);
                    cur = rest;
                    cur_w = display_width(&cur);
                    last_space = cur.rfind(' ');
                } else {
                    out.push(cur.clone());
                    cur.clear();
                    cur_w = 0;
                    last_space = None;
                }
                // retry current char in fresh/continuation line
                let ch_w2 = UnicodeWidthChar::width(ch).unwrap_or(0);
                if cur_w + ch_w2 > max_width && !cur.is_empty() {
                    out.push(cur.clone());
                    cur.clear();
                    cur_w = 0;
                    last_space = None;
                }
                if ch == ' ' {
                    if cur.is_empty() {
                        continue;
                    }
                    last_space = Some(cur.len());
                }
                cur.push(ch);
                cur_w += ch_w2;
            } else {
                if ch == ' ' {
                    last_space = Some(cur.len());
                }
                cur.push(ch);
                cur_w += ch_w;
            }
        }
        out.push(cur);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn width_handles_cjk_and_emoji() {
        assert_eq!(display_width("abc"), 3);
        assert_eq!(display_width("漢字"), 4);
        assert_eq!(display_width("🙂"), 2);
    }
    #[test]
    fn truncate_ellipsis() {
        assert_eq!(truncate_to_width_ellipsis("hello world", 8), "hello...");
    }
    #[test]
    fn wrap_wide_chars() {
        let lines = wrap_by_width("漢字漢字", 4);
        assert_eq!(lines, vec!["漢字".to_string(), "漢字".to_string()]);
    }
}
