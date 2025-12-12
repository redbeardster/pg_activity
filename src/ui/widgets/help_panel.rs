use ratatui::{
    layout::Rect,
    style::{Color, Style, Modifier},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Clear, Wrap},
    Frame,
};

pub struct HelpPanel {
    pub visible: bool,
}

impl HelpPanel {
    pub fn new() -> Self {
        Self { visible: false }
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    pub fn render(&self, f: &mut Frame, area: Rect) {
        if !self.visible {
            return;
        }

        // Clear the area first
        f.render_widget(Clear, area);

        let lines = vec![
            Line::from(vec![
                Span::styled("Navigation", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(vec![
                Span::raw("  ↑/↓: Select process"),
                Span::raw("  ←/→: Select column"),
            ]),
            Line::from(vec![
                Span::raw("  +/-: Adjust column width"),
                Span::raw("  Enter: Show query details"),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Actions", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(vec![
                Span::raw("  [p]: Pause/Resume refresh"),
                Span::raw("  [r]: Refresh now"),
            ]),
            Line::from(vec![
                Span::raw("  [k]: Kill selected process"),
                Span::raw("  [c]: Cancel selected query"),
            ]),
            Line::from(vec![
                Span::raw("  [i]: Toggle idle processes"),
                Span::raw("  [w]: Toggle waiting processes"),
            ]),
            Line::from(vec![
                Span::raw("  [b]: Toggle blocked processes"),
                Span::raw("  [f]: Set filter"),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Display", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(vec![
                Span::raw("  [s]: Change sort column"),
                Span::raw("  [R]: Reverse sort order"),
            ]),
            Line::from(vec![
                Span::raw("  [W]: Toggle query wrap"),
                Span::raw("  [F1/h]: This help"),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Other", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(vec![
                Span::raw("  [q]: Quit"),
                Span::raw("  [?]: Quick help"),
                Span::raw("  [ESC]: Cancel/Close"),
            ]),
        ];

        let block = Block::default()
            .borders(Borders::ALL)
            .title("Help (Press F1 or ESC to close)")
            .border_style(Style::default().fg(Color::Yellow));

        let paragraph = Paragraph::new(lines)
            .block(block)
            .style(Style::default().fg(Color::White))
            .wrap(Wrap { trim: true });

        f.render_widget(paragraph, area);
    }
}
