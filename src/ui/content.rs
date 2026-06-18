use iced::widget::{column, container, row, scrollable, text, Space};
use iced::{Background, Border, Color, Element, Font, Length, Padding};

use crate::ui::icons::{self, PHOSPHOR};

use crate::app::{AppState, Message, Selection};
use crate::hosts::parser::HostEntry;
use crate::ui::theme as col;

#[derive(Debug, Clone, Copy)]
enum LineKind {
    Comment,
    Ip,
    Empty,
    Normal,
}

fn classify(line: &str) -> LineKind {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return LineKind::Empty;
    }
    if trimmed.starts_with('#') {
        return LineKind::Comment;
    }
    let first = trimmed.split_whitespace().next().unwrap_or("");
    let looks_ip = first.contains('.')
        || first.contains(':')
        || first.starts_with(|c: char| c.is_ascii_digit());
    if looks_ip {
        LineKind::Ip
    } else {
        LineKind::Normal
    }
}

fn line_color(kind: LineKind) -> Color {
    match kind {
        LineKind::Comment => col::SYNTAX_COMMENT,
        LineKind::Ip => col::SYNTAX_IP,
        LineKind::Empty => col::COLOR_TEXT_MUTED,
        LineKind::Normal => col::SYNTAX_HOSTNAME,
    }
}

fn gutter<'a>(entries: &'a [HostEntry]) -> Element<'a, Message> {
    let mono = Font::MONOSPACE;
    let numbers: Vec<Element<'a, Message>> = entries
        .iter()
        .enumerate()
        .map(|(i, _)| {
            text(format!("{:>4}", i + 1))
                .size(13)
                .font(mono)
                .color(col::COLOR_GUTTER_TEXT)
                .into()
        })
        .collect();

    container(
        scrollable(column(numbers).spacing(2))
            .height(Length::Fill),
    )
    .width(44)
    .height(Length::Fill)
    .padding(Padding::from([4, 4]))
    .style(|_theme| iced::widget::container::Style {
        background: Some(Background::Color(col::BG_RAIL)),
        border: Border {
            color: col::COLOR_GUTTER_DIVIDER,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    })
    .into()
}

fn code_area<'a>(entries: &'a [HostEntry]) -> Element<'a, Message> {
    let mono = Font::MONOSPACE;
    let lines: Vec<Element<'a, Message>> = entries
        .iter()
        .map(|entry| {
            let kind = classify(&entry.raw_line);
            let color = line_color(kind);
            text(entry.raw_line.as_str())
                .size(13)
                .font(mono)
                .color(color)
                .into()
        })
        .collect();

    scrollable(
        container(column(lines).spacing(2))
            .padding(Padding::from([4, 16])),
    )
    .height(Length::Fill)
    .into()
}

fn status_bar<'a>(entries: &'a [HostEntry], read_only: bool) -> Element<'a, Message> {
    let line_count = entries.len();
    let byte_count: usize = entries.iter().map(|e| e.raw_line.len() + 1).sum();
    let ro_suffix = if read_only { " · Read Only" } else { "" };
    let label = format!("{line_count} lines · {byte_count} B{ro_suffix}");

    container(
        text(label)
            .size(12)
            .font(Font::MONOSPACE)
            .color(col::COLOR_STATUS_TEXT),
    )
    .width(Length::Fill)
    .height(24)
    .padding(Padding::from([4, 12]))
    .style(|_theme| iced::widget::container::Style {
        background: Some(Background::Color(col::BG_STATUS)),
        border: Border {
            color: col::COLOR_DIVIDER,
            width: 0.5,
            radius: 0.0.into(),
        },
        ..Default::default()
    })
    .into()
}

fn title_bar<'a>(title: &'a str, read_only: bool) -> Element<'a, Message> {
    let badge: Element<'a, Message> = if read_only {
        container(
            text("Read Only")
                .size(11)
                .color(col::COLOR_BADGE_TEXT),
        )
        .padding(Padding::from([2, 8]))
        .style(|_theme| iced::widget::container::Style {
            background: Some(Background::Color(col::COLOR_BADGE_BG)),
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
    } else {
        Space::with_width(0).into()
    };

    let sidebar_toggle = iced::widget::button(
        text(icons::ICON_SIDEBAR).font(PHOSPHOR).size(18).color(col::COLOR_ICON_DEFAULT),
    )
    .on_press(Message::ToggleSidebar)
    .style(|_theme, _status| iced::widget::button::Style {
        background: Some(Background::Color(Color::TRANSPARENT)),
        border: Border::default(),
        text_color: col::COLOR_ICON_DEFAULT,
        shadow: iced::Shadow::default(),
    })
    .padding(Padding::from([2, 8]));

    container(
        row![
            text(title).size(14).color(col::COLOR_TEXT_WHITE),
            Space::with_width(8),
            badge,
            Space::with_width(Length::Fill),
            sidebar_toggle,
        ]
        .align_y(iced::Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Padding::from([8, 12]))
    .style(|_theme| iced::widget::container::Style {
        background: Some(Background::Color(col::BG_CONTENT)),
        border: Border {
            color: col::COLOR_DIVIDER,
            width: 0.5,
            radius: 0.0.into(),
        },
        ..Default::default()
    })
    .into()
}

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    let (title, entries, read_only) = match &state.selected {
        Selection::SystemHosts => (
            "System Hosts",
            state.system_entries.as_slice(),
            !state.hosts_writable,
        ),
        Selection::Profile(id) => {
            let profile = state
                .groups
                .iter()
                .flat_map(|g| g.profiles.iter())
                .chain(state.root_profiles.iter())
                .find(|p| p.id == *id);
            if let Some(p) = profile {
                (p.name.as_str(), [].as_slice(), false)
            } else {
                ("", [].as_slice(), false)
            }
        }
        Selection::Group(id) => {
            let group = state.groups.iter().find(|g| g.id == *id);
            if let Some(g) = group {
                (g.name.as_str(), [].as_slice(), false)
            } else {
                ("", [].as_slice(), false)
            }
        }
        Selection::Trashcan => ("Trashcan", [].as_slice(), false),
    };

    let body = row![gutter(entries), code_area(entries)].height(Length::Fill);

    column![
        title_bar(title, read_only),
        body,
        status_bar(entries, read_only),
    ]
    .into()
}
