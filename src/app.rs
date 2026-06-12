use bollard::models::ContainerSummary;
use bollard::models::ImageSummary;
use crossterm::event::KeyCode;

/// The active screen the UI is displaying.
pub enum CurrentView {
    Running,
    All,
    Images,
    Logs,
    Volumes,
    Help,
}

/// Tracks which top-level tab is selected for navigation.
pub enum Tab {
    Running,
    All,
    Images,
}

/// Central application state.
pub struct App {
    pub current_view: CurrentView,
    pub active_tab: Tab,
    pub containers: Vec<ContainerSummary>,
    pub images: Vec<ImageSummary>,
    pub logs: Vec<String>,
    pub log_container_id: String,
    pub log_container_name: String,
    pub mounts_display: Vec<String>,
    pub mounts_container_name: String,
    pub selected_running: usize,
    pub selected_all: usize,
    pub selected_image: usize,
    pub log_scroll: usize,
    pub info_scroll: usize,
    pub should_quit: bool,
    pub loading: bool,
    pub status_message: Option<String>,
}

impl App {
    pub fn new() -> Self {
        Self {
            current_view: CurrentView::Running,
            active_tab: Tab::Running,
            containers: Vec::new(),
            images: Vec::new(),
            logs: Vec::new(),
            log_container_id: String::new(),
            log_container_name: String::new(),
            mounts_display: Vec::new(),
            mounts_container_name: String::new(),
            selected_running: 0,
            selected_all: 0,
            selected_image: 0,
            log_scroll: 0,
            info_scroll: 0,
            should_quit: false,
            loading: false,
            status_message: None,
        }
    }

    /// Return the containers that are currently running.
    pub fn running_containers(&self) -> Vec<&ContainerSummary> {
        self.containers
            .iter()
            .filter(|c| c.state.as_deref() == Some("running"))
            .collect()
    }

    /// Return the container selected in the current container view.
    pub fn selected_container(&self) -> Option<&ContainerSummary> {
        match self.current_view {
            CurrentView::Running => self
                .running_containers()
                .into_iter()
                .nth(self.selected_running),
            _ => self.containers.get(self.selected_all),
        }
    }

    /// Return the container name (or ID) currently selected.
    pub fn selected_container_name(&self) -> Option<String> {
        self.selected_container().and_then(|c| {
            c.names
                .as_ref()
                .and_then(|n| n.first())
                .map(|n| n.trim_start_matches('/').to_string())
                .or_else(|| c.id.clone())
        })
    }

    /// Return the image name (or ID) currently selected.
    pub fn selected_image_name(&self) -> Option<String> {
        self.images.get(self.selected_image).map(|img| {
            img.repo_tags
                .first()
                .cloned()
                .unwrap_or_else(|| img.id[..12].to_string())
        })
    }

    /// Build the display lines for mounts of the currently selected container.
    pub fn load_mounts(&mut self) {
        let name = self.selected_container_name().unwrap_or_default();
        self.mounts_container_name = name;
        self.info_scroll = 0;

        let lines: Vec<String> = match self.selected_container() {
            None => vec!["  No container selected".into()],
            Some(c) => match c.mounts.as_ref() {
                None => vec!["  No mount info available".into()],
                Some(mounts) if mounts.is_empty() => vec!["  No mounts".into()],
                Some(mounts) => {
                    let mut out = Vec::new();
                    for m in mounts {
                        let typ = m
                            .typ
                            .as_ref()
                            .map(|t| format!("{t:?}"))
                            .unwrap_or("-".into());
                        let src = m.source.as_deref().unwrap_or("-");
                        let dst = m.destination.as_deref().unwrap_or("-");
                        let mode = m.mode.as_deref().unwrap_or("-");
                        let rw = if m.rw.unwrap_or(true) { "rw" } else { "ro" };
                        out.push(format!("  Type:       {typ}"));
                        out.push(format!("  Source:     {src}"));
                        out.push(format!("  Dest:       {dst}"));
                        out.push(format!("  Mode:       {mode}"));
                        out.push(format!("  Access:     {rw}"));
                        out.push(String::new());
                    }
                    out
                }
            },
        };

        self.mounts_display = lines;
    }

