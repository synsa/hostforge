use iced::widget::row;
use iced::window::{self, Id as WindowId};
use iced::{Element, Event, Point, Size, Subscription, Task, Theme};
use uuid::Uuid;

use crate::config::store::{self, HostGroup, HostProfile};
use crate::hosts::parser::HostEntry;
use crate::hosts::{platform, writer};
use crate::tray::{self, TrayAction};
use crate::ui::{activity_rail, content, mini, sidebar};
use crate::AppError;

#[derive(Debug, Clone, PartialEq)]
pub enum WindowMode {
    Full,
    Mini,
}

#[derive(Debug, Clone)]
pub enum Selection {
    SystemHosts,
    Group(Uuid),
    Profile(Uuid),
    Trashcan,
}

pub struct AppState {
    pub system_entries: Vec<HostEntry>,
    pub groups: Vec<HostGroup>,
    pub root_profiles: Vec<HostProfile>,
    pub trashcan: Vec<HostProfile>,
    pub selected: Selection,
    pub hosts_writable: bool,
    pub sidebar_visible: bool,
    pub window_mode: WindowMode,
    pub window_visible: bool,
    pub tray: Option<tray::Tray>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Message {
    SelectSystemHosts,
    SelectProfile(Uuid),
    SelectGroup(Uuid),
    ToggleProfile(Uuid),
    ToggleGroup(Uuid),
    ToggleGroupExpand(Uuid),
    ShowTrashcan,
    ToggleSidebar,
    OpenSearch,
    OpenHistory,
    OpenSettings,
    AddProfile,
    HostsWritten(Result<(), String>),
    // Window / tray
    OpenFullApp,
    TrayIconClicked,   // toggle mini popup
    TrayMenuShowHide,  // toggle main window visibility
    TrayQuit,
    PollTray,
    WindowCloseRequested(WindowId),
}

const FULL_SIZE: Size = Size::new(1200.0, 750.0);
const MINI_SIZE: Size = Size::new(300.0, 480.0);

impl AppState {
    pub fn new() -> Result<Self, AppError> {
        let config = store::load_config()?;
        let hosts_path = platform::hosts_file_path();
        let parsed = crate::hosts::parser::parse_hosts_file(&hosts_path)?;
        let hosts_writable = platform::is_writable();

        let tray = match tray::Tray::new() {
            Ok(t) => Some(t),
            Err(e) => {
                eprintln!("Warning: failed to create system tray: {e}");
                None
            }
        };

        Ok(AppState {
            system_entries: parsed.system_entries,
            groups: config.groups,
            root_profiles: config.root_profiles,
            trashcan: config.trashcan,
            selected: Selection::SystemHosts,
            hosts_writable,
            sidebar_visible: true,
            window_mode: WindowMode::Full,
            window_visible: true,
            tray,
        })
    }

    fn persist_config(&self) {
        let config = store::Config {
            groups: self.groups.clone(),
            root_profiles: self.root_profiles.clone(),
            trashcan: self.trashcan.clone(),
        };
        let _ = store::save_config(&config);
    }

