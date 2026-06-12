use crate::app::App;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

/// Render the mounts/volumes info for the currently selected container.
pub fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let title = format!(
        " Mounts: {} ",
        if app.mounts_container_name.is_empty() {
            "container"
        } else {
            &app.mounts_container_name
        }
    );

    let text = app.mounts_display.join("\n");

    let paragraph = Paragraph::new(text)
        .block(Block::bordered().title(title).borders(Borders::ALL))
        .style(Style::default().fg(Color::White))
        .scroll((app.info_scroll as u16, 0));

    frame.render_widget(paragraph, area);
}
