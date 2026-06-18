use iced::widget::{column, container, row, scrollable, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use uuid::Uuid;

use crate::app::{AppState, Message, Selection};
use crate::ui::icons::{self, PHOSPHOR};
use crate::ui::theme as col;

fn system_hosts_row(selected: bool) -> Element<'static, Message> {
    let bg = if selected {
        col::COLOR_SELECTED_SYSTEM_BG
    } else {
        Color::TRANSPARENT
    };
    let text_color = if selected { Color::WHITE } else { col::COLOR_TEXT_MUTED };

    let icon = text(icons::ICON_MONITOR)
        .font(PHOSPHOR)
        .size(14)
        .color(text_color);

    let label = text("System Hosts")
        .size(13)
        .color(text_color);

    let content = row![icon, Space::with_width(6), label]
        .align_y(Alignment::Center);

    iced::widget::button(content)
        .on_press(Message::SelectSystemHosts)
        .width(Length::Fill)
        .padding(Padding::from([6, 12]))
        .style(move |_theme, _status| iced::widget::button::Style {
            background: Some(Background::Color(bg)),
            border: Border::default(),
            text_color,
            shadow: iced::Shadow::default(),
        })
        .into()
}

fn toggle_button(enabled: bool, on_msg: Message) -> Element<'static, Message> {
    let (bg, thumb) = if enabled {
        (col::TOGGLE_ON_BG, Color::WHITE)
    } else {
        (col::TOGGLE_OFF_BG, col::TOGGLE_OFF_THUMB)
    };
    let label = if enabled { "●" } else { "○" };
    iced::widget::button(text(label).size(11).color(thumb))
        .on_press(on_msg)
        .padding(Padding::from([2, 6]))
        .style(move |_theme, _status| iced::widget::button::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                radius: 10.0.into(),
                ..Default::default()
            },
            text_color: thumb,
            shadow: iced::Shadow::default(),
        })
        .into()
}

fn group_row<'a>(
    group_id: Uuid,
    name: &'a str,
    expanded: bool,
    enabled: bool,
    selected: bool,
) -> Element<'a, Message> {
    let caret_icon = if expanded { icons::ICON_CARET_DOWN } else { icons::ICON_CARET_RIGHT };
    let folder_icon = if expanded { icons::ICON_FOLDER_OPEN } else { icons::ICON_FOLDER };

    let bg = if selected { col::COLOR_SELECTED_PROFILE_BG } else { Color::TRANSPARENT };
    let text_color = if selected { Color::WHITE } else { col::COLOR_TEXT_MUTED };

    let content = row![
        text(caret_icon).font(PHOSPHOR).size(12).color(text_color),
        Space::with_width(2),
        text(folder_icon).font(PHOSPHOR).size(14).color(text_color),
        Space::with_width(6),
        text(name).size(13).color(text_color),
        Space::with_width(Length::Fill),
        toggle_button(enabled, Message::ToggleGroup(group_id)),
    ]
    .align_y(Alignment::Center);

    iced::widget::button(content)
        .on_press(Message::ToggleGroupExpand(group_id))
        .width(Length::Fill)
        .padding(Padding::from([5, 12]))
        .style(move |_theme, status| {
            let bg_color = match status {
                iced::widget::button::Status::Hovered => col::COLOR_HOVER_ROW,
                _ => bg,
            };
            iced::widget::button::Style {
                background: Some(Background::Color(bg_color)),
                border: Border::default(),
                text_color,
                shadow: iced::Shadow::default(),
            }
        })
        .into()
}

fn profile_row<'a>(
    profile_id: Uuid,
    name: &'a str,
    enabled: bool,
    selected: bool,
    indent: bool,
) -> Element<'a, Message> {
    let bg = if selected { col::COLOR_SELECTED_PROFILE_BG } else { Color::TRANSPARENT };
    let text_color = if selected { Color::WHITE } else { col::COLOR_TEXT_MUTED };
    let indent_px = if indent { 20.0 } else { 0.0 };

    let content = row![
        Space::with_width(indent_px),
        text(icons::ICON_FILE).font(PHOSPHOR).size(14).color(text_color),
        Space::with_width(6),
        text(name).size(13).color(text_color),
        Space::with_width(Length::Fill),
        toggle_button(enabled, Message::ToggleProfile(profile_id)),
    ]
    .align_y(Alignment::Center);

    iced::widget::button(content)
        .on_press(Message::SelectProfile(profile_id))
        .width(Length::Fill)
        .padding(Padding::from([5, 12]))
        .style(move |_theme, status| {
            let bg_color = match status {
                iced::widget::button::Status::Hovered => col::COLOR_HOVER_ROW,
                _ => bg,
            };
            iced::widget::button::Style {
                background: Some(Background::Color(bg_color)),
                border: Border::default(),
                text_color,
                shadow: iced::Shadow::default(),
            }
        })
        .into()
}

pub fn view<'a>(state: &'a AppState) -> Element<'a, Message> {
    let system_selected = matches!(state.selected, Selection::SystemHosts);

    let mut items: Vec<Element<'a, Message>> = Vec::new();
    items.push(system_hosts_row(system_selected));

    for group in &state.groups {
        let group_selected = matches!(&state.selected, Selection::Group(id) if *id == group.id);
        items.push(group_row(
            group.id,
            &group.name,
            group.expanded,
            group.enabled,
            group_selected,
        ));
        if group.expanded {
            for profile in &group.profiles {
                let prof_selected =
                    matches!(&state.selected, Selection::Profile(id) if *id == profile.id);
                items.push(profile_row(
                    profile.id, &profile.name, profile.enabled, prof_selected, true,
                ));
            }
        }
    }

    for profile in &state.root_profiles {
        let prof_selected =
            matches!(&state.selected, Selection::Profile(id) if *id == profile.id);
        items.push(profile_row(
            profile.id, &profile.name, profile.enabled, prof_selected, false,
        ));
    }

    let add_btn = iced::widget::button(
        text(icons::ICON_PLUS).font(PHOSPHOR).size(16).color(col::COLOR_ICON_DEFAULT),
    )
    .on_press(Message::AddProfile)
    .style(|_theme, status| iced::widget::button::Style {
        background: Some(Background::Color(match status {
            iced::widget::button::Status::Hovered => col::COLOR_HOVER_ROW,
            _ => Color::TRANSPARENT,
        })),
        border: Border { radius: 4.0.into(), ..Default::default() },
        text_color: col::COLOR_ICON_DEFAULT,
        shadow: iced::Shadow::default(),
    })
    .padding(Padding::from([2, 8]));

    let header = container(
        row![Space::with_width(Length::Fill), add_btn].align_y(Alignment::Center),
    )
    .padding(Padding::from([4, 4]));

    let tree = scrollable(column(items).spacing(0).width(Length::Fill)).height(Length::Fill);

    let sidebar_col = column![header, tree].spacing(0);

    container(sidebar_col)
        .width(240)
        .height(Length::Fill)
        .style(|_theme| iced::widget::container::Style {
            background: Some(Background::Color(col::BG_SIDEBAR)),
            border: Border {
                color: col::COLOR_DIVIDER,
                width: 0.5,
                radius: 0.0.into(),
            },
            ..Default::default()
        })
        .into()
}
