use anyhow::Result;
use crossterm::cursor::Show;
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::ExecutableCommand;
use ratatui::prelude::*;
use std::io::{stdout, Stdout};
use std::panic;

pub struct TerminalGuard {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl TerminalGuard {
    pub fn enter() -> Result<Self> {
        terminal::enable_raw_mode()?;
        let result = (|| -> Result<Self> {
            let mut out = stdout();
            out.execute(EnterAlternateScreen)?;
            let backend = CrosstermBackend::new(out);
            let mut terminal = Terminal::new(backend)?;
            terminal.hide_cursor()?;
            Ok(Self { terminal })
        })();
        if result.is_err() {
            let _ = terminal::disable_raw_mode();
            let _ = stdout().execute(LeaveAlternateScreen);
        }
        result
    }

    pub fn terminal(&mut self) -> &mut Terminal<CrosstermBackend<Stdout>> {
        &mut self.terminal
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        let _ = self.terminal.backend_mut().execute(Show);
        let _ = self.terminal.backend_mut().execute(LeaveAlternateScreen);
    }
}

pub fn install_panic_hook() {
    let original = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = terminal::disable_raw_mode();
        let mut out = stdout();
        let _ = out.execute(Show);
        let _ = out.execute(LeaveAlternateScreen);
        original(info);
    }));
}
