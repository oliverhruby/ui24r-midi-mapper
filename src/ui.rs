//! The window. Spec: `specs/user-interface.md`.
//!
//! Everything lives on one screen: controller and mixer status on top, the mapping list in
//! the middle, Learn at the bottom. Settings save themselves.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::tray::{Action, Tray};
use eframe::egui::{
    self, Align, Color32, FontId, Layout, Margin, RichText, Sense, TextStyle, Theme, Vec2,
};
use ui24r_midi_mapper::config::{self, Config};
use ui24r_midi_mapper::controller::Controller;
use ui24r_midi_mapper::engine::Engine;
use ui24r_midi_mapper::link::{normalize_host, Notify, Status};
use ui24r_midi_mapper::mapping::{self, Learned};
use ui24r_midi_mapper::midi::{self, Kind, MidiEvent, Source};
use ui24r_midi_mapper::profile;
use ui24r_midi_mapper::protocol::{Param, Strip, Target};

// A dark, console-like palette with one warm accent.
const BG: Color32 = Color32::from_rgb(0x17, 0x19, 0x1c);
const PANEL: Color32 = Color32::from_rgb(0x20, 0x23, 0x28);
const FIELD: Color32 = Color32::from_rgb(0x2a, 0x2e, 0x34);
const TEXT: Color32 = Color32::from_rgb(0xe6, 0xe3, 0xdc);
const MUTED: Color32 = Color32::from_rgb(0x8b, 0x90, 0x99);
const ACCENT: Color32 = Color32::from_rgb(0xf2, 0xa3, 0x3a);
const ACCENT_DIM: Color32 = Color32::from_rgb(0x7a, 0x53, 0x20);
const GOOD: Color32 = Color32::from_rgb(0x7f, 0xd1, 0x8b);

const MIDI_SCAN_EVERY: Duration = Duration::from_millis(1500);
const SAVE_AFTER: Duration = Duration::from_millis(300);
const RETRY_SAVE_AFTER: Duration = Duration::from_secs(5);
const RECENT: Duration = Duration::from_millis(400);

pub struct App {
    root: Option<PathBuf>,
    profile: String,
    profiles: Vec<String>,
    config: Config,
    notice: Option<String>,

    engine: Arc<Engine>,
    events: Receiver<MidiEvent>,
    controller: Controller,
    last_scan: Option<Instant>,

    host_input: String,
    /// Text being typed for "Save as", while that box is open.
    save_as: Option<String>,
    template_to_copy: Option<String>,
    confirm_delete: bool,
    learning: bool,
    activity: HashMap<Source, (u8, Instant)>,
    last_message: Option<String>,
    toast: Option<(String, Instant)>,
    last_change: Option<Instant>,
    retry_save_at: Option<Instant>,
    tray: Option<Tray>,
    about_open: bool,
}

enum ProfileAction {
    StartSaveAs,
    StartTemplate(String),
    CancelSaveAs,
    SaveAs {
        name: String,
        template_id: Option<String>,
    },
    StartDelete,
    CancelDelete,
    ConfirmDelete,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_theme(&cc.egui_ctx);

        let root = profile::root();
        let (profile_name, loaded) = match &root {
            Some(root) => {
                profile::migrate_legacy(root);
                let name = profile::startup_name(root);
                let loaded = config::load(&profile::path(root, &name));
                (name, loaded)
            }
            None => (
                profile::DEFAULT.to_string(),
                config::Loaded {
                    config: Config::default(),
                    notice: Some("No settings folder was found, so changes won't be saved.".into()),
                },
            ),
        };

        let ctx = cc.egui_ctx.clone();
        let notify: Notify = Arc::new(move || ctx.request_repaint());
        let (engine, events) = Engine::new(&loaded.config, notify);
        let controller = Controller::new(Arc::clone(&engine));
        let mut notice = loaded.notice;
        let tray = match Tray::new(cc.egui_ctx.clone()) {
            Ok(tray) => Some(tray),
            Err(error) => {
                let tray_notice =
                    format!("System tray unavailable: {error}. Closing will exit the app.");
                notice = Some(match notice {
                    Some(existing) => format!("{existing} {tray_notice}"),
                    None => tray_notice,
                });
                None
            }
        };

