use iced::widget::{column, container, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};

use crate::app::Message;
use crate::ui::theme as col;

fn icon_btn<'a>(label: &'a str, msg: Message) -> Element<'a, Message> {
    iced::widget::button(
        text(label)
            .size(18)
            .color(col::COLOR_ICON_DEFAULT),
    )
    .on_press(msg)
    .style(|_theme, _status| iced::widget::button::Style {
        background: Some(Background::Color(Color::TRANSPARENT)),
        border: Border::default(),
        text_color: col::COLOR_ICON_DEFAULT,
        shadow: iced::Shadow::default(),
    })
    .padding(Padding::from([4, 0]))
    .into()
}

pub fn view<'a>() -> Element<'a, Message> {
    let top_icons = column![
        icon_btn("☰", Message::ToggleSidebar),
        icon_btn("🗑", Message::ShowTrashcan),
    ]
    .spacing(12)
    .align_x(Alignment::Center);

    let bottom_icons = column![
        icon_btn("🔍", Message::OpenSearch),
        icon_btn("⏱", Message::OpenHistory),
        icon_btn("⚙", Message::OpenSettings),
    ]
    .spacing(12)
    .align_x(Alignment::Center);

    let rail_col = column![
        top_icons,
        Space::with_height(Length::Fill),
        bottom_icons,
    ]
    .align_x(Alignment::Center)
    .padding(Padding::from([12, 0]));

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
