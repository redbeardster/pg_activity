use ratatui::{
    layout::Rect,
    style::{Color, Style, Modifier},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Clear, Wrap},
    Frame,
};

pub struct FilterInput {
    pub visible: bool,
    pub input: String,
    pub cursor_position: usize,
    pub history: Vec<String>,
    pub history_index: usize,
}

impl FilterInput {
    pub fn new() -> Self {
        Self {
            visible: false,
            input: String::new(),
            cursor_position: 0,
            history: Vec::new(),
            history_index: 0,
        }
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
        if !self.visible {
            if !self.input.is_empty() {
                self.history.push(self.input.clone());
            }
            self.input.clear();
            self.cursor_position = 0;
            self.history_index = self.history.len();
        }
    }

    pub fn add_char(&mut self, c: char) {
        self.input.insert(self.cursor_position, c);
        self.cursor_position += 1;
    }

    pub fn delete_char(&mut self) {
        if self.cursor_position > 0 {
            self.input.remove(self.cursor_position - 1);
            self.cursor_position -= 1;
        }
    }

    pub fn delete_forward(&mut self) {
        if self.cursor_position < self.input.len() {
            self.input.remove(self.cursor_position);
        }
    }

    pub fn move_cursor_left(&mut self) {
        if self.cursor_position > 0 {
            self.cursor_position -= 1;
        }
    }

    pub fn move_cursor_right(&mut self) {
        if self.cursor_position < self.input.len() {
            self.cursor_position += 1;
        }
    }

    pub fn clear(&mut self) {
        self.input.clear();
        self.cursor_position = 0;
    }

    pub fn history_previous(&mut self) {
        if !self.history.is_empty() && self.history_index > 0 {
            self.history_index -= 1;
            self.input = self.history[self.history_index].clone();
            self.cursor_position = self.input.len();
        }
    }

    pub fn history_next(&mut self) {
        if self.history_index < self.history.len() {
            self.history_index += 1;
            if self.history_index < self.history.len() {
                self.input = self.history[self.history_index].clone();
            } else {
                self.input.clear();
            }
            self.cursor_position = self.input.len();
        }
    }

    pub fn render(&self, f: &mut Frame, area: Rect) {
        if !self.visible {
            return;
        }

        // Clear the area first
        f.render_widget(Clear, area);

        let cursor_pos = self.cursor_position.min(self.input.len());
        let display_input = if self.input.is_empty() {
            "Enter filter pattern".to_string()
        } else {
            self.input.clone()
        };

        let history_info = if !self.history.is_empty() {
            format!(" (History: {}/{})", self.history_index + 1, self.history.len())
        } else {
            String::new()
        };

        let lines = vec![
            Line::from(vec![
                Span::styled("Filter: ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                Span::styled(&display_input, Style::default().fg(Color::Cyan)),
            ]),
            Line::from(vec![
                Span::styled("Press Enter to apply, Esc to cancel", Style::default().fg(Color::Green)),
                Span::styled(&history_info, Style::default().fg(Color::Magenta)),
            ]),
            Line::from(vec![
                Span::styled("Tip: Use ↑/↓ for history, Ctrl+U to clear", Style::default().fg(Color::Blue)),
            ]),
        ];

        let block = Block::default()
            .borders(Borders::ALL)
            .title("Filter Input")
            .border_style(Style::default().fg(Color::Green));

        let paragraph = Paragraph::new(lines)
            .block(block)
            .style(Style::default().fg(Color::White))
            .wrap(Wrap { trim: true });

        f.render_widget(paragraph, area);

        // Рендерим курсор
        if self.visible && !self.input.is_empty() {
            let cursor_x = area.x + 8 + cursor_pos as u16; // "Filter: " = 8 chars
            let cursor_y = area.y + 1;

            if cursor_x < area.x + area.width - 1 {
                f.set_cursor(cursor_x, cursor_y);
            }
        }
    }
}
