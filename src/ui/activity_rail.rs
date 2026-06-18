use iced::widget::{column, container, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};

use crate::app::Message;
use crate::ui::icons::{self, PHOSPHOR};
use crate::ui::theme as col;

fn icon_btn<'a>(icon: &'a str, msg: Message) -> Element<'a, Message> {
    iced::widget::button(
        text(icon)
            .font(PHOSPHOR)
            .size(20)
            .color(col::COLOR_ICON_DEFAULT),
    )
    .on_press(msg)
    .style(|_theme, status| iced::widget::button::Style {
        background: Some(Background::Color(match status {
            iced::widget::button::Status::Hovered => col::COLOR_HOVER_ROW,
            _ => Color::TRANSPARENT,
        })),
        border: Border {
            radius: 6.0.into(),
            ..Default::default()
        },
        text_color: match status {
            iced::widget::button::Status::Hovered => col::COLOR_ICON_HOVER,
            _ => col::COLOR_ICON_DEFAULT,
        },
        shadow: iced::Shadow::default(),
    })
    .padding(Padding::from([6, 6]))
    .into()
}

pub fn view<'a>() -> Element<'a, Message> {
    let top_icons = column![
        icon_btn(icons::ICON_LIST, Message::ToggleSidebar),
        icon_btn(icons::ICON_TRASH, Message::ShowTrashcan),
    ]
    .spacing(4)
    .align_x(Alignment::Center);

    let bottom_icons = column![
        icon_btn(icons::ICON_SEARCH, Message::OpenSearch),
        icon_btn(icons::ICON_HISTORY, Message::OpenHistory),
        icon_btn(icons::ICON_SETTINGS, Message::OpenSettings),
    ]
    .spacing(4)
    .align_x(Alignment::Center);

    let rail_col = column![
        top_icons,
        Space::with_height(Length::Fill),
        bottom_icons,
    ]
    .align_x(Alignment::Center)
    .padding(Padding::from([12, 4]));

    container(rail_col)
        .width(48)
        .height(Length::Fill)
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
