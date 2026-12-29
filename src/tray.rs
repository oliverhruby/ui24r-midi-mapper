use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

use eframe::egui;
#[cfg(target_os = "macos")]
use tray_icon::menu::Submenu;
use tray_icon::menu::{ContextMenu, Menu, MenuEvent, MenuItem};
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
    actions: Receiver<Action>,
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

        let (sender, actions) = channel();
        let menu_sender = sender.clone();
        let menu_ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event| {
            if let Some(action) = menu_action(event.id.as_ref()) {
                let _ = menu_sender.send(action);
                menu_ctx.request_repaint();
            }
        })));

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
                let _ = sender.send(Action::Show);
                ctx.request_repaint();
            }
        }));

        Ok(Self {
            _icon: tray_icon,
            actions,
        })
    }

    pub(crate) fn take_actions(&self) -> Vec<Action> {
        self.actions.try_iter().collect()
    }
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
}
