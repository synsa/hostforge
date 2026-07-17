#![allow(dead_code)]

use iced::mouse;
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path};
use iced::{Rectangle, Renderer, Theme};

use crate::ui::theme as col;

const WIDTH: f32 = 36.0;
const HEIGHT: f32 = 20.0;
const THUMB_RADIUS: f32 = 8.0;
const PADDING: f32 = 2.0;

pub struct Toggle {
    enabled: bool,
}

impl Toggle {
    pub fn new(enabled: bool) -> Self {
        Toggle { enabled }
    }
}

impl<Message> canvas::Program<Message> for Toggle
where
    Message: Clone,
{
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());

        let bg_color = if self.enabled {
            col::TOGGLE_ON_BG
        } else {
            col::TOGGLE_OFF_BG
        };

        let pill = Path::new(|b| {
            let r = HEIGHT / 2.0;
            b.move_to(iced::Point::new(r, 0.0));
            b.line_to(iced::Point::new(WIDTH - r, 0.0));
            b.arc(canvas::path::Arc {
                center: iced::Point::new(WIDTH - r, r),
                radius: r,
                start_angle: iced::Radians(-std::f32::consts::FRAC_PI_2),
                end_angle: iced::Radians(std::f32::consts::FRAC_PI_2),
            });
            b.line_to(iced::Point::new(r, HEIGHT));
            b.arc(canvas::path::Arc {
                center: iced::Point::new(r, r),
                radius: r,
                start_angle: iced::Radians(std::f32::consts::FRAC_PI_2),
                end_angle: iced::Radians(std::f32::consts::FRAC_PI_2 * 3.0),
            });
            b.close();
        });

        frame.fill(&pill, bg_color);

        let thumb_x = if self.enabled {
            WIDTH - PADDING - THUMB_RADIUS
        } else {
            PADDING + THUMB_RADIUS
        };
        let thumb_color = if self.enabled {
            col::TOGGLE_ON_THUMB
        } else {
            col::TOGGLE_OFF_THUMB
        };

        let thumb = Path::circle(
            iced::Point::new(thumb_x, HEIGHT / 2.0),
            THUMB_RADIUS,
        );
        frame.fill(&thumb, thumb_color);

        vec![frame.into_geometry()]
    }
}

pub fn toggle_widget<Message>(enabled: bool) -> Canvas<Toggle, Message>
where
    Message: Clone,
{
    Canvas::new(Toggle::new(enabled))
        .width(WIDTH)
        .height(HEIGHT)
}
