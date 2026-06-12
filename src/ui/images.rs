use crate::app::App;
use crate::util;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::widgets::{Block, Borders, Row, Table};
use ratatui::Frame;
use std::time::{SystemTime, UNIX_EPOCH};

/// Render the images table with columns: Repository, Tag, Image ID, Size, Created.
pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let header = ["Repository", "Tag", "Image ID", "Size", "Created"]
        .iter()
        .map(|s| s.to_string());

    let widths = [
        Constraint::Length(30),
        Constraint::Length(15),
        Constraint::Length(15),
        Constraint::Length(10),
        Constraint::Length(15),
    ];

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let rows: Vec<Row> = app
        .images
        .iter()
        .enumerate()
        .map(|(i, img)| {
            let repo = img
                .repo_tags
                .first()
                .and_then(|t| t.split(':').next())
                .unwrap_or("<none>");
            let tag = img
                .repo_tags
                .first()
                .and_then(|t| t.split(':').nth(1))
                .unwrap_or("<none>");
            // Shorten the image digest to the first 12 hex characters.
            let id = img.id.split(':').nth(1).unwrap_or(&img.id)[..12].to_string();
            let size = if img.size > 1_000_000_000 {
                format!("{:.1}GB", img.size as f64 / 1_000_000_000.0)
            } else if img.size > 1_000_000 {
                format!("{:.1}MB", img.size as f64 / 1_000_000.0)
            } else {
                format!("{:.1}KB", img.size as f64 / 1_000.0)
            };
            let created = {
                let ts = img.created;
                let secs = now.saturating_sub(ts as u64);
                util::fmt_duration(secs)
            };

            let style = if i == app.selected_image {
                Style::default().fg(Color::Yellow).bg(Color::DarkGray)
            } else {
                Style::default()
            };

            Row::new(vec![repo.to_string(), tag.to_string(), id, size, created]).style(style)
        })
        .collect();

    let table = Table::new(rows, widths)
        .header(
            Row::new(header)
                .style(Style::default().fg(Color::Cyan).bold()),
        )
        .block(Block::bordered().title(" Images ").borders(Borders::ALL))
        .row_highlight_style(Style::default().fg(Color::Yellow).bg(Color::DarkGray));

    frame.render_widget(table, area);
}
