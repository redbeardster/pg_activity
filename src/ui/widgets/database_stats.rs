use ratatui::{
    layout::{Constraint, Rect},
    style::{Color, Style},
    text::Span,
    widgets::{Block, Borders, Cell, Row, Table},
    Frame,
};
use crate::types::DatabaseStats;

pub struct DatabaseStatsWidget;

impl DatabaseStatsWidget {
    pub fn render(
        f: &mut Frame,
        area: Rect,
        db_stats: &[DatabaseStats],
    ) {
        if db_stats.is_empty() {
            return;
        }

        let rows: Vec<Row> = db_stats
            .iter()
            .map(|stats| {
                let connections_color = if stats.connections > 50 {
                    Color::Red
                } else if stats.connections > 20 {
                    Color::Yellow
                } else {
                    Color::Green
                };

                let active_percent = if stats.connections > 0 {
                    (stats.active_connections as f32 / stats.connections as f32) * 100.0
                } else {
                    0.0
                };

                let active_color = if active_percent > 70.0 {
                    Color::Green
                } else if active_percent > 30.0 {
                    Color::Yellow
                } else {
                    Color::Blue
                };

                Row::new(vec![
                    Cell::from(Span::styled(
                        stats.name.clone(),
                        Style::default().fg(Color::Cyan),
                    )),
                    Cell::from(Span::styled(
                        stats.connections.to_string(),
                        Style::default().fg(connections_color),
                    )),
                    Cell::from(Span::styled(
                        format!("{:.1}%", active_percent),
                        Style::default().fg(active_color),
                    )),
                    Cell::from(Span::styled(
                        stats.tuples_returned.to_string(),
                        Style::default().fg(Color::Blue),
                    )),
                    Cell::from(Span::styled(
                        stats.tuples_fetched.to_string(),
                        Style::default().fg(Color::Magenta),
                    )),
                    Cell::from(Span::styled(
                        stats.tuples_inserted.to_string(),
                        Style::default().fg(Color::Green),
                    )),
                    Cell::from(Span::styled(
                        stats.tuples_updated.to_string(),
                        Style::default().fg(Color::Yellow),
                    )),
                    Cell::from(Span::styled(
                        stats.tuples_deleted.to_string(),
                        Style::default().fg(Color::Red),
                    )),
                ])
            })
            .collect();

        let header_cells = [
            "Database", "Conn", "Active%", "Returned", "Fetched", "Inserted", "Updated", "Deleted"
        ].iter().map(|h| Cell::from(*h));

        let header = Row::new(header_cells)
            .style(Style::default().fg(Color::Yellow))
            .height(1);

        let table = Table::new(rows)
            .header(header)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Database Statistics")
            )
            .widths(&[
                Constraint::Length(15),
                Constraint::Length(6),
                Constraint::Length(8),
                Constraint::Length(10),
                Constraint::Length(10),
                Constraint::Length(10),
                Constraint::Length(10),
                Constraint::Length(10),
            ])
            .column_spacing(1);

        f.render_widget(table, area);
    }
}