    /// Process a key press and return an action for the main loop to execute,
    /// or None if the key only affects local state (e.g. navigation).
    pub fn handle_key(&mut self, code: KeyCode) -> Option<Action> {
        match &self.current_view {
            CurrentView::Help => match code {
                KeyCode::Esc | KeyCode::Char('q') => self.switch_to_tab(),
                _ => {}
            },
            CurrentView::Logs => match code {
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.current_view = match self.active_tab {
                        Tab::Running => CurrentView::Running,
                        Tab::All => CurrentView::All,
                        Tab::Images => CurrentView::Images,
                    };
                }
                KeyCode::Up => self.log_scroll = self.log_scroll.saturating_sub(1),
                KeyCode::Down => self.log_scroll = self.log_scroll.saturating_add(1),
                KeyCode::PageUp => self.log_scroll = self.log_scroll.saturating_sub(50),
                KeyCode::PageDown => self.log_scroll = self.log_scroll.saturating_add(50),
                _ => {}
            },
            CurrentView::Volumes => match code {
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.current_view = match self.active_tab {
                        Tab::Running => CurrentView::Running,
                        Tab::All => CurrentView::All,
                        Tab::Images => CurrentView::Images,
                    };
                }
                KeyCode::Up => self.info_scroll = self.info_scroll.saturating_sub(1),
                KeyCode::Down => self.info_scroll = self.info_scroll.saturating_add(1),
                KeyCode::PageUp => self.info_scroll = self.info_scroll.saturating_sub(50),
                KeyCode::PageDown => self.info_scroll = self.info_scroll.saturating_add(50),
                _ => {}
            },
            CurrentView::Running => match code {
                KeyCode::Char('q') => self.should_quit = true,
                KeyCode::Char('?') => self.current_view = CurrentView::Help,
                KeyCode::Right | KeyCode::Tab => {
                    self.active_tab = Tab::All;
                    self.current_view = CurrentView::All;
                }
                KeyCode::Char('2') => {
                    self.active_tab = Tab::All;
                    self.current_view = CurrentView::All;
                }
                KeyCode::Char('3') => {
                    self.active_tab = Tab::Images;
                    self.current_view = CurrentView::Images;
                }
                KeyCode::Up => {
                    self.selected_running = self.selected_running.saturating_sub(1);
                }
                KeyCode::Down => {
                    let max = self.running_containers().len().saturating_sub(1);
                    self.selected_running =
                        self.selected_running.min(max).saturating_add(1).min(max);
                }
                KeyCode::Char('r') => return Some(Action::RefreshContainers),
                KeyCode::Char('s') => return Some(Action::StartContainer),
                KeyCode::Char('t') => return Some(Action::StopContainer),
                KeyCode::Char('d') => return Some(Action::RemoveContainer),
                KeyCode::Char('l') => return Some(Action::ViewLogs),
                KeyCode::Char('v') => {
                    self.load_mounts();
                    self.current_view = CurrentView::Volumes;
                }
                _ => {}
            },
            CurrentView::All => match code {
                KeyCode::Char('q') => self.should_quit = true,
                KeyCode::Char('?') => self.current_view = CurrentView::Help,
                KeyCode::Tab | KeyCode::Right => {
                    self.active_tab = Tab::Images;
                    self.current_view = CurrentView::Images;
                }
                KeyCode::Left => {
                    self.active_tab = Tab::Running;
                    self.current_view = CurrentView::Running;
                }
                KeyCode::Char('1') => {
                    self.active_tab = Tab::Running;
                    self.current_view = CurrentView::Running;
                }
                KeyCode::Char('2') => {
                    self.active_tab = Tab::All;
                    self.current_view = CurrentView::All;
                }
                KeyCode::Char('3') => {
                    self.active_tab = Tab::Images;
                    self.current_view = CurrentView::Images;
                }
                KeyCode::Up => {
                    self.selected_all = self.selected_all.saturating_sub(1);
                }
                KeyCode::Down => {
                    let max = self.containers.len().saturating_sub(1);
                    self.selected_all = self.selected_all.min(max).saturating_add(1).min(max);
                }
                KeyCode::Char('r') => return Some(Action::RefreshContainers),
                KeyCode::Char('s') => return Some(Action::StartContainer),
                KeyCode::Char('t') => return Some(Action::StopContainer),
                KeyCode::Char('d') => return Some(Action::RemoveContainer),
                KeyCode::Char('l') => return Some(Action::ViewLogs),
                KeyCode::Char('v') => {
                    self.load_mounts();
                    self.current_view = CurrentView::Volumes;
                }
                _ => {}
            },
            CurrentView::Images => match code {
                KeyCode::Char('q') => self.should_quit = true,
                KeyCode::Char('?') => self.current_view = CurrentView::Help,
                KeyCode::Tab => {
                    self.active_tab = Tab::Running;
                    self.current_view = CurrentView::Running;
                }
                KeyCode::Left => {
                    self.active_tab = Tab::All;
                    self.current_view = CurrentView::All;
                }
                KeyCode::Char('1') => {
                    self.active_tab = Tab::Running;
                    self.current_view = CurrentView::Running;
                }
                KeyCode::Char('2') => {
                    self.active_tab = Tab::All;
                    self.current_view = CurrentView::All;
                }
                KeyCode::Up => {
                    self.selected_image = self.selected_image.saturating_sub(1);
                }
                KeyCode::Down => {
                    let max = self.images.len().saturating_sub(1);
                    self.selected_image = self.selected_image.min(max).saturating_add(1).min(max);
                }
                KeyCode::Char('r') => return Some(Action::RefreshImages),
                KeyCode::Char('d') => return Some(Action::RemoveImage),
                _ => {}
            },
        }
        None
    }

    /// Return to the tab that was active before opening Help.
    fn switch_to_tab(&mut self) {
        self.current_view = match self.active_tab {
            Tab::Running => CurrentView::Running,
            Tab::All => CurrentView::All,
            Tab::Images => CurrentView::Images,
        };
    }

    /// Display a transient status message in the footer.
    pub fn set_status(&mut self, msg: String) {
        self.status_message = Some(msg);
    }
}

/// Operations that require async Docker API calls, dispatched by the main loop.
pub enum Action {
    RefreshContainers,
    RefreshImages,
    StartContainer,
    StopContainer,
    RemoveContainer,
    ViewLogs,
    RemoveImage,
}
