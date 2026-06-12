use crate::app::App;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

/// Render a scrollable log view for the currently selected container.
pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let title = format!(
        " Logs: {} ",
        if app.log_container_name.is_empty() {
            &app.log_container_id
        } else {
            &app.log_container_name
        }
    );

    let text = app.logs.join("\n");

    let paragraph = Paragraph::new(text)
        .block(Block::bordered().title(title).borders(Borders::ALL))
        .style(Style::default().fg(Color::White))
        .scroll((app.log_scroll as u16, 0));

    frame.render_widget(paragraph, area);
}
