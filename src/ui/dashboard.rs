use std::io;
use std::time::Duration;
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use sysinfo::{SystemExt, CpuExt};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout, Rect},
    widgets::Paragraph,
    Terminal,
};
use crate::types::{Backend as PgBackend, DatabaseStats, SystemInfo, SortField, SortOrder};
use crate::config::Config;
use crate::database::{DatabaseConnection, Queries, MetricsCollector};
use super::widgets::*;

pub struct Dashboard {
    pub backends: Vec<PgBackend>,
    pub db_stats: Vec<DatabaseStats>,
    pub system_info: SystemInfo,
    pub config: Config,
    pub db_conn: Option<DatabaseConnection>,
    pub metrics_collector: MetricsCollector,

    // UI состояние
    pub backend_table: BackendTable,
    pub help_panel: HelpPanel,
    pub filter_input: FilterInput,
    pub query_details: QueryDetails,

    // Настройки
    pub show_idle: bool,
    pub show_waiting: bool,
    pub show_blocked: bool,
    pub paused: bool,
    pub sort_field: SortField,
    pub sort_order: SortOrder,

    // Внутреннее состояние
    filtered_indices: Vec<usize>,
    last_refresh_time: Option<std::time::Instant>,
    refresh_count: u64,
    error_message: Option<String>,
}

impl Dashboard {
    pub fn new(config: Config) -> Self {
        let metrics_collector = MetricsCollector::new();

        let system_info = SystemInfo {
            timestamp: chrono::Utc::now(),
            hostname: metrics_collector.system.host_name().unwrap_or_else(|| "unknown".to_string()),
            postgres_version: String::new(),
            total_connections: 0,
            max_connections: 0,
            memory_used: 0,
            memory_total: 0,
            cpu_usage: 0.0,
        };

        Self {
            backends: Vec::new(),
            db_stats: Vec::new(),
            system_info,
            config: config.clone(),
            db_conn: None,
            metrics_collector,
            backend_table: BackendTable::new(),
            help_panel: HelpPanel::new(),
            filter_input: FilterInput::new(),
            query_details: QueryDetails::new(),
            show_idle: config.show_idle,
            show_waiting: config.show_waiting,
            show_blocked: config.show_blocked,
            paused: false,
            sort_field: SortField::Pid,
            sort_order: SortOrder::Ascending,
            filtered_indices: Vec::new(),
            last_refresh_time: None,
            refresh_count: 0,
            error_message: None,
        }
    }

    pub async fn run(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // Подключаемся к БД
        self.connect_to_database().await?;

        // Первоначальная загрузка данных
        self.refresh_all_data().await?;

        // Настраиваем терминал
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        terminal.clear()?;
        terminal.hide_cursor()?;

        // Главный цикл событий
        let result = self.event_loop(&mut terminal).await;

        // Восстанавливаем терминал
        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        terminal.show_cursor()?;

        result
    }

    async fn event_loop<B: Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut last_refresh = tokio::time::Instant::now();