        let mut app = App {
            root,
            profile: profile_name,
            profiles: Vec::new(),
            host_input: loaded.config.mixer_host.clone(),
            config: loaded.config,
            notice,
            engine,
            events,
            controller,
            last_scan: None,
            save_as: None,
            template_to_copy: None,
            confirm_delete: false,
            learning: false,
            activity: HashMap::new(),
            last_message: None,
            toast: None,
            last_change: None,
            retry_save_at: None,
            tray,
            about_open: false,
        };
        if let Some(root) = &app.root {
            // Make sure the profile shows up in lists from the first run.
            if !profile::path(root, &app.profile).exists() {
                let _ = profile::save(root, &app.profile, &app.config);
            }
            let _ = profile::set_last_used(root, &app.profile);
        }
        app.refresh_profiles();
        app.scan_controller();
        app
    }

    // ---- state changes -------------------------------------------------------------

    fn touch(&mut self) {
        self.last_change = Some(Instant::now());
        self.retry_save_at = None;
    }

    fn mappings_changed(&mut self) {
        self.engine.set_mappings(self.config.mappings.clone());
        self.touch();
    }

    fn say(&mut self, text: impl Into<String>) {
        self.toast = Some((text.into(), Instant::now()));
    }

    fn set_learning(&mut self, on: bool) {
        self.learning = on;
        self.engine.set_learning(on);
    }

    fn apply_host(&mut self) {
        if self.host_input.trim() != self.config.mixer_host {
            self.config.mixer_host = self.host_input.trim().to_string();
            self.engine.link().set_host(&self.config.mixer_host);
            self.touch();
        }
    }

    fn save_now(&mut self) -> bool {
        let Some(root) = &self.root else {
            self.last_change = None;
            self.retry_save_at = None;
            return true;
        };
        match profile::save(root, &self.profile, &self.config) {
            Ok(()) => {
                self.last_change = None;
                self.retry_save_at = None;
                true
            }
            Err(error) => {
                self.say(format!("Couldn't save settings: {error}"));
                self.retry_save_at = Some(Instant::now() + RETRY_SAVE_AFTER);
                false
            }
        }
    }

    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        if self.last_change.is_some() {
            self.save_now();
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
    }

    fn handle_tray_actions(&mut self, ctx: &egui::Context) {
        let actions = self
            .tray
            .as_ref()
            .map(Tray::take_actions)
            .unwrap_or_default();

        for action in actions {
            match action {
                Action::Show => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                Action::Quit => {
                    if self.last_change.is_some() {
                        self.save_now();
                    }
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    // ---- profiles ------------------------------------------------------------------

    fn refresh_profiles(&mut self) {
        if let Some(root) = &self.root {
            self.profiles = profile::list(root);
        }
    }

    /// Make `name` the current profile, using its saved settings. Pending edits of the
    /// profile being left are saved first, unless it was just deleted.
    fn load_profile(&mut self, name: &str, keep_current: bool) {
        let Some(root) = self.root.clone() else {
            return;
        };
        if keep_current && !self.save_now() {
            return;
        }
        let loaded = config::load(&profile::path(&root, name));
        self.profile = name.to_string();
        self.host_input = loaded.config.mixer_host.clone();
        self.config = loaded.config;
        self.notice = loaded.notice;
        self.engine.set_mappings(self.config.mappings.clone());
        self.engine.link().set_host(&self.config.mixer_host);
        self.set_learning(false);
        self.activity.clear();
        self.controller.disconnect();
        self.scan_controller();
        let _ = profile::set_last_used(&root, name);
        self.refresh_profiles();
    }

    fn profile_action(&mut self, action: ProfileAction) {
        match action {
            ProfileAction::StartSaveAs => {
                self.save_as = Some(String::new());
                self.template_to_copy = None;
            }
            ProfileAction::StartTemplate(id) => {
                let Some(template) = profile::template(&id) else {
                    self.say(format!("Unknown built-in template \"{id}\"."));
                    return;
                };
                self.save_as = Some(template.suggested_profile_name.to_string());
                self.template_to_copy = Some(id);
            }
            ProfileAction::CancelSaveAs => {
                self.save_as = None;
                self.template_to_copy = None;
            }
            ProfileAction::SaveAs { name, template_id } => {
                let Some(root) = self.root.clone() else {
                    return;
                };
                if !self.save_now() {
                    return;
                }
                let created = match template_id.as_deref() {
                    Some(id) => profile::create_from_template(&root, &name, id, &self.config),
                    None => profile::create(&root, &name, &self.config),
                };
                match created {
                    Ok(()) => {
                        self.save_as = None;
                        self.template_to_copy = None;
                        self.load_profile(&name, false);
                    }
                    Err(e) => self.say(e.to_string()),
                }
            }
            ProfileAction::StartDelete => self.confirm_delete = true,
            ProfileAction::CancelDelete => self.confirm_delete = false,
            ProfileAction::ConfirmDelete => {
                self.confirm_delete = false;
                let Some(root) = self.root.clone() else {
                    return;
                };
                if let Err(e) = profile::delete(&root, &self.profile) {
                    self.say(e.to_string());
                    return;
                }
                self.last_change = None; // the deleted profile must not be written back
                self.refresh_profiles();
                if let Some(next) = self.profiles.first().cloned() {
                    self.load_profile(&next, false);
                }
            }
        }
    }

    // ---- MIDI ----------------------------------------------------------------------

    /// Look at the ports: drop an unplugged controller and connect the wanted one when present.
    fn scan_controller(&mut self) {
        self.last_scan = Some(Instant::now());
        self.controller.scan(self.config.midi_port.as_deref());
        match self.controller.connected().map(str::to_string) {
            Some(name) if self.config.midi_port.is_none() => {
                // First run: remember the controller that was picked for us.
                self.config.midi_port = Some(name);
                self.touch();
            }
            Some(_) => {}
            None => self.set_learning(false),
        }
    }

    fn drain_events(&mut self) {
        while let Ok(event) = self.events.try_recv() {
            self.activity
                .insert(event.source(), (event.value(), Instant::now()));
            self.last_message = Some(event.describe());
            if self.learning {
                self.learn(event.source());
            }
        }
    }

    fn learn(&mut self, source: Source) {
        self.set_learning(false);
        match mapping::learn(&mut self.config.mappings, source) {
            Learned::Added(_) => self.mappings_changed(),
            Learned::Existing(_) => self.say(format!("{} is already mapped.", source.label())),
        }
    }

    // ---- drawing -------------------------------------------------------------------

    fn header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading(RichText::new("UI24R MIDI Mapper").strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("About").clicked() {
                    self.about_open = true;
                }
            });
        });
        ui.add_space(8.0);

        if let Some(notice) = self.notice.clone() {
            ui.horizontal(|ui| {
                ui.colored_label(ACCENT, notice);
                if ui.button("Dismiss").clicked() {
                    self.notice = None;
                }
            });
            ui.add_space(8.0);
        }

        egui::Grid::new("connections")
            .num_columns(3)
            .spacing([16.0, 10.0])
            .show(ui, |ui| {
                ui.spacing_mut().interact_size.y = 28.0;

                ui.label("Profile");
                self.profile_picker(ui);
                self.profile_actions(ui);
                ui.end_row();

                ui.label("Controller");
                self.controller_picker(ui);
                let (color, text) = self.controller_status();
                status(ui, color, text);
                ui.end_row();

                ui.label("Mixer");
                let host = ui.add_sized(
                    [300.0, ui.spacing().interact_size.y],
                    egui::TextEdit::singleline(&mut self.host_input)
                        .hint_text("Mixer IP address, e.g. 192.168.1.50"),
                );
                if host.lost_focus() {
                    self.apply_host();
                }
                let (color, text) = self.mixer_status();
                status(ui, color, text);
                ui.end_row();
            });
    }

    fn about_dialog(&mut self, ctx: &egui::Context, id: egui::Id) {
        let modal = egui::Modal::new(id).show(ctx, |ui| {
            ui.set_width(360.0);
            ui.horizontal(|ui| {
                app_logo(ui);
                ui.vertical(|ui| {
                    ui.heading(RichText::new("UI24R MIDI Mapper").strong());
                    ui.label(
                        RichText::new(format!("Version {}", env!("CARGO_PKG_VERSION")))
                            .color(MUTED),
                    );
                    ui.label(
                        RichText::new(format!("By {}", env!("CARGO_PKG_AUTHORS"))).color(MUTED),
                    );
                });
            });
            ui.add_space(14.0);
            ui.label("Map MIDI controllers to a Soundcraft Ui24R.");
            ui.add_space(8.0);
            ui.add(egui::Label::new(env!("CARGO_PKG_REPOSITORY")).selectable(true));
            ui.add_space(14.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.button("Close").clicked()
            })
            .inner
        });
        self.about_open = !modal.inner && !modal.should_close();
    }

    fn profile_picker(&mut self, ui: &mut egui::Ui) {
        let mut chosen = None;
        egui::ComboBox::from_id_salt("profile")
            .width(300.0)
            .selected_text(self.profile.clone())
            .show_ui(ui, |ui| {
                for name in &self.profiles {
                    if ui.selectable_label(*name == self.profile, name).clicked() {
                        chosen = Some(name.clone());
                    }
                }
            });
        if let Some(name) = chosen.filter(|n| *n != self.profile) {
            self.load_profile(&name, true);
        }
    }

    fn profile_actions(&mut self, ui: &mut egui::Ui) {
        let mut action = None;
        let name_id = ui.make_persistent_id("save-as-name");
        ui.horizontal(|ui| {
            if let Some(text) = self.save_as.as_mut() {
                let mut selected_template = self.template_to_copy.clone();
                if let Some(id) = selected_template.clone() {
                    let selected_name = profile::template(&id)
                        .map(|template| template.name)
                        .unwrap_or("Choose a template");
                    egui::ComboBox::from_id_salt("profile-template")
                        .selected_text(selected_name)
                        .show_ui(ui, |ui| {
                            for template in profile::templates() {
                                if ui
                                    .selectable_label(id == template.id, template.name)
                                    .clicked()
                                {
                                    selected_template = Some(template.id.to_string());
                                }
                            }
                        });
                }
                let edit = ui.add(
                    egui::TextEdit::singleline(text)
                        .id(name_id)
                        .hint_text(if selected_template.is_some() {
                            "Name for the template copy"
                        } else {
                            "Name for the copy"
                        })
                        .desired_width(150.0),
                );
                let valid = profile::is_valid_name(text) && !self.profiles.contains(text);
                let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.add_enabled(valid, egui::Button::new("Create")).clicked() || (enter && valid)
                {
                    action = Some(ProfileAction::SaveAs {
                        name: text.clone(),
                        template_id: selected_template.clone(),
                    });
                }
                if ui.button("Cancel").clicked() {
                    action = Some(ProfileAction::CancelSaveAs);
                }
                self.template_to_copy = selected_template;
            } else if self.confirm_delete {
                ui.label(format!("Delete \"{}\"?", self.profile));
                if ui.button("Delete").clicked() {
                    action = Some(ProfileAction::ConfirmDelete);
                }
                if ui.button("Cancel").clicked() {
                    action = Some(ProfileAction::CancelDelete);
                }
            } else {
                if ui
                    .button("Save as…")
                    .on_hover_text("Copy this setup into a new profile")
                    .clicked()
                {
                    ui.memory_mut(|m| m.request_focus(name_id));
                    action = Some(ProfileAction::StartSaveAs);
                }
                let template = profile::templates().first().copied();
                if let Some(template) = template {
                    if ui
                        .add_enabled(self.root.is_some(), egui::Button::new("From template…"))
                        .on_hover_text(template.description)
                        .on_disabled_hover_text("Templates need a writable settings folder.")
                        .clicked()
                    {
                        ui.memory_mut(|m| m.request_focus(name_id));
                        action = Some(ProfileAction::StartTemplate(template.id.to_string()));
                    }
                }
                let can_delete = self.profiles.len() > 1;
                if ui
                    .add_enabled(can_delete, egui::Button::new("Delete"))
                    .on_disabled_hover_text("You need at least one profile")
                    .clicked()
                {
                    action = Some(ProfileAction::StartDelete);
                }
            }
        });
        if let Some(action) = action {
            self.profile_action(action);
        }
    }

    fn controller_picker(&mut self, ui: &mut egui::Ui) {
        let shown = self
            .config
            .midi_port
            .clone()
            .unwrap_or_else(|| "No controller found".to_string());
        let mut chosen = None;
        egui::ComboBox::from_id_salt("controller")
            .width(300.0)
            .selected_text(shown)
            .show_ui(ui, |ui| {
                if self.controller.ports().is_empty() {
                    ui.label(RichText::new("No MIDI controllers found").color(MUTED));
                }
                for port in self.controller.ports() {
                    let name = midi::stable_name(port);
                    let selected = self.config.midi_port.as_deref() == Some(name.as_str());
                    if ui.selectable_label(selected, &name).clicked() {
                        chosen = Some(name);
                    }
                }
            });
        if let Some(name) = chosen {
            self.config.midi_port = Some(name.clone());
            self.touch();
            if let Err(e) = self.controller.select(&name) {
                self.say(format!("Couldn't open the controller: {e}"));
            }
        }
    }

    fn controller_status(&self) -> (Color32, &'static str) {
        if self.controller.connected().is_some() {
            (GOOD, "Connected")
        } else if self.config.midi_port.is_some() {
            (ACCENT, "Not found. It connects when you plug it in.")
        } else {
            (MUTED, "Plug in your MIDI controller")
        }
    }

    fn mixer_status(&self) -> (Color32, &'static str) {
        match self.engine.link().status() {
            Status::Connected => (GOOD, "Connected"),
            Status::Connecting => (ACCENT, "Connecting…"),
            Status::Disconnected => {
                if normalize_host(&self.config.mixer_host).is_none() {
                    (MUTED, "Enter your mixer's IP address")
                } else {
                    (ACCENT, "Not connected. Retrying…")
                }
            }
        }
    }

    fn mappings_view(&mut self, ui: &mut egui::Ui) {
        if self.config.mappings.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(70.0);
                ui.label(RichText::new("No mappings yet").size(22.0));
                ui.add_space(6.0);
                let hint = if self.controller.connected().is_some() {
                    "Click Learn, then move a fader or press a button on your controller."
                } else {
                    "Plug in your MIDI controller, then click Learn."
                };
                ui.label(RichText::new(hint).color(MUTED));
            });
            return;
        }

        let mut changed = false;
        let mut remove = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new("mappings")
                    .num_columns(7)
                    .spacing([16.0, 8.0])
                    .striped(true)
                    .show(ui, |ui| {
                        for title in ["Control", "Level", "Mixer target", "", "", "Max", ""] {
                            ui.label(RichText::new(title).color(MUTED));
                        }
                        ui.end_row();

                        for (i, m) in self.config.mappings.iter_mut().enumerate() {
                            ui.label(m.source.label());
                            let note = m.source.kind == Kind::Note;

                            let (value, recent) = match self.activity.get(&m.source) {
                                Some((v, at)) => (f32::from(*v) / 127.0, at.elapsed() < RECENT),
                                None => (0.0, false),
                            };
                            ui.add(
                                egui::ProgressBar::new(value)
                                    .desired_width(90.0)
                                    .fill(if recent { ACCENT } else { ACCENT_DIM }),
                            );

                            egui::ComboBox::from_id_salt(("strip", i))
                                .width(110.0)
                                .selected_text(m.target.strip.label())
                                .show_ui(ui, |ui| {
                                    for s in Strip::ALL
                                        .into_iter()
                                        .filter(|s| !note || *s != Strip::Master)
                                    {
                                        changed |= ui
                                            .selectable_value(&mut m.target.strip, s, s.label())
                                            .changed();
                                    }
                                });

                            if m.target.strip.count() > 1 {
                                changed |= ui
                                    .add(
                                        egui::DragValue::new(&mut m.target.number)
                                            .range(1..=m.target.strip.count())
                                            .speed(0.1),
                                    )
                                    .changed();
                            } else {
                                ui.label("");
                            }

                            egui::ComboBox::from_id_salt(("param", i))
                                .width(90.0)
                                .selected_text(m.target.param.label())
                                .show_ui(ui, |ui| {
                                    for p in Param::ALL {
                                        if Target::allows(m.target.strip, p)
                                            && (!note || p == Param::Mute)
                                        {
                                            changed |= ui
                                                .selectable_value(&mut m.target.param, p, p.label())
                                                .changed();
                                        }
                                    }
                                });

                            if m.target.param == Param::Mute {
                                ui.label("");
                            } else {
                                changed |= ui
                                    .add(
                                        egui::DragValue::new(&mut m.max_percent)
                                            .range(1..=100)
                                            .suffix(" %"),
                                    )
                                    .changed();
                            }

                            if ui.small_button("Remove").clicked() {
                                remove = Some(i);
                            }
                            *m = m.normalized();
                            ui.end_row();
                        }
                    });
            });

        if let Some(i) = remove {
            self.config.mappings.remove(i);
            changed = true;
        }
        if changed {
            self.mappings_changed();
        }
    }

    fn footer(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if self.learning {
                if ui.button("Cancel").clicked() {
                    self.set_learning(false);
                }
                ui.colored_label(ACCENT, "Move a fader or press a button on your controller…");
            } else {
                let learn =
                    egui::Button::new(RichText::new("Learn").strong().color(Color32::BLACK))
                        .fill(ACCENT);
                let clicked = ui
                    .add_enabled(self.controller.connected().is_some(), learn)
                    .on_disabled_hover_text("Connect a controller first")
                    .clicked();
                if clicked {
                    self.set_learning(true);
                }
            }

            let tray_button = if self.tray.is_some() {
                ui.button("Minimize to tray")
                    .on_hover_text("Hide this window and keep the app running in the system tray.")
            } else {
                ui.add_enabled(false, egui::Button::new("Minimize to tray"))
                    .on_disabled_hover_text("System tray is unavailable")
            };
            if tray_button.clicked() {
                self.hide_to_tray(ui.ctx());
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let toast = self
                    .toast
                    .as_ref()
                    .filter(|(_, at)| at.elapsed() < Duration::from_secs(4));
                if let Some((text, _)) = toast {
                    ui.colored_label(ACCENT, text);
                } else if let Some(msg) = &self.last_message {
                    ui.label(RichText::new(format!("Last message: {msg}")).color(MUTED));
                }
            });
        });
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_tray_actions(ctx);

        self.drain_events();
        if self
            .last_scan
            .is_none_or(|t| t.elapsed() >= MIDI_SCAN_EVERY)
        {
            self.scan_controller();
        }
        if self.learning && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.set_learning(false);
        }
        if let Some(changed) = self.last_change {
            let due = self.retry_save_at.unwrap_or(changed + SAVE_AFTER);
            if due <= Instant::now() {
                self.save_now();
            } else {
                ctx.request_repaint_after(due.saturating_duration_since(Instant::now()));
            }
        }

        let busy = self
            .activity
            .values()
            .any(|(_, at)| at.elapsed() < Duration::from_millis(500));
        ctx.request_repaint_after(Duration::from_millis(if busy { 60 } else { 1000 }));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let frame = egui::Frame::new()
            .fill(PANEL)
            .inner_margin(Margin::symmetric(18, 14));
        egui::Panel::top("header")
            .frame(frame)
            .show(ui, |ui| self.header(ui));
        egui::Panel::bottom("footer")
            .frame(frame)
            .show(ui, |ui| self.footer(ui));
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(18, 14)),
            )
            .show(ui, |ui| self.mappings_view(ui));
        if self.about_open {
            self.about_dialog(ui.ctx(), ui.make_persistent_id("about-dialog"));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.last_change.is_some() {
            let _ = self.save_now();
        }
    }
}

