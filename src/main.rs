mod app;
mod docker;
mod event;
mod tui;
mod ui;
mod util;

use app::{Action, App, CurrentView};
use bollard::Docker;
use event::Event;
use std::time::Duration;
use tokio::time::sleep;

/// Fetch containers and images when the app starts.
async fn initial_load(docker: &Docker, app: &mut App) {
    app.containers = docker::actions::list_containers(docker, true).await;
    app.images = docker::actions::list_images(docker).await;
    app.loading = false;
}

/// Execute an action returned by the key handler, performing Docker API calls.
async fn handle_action(docker: &Docker, app: &mut App, action: Action) {
    app.loading = true;

    match action {
        Action::RefreshContainers => {
            app.set_status("Refreshing containers...".into());
            app.containers = docker::actions::list_containers(docker, true).await;
        }
        Action::RefreshImages => {
            app.set_status("Refreshing images...".into());
            app.images = docker::actions::list_images(docker).await;
        }
        Action::StartContainer => {
            if let Some(name) = app.selected_container_name() {
                app.set_status(format!("Starting container {name}..."));
                if let Some(c) = app.selected_container() {
                    if let Some(id) = c.id.as_deref() {
                        docker::actions::start_container(docker, id).await;
                        app.set_status(format!("Started container {name}"));
                    }
                }
            }
            app.containers = docker::actions::list_containers(docker, true).await;
        }
        Action::StopContainer => {
            if let Some(name) = app.selected_container_name() {
                app.set_status(format!("Stopping container {name}..."));
                if let Some(c) = app.selected_container() {
                    if let Some(id) = c.id.as_deref() {
                        docker::actions::stop_container(docker, id).await;
                        app.set_status(format!("Stopped container {name}"));
                    }
                }
            }
            app.containers = docker::actions::list_containers(docker, true).await;
        }
        Action::RemoveContainer => {
            if let Some(name) = app.selected_container_name() {
                app.set_status(format!("Removing container {name}..."));
                if let Some(c) = app.selected_container() {
                    if let Some(id) = c.id.as_deref() {
                        docker::actions::remove_container(docker, id).await;
                        app.set_status(format!("Removed container {name}"));
                    }
                }
            }
            app.containers = docker::actions::list_containers(docker, true).await;
        }
        Action::ViewLogs => {
            let (id, name) = app
                .selected_container()
                .and_then(|c| {
                    let id = c.id.as_deref()?;
                    let name = c
                        .names
                        .as_ref()
                        .and_then(|n| n.first())
                        .map(|n| n.trim_start_matches('/').to_string())
                        .unwrap_or_default();
                    Some((id.to_string(), name))
                })
                .unwrap_or_default();

            if !id.is_empty() {
                app.set_status("Fetching logs...".into());
                app.log_container_id = id.clone();
                app.log_container_name = name;
                app.logs = docker::actions::container_logs(docker, &id, 100).await;
                app.log_scroll = 0;
                app.current_view = CurrentView::Logs;
            }
        }
        Action::RemoveImage => {
            if let Some(name) = app.selected_image_name() {
                app.set_status(format!("Removing image {name}..."));
                if let Some(img) = app.images.get(app.selected_image) {
                    docker::actions::remove_image(docker, &img.id).await;
                    app.set_status(format!("Removed image {name}"));
                }
            }
            app.images = docker::actions::list_images(docker).await;
        }
    }

    app.loading = false;
}

#[tokio::main]
async fn main() -> color_eyre::eyre::Result<()> {
    color_eyre::install()?;

    let docker = match docker::client::connect() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Error: Could not connect to Docker daemon.\n{e}");
            std::process::exit(1);
        }
    };

    let mut terminal = tui::init()?;
    let mut app = App::new();
    let mut events = event::start();

    // Show a loading screen while the initial data is fetched.
    app.loading = true;
    terminal.draw(|f| ui::render(f, &mut app))?;

    initial_load(&docker, &mut app).await;

    loop {
        terminal.draw(|f| ui::render(f, &mut app))?;

        match events.recv().await {
            Some(Event::Key(key)) => {
                if let Some(action) = app.handle_key(key.code) {
                    // Render immediately so the user sees the pending status.
                    terminal.draw(|f| ui::render(f, &mut app))?;
                    handle_action(&docker, &mut app, action).await;
                }
                if app.should_quit {
                    break;
                }
            }
            Some(Event::Tick) => {}
            None => break,
        }

        sleep(Duration::from_millis(16)).await;
    }

    tui::restore()?;
    Ok(())
}