        loop {
            // Обработка событий с таймаутом
            let timeout = if self.paused || !self.config.is_auto_refresh() ||
                           self.filter_input.visible || self.query_details.visible {
                Duration::from_secs(3600)
            } else {
                self.config.refresh_interval()
                    .checked_sub(last_refresh.elapsed())
                    .unwrap_or(Duration::ZERO)
            };

            if event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
                    if self.handle_key(key).await? {
                        break;
                    }
                }
            }

            // Обновляем данные если нужно
            if !self.paused &&
               self.config.is_auto_refresh() &&
               !self.filter_input.visible &&
               !self.query_details.visible &&
               last_refresh.elapsed() >= self.config.refresh_interval() {
                if let Err(e) = self.refresh_all_data().await {
                    self.error_message = Some(format!("Refresh error: {}", e));
                } else {
                    self.error_message = None;
                }
                last_refresh = tokio::time::Instant::now();
                self.refresh_count += 1;
            }

            // Отрисовываем UI
            if let Err(e) = self.draw(terminal) {
                log::error!("Draw error: {}", e);
                break;
            }
        }

        Ok(())
    }

    fn draw<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> Result<(), io::Error> {
        terminal.draw(|f| {
            let size = f.size();

            if self.help_panel.visible {
                let help_area = centered_rect(60, 70, size);
                self.help_panel.render(f, help_area);
                return;
            }

            if self.filter_input.visible {
                let filter_area = centered_rect(60, 20, size);
                self.filter_input.render(f, filter_area);
                return;
            }

            if self.query_details.visible {
                let details_area = centered_rect(80, 80, size);
                if let Some(selected) = self.backend_table.state.selected() {
                    if let Some(&index) = self.filtered_indices.get(selected) {
                        let selected_backend = self.backends.get(index);
                        self.query_details.render(f, details_area, selected_backend);
                    }
                }
                return;
            }

            // Основной layout
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .margin(1)
                .constraints([
                    Constraint::Length(3),  // System info
                    Constraint::Length(8),  // Database stats
                    Constraint::Min(10),    // Backend table
                    Constraint::Length(3),  // Status bar
                ])
                .split(size);

            // System info
            self.update_system_metrics();
            SystemInfoWidget::render(f, chunks[0], &self.system_info);

            // Database stats
            if !self.db_stats.is_empty() {
                DatabaseStatsWidget::render(f, chunks[1], &self.db_stats);
            }

            // Backend table
            self.filtered_indices = self.backend_table.render(
                f,
                chunks[2],
                &self.backends,
                &self.config,
                self.show_idle,
                &self.filter_input.input,
                &self.sort_field,
                &self.sort_order,
            );

            // Status bar
            self.render_status_bar(f, chunks[3]);

            // Показываем ошибку если есть
            if let Some(error) = &self.error_message {
                let error_area = Rect {
                    x: size.x + 1,
                    y: size.height - 2,
                    width: size.width.saturating_sub(2),
                    height: 1,
                };

                let error_text = Paragraph::new(error.clone())
                    .style(ratatui::style::Style::default()
                        .fg(ratatui::style::Color::Red)
                        .bg(ratatui::style::Color::Black));

                f.render_widget(error_text, error_area);
            }
        })?;

        Ok(())
    }

    fn render_status_bar(&self, f: &mut ratatui::Frame, area: Rect) {
        let paused_str = if self.paused { "PAUSED " } else { "" };
        let idle_str = if self.show_idle { "I" } else { "i" };
        let waiting_str = if self.show_waiting { "W" } else { "w" };
        let blocked_str = if self.show_blocked { "B" } else { "b" };
        let filter_str = if !self.filter_input.input.is_empty() {
            format!(" FILTER:'{}'", self.filter_input.input)
        } else {
            String::new()
        };

        let sort_str = format!("SORT:{:?}:{:?}", self.sort_field, self.sort_order);

        let refresh_str = if let Some(last_refresh) = self.last_refresh_time {
            let elapsed = last_refresh.elapsed();
            format!("Last:{:.1}s", elapsed.as_secs_f32())
        } else {
            String::new()
        };

        let status = format!(
            "{}[{}{}{}] Processes:{} {} {} {}Press F1 for help | q:quit",
            paused_str,
            idle_str,
            waiting_str,
            blocked_str,
            self.backends.len(),
            sort_str,
            filter_str,
            refresh_str
        );

        let paragraph = ratatui::widgets::Paragraph::new(status)
            .style(ratatui::style::Style::default()
                .fg(ratatui::style::Color::Yellow)
                .bg(ratatui::style::Color::Black));

        f.render_widget(paragraph, area);
    }

    async fn handle_key(&mut self, key: KeyEvent) -> Result<bool, Box<dyn std::error::Error>> {
        if self.filter_input.visible {
            return self.handle_filter_input(key).await;
        }

        if self.query_details.visible {
            return self.handle_query_details(key).await;
        }

        if self.help_panel.visible {
            return self.handle_help_panel(key).await;
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => return Ok(true),

            KeyCode::Char('p') | KeyCode::Char('P') => {
                self.paused = !self.paused;
            }

            KeyCode::Char('r') => {
                if key.modifiers.contains(KeyModifiers::CONTROL) {
                    self.refresh_all_data().await?;
                }
            }

            KeyCode::Char(' ') => {
                self.refresh_all_data().await?;
            }

            KeyCode::Up => {
                self.backend_table.previous();
            }

            KeyCode::Down => {
                self.backend_table.next();
            }

            KeyCode::Left => {
                self.backend_table.previous_column();
            }

            KeyCode::Right => {
                self.backend_table.next_column();
            }

            KeyCode::Char('+') => {
                self.backend_table.increase_column_width();
            }

            KeyCode::Char('-') => {
                self.backend_table.decrease_column_width();
            }

            KeyCode::Char('=') => {
                self.backend_table.reset_column_widths();
            }

            KeyCode::Char('i') | KeyCode::Char('I') => {
                self.show_idle = !self.show_idle;
            }

            KeyCode::Char('w') => {
                self.show_waiting = !self.show_waiting;
            }

            KeyCode::Char('b') | KeyCode::Char('B') => {
                self.show_blocked = !self.show_blocked;
            }

            KeyCode::Char('f') | KeyCode::Char('F') => {
                if key.modifiers.contains(KeyModifiers::CONTROL) {
                    self.filter_input.toggle();
                }
            }

            KeyCode::F(1) | KeyCode::Char('h') | KeyCode::Char('H') | KeyCode::Char('?') => {
                self.help_panel.toggle();
            }

            KeyCode::Char('s') | KeyCode::Char('S') => {
                self.cycle_sort_field();
            }

            KeyCode::Char('R') => {
                if key.modifiers.contains(KeyModifiers::SHIFT) {
                    self.sort_order = match self.sort_order {
                        SortOrder::Ascending => SortOrder::Descending,
                        SortOrder::Descending => SortOrder::Ascending,
                    };
                }
            }

            KeyCode::Char('W') => {
                if key.modifiers.contains(KeyModifiers::SHIFT) {
                    // TODO: Toggle wrap
                }
            }

            KeyCode::Char('k') | KeyCode::Char('K') => {
                self.kill_selected_process().await?;
            }

            KeyCode::Char('c') | KeyCode::Char('C') => {
                self.cancel_selected_query().await?;
            }

            KeyCode::Enter => {
                self.query_details.toggle();
            }

            _ => {}
        }

        Ok(false)
    }

    async fn handle_filter_input(&mut self, key: KeyEvent) -> Result<bool, Box<dyn std::error::Error>> {
        match key.code {
            KeyCode::Esc => {
                self.filter_input.toggle();
            }

            KeyCode::Enter => {
                self.filter_input.toggle();
            }

            KeyCode::Char(c) => {
                if key.modifiers.contains(KeyModifiers::CONTROL) && c == 'u' {
                    self.filter_input.clear();
                } else {
                    self.filter_input.add_char(c);
                }
            }

            KeyCode::Backspace => {
                self.filter_input.delete_char();
            }

            KeyCode::Delete => {
                self.filter_input.delete_forward();
            }

            KeyCode::Left => {
                self.filter_input.move_cursor_left();
            }

            KeyCode::Right => {
                self.filter_input.move_cursor_right();
            }

            KeyCode::Up => {
                self.filter_input.history_previous();
            }

            KeyCode::Down => {
                self.filter_input.history_next();
            }

            KeyCode::Home => {
                self.filter_input.cursor_position = 0;
            }

            KeyCode::End => {
                self.filter_input.cursor_position = self.filter_input.input.len();
            }

            _ => {}
        }

        Ok(false)
    }

    async fn handle_query_details(&mut self, key: KeyEvent) -> Result<bool, Box<dyn std::error::Error>> {
        match key.code {
            KeyCode::Esc | KeyCode::Enter => {
                self.query_details.toggle();
            }

            KeyCode::Up => {
                self.query_details.scroll_up();
            }

            KeyCode::Down => {
                self.query_details.scroll_down();
            }

            _ => {}
        }

        Ok(false)
    }

    async fn handle_help_panel(&mut self, key: KeyEvent) -> Result<bool, Box<dyn std::error::Error>> {
        match key.code {
            KeyCode::Esc | KeyCode::F(1) | KeyCode::Char('h') | KeyCode::Char('H') | KeyCode::Char('?') => {
                self.help_panel.toggle();
            }

            _ => {}
        }

        Ok(false)
    }

    async fn connect_to_database(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        log::info!("Connecting to PostgreSQL...");

        let db_conn = DatabaseConnection::connect(&self.config).await?;

        // Получаем версию PostgreSQL
        let version = db_conn.get_postgres_version().await?;
        let max_connections = db_conn.get_max_connections().await?;

        log::info!("Connected to PostgreSQL {}", version);
        log::debug!("Max connections: {}", max_connections);

        self.system_info.postgres_version = version;
        self.system_info.max_connections = max_connections as u32;
        self.db_conn = Some(db_conn);

        Ok(())
    }

    async fn refresh_all_data(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(ref db_conn) = self.db_conn {
            log::debug!("Refreshing data...");

            // Получаем данные о процессах
            log::debug!("Getting backends...");
            let backends = match Queries::get_backends(&db_conn.client).await {
                Ok(backends) => backends,
                Err(e) => {
                    log::error!("Failed to get backends: {}", e);
                    return Err(format!("Failed to get backends: {}", e).into());
                }
            };
            self.backends = backends;

            // Получаем статистику БД
            log::debug!("Getting database stats...");
            let db_stats = match Queries::get_database_stats(&db_conn.client).await {
                Ok(stats) => stats,
                Err(e) => {
                    log::error!("Failed to get database stats: {}", e);
                    return Err(format!("Failed to get database stats: {}", e).into());
                }
            };
            self.db_stats = db_stats;

            // Обновляем системную информацию
            self.system_info.timestamp = chrono::Utc::now();
            self.system_info.total_connections = self.backends.len() as u32;

            self.last_refresh_time = Some(std::time::Instant::now());
            log::debug!("Data refreshed. Backends: {}", self.backends.len());
        } else {
            return Err("Not connected to database".into());
        }

        Ok(())
    }

    fn update_system_metrics(&mut self) {
        self.metrics_collector.refresh();

        // CPU usage
        self.system_info.cpu_usage = self.metrics_collector.system.global_cpu_info().cpu_usage();

        // Memory usage
        self.system_info.memory_total = self.metrics_collector.system.total_memory();
        self.system_info.memory_used = self.metrics_collector.system.used_memory();

        // Hostname
        if self.system_info.hostname.is_empty() {
            self.system_info.hostname = self.metrics_collector.system
                .host_name()
                .unwrap_or_else(|| "unknown".to_string());
        }
    }

    fn cycle_sort_field(&mut self) {
        self.sort_field = match self.sort_field {
            SortField::Pid => SortField::Database,
            SortField::Database => SortField::Username,
            SortField::Username => SortField::ClientAddr,
            SortField::ClientAddr => SortField::State,
            SortField::State => SortField::Duration,
            SortField::Duration => SortField::Query,
            SortField::Query => SortField::Cpu,
            SortField::Cpu => SortField::Memory,
            SortField::Memory => SortField::Pid,
        };
    }

    fn get_selected_backend(&self) -> Option<&PgBackend> {
        if let Some(selected) = self.backend_table.state.selected() {
            if let Some(&index) = self.filtered_indices.get(selected) {
                return self.backends.get(index);
            }
        }
        None
    }

    async fn kill_selected_process(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(selected_pid) = self.backend_table.get_selected_pid(&self.backends, &self.filtered_indices) {
            if let Some(ref db_conn) = self.db_conn {
                log::info!("Terminating process {}", selected_pid);
                let result = Queries::terminate_backend(&db_conn.client, selected_pid).await?;
                if result {
                    log::info!("Process {} terminated", selected_pid);
                    self.refresh_all_data().await?;
                } else {
                    log::warn!("Failed to terminate process {}", selected_pid);
                    self.error_message = Some(format!("Failed to terminate process {}", selected_pid));
                }
            }
        }
        Ok(())
    }

    async fn cancel_selected_query(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(selected_pid) = self.backend_table.get_selected_pid(&self.backends, &self.filtered_indices) {
            if let Some(ref db_conn) = self.db_conn {
                log::info!("Cancelling query for process {}", selected_pid);
                let result = Queries::cancel_backend(&db_conn.client, selected_pid).await?;
                if result {
                    log::info!("Query cancelled for process {}", selected_pid);
                    self.refresh_all_data().await?;
                } else {
                    log::warn!("Failed to cancel query for process {}", selected_pid);
                    self.error_message = Some(format!("Failed to cancel query for process {}", selected_pid));
                }
            }
        }
        Ok(())
    }
}

// Вспомогательная функция для центрирования прямоугольника
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
