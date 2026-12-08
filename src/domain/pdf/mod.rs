pub mod paginate;
pub mod parse;
pub mod write;

use crate::domain::layout::PageMetrics;
use crate::domain::model::Paper;

pub use paginate::{paginate, Page, PlacedLine, Segment};
pub use parse::{
    parse, Align, ElementMacro, Item, ParseError, Setting, SpaceAmount, Unit,
};
pub use write::write_pdf;

/// Render a troff stream produced by `render_troff` to PDF bytes.
pub fn render(troff: &str, paper: Paper) -> anyhow::Result<Vec<u8>> {
    let metrics = PageMetrics::for_paper(paper);
    let items = parse(troff)?;
    let pages = paginate(&items, &metrics);
    write_pdf(&pages, &metrics)
}