    fn write_hosts(&self) -> Result<(), AppError> {
        if !self.hosts_writable {
            return Ok(());
        }
        let hosts_path = platform::hosts_file_path();
        let owned_blocks: Vec<(String, String, Vec<HostEntry>)> = self
            .groups
            .iter()
            .flat_map(|group| {
                group.profiles.iter().filter_map(|profile| {
                    if profile.enabled && group.enabled {
                        let entries = profile
                            .entries
                            .iter()
                            .map(|e| HostEntry {
                                ip: String::new(),
                                hostnames: vec![],
                                comment: None,
                                raw_line: e.raw_line.clone(),
                            })
                            .collect();
                        Some((profile.name.clone(), profile.id.to_string(), entries))
                    } else {
                        None
                    }
                })
            })
            .chain(self.root_profiles.iter().filter_map(|profile| {
                if profile.enabled {
                    let entries = profile
                        .entries
                        .iter()
                        .map(|e| HostEntry {
                            ip: String::new(),
                            hostnames: vec![],
                            comment: None,
                            raw_line: e.raw_line.clone(),
                        })
                        .collect();
                    Some((profile.name.clone(), profile.id.to_string(), entries))
                } else {
                    None
                }
            }))
            .collect();

        let blocks: Vec<writer::ProfileBlock<'_>> = owned_blocks
            .iter()
            .map(|(name, id, entries)| writer::ProfileBlock {
                name: name.as_str(),
                id: id.as_str(),
                entries: entries.as_slice(),
            })
            .collect();

        writer::write_hosts_file(&hosts_path, &self.system_entries, &blocks)
    }
}

fn with_main_window(f: impl Fn(WindowId) -> Task<Message> + Send + 'static) -> Task<Message> {
    window::get_oldest().then(move |id| {
        if let Some(id) = id {
            f(id)
        } else {
            Task::none()
        }
    })
}

pub fn update(state: &mut AppState, message: Message) -> Task<Message> {
    match message {
        Message::SelectSystemHosts => {
            state.selected = Selection::SystemHosts;
        }
        Message::SelectProfile(id) => {
            state.selected = Selection::Profile(id);
        }
        Message::SelectGroup(id) => {
            state.selected = Selection::Group(id);
        }
        Message::ToggleGroupExpand(id) => {
            if let Some(group) = state.groups.iter_mut().find(|g| g.id == id) {
                group.expanded = !group.expanded;
                state.selected = Selection::Group(id);
            }
        }
        Message::ToggleProfile(id) => {
            let mut found = false;
            for group in state.groups.iter_mut() {
                for profile in group.profiles.iter_mut() {
                    if profile.id == id {
                        profile.enabled = !profile.enabled;
                        found = true;
                        break;
                    }
                }
                if found {
                    break;
                }
            }
            if !found {
                if let Some(p) = state.root_profiles.iter_mut().find(|p| p.id == id) {
                    p.enabled = !p.enabled;
                }
            }
            state.persist_config();
            let _ = state.write_hosts();
        }
        Message::ToggleGroup(id) => {
            if let Some(group) = state.groups.iter_mut().find(|g| g.id == id) {
                group.enabled = !group.enabled;
            }
            state.persist_config();
            let _ = state.write_hosts();
        }
        Message::ShowTrashcan => {
            state.selected = Selection::Trashcan;
        }
        Message::ToggleSidebar => {
            state.sidebar_visible = !state.sidebar_visible;
        }

        // Tray icon click → toggle mini mode
        Message::TrayIconClicked => {
            if state.window_mode == WindowMode::Mini && state.window_visible {
                // Already in mini mode — hide
                state.window_visible = false;
                return with_main_window(|id| window::change_mode(id, window::Mode::Hidden));
            } else {
                // Switch to mini mode and show
                state.window_mode = WindowMode::Mini;
                state.window_visible = true;
                return with_main_window(|id| {
                    Task::batch([
                        window::change_mode(id, window::Mode::Windowed),
                        window::resize(id, MINI_SIZE),
                        window::move_to(id, Point::new(1100.0, 24.0)),
                        window::gain_focus(id),
                    ])
                });
            }
        }

        // "Open HostForge" button in mini view → expand to full
        Message::OpenFullApp => {
            state.window_mode = WindowMode::Full;
            state.window_visible = true;
            return with_main_window(|id| {
                Task::batch([
                    window::change_mode(id, window::Mode::Windowed),
                    window::resize(id, FULL_SIZE),
                    window::gain_focus(id),
                ])
            });
        }

        // Tray menu "Show / Hide" → toggle main window
        Message::TrayMenuShowHide => {
            if state.window_visible && state.window_mode == WindowMode::Full {
                state.window_visible = false;
                return with_main_window(|id| window::change_mode(id, window::Mode::Hidden));
            } else {
                state.window_mode = WindowMode::Full;
                state.window_visible = true;
                return with_main_window(|id| {
                    Task::batch([
                        window::change_mode(id, window::Mode::Windowed),
                        window::resize(id, FULL_SIZE),
                        window::gain_focus(id),
                    ])
                });
            }
        }

        // Red-X on window → hide to tray
        Message::WindowCloseRequested(_id) => {
            state.window_visible = false;
            return with_main_window(|id| window::change_mode(id, window::Mode::Hidden));
        }

        Message::TrayQuit => return iced::exit(),

        Message::PollTray => {
            if let Some(tray) = &state.tray {
                let actions = tray::poll_events(tray);
                let mut tasks: Vec<Task<Message>> = Vec::new();
                for action in actions {
                    match action {
                        TrayAction::IconClicked => tasks.push(update(state, Message::TrayIconClicked)),
                        TrayAction::ShowHide => tasks.push(update(state, Message::TrayMenuShowHide)),
                        TrayAction::Quit => return iced::exit(),
                    }
                }
                if !tasks.is_empty() {
                    return Task::batch(tasks);
                }
            }
        }

        Message::AddProfile
        | Message::OpenSearch
        | Message::OpenHistory
        | Message::OpenSettings
        | Message::HostsWritten(_) => {}
    }

    Task::none()
}

pub fn subscription(_state: &AppState) -> Subscription<Message> {
    let tray_poll =
        iced::time::every(std::time::Duration::from_millis(100)).map(|_| Message::PollTray);

    let window_events = iced::event::listen_with(|event, _status, id| match event {
        Event::Window(window::Event::CloseRequested) => Some(Message::WindowCloseRequested(id)),
        _ => None,
    });

    Subscription::batch([tray_poll, window_events])
}

pub fn view(state: &AppState) -> Element<'_, Message> {
    if state.window_mode == WindowMode::Mini {
        return mini::view(state);
    }

    let rail = activity_rail::view();
    let content_pane = content::view(state);

    if state.sidebar_visible {
        row![rail, sidebar::view(state), content_pane].into()
    } else {
        row![rail, content_pane].into()
    }
}

pub fn theme(_state: &AppState) -> Theme {
    Theme::Dark
}
