use iced::widget::{column, container, row, scrollable, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};

use crate::app::{AppState, Message};
use crate::ui::icons::{self, PHOSPHOR};
use crate::ui::theme as col;

fn mini_toggle(enabled: bool, on_msg: Message) -> Element<'static, Message> {
    let (bg, dot_color) = if enabled {
        (col::TOGGLE_ON_BG, Color::WHITE)
    } else {
        (col::TOGGLE_OFF_BG, col::TOGGLE_OFF_THUMB)
    };
    iced::widget::button(
        text(if enabled { "●" } else { "○" })
            .size(10)
            .color(dot_color),
    )
    .on_press(on_msg)
    .padding(Padding::from([2, 5]))
    .style(move |_theme, _status| iced::widget::button::Style {
        background: Some(Background::Color(bg)),
        border: Border { radius: 10.0.into(), ..Default::default() },
        text_color: dot_color,
        shadow: iced::Shadow::default(),
    })
    .into()
}

fn header<'a>() -> Element<'a, Message> {
    let title = row![
        text(icons::ICON_MONITOR).font(PHOSPHOR).size(16).color(col::TOGGLE_ON_BG),
        Space::with_width(6),
        text("HostForge").size(13).color(col::COLOR_TEXT_WHITE),
    ]
    .align_y(Alignment::Center);

    let open_btn = iced::widget::button(
        row![
            text(icons::ICON_SIDEBAR).font(PHOSPHOR).size(14).color(col::COLOR_ICON_DEFAULT),
        ]
        .align_y(Alignment::Center),
    )
    .on_press(Message::OpenFullApp)
    .padding(Padding::from([4, 6]))
    .style(|_theme, status| iced::widget::button::Style {
        background: Some(Background::Color(match status {
            iced::widget::button::Status::Hovered => col::COLOR_HOVER_ROW,
            _ => Color::TRANSPARENT,
        })),
        border: Border { radius: 4.0.into(), ..Default::default() },
        text_color: col::COLOR_ICON_DEFAULT,
        shadow: iced::Shadow::default(),
    });

    container(
        row![title, Space::with_width(Length::Fill), open_btn]
            .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding(Padding::from([10, 12]))
    .style(|_theme| iced::widget::container::Style {
        background: Some(Background::Color(col::BG_RAIL)),
        border: Border {
            color: col::COLOR_DIVIDER,
            width: 0.5,
            radius: 0.0.into(),
        },
        ..Default::default()
    })
    .into()
}

fn group_row<'a>(
    group_id: uuid::Uuid,
    name: &'a str,
    expanded: bool,
    enabled: bool,
) -> Element<'a, Message> {
    let caret = if expanded { icons::ICON_CARET_DOWN } else { icons::ICON_CARET_RIGHT };
    let folder = if expanded { icons::ICON_FOLDER_OPEN } else { icons::ICON_FOLDER };

    let content = row![
        text(caret).font(PHOSPHOR).size(11).color(col::COLOR_TEXT_MUTED),
        Space::with_width(2),
        text(folder).font(PHOSPHOR).size(13).color(col::COLOR_TEXT_MUTED),
        Space::with_width(6),
        text(name).size(12).color(col::COLOR_TEXT_MUTED),
        Space::with_width(Length::Fill),
        mini_toggle(enabled, Message::ToggleGroup(group_id)),
    ]
    .align_y(Alignment::Center);

    iced::widget::button(content)
        .on_press(Message::ToggleGroupExpand(group_id))
        .width(Length::Fill)
        .padding(Padding::from([5, 12]))
        .style(|_theme, status| iced::widget::button::Style {
            background: Some(Background::Color(match status {
                iced::widget::button::Status::Hovered => col::COLOR_HOVER_ROW,
                _ => Color::TRANSPARENT,
            })),
            border: Border::default(),
            text_color: col::COLOR_TEXT_MUTED,
            shadow: iced::Shadow::default(),
        })
        .into()
}

fn profile_row<'a>(
    profile_id: uuid::Uuid,
    name: &'a str,
    enabled: bool,
    indent: bool,
) -> Element<'a, Message> {
    let indent_px = if indent { 18.0 } else { 0.0 };
    let text_color = if enabled { col::COLOR_TEXT_WHITE } else { col::COLOR_TEXT_MUTED };

    let content = row![
        Space::with_width(indent_px),
        text(icons::ICON_FILE).font(PHOSPHOR).size(13).color(text_color),
        Space::with_width(6),
        text(name).size(12).color(text_color),
        Space::with_width(Length::Fill),
        mini_toggle(enabled, Message::ToggleProfile(profile_id)),
    ]
    .align_y(Alignment::Center);

    iced::widget::button(content)
        .on_press(Message::SelectProfile(profile_id))
        .width(Length::Fill)
        .padding(Padding::from([5, 12]))
        .style(move |_theme, status| iced::widget::button::Style {
            background: Some(Background::Color(match status {
                iced::widget::button::Status::Hovered => col::COLOR_HOVER_ROW,
                _ => Color::TRANSPARENT,
            })),
            border: Border::default(),
            text_color,
            shadow: iced::Shadow::default(),
        })
        .into()
}

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    let mut items: Vec<Element<'a, Message>> = Vec::new();

    // System Hosts row
    let sys_enabled = state.hosts_writable;
    items.push(
        container(
            row![
                text(icons::ICON_MONITOR).font(PHOSPHOR).size(13).color(col::COLOR_TEXT_MUTED),
                Space::with_width(6),
                text("System Hosts").size(12).color(col::COLOR_TEXT_MUTED),
                Space::with_width(Length::Fill),
                // System hosts is always read-only from here
                container(
                    text("Read Only").size(10).color(col::COLOR_BADGE_TEXT),
                )
                .padding(Padding::from([1, 6]))
                .style(|_theme| iced::widget::container::Style {
                    background: Some(Background::Color(col::COLOR_BADGE_BG)),
                    border: Border { radius: 3.0.into(), ..Default::default() },
                    ..Default::default()
                }),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(Padding::from([6, 12]))
        .into(),
    );

    // Divider
    items.push(
        container(Space::with_height(1))
            .width(Length::Fill)
            .style(|_theme| iced::widget::container::Style {
                background: Some(Background::Color(col::COLOR_DIVIDER)),
                ..Default::default()
            })
            .into(),
    );

    for group in &state.groups {
        items.push(group_row(group.id, &group.name, group.expanded, group.enabled));
        if group.expanded {
            for profile in &group.profiles {
                items.push(profile_row(profile.id, &profile.name, profile.enabled, true));
            }
        }
    }

    for profile in &state.root_profiles {
        items.push(profile_row(profile.id, &profile.name, profile.enabled, false));
    }

    let tree = scrollable(column(items).spacing(0).width(Length::Fill)).height(Length::Fill);

    container(
        column![header(), tree]
            .spacing(0)
            .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_theme| iced::widget::container::Style {
        background: Some(Background::Color(col::BG_SIDEBAR)),
        ..Default::default()
    })
    .into()
}
