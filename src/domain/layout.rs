use crate::domain::model::Paper;

/// Courier is a Base-14 font with a fixed 0.6 em advance.
pub const COURIER_ADVANCE_EM: f32 = 0.6;
pub const FONT_SIZE_PT: f32 = 12.0;
pub const LEADING_PT: f32 = 14.0;

/// Page geometry in PDF points, one point being 1/72 inch.
///
/// Values mirror the troff preamble emitted by [`crate::domain::export::render_troff`]:
/// `page_length_pt` is `.pl`, `page_offset_pt` is `.po`, `line_length_pt` is `.ll`,
/// and the indent fields are the `.in` values chosen by the element macros.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageMetrics {
    pub page_width_pt: f32,
    pub page_height_pt: f32,
    pub page_length_pt: f32,
    pub page_offset_pt: f32,
    pub line_length_pt: f32,
    pub character_indent_pt: f32,
    pub parenthetical_indent_pt: f32,
    pub parenthetical_line_length_pt: f32,
    pub dialogue_indent_pt: f32,
    pub dialogue_line_length_pt: f32,
    pub transition_indent_pt: f32,
}

impl PageMetrics {
    pub fn for_paper(paper: Paper) -> Self {
        match paper {
            Paper::Letter => Self {
                page_width_pt: 8.5 * 72.0,
                page_height_pt: 11.0 * 72.0,
                page_length_pt: 9.8 * 72.0,
                page_offset_pt: 1.5 * 72.0,
                line_length_pt: 6.0 * 72.0,
                character_indent_pt: 2.0 * 72.0,
                parenthetical_indent_pt: 1.5 * 72.0,
                parenthetical_line_length_pt: 4.0 * 72.0,
                dialogue_indent_pt: 1.0 * 72.0,
                dialogue_line_length_pt: 4.5 * 72.0,
                transition_indent_pt: 4.0 * 72.0,
            },
            Paper::A4 => Self {
                page_width_pt: 595.28,
                page_height_pt: 841.89,
                page_length_pt: 10.49 * 72.0,
                page_offset_pt: 1.5 * 72.0,
                line_length_pt: 5.77 * 72.0,
                character_indent_pt: 1.9233 * 72.0,
                parenthetical_indent_pt: 1.4425 * 72.0,
                parenthetical_line_length_pt: 3.8467 * 72.0,
                dialogue_indent_pt: 0.9617 * 72.0,
                dialogue_line_length_pt: 4.3275 * 72.0,
                transition_indent_pt: 3.8467 * 72.0,
            },
        }
    }

    /// Right edge of the text block. `line_length` is measured from the page
    /// offset, so indentation narrows the usable width.
    pub fn text_right_pt(&self) -> f32 {
        self.page_offset_pt + self.line_length_pt
    }
}

pub fn text_width_pt(text: &str) -> f32 {
    text.chars().count() as f32 * COURIER_ADVANCE_EM * FONT_SIZE_PT
}

pub fn chars_per_line(width_pt: f32) -> usize {
    // `+ 1e-4` keeps exact multiples (432 / 7.2) from flooring to one less.
    ((width_pt / (COURIER_ADVANCE_EM * FONT_SIZE_PT)) + 1e-4).floor() as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::Paper;

    #[test]
    fn letter_metrics_match_emitted_preamble() {
        let m = PageMetrics::for_paper(Paper::Letter);
        assert!((m.page_width_pt - 612.0).abs() < 0.01);
        assert!((m.page_height_pt - 792.0).abs() < 0.01);
        assert!((m.page_length_pt - 705.6).abs() < 0.01); // .pl 9.8i
        assert!((m.page_offset_pt - 108.0).abs() < 0.01); // .po 1.5i
        assert!((m.line_length_pt - 432.0).abs() < 0.01); // .ll 6i
        assert!((m.character_indent_pt - 144.0).abs() < 0.01);
        assert!((m.parenthetical_indent_pt - 108.0).abs() < 0.01);
        assert!((m.parenthetical_line_length_pt - 288.0).abs() < 0.01);
        assert!((m.dialogue_indent_pt - 72.0).abs() < 0.01);
        assert!((m.dialogue_line_length_pt - 324.0).abs() < 0.01);
        assert!((m.transition_indent_pt - 288.0).abs() < 0.01);
        assert!((m.text_right_pt() - 540.0).abs() < 0.01);
    }

    #[test]
    fn a4_metrics_match_emitted_preamble() {
        let m = PageMetrics::for_paper(Paper::A4);
        assert!((m.page_width_pt - 595.28).abs() < 0.1);
        assert!((m.page_height_pt - 841.89).abs() < 0.1);
        assert!((m.page_length_pt - 755.28).abs() < 0.01); // .pl 10.49i
        assert!((m.line_length_pt - 415.44).abs() < 0.01); // .ll 5.77i
        assert!((m.character_indent_pt - 138.4776).abs() < 0.01);
        assert!((m.dialogue_line_length_pt - 311.58).abs() < 0.01);
        assert!((m.transition_indent_pt - 276.9624).abs() < 0.01);
    }

    #[test]
    fn courier_fits_sixty_characters_in_six_inches() {
        assert_eq!(chars_per_line(432.0), 60);
        assert_eq!(chars_per_line(415.44), 57);
    }

    #[test]
    fn courier_advance_is_six_tenths_em() {
        assert!((text_width_pt("ABC") - 21.6).abs() < 0.001);
    }
}
