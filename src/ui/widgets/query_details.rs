use ratatui::{
    layout::Rect,
    style::{Color, Style, Modifier},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Clear, Wrap},
    Frame,
};
use crate::types::Backend as PgBackend;

pub struct QueryDetails {
    pub visible: bool,
    pub scroll: u16,
}

impl QueryDetails {
    pub fn new() -> Self {
        Self {
            visible: false,
            scroll: 0,
        }
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
        self.scroll = 0;
    }

    pub fn scroll_up(&mut self) {
        if self.scroll > 0 {
            self.scroll -= 1;
        }
    }

    pub fn scroll_down(&mut self) {
        self.scroll += 1;
    }

    pub fn render(&mut self, f: &mut Frame, area: Rect, backend: Option<&PgBackend>) {
        if !self.visible || backend.is_none() {
            return;
        }

        let backend = backend.unwrap();

        // Clear the area first
        f.render_widget(Clear, area);

        let lines = vec![
            Line::from(vec![
                Span::styled("Query Details", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(vec![
                Span::styled("PID: ", Style::default().fg(Color::Cyan)),
                Span::styled(backend.pid.to_string(), Style::default().fg(Color::White)),
                Span::styled(" | Database: ", Style::default().fg(Color::Cyan)),
                Span::styled(&backend.database, Style::default().fg(Color::White)),
                Span::styled(" | User: ", Style::default().fg(Color::Cyan)),
                Span::styled(&backend.username, Style::default().fg(Color::White)),
            ]),
            Line::from(vec![
                Span::styled("State: ", Style::default().fg(Color::Cyan)),
                Span::styled(format!("{:?}", backend.state), Style::default().fg(Color::Green)),
                Span::styled(" | Duration: ", Style::default().fg(Color::Cyan)),
                Span::styled(format_duration(&backend.query_duration), Style::default().fg(Color::Yellow)),
                Span::styled(" | Type: ", Style::default().fg(Color::Cyan)),
                Span::styled(&backend.backend_type, Style::default().fg(Color::White)),
            ]),
            Line::from(vec![
                Span::styled("Client: ", Style::default().fg(Color::Cyan)),
                Span::styled(
                    backend.client_addr.as_deref().unwrap_or("local"),
                    Style::default().fg(Color::White)
                ),
                Span::styled(" | Started: ", Style::default().fg(Color::Cyan)),
                Span::styled(
                    backend.backend_start.format("%Y-%m-%d %H:%M:%S").to_string(),
                    Style::default().fg(Color::White)
                ),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Full Query:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(vec![
                Span::styled(&backend.query, Style::default().fg(Color::Gray)),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Press ESC to close, ↑/↓ to scroll", Style::default().fg(Color::Blue)),
            ]),
        ];

        let block = Block::default()
            .borders(Borders::ALL)
            .title("Query Details (Press ESC to close)")
            .border_style(Style::default().fg(Color::Yellow));

        let paragraph = Paragraph::new(lines)
            .block(block)
            .style(Style::default().fg(Color::White))
            .wrap(Wrap { trim: true })
            .scroll((self.scroll, 0));

        f.render_widget(paragraph, area);
    }
}

fn format_duration(duration: &std::time::Duration) -> String {
    let secs = duration.as_secs();
    if secs < 60 {
        format!("{} seconds", secs)
    } else if secs < 3600 {
        format!("{} minutes {} seconds", secs / 60, secs % 60)
    } else {
        format!("{} hours {} minutes", secs / 3600, (secs % 3600) / 60)
    }
}
