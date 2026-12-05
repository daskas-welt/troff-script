mod app;
mod export;
mod input;
mod model;
mod store;
mod ui;

use anyhow::Result;

fn main() -> Result<()> {
    app::run()
}
