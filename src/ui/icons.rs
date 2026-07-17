use iced::Font;

pub const PHOSPHOR_FONT_BYTES: &[u8] =
    include_bytes!("../../assets/Phosphor.ttf");

pub const PHOSPHOR: Font = Font::with_name("Phosphor");

// Codepoints from Phosphor regular weight
pub const ICON_LIST:            &str = "\u{E2F0}"; // list (hamburger menu)
pub const ICON_TRASH:           &str = "\u{E4A6}"; // trash
pub const ICON_SEARCH:          &str = "\u{E30C}"; // magnifying-glass
pub const ICON_HISTORY:         &str = "\u{E1A0}"; // clock-counter-clockwise
pub const ICON_SETTINGS:        &str = "\u{E272}"; // gear-six
pub const ICON_PLUS:            &str = "\u{E3D4}"; // plus
pub const ICON_FOLDER:          &str = "\u{E24A}"; // folder
pub const ICON_FOLDER_OPEN:     &str = "\u{E256}"; // folder-open
pub const ICON_FILE:            &str = "\u{E230}"; // file
pub const ICON_CARET_DOWN:      &str = "\u{E136}"; // caret-down
pub const ICON_CARET_RIGHT:     &str = "\u{E13A}"; // caret-right
pub const ICON_MONITOR:         &str = "\u{E32E}"; // monitor
pub const ICON_SIDEBAR:         &str = "\u{EC24}"; // sidebar-simple
#[allow(dead_code)]
pub const ICON_CLOSE:           &str = "\u{E4F6}"; // x
