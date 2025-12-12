use ratatui::{
    layout::{Constraint, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Row, Table, TableState},
    Frame,
};
use crate::types::{Backend as PgBackend, BackendState, WaitEventType, SortField, SortOrder};
use crate::config::Config;
use std::time::Duration;

pub struct BackendTable {
    pub state: TableState,
    pub scroll_offset: u16,
    pub selected_column: usize,
    pub column_widths: [u16; 12],
}

impl BackendTable {
    pub fn new() -> Self {
        Self {
            state: TableState::default(),
            scroll_offset: 0,
            selected_column: 0,
            column_widths: [6, 12, 12, 15, 8, 10, 10, 10, 10, 10, 8, 40],
        }
    }

    pub fn next(&mut self) {
        let i = match self.state.selected() {
            Some(i) => {
                if i >= 99 { 0 } else { i + 1 }
            }
            None => 0,
        };
        self.state.select(Some(i));
    }

    pub fn previous(&mut self) {
        let i = match self.state.selected() {
            Some(i) => {
                if i == 0 { 99 } else { i - 1 }
            }
            None => 0,
        };
        self.state.select(Some(i));
    }

    pub fn next_column(&mut self) {
        self.selected_column = (self.selected_column + 1) % self.column_widths.len();
    }

    pub fn previous_column(&mut self) {
        self.selected_column = if self.selected_column == 0 {
            self.column_widths.len() - 1
        } else {
            self.selected_column - 1
        };
    }

    pub fn increase_column_width(&mut self) {
        if self.column_widths[self.selected_column] < 100 {
            self.column_widths[self.selected_column] += 1;
        }
    }

    pub fn decrease_column_width(&mut self) {
        if self.column_widths[self.selected_column] > 3 {
            self.column_widths[self.selected_column] -= 1;
        }
    }

    pub fn reset_column_widths(&mut self) {
        self.column_widths = [6, 12, 12, 15, 8, 10, 10, 10, 10, 10, 8, 40];
    }

    pub fn get_selected_pid(&self, backends: &[PgBackend], filtered_indices: &[usize]) -> Option<i32> {
        if let Some(selected) = self.state.selected() {
            if let Some(&index) = filtered_indices.get(selected) {
                if let Some(backend) = backends.get(index) {
                    return Some(backend.pid);
                }
            }
        }
        None
    }

