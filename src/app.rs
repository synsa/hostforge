use iced::widget::row;
use iced::{Element, Task, Theme};
use uuid::Uuid;

use crate::config::store::{self, HostGroup, HostProfile};
use crate::hosts::parser::HostEntry;
use crate::hosts::{platform, writer};
use crate::ui::{activity_rail, content, sidebar};
use crate::AppError;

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
}

#[derive(Debug, Clone)]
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
}

impl AppState {
    pub fn new() -> Result<Self, AppError> {
        let config = store::load_config()?;
        let hosts_path = platform::hosts_file_path();
        let parsed = crate::hosts::parser::parse_hosts_file(&hosts_path)?;
        let hosts_writable = platform::is_writable();

        let state = AppState {
            system_entries: parsed.system_entries,
            groups: config.groups,
            root_profiles: config.root_profiles,
            trashcan: config.trashcan,
            selected: Selection::SystemHosts,
            hosts_writable,
            sidebar_visible: true,
        };

        Ok(state)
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
                if let Some(profile) =
                    state.root_profiles.iter_mut().find(|p| p.id == id)
                {
                    profile.enabled = !profile.enabled;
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
        Message::AddProfile
        | Message::OpenSearch
        | Message::OpenHistory
        | Message::OpenSettings => {}
        Message::HostsWritten(_) => {}
    }

    Task::none()
}

pub fn view(state: &AppState) -> Element<'_, Message> {
    let rail = activity_rail::view();
    let content_pane = content::view(state);

    if state.sidebar_visible {
        let sidebar_pane = sidebar::view(state);
        row![rail, sidebar_pane, content_pane].into()
    } else {
        row![rail, content_pane].into()
    }
}

pub fn theme(_state: &AppState) -> Theme {
    Theme::Dark
}
