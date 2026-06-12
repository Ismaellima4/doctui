pub mod containers;
pub mod images;
pub mod logs;
pub mod volumes;
pub mod help;

use crate::app::{App, CurrentView, Tab};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph, Tabs};
use ratatui::Frame;

/// Top-level layout: header (tabs), content area, footer (shortcuts + status).
pub fn render(frame: &mut Frame, app: &mut App) {
    let areas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(frame.area());

    render_header(frame, areas[0], app);
    render_content(frame, areas[1], app);
    render_footer(frame, areas[2], app);
}

/// Render the tab bar at the top of the screen.
fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let tab_titles = vec![" Running ", " All ", " Images "];
    let selected = match app.active_tab {
        Tab::Running => 0,
        Tab::All => 1,
        Tab::Images => 2,
    };

    let tabs = Tabs::new(tab_titles)
        .select(selected)
        .block(Block::bordered().title(" doctui "))
        .style(Style::default().fg(Color::White))
        .highlight_style(Style::default().fg(Color::Yellow).bold());

    frame.render_widget(tabs, area);
}

/// Dispatch rendering to the appropriate sub-module based on the current view.
fn render_content(frame: &mut Frame, area: Rect, app: &mut App) {
    match &app.current_view {
        CurrentView::Running => {
            let running = app.running_containers();
            containers::render(frame, area, " Running ", &running, app.selected_running);
        }
        CurrentView::All => {
            let all: Vec<&bollard::models::ContainerSummary> = app.containers.iter().collect();
            containers::render(frame, area, " All Containers ", &all, app.selected_all);
        }
        CurrentView::Images => images::render(frame, area, app),
        CurrentView::Logs => logs::render(frame, area, app),
        CurrentView::Volumes => volumes::render(frame, area, app),
        CurrentView::Help => help::render(frame, area),
    }
}

/// Render the footer with shortcut hints and status messages.
fn render_footer(frame: &mut Frame, area: Rect, app: &App) {
    let help_text = if let CurrentView::Help = &app.current_view {
        " Esc/q: voltar "
    } else {
        " ?:help | Tab:nav | q:quit "
    };

    let mut msg = String::new();
    if app.loading {
        msg.push_str(" ... ");
    }
    if let Some(ref status) = app.status_message {
        msg.push_str(&format!(" [{status}] "));
    }

    let line = Line::from(vec![
        ratatui::text::Span::styled(help_text, Style::default().fg(Color::Cyan)),
        ratatui::text::Span::styled(msg, Style::default().fg(Color::Green)),
    ]);

    let paragraph = Paragraph::new(line)
        .block(Block::default().borders(Borders::TOP))
        .style(Style::default());

    frame.render_widget(paragraph, area);
}