fn app_logo(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, egui::CornerRadius::same(10), FIELD);

    for (track, position) in [(0.32, 0.65), (0.5, 0.38), (0.68, 0.52)] {
        let x = rect.left() + rect.width() * track;
        let y = rect.top() + rect.height() * position;
        painter.line_segment(
            [
                egui::pos2(x, rect.top() + 11.0),
                egui::pos2(x, rect.bottom() - 11.0),
            ],
            egui::Stroke::new(3.0, MUTED),
        );
        painter.line_segment(
            [egui::pos2(x - 5.0, y), egui::pos2(x + 5.0, y)],
            egui::Stroke::new(4.0, ACCENT),
        );
    }
}

/// A coloured dot and a sentence. Colour is never the only signal.
fn status(ui: &mut egui::Ui, color: Color32, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 5.0, color);
        ui.label(text);
    });
}

fn apply_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.set_visuals_of(Theme::Dark, {
        let mut v = egui::Visuals::dark();
        v.override_text_color = Some(TEXT);
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.extreme_bg_color = FIELD;
        v.faint_bg_color = PANEL;
        v.selection.bg_fill = ACCENT_DIM;
        v.selection.stroke = egui::Stroke::new(1.0_f32, ACCENT);
        v.widgets.inactive.weak_bg_fill = FIELD;
        v.widgets.inactive.bg_fill = FIELD;
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x36, 0x3b, 0x43);
        v
    });
    ctx.style_mut_of(Theme::Dark, |style| {
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(15.0));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(15.0));
        style
            .text_styles
            .insert(TextStyle::Small, FontId::proportional(13.0));
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(12.0, 6.0);
    });
}
