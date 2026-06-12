use bollard::models::ContainerSummary;
use crate::util;
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::widgets::{Block, Borders, Row, Table};
use std::time::{SystemTime, UNIX_EPOCH};

/// Render a container table from a slice of containers with the given title
/// and highlighted row index.
pub fn render(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    containers: &[&ContainerSummary],
    selected: usize,
) {
    let header = ["Name", "Image", "Status", "Ports", "Created"]
        .iter()
        .map(|s| s.to_string());

    let widths = [
        Constraint::Length(25),
        Constraint::Length(25),
        Constraint::Length(15),
        Constraint::Length(25),
        Constraint::Length(15),
    ];

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let rows: Vec<Row> = containers
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let name = c
                .names
                .as_ref()
                .and_then(|n| n.first())
                .map(|n| n.trim_start_matches('/').to_string())
                .unwrap_or_default();
            let image = c.image.as_deref().unwrap_or("-");
            let status = c.status.as_deref().unwrap_or("-").to_string();
            let ports = c
                .ports
                .as_ref()
                .map(|p| {
                    p.iter()
                        .filter_map(|p| {
                            Some(format!(
                                "{}:{}->{}",
                                p.ip.as_deref()?,
                                p.public_port?,
                                p.private_port,
                            ))
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            let created = c
                .created
                .map(|ts| {
                    let secs = now.saturating_sub(ts as u64);
                    util::fmt_duration(secs)
                })
                .unwrap_or_default();

            let style = if i == selected {
                Style::default().fg(Color::Yellow).bg(Color::DarkGray)
            } else {
                Style::default()
            };

            Row::new(vec![name, image.to_string(), status, ports, created]).style(style)
        })
        .collect();

    let table = Table::new(rows, widths)
        .header(Row::new(header).style(Style::default().fg(Color::Cyan).bold()))
        .block(Block::bordered().title(title).borders(Borders::ALL))
        .row_highlight_style(Style::default().fg(Color::Yellow).bg(Color::DarkGray));

    frame.render_widget(table, area);
}
