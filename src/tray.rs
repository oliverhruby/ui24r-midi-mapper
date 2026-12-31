use std::collections::VecDeque;
use std::sync::Arc;

use eframe::egui;
use parking_lot::Mutex;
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
    actions: Arc<Mutex<VecDeque<Action>>>,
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
            .with_menu_on_left_click(false)
            .with_menu_on_right_click(true)
            .with_icon(icon)
            .build()
            .map_err(|error| error.to_string())?;

        let actions = Arc::new(Mutex::new(VecDeque::new()));
        let menu_actions = Arc::clone(&actions);
        let menu_ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event| {
            if let Some(action) = menu_action(event.id.as_ref()) {
                queue_action(&menu_actions, &menu_ctx, action);
            }
        })));

        let icon_ctx = ctx;
        let icon_actions = Arc::clone(&actions);
        TrayIconEvent::set_event_handler(Some(move |event| {
            let open = match event {
                TrayIconEvent::Click {
                    button,
                    button_state,
                    ..
                } => is_open_click(button, button_state),
                TrayIconEvent::DoubleClick { button, .. } => button == MouseButton::Left,
                _ => false,
            };
            if open {
                queue_action(&icon_actions, &icon_ctx, Action::Show);
            }
        }));

        Ok(Self {
            _icon: tray_icon,
            actions,
        })
    }

    pub(crate) fn take_actions(&self) -> Vec<Action> {
        std::mem::take(&mut *self.actions.lock()).into()
    }
}

fn queue_action(actions: &Mutex<VecDeque<Action>>, ctx: &egui::Context, action: Action) {
    actions.lock().push_back(action);
    ctx.request_repaint();
}

fn menu_action(id: &str) -> Option<Action> {
    match id {
        SHOW_ID => Some(Action::Show),
        QUIT_ID => Some(Action::Quit),
        _ => None,
    }
}

fn is_open_click(button: MouseButton, state: MouseButtonState) -> bool {
    button == MouseButton::Left && state == MouseButtonState::Up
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
    // Scenario: Tray menu actions reach a hidden app
    fn tray_actions_are_available_to_hidden_app_logic() {
        let ctx = egui::Context::default();
        let actions = Mutex::new(VecDeque::new());

        queue_action(&actions, &ctx, Action::Show);
        queue_action(&actions, &ctx, Action::Quit);

        assert_eq!(
            std::mem::take(&mut *actions.lock())
                .into_iter()
                .collect::<Vec<_>>(),
            [Action::Show, Action::Quit]
        );
        assert!(actions.lock().is_empty());
    }

    #[test]
    // Scenario: Right-clicking the tray icon opens its menu without restoring the window
    fn right_click_does_not_restore_the_window() {
        assert!(is_open_click(MouseButton::Left, MouseButtonState::Up));
        assert!(!is_open_click(MouseButton::Right, MouseButtonState::Up));
        assert!(!is_open_click(MouseButton::Left, MouseButtonState::Down));
    }
}
