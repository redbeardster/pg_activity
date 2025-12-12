use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Gauge},
    Frame,
};
use crate::types::SystemInfo;

pub struct SystemInfoWidget;

impl SystemInfoWidget {
    pub fn render(
        f: &mut Frame,
        area: Rect,
        system_info: &SystemInfo,
    ) {
        let memory_usage = if system_info.memory_total > 0 {
            (system_info.memory_used as f32 / system_info.memory_total as f32) * 100.0
        } else {
            0.0
        };

        let connection_usage = if system_info.max_connections > 0 {
            (system_info.total_connections as f32 / system_info.max_connections as f32) * 100.0
        } else {
            0.0
        };

        let lines = vec![
            Line::from(vec![
                Span::styled("Host: ", Style::default().fg(Color::Yellow)),
                Span::styled(&system_info.hostname, Style::default().fg(Color::Cyan)),
                Span::styled(" | ", Style::default().fg(Color::DarkGray)),
                Span::styled("PostgreSQL: ", Style::default().fg(Color::Yellow)),
                Span::styled(&system_info.postgres_version, Style::default().fg(Color::Green)),
            ]),
            Line::from(vec![
                Span::styled("Connections: ", Style::default().fg(Color::Yellow)),
                Span::styled(
                    format!("{}/{}", system_info.total_connections, system_info.max_connections),
                    Style::default().fg(if connection_usage > 80.0 { Color::Red } else { Color::Green }),
                ),
                Span::raw(" "),
            ]),
            Line::from(vec![
                Span::styled("CPU: ", Style::default().fg(Color::Yellow)),
                Span::styled(
                    format!("{:.1}%", system_info.cpu_usage),
                    Style::default().fg(if system_info.cpu_usage > 80.0 { Color::Red } else if system_info.cpu_usage > 50.0 { Color::Yellow } else { Color::Green }),
                ),
                Span::styled(" | Memory: ", Style::default().fg(Color::Yellow)),
                Span::styled(
                    format!("{:.1}%", memory_usage),
                    Style::default().fg(if memory_usage > 80.0 { Color::Red } else if memory_usage > 50.0 { Color::Yellow } else { Color::Green }),
                ),
                Span::styled(" | Time: ", Style::default().fg(Color::Yellow)),
                Span::styled(
                    system_info.timestamp.format("%H:%M:%S").to_string(),
                    Style::default().fg(Color::Blue),
                ),
            ]),
        ];

        let block = Block::default()
            .borders(Borders::ALL)
            .title("System Information");

        let paragraph = Paragraph::new(lines).block(block);
        f.render_widget(paragraph, area);

        // Рендерим gauge для соединений если есть место
        if area.height > 5 {
            let gauge_area = Rect {
                x: area.x + 1,
                y: area.y + 2,
                width: area.width.saturating_sub(2),
                height: 1,
            };

            let connection_gauge = Gauge::default()
                .block(Block::default())
                .gauge_style(
                    Style::default()
                        .fg(if connection_usage > 80.0 { Color::Red } else if connection_usage > 50.0 { Color::Yellow } else { Color::Green })
                        .bg(Color::Black)
                )
                .percent(connection_usage as u16)
                .label(format!("{:.1}%", connection_usage));

            f.render_widget(connection_gauge, gauge_area);
        }
    }
}
