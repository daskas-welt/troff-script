use anyhow::Result;
use printpdf::{
    BuiltinFont, Op, PdfDocument, PdfFontHandle, PdfPage, PdfSaveOptions, Point, Pt, TextItem,
};

use crate::domain::layout::{PageMetrics, FONT_SIZE_PT};

use super::paginate::Page;

/// Write the laid-out pages as a PDF using the Base-14 Courier font.
///
/// `printpdf` serializes built-in fonts as WinAnsi bytes and replaces
/// characters outside Windows-1252 with `?`, so no font file or encoder is
/// needed here.
pub fn write_pdf(pages: &[Page], metrics: &PageMetrics) -> Result<Vec<u8>> {
    let mut document = PdfDocument::new("Screenplay");
    let mut pdf_pages = Vec::with_capacity(pages.len());

    for page in pages {
        let mut ops = Vec::new();
        if let Some(header) = &page.header {
            ops.extend(text_ops(
                &header.text,
                header.x_pt,
                30.0,
                metrics.page_height_pt,
            ));
        }
        for line in &page.lines {
            for segment in &line.segments {
                ops.extend(text_ops(
                    &segment.text,
                    segment.x_pt,
                    line.y_pt,
                    metrics.page_height_pt,
                ));
            }
        }
        pdf_pages.push(PdfPage::new(
            Pt(metrics.page_width_pt).into(),
            Pt(metrics.page_height_pt).into(),
            ops,
        ));
    }

    let mut warnings = Vec::new();
    Ok(document
        .with_pages(pdf_pages)
        .save(&PdfSaveOptions::default(), &mut warnings))
}

fn text_ops(text: &str, x_pt: f32, y_from_top_pt: f32, page_height_pt: f32) -> Vec<Op> {
    if text.is_empty() {
        return Vec::new();
    }
    vec![
        Op::StartTextSection,
        Op::SetTextCursor {
            pos: Point::new(
                Pt(x_pt).into(),
                Pt(page_height_pt - y_from_top_pt).into(),
            ),
        },
        Op::SetFont {
            font: PdfFontHandle::Builtin(BuiltinFont::Courier),
            size: Pt(FONT_SIZE_PT),
        },
        Op::ShowText {
            items: vec![TextItem::Text(text.to_string())],
        },
        Op::EndTextSection,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::layout::PageMetrics;
    use crate::domain::model::Paper;
    use crate::domain::pdf::paginate::{PlacedLine, Segment};

    fn metrics() -> PageMetrics {
        PageMetrics::for_paper(Paper::Letter)
    }

    #[test]
    fn pdf_has_expected_header_and_page_count() {
        let pages = vec![
            Page {
                number: 1,
                header: None,
                lines: vec![],
            },
            Page {
                number: 2,
                header: None,
                lines: vec![],
            },
        ];
        let bytes = write_pdf(&pages, &metrics()).unwrap();
        assert!(bytes.starts_with(b"%PDF-1."));
        let doc = lopdf::Document::load_mem(&bytes).unwrap();
        assert_eq!(doc.get_pages().len(), 2);
    }

    #[test]
    fn text_is_extractable() {
        let pages = vec![Page {
            number: 1,
            header: None,
            lines: vec![PlacedLine {
                y_pt: 100.0,
                segments: vec![Segment {
                    x_pt: 108.0,
                    text: "INT. ROOM - DAY".into(),
                }],
            }],
        }];
        let bytes = write_pdf(&pages, &metrics()).unwrap();
        let doc = lopdf::Document::load_mem(&bytes).unwrap();
        let text = doc.extract_text(&[1]).unwrap();
        assert!(text.contains("INT. ROOM - DAY"), "{text}");
    }

    #[test]
    fn unsupported_characters_are_replaced() {
        let pages = vec![Page {
            number: 1,
            header: None,
            lines: vec![PlacedLine {
                y_pt: 100.0,
                segments: vec![Segment {
                    x_pt: 108.0,
                    text: "名前 😀".into(),
                }],
            }],
        }];
        let bytes = write_pdf(&pages, &metrics()).unwrap();
        let doc = lopdf::Document::load_mem(&bytes).unwrap();
        let text = doc.extract_text(&[1]).unwrap();
        assert!(!text.contains('名'), "{text}");
        assert!(!text.contains('😀'), "{text}");
    }

    #[test]
    fn winansi_characters_survive() {
        let pages = vec![Page {
            number: 1,
            header: None,
            lines: vec![PlacedLine {
                y_pt: 100.0,
                segments: vec![Segment {
                    x_pt: 108.0,
                    text: "café — “quote”".into(),
                }],
            }],
        }];
        let bytes = write_pdf(&pages, &metrics()).unwrap();
        let doc = lopdf::Document::load_mem(&bytes).unwrap();
        let text = doc.extract_text(&[1]).unwrap();
        assert!(text.contains("café"), "{text}");
        assert!(text.contains('—'), "{text}");
    }
}
