use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

/// Render the keyboard shortcuts help screen.
pub fn render(frame: &mut Frame, area: Rect) {
    let help_text = vec![
        ("Global", "q", "Quit"),
        ("Global", "?", "Toggle help"),
        ("Global", "Tab / ← →", "Navigate tabs"),
        ("Global", "1-3", "Go to tab"),
        ("Running/All", "r", "Refresh list"),
        ("Running/All", "s", "Start container"),
        ("Running/All", "t", "Stop container"),
        ("Running/All", "d", "Remove container"),
        ("Running/All", "l", "View logs"),
        ("Running/All", "v", "View mounts"),
        ("Running/All", "↑ ↓", "Navigate list"),
        ("Images", "r", "Refresh list"),
        ("Images", "d", "Remove image"),
        ("Images", "↑ ↓", "Navigate list"),
        ("Logs/Info", "↑ ↓", "Scroll"),
        ("Logs/Info", "PgUp/PgDn", "Scroll faster"),
        ("Logs/Info", "Esc / q", "Back to list"),
    ];

    let lines: Vec<String> = help_text
        .iter()
        .map(|(section, key, desc)| {
            format!("  [{section:15}] {key:<15} → {desc}")
        })
        .collect();

    let text = format!(
        "  KEYBOARD SHORTCUTS\n\n{}\n\n  [Esc/q] Close help",
        lines.join("\n")
    );

    let paragraph = Paragraph::new(text)
        .block(
            Block::bordered()
                .title(" Help ")
                .borders(Borders::ALL)
                .style(Style::default().fg(Color::Cyan)),
        )
        .style(Style::default().fg(Color::White))
        .wrap(Wrap { trim: false })
        .alignment(Alignment::Left);

    frame.render_widget(paragraph, area);
}
