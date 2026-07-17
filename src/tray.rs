use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::AppError;

pub struct Tray {
    _icon: TrayIcon,
    show_hide_id: MenuId,
    quit_id: MenuId,
}

impl Tray {
    pub fn new() -> Result<Self, AppError> {
        let icon = build_icon()?;

        let show_hide = MenuItem::new("Show / Hide", true, None);
        let quit = MenuItem::new("Quit HostForge", true, None);

        let show_hide_id = show_hide.id().clone();
        let quit_id = quit.id().clone();

        let menu = Menu::new();
        menu.append(&show_hide)
            .map_err(|e| AppError::Tray(e.to_string()))?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| AppError::Tray(e.to_string()))?;
        menu.append(&quit)
            .map_err(|e| AppError::Tray(e.to_string()))?;

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("HostForge")
            .with_icon(icon)
            .build()
            .map_err(|e| AppError::Tray(e.to_string()))?;

        Ok(Tray {
            _icon: tray,
            show_hide_id,
            quit_id,
        })
    }
}

fn build_icon() -> Result<tray_icon::Icon, AppError> {
    const SIZE: u32 = 32;
    let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];

    for y in 0..SIZE {
        for x in 0..SIZE {
            let idx = ((y * SIZE + x) * 4) as usize;
            let cx = x as f32 - SIZE as f32 / 2.0;
            let cy = y as f32 - SIZE as f32 / 2.0;
            let dist = (cx * cx + cy * cy).sqrt();
            let r = SIZE as f32 / 2.0 - 1.0;

            if dist <= r {
                // teal circle
                rgba[idx] = 0x0d;
                rgba[idx + 1] = 0x94;
                rgba[idx + 2] = 0x88;
                rgba[idx + 3] = 255;

                // three white horizontal bars (hamburger icon)
                let bar_x = x >= SIZE / 4 && x <= SIZE * 3 / 4;
                let bar1 = y == SIZE * 3 / 10;
                let bar2 = y == SIZE / 2;
                let bar3 = y == SIZE * 7 / 10;

                if bar_x && (bar1 || bar2 || bar3) {
                    rgba[idx] = 255;
                    rgba[idx + 1] = 255;
                    rgba[idx + 2] = 255;
                    rgba[idx + 3] = 255;
                }
            }
        }
    }

    tray_icon::Icon::from_rgba(rgba, SIZE, SIZE)
        .map_err(|e| AppError::Tray(e.to_string()))
}

pub enum TrayAction {
    IconClicked,   // tray icon click → mini popup
    ShowHide,      // menu item → toggle main window
    Quit,
}

pub fn poll_events(tray: &Tray) -> Vec<TrayAction> {
    let mut actions = Vec::new();

    while let Ok(event) = MenuEvent::receiver().try_recv() {
        if event.id == tray.show_hide_id {
            actions.push(TrayAction::ShowHide);
        } else if event.id == tray.quit_id {
            actions.push(TrayAction::Quit);
        }
    }

    // Only respond to actual left-clicks on the tray icon, not hover/enter/leave/move
    while let Ok(event) = TrayIconEvent::receiver().try_recv() {
        if let TrayIconEvent::Click {
            button: tray_icon::MouseButton::Left,
            button_state: tray_icon::MouseButtonState::Up,
            ..
        } = event
        {
            actions.push(TrayAction::IconClicked);
        }
    }

    actions
}
