use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use eframe::egui;
#[cfg(not(target_os = "macos"))]
use tray_icon::menu::Menu;
#[cfg(target_os = "macos")]
use tray_icon::menu::Submenu;
use tray_icon::menu::{ContextMenu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

const SHOW_ID: &str = "show";
const QUIT_ID: &str = "quit";
const ICON_SIZE: u32 = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Action {
    Show,
    Quit,
}

pub(crate) struct Tray {
    _icon: TrayIcon,
    quit_requested: Arc<AtomicBool>,
}

impl Tray {
    pub(crate) fn new(ctx: egui::Context) -> Result<Self, String> {
        let show = MenuItem::with_id(SHOW_ID, "Open UI24R MIDI Mapper", true, None);
        let quit = MenuItem::with_id(QUIT_ID, "Quit", true, None);

        #[cfg(target_os = "macos")]
        let menu: Box<dyn ContextMenu> = {
            let menu = Submenu::new("UI24R MIDI Mapper", true);
            menu.append(&show).map_err(|error| error.to_string())?;
            menu.append(&quit).map_err(|error| error.to_string())?;
            Box::new(menu)
        };
        #[cfg(not(target_os = "macos"))]
        let menu: Box<dyn ContextMenu> = {
            let menu = Menu::new();
            menu.append(&show).map_err(|error| error.to_string())?;
            menu.append(&quit).map_err(|error| error.to_string())?;
            Box::new(menu)
        };

        let icon = tray_icon().map_err(|error| error.to_string())?;
        let tray_icon = TrayIconBuilder::new()
            .with_tooltip("UI24R MIDI Mapper")
            .with_menu(menu)
            .with_icon(icon)
            .build()
            .map_err(|error| error.to_string())?;

        let quit_requested = Arc::new(AtomicBool::new(false));
        let menu_quit_requested = Arc::clone(&quit_requested);
        let menu_ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event| {
            if let Some(action) = menu_action(event.id.as_ref()) {
                apply_action(&menu_ctx, action, &menu_quit_requested);
            }
        })));

        let icon_ctx = ctx;
        TrayIconEvent::set_event_handler(Some(move |event| {
            let clicked = matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } | TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                }
            );
            if clicked {
                show_window(&icon_ctx);
            }
        }));

        Ok(Self {
            _icon: tray_icon,
            quit_requested,
        })
    }

    pub(crate) fn quit_requested(&self) -> bool {
        self.quit_requested.load(Ordering::Acquire)
    }
}

fn apply_action(ctx: &egui::Context, action: Action, quit_requested: &AtomicBool) {
    match action {
        Action::Show => show_window(ctx),
        Action::Quit => {
            quit_requested.store(true, Ordering::Release);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            ctx.request_repaint();
        }
    }
}

fn show_window(ctx: &egui::Context) {
    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    ctx.request_repaint();
}

fn menu_action(id: &str) -> Option<Action> {
    match id {
        SHOW_ID => Some(Action::Show),
        QUIT_ID => Some(Action::Quit),
        _ => None,
    }
}

fn tray_icon() -> Result<Icon, tray_icon::BadIcon> {
    let mut rgba = Vec::with_capacity((ICON_SIZE * ICON_SIZE * 4) as usize);
    for y in 0..ICON_SIZE {
        for x in 0..ICON_SIZE {
            let fader = ((x == 7 || x == 8) && (2..14).contains(&y))
                || ((3..13).contains(&x) && (6..10).contains(&y));
            let pixel = if fader {
                [0xf2, 0xa3, 0x3a, 0xff]
            } else {
                [0, 0, 0, 0]
            };
            rgba.extend_from_slice(&pixel);
        }
    }
    Icon::from_rgba(rgba, ICON_SIZE, ICON_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // Scenario: The tray menu resolves open and quit actions
    fn tray_menu_actions_are_recognized() {
        assert_eq!(menu_action(SHOW_ID), Some(Action::Show));
        assert_eq!(menu_action(QUIT_ID), Some(Action::Quit));
        assert_eq!(menu_action("other"), None);
    }

    #[test]
    fn quit_action_marks_the_window_close_as_explicit() {
        let ctx = egui::Context::default();
        let quit_requested = AtomicBool::new(false);

        apply_action(&ctx, Action::Quit, &quit_requested);

        assert!(quit_requested.load(Ordering::Acquire));
    }
}
