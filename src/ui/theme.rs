use iced::Color;

pub const BG_RAIL: Color = Color::from_rgb(
    0x1a as f32 / 255.0,
    0x1a as f32 / 255.0,
    0x1a as f32 / 255.0,
);

pub const BG_SIDEBAR: Color = Color::from_rgb(
    0x25 as f32 / 255.0,
    0x25 as f32 / 255.0,
    0x25 as f32 / 255.0,
);

pub const BG_CONTENT: Color = Color::from_rgb(
    0x1e as f32 / 255.0,
    0x1e as f32 / 255.0,
    0x1e as f32 / 255.0,
);

pub const BG_STATUS: Color = BG_SIDEBAR;

pub const COLOR_DIVIDER: Color = Color::from_rgb(
    0x33 as f32 / 255.0,
    0x33 as f32 / 255.0,
    0x33 as f32 / 255.0,
);

pub const COLOR_ICON_DEFAULT: Color = Color::from_rgb(
    0x6b as f32 / 255.0,
    0x72 as f32 / 255.0,
    0x80 as f32 / 255.0,
);

pub const COLOR_ICON_HOVER: Color = Color::WHITE;

pub const COLOR_SELECTED_SYSTEM_BG: Color = Color::from_rgb(
    0xb9 as f32 / 255.0,
    0x1c as f32 / 255.0,
    0x1c as f32 / 255.0,
);

pub const COLOR_SELECTED_PROFILE_BG: Color = Color::from_rgb(
    0x1e as f32 / 255.0,
    0x3a as f32 / 255.0,
    0x5f as f32 / 255.0,
);

pub const COLOR_HOVER_ROW: Color = Color::from_rgb(
    0x2f as f32 / 255.0,
    0x2f as f32 / 255.0,
    0x2f as f32 / 255.0,
);

pub const TOGGLE_ON_BG: Color = Color::from_rgb(
    0x0d as f32 / 255.0,
    0x94 as f32 / 255.0,
    0x88 as f32 / 255.0,
);

pub const TOGGLE_OFF_BG: Color = Color::from_rgb(
    0x37 as f32 / 255.0,
    0x41 as f32 / 255.0,
    0x51 as f32 / 255.0,
);

#[allow(dead_code)]
pub const TOGGLE_ON_THUMB: Color = Color::WHITE;

pub const TOGGLE_OFF_THUMB: Color = Color::from_rgb(
    0x6b as f32 / 255.0,
    0x72 as f32 / 255.0,
    0x80 as f32 / 255.0,
);

pub const COLOR_BADGE_BG: Color = TOGGLE_OFF_BG;

pub const COLOR_BADGE_TEXT: Color = Color::from_rgb(
    0x9c as f32 / 255.0,
    0xa3 as f32 / 255.0,
    0xaf as f32 / 255.0,
);

pub const COLOR_GUTTER_TEXT: Color = Color::from_rgb(
    0x3a as f32 / 255.0,
    0x3a as f32 / 255.0,
    0x3a as f32 / 255.0,
);

pub const COLOR_GUTTER_DIVIDER: Color = Color::from_rgb(
    0x2a as f32 / 255.0,
    0x2a as f32 / 255.0,
    0x2a as f32 / 255.0,
);

pub const SYNTAX_COMMENT: Color = Color::from_rgb(
    0x4a as f32 / 255.0,
    0xde as f32 / 255.0,
    0x80 as f32 / 255.0,
);

pub const SYNTAX_IP: Color = Color::from_rgb(
    0x60 as f32 / 255.0,
    0xa5 as f32 / 255.0,
    0xfa as f32 / 255.0,
);

pub const SYNTAX_HOSTNAME: Color = Color::from_rgb(
    0xe2 as f32 / 255.0,
    0xe8 as f32 / 255.0,
    0xf0 as f32 / 255.0,
);

pub const COLOR_STATUS_TEXT: Color = COLOR_ICON_DEFAULT;
pub const COLOR_TEXT_MUTED: Color = COLOR_ICON_DEFAULT;
pub const COLOR_TEXT_WHITE: Color = Color::WHITE;