    pub fn render(
        &mut self,
        f: &mut Frame,
        area: Rect,
        backends: &[PgBackend],
        config: &Config,
        show_idle: bool,
        filter: &str,
        sort_field: &SortField,
        sort_order: &SortOrder,
    ) -> Vec<usize> {
        // Фильтрация
        let mut filtered_backends: Vec<&PgBackend> = backends
            .iter()
            .filter(|b| {
                if !show_idle && matches!(b.state, BackendState::Idle) {
                    return false;
                }

                if !filter.is_empty() {
                    let filter_lower = filter.to_lowercase();
                    b.pid.to_string().contains(&filter_lower) ||
                    b.database.to_lowercase().contains(&filter_lower) ||
                    b.username.to_lowercase().contains(&filter_lower) ||
                    b.query.to_lowercase().contains(&filter_lower)
                } else {
                    true
                }
            })
            .collect();

        // Сортировка
        filtered_backends.sort_by(|a, b| a.compare(b, sort_field, sort_order));

        // Подготавливаем данные для таблицы
        let rows: Vec<Row> = filtered_backends
            .iter()
            .map(|backend| {
                let state_color = match backend.state {
                    BackendState::Active => Color::Green,
                    BackendState::Idle => Color::Yellow,
                    BackendState::IdleInTransaction => Color::Red,
                    BackendState::IdleInTransactionAborted => Color::Magenta,
                    BackendState::FastpathFunctionCall => Color::Cyan,
                    BackendState::Disabled => Color::DarkGray,
                    BackendState::Unknown => Color::Gray,
                };

                let wait_event_color = match &backend.wait_event_type {
                    Some(WaitEventType::Lock) => Color::Red,
                    Some(WaitEventType::LwLock) => Color::Yellow,
                    Some(WaitEventType::BufferPin) => Color::Magenta,
                    Some(WaitEventType::Activity) => Color::Cyan,
                    Some(WaitEventType::Extension) => Color::Blue,
                    Some(WaitEventType::Client) => Color::Green,
                    Some(WaitEventType::IPC) => Color::LightBlue,
                    Some(WaitEventType::Timeout) => Color::LightRed,
                    Some(WaitEventType::IO) => Color::LightMagenta,
                    Some(WaitEventType::Other) => Color::Gray,
                    None => Color::DarkGray,
                };

                let wait_event = backend.wait_event.as_deref().unwrap_or("-");
                let blocked = if !backend.blocking_pids.is_empty() {
                    "BLOCKED"
                } else {
                    ""
                };

                let client_info = if let (Some(addr), Some(port)) = (&backend.client_addr, backend.client_port) {
                    format!("{}:{}", addr, port)
                } else if let Some(addr) = &backend.client_addr {
                    addr.clone()
                } else {
                    "local".to_string()
                };

                // Форматируем время
                let query_duration_str = format_duration(&backend.query_duration);
                let xact_duration_str = backend.xact_duration.as_ref()
                    .map(format_duration)
                    .unwrap_or_else(|| "-".to_string());

                // Обрезаем запрос если нужно
                let query = if config.wrap_query {
                    backend.query.clone()
                } else {
                    let max_len = self.column_widths[11] as usize;
                    if backend.query.len() > max_len {
                        format!("{}...", &backend.query[..max_len.saturating_sub(3)])
                    } else {
                        backend.query.clone()
                    }
                };

                Row::new(vec![
                    Cell::from(Span::styled(
                        backend.pid.to_string(),
                        Style::default().fg(Color::White),
                    )),
                    Cell::from(Span::styled(
                        backend.database.clone(),
                        Style::default().fg(Color::Cyan),
                    )),
                    Cell::from(Span::styled(
                        backend.username.clone(),
                        Style::default().fg(Color::Blue),
                    )),
                    Cell::from(Span::styled(
                        client_info,
                        Style::default().fg(Color::Magenta),
                    )),
                    Cell::from(Span::styled(
                        format_state(&backend.state),
                        Style::default().fg(state_color),
                    )),
                    Cell::from(Span::styled(
                        wait_event.to_string(),
                        Style::default().fg(wait_event_color),
                    )),
                    Cell::from(Span::styled(
                        query_duration_str,
                        Style::default().fg(duration_color(&backend.query_duration)),
                    )),
                    Cell::from(Span::styled(
                        xact_duration_str,
                        Style::default().fg(Color::Yellow),
                    )),
                    Cell::from(Span::styled(
                        backend.backend_type.clone(),
                        Style::default().fg(Color::Green),
                    )),
                    Cell::from(Span::styled(
                        blocked.to_string(),
                        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                    )),
                    Cell::from(Span::styled(
                        "0%".to_string(),
                        Style::default().fg(Color::LightBlue),
                    )),
                    Cell::from(Span::styled(
                        query,
                        Style::default().fg(Color::Gray),
                    )),
                ])
            })
            .collect();

        // Заголовки столбцов
        let header_cells = [
            "PID", "Database", "User", "Client", "State", "Wait", "Query", "Xact", "Type", "Blocked", "Mem%", "Query"
        ].iter().map(|h| Cell::from(*h));

        let header = Row::new(header_cells)
            .style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
            .height(1);

        // Создаем таблицу
        let widths = [
            Constraint::Length(self.column_widths[0]),
            Constraint::Length(self.column_widths[1]),
            Constraint::Length(self.column_widths[2]),
            Constraint::Length(self.column_widths[3]),
            Constraint::Length(self.column_widths[4]),
            Constraint::Length(self.column_widths[5]),
            Constraint::Length(self.column_widths[6]),
            Constraint::Length(self.column_widths[7]),
            Constraint::Length(self.column_widths[8]),
            Constraint::Length(self.column_widths[9]),
            Constraint::Length(self.column_widths[10]),
            Constraint::Min(self.column_widths[11]),
        ];

        let table = Table::new(rows)
            .header(header)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(Line::from(vec![
                        Span::styled("PostgreSQL Activity", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                        Span::raw(format!(" ({} processes)", filtered_backends.len())),
                    ]))
            )
            .widths(&widths)
            .column_spacing(1)
            .highlight_style(Style::default().add_modifier(Modifier::REVERSED));

        f.render_stateful_widget(table, area, &mut self.state);

        // Возвращаем индексы отфильтрованных элементов
        (0..filtered_backends.len()).collect()
    }
}

fn format_duration(duration: &Duration) -> String {
    let secs = duration.as_secs();
    if secs < 60 {
        format!("{}s", secs)
    } else if secs < 3600 {
        format!("{}m{}s", secs / 60, secs % 60)
    } else {
        format!("{}h{}m", secs / 3600, (secs % 3600) / 60)
    }
}

fn format_state(state: &BackendState) -> &'static str {
    match state {
        BackendState::Active => "active",
        BackendState::Idle => "idle",
        BackendState::IdleInTransaction => "idle in xact",
        BackendState::IdleInTransactionAborted => "idle in xact (aborted)",
        BackendState::FastpathFunctionCall => "fastpath",
        BackendState::Disabled => "disabled",
        BackendState::Unknown => "unknown",
    }
}

fn duration_color(duration: &Duration) -> Color {
    let secs = duration.as_secs();
    if secs < 1 {
        Color::Green
    } else if secs < 10 {
        Color::Yellow
    } else if secs < 60 {
        Color::LightRed
    } else {
        Color::Red
    }
}
