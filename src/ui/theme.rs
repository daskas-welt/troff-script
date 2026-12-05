use ratatui::style::{Color, Modifier, Style};

#[derive(Clone, Copy)]
pub struct Theme {
    pub no_color: bool,
}

impl Theme {
    pub fn detect() -> Self {
        let no_color = std::env::var_os("NO_COLOR").is_some()
            || matches!(
                std::env::var("TERM").ok().as_deref(),
                Some("dumb") | Some("")
            );
        Self { no_color }
    }
    pub fn fg(&self) -> Style {
        Style::default()
    }
    pub fn muted(&self) -> Style {
        Style::default().add_modifier(Modifier::DIM)
    }
    pub fn strong(&self) -> Style {
        Style::default().add_modifier(Modifier::BOLD)
    }
    pub fn accent(&self) -> Style {
        if self.no_color {
            Style::default().add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
        } else {
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        }
    }
    pub fn warn(&self) -> Style {
        if self.no_color {
            Style::default().add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Yellow)
        }
    }
    pub fn err(&self) -> Style {
        if self.no_color {
            Style::default().add_modifier(Modifier::BOLD | Modifier::REVERSED)
        } else {
            Style::default().fg(Color::Red)
        }
    }
    pub fn ok(&self) -> Style {
        if self.no_color {
            Style::default().add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Green)
        }
    }
    pub fn border(&self) -> Style {
        self.muted()
    }
    pub fn border_focus(&self) -> Style {
        if self.no_color {
            Style::default().add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Cyan)
        }
    }
    pub fn rev(&self) -> Style {
        Style::default().add_modifier(Modifier::REVERSED)
    }
}
