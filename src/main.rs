//! UI24R MIDI Mapper: map MIDI controllers to a Soundcraft Ui24R mixer.
//!
//! No arguments opens the window. `run` and `profiles` work without one.

// Keep the console window away on Windows release builds. Command-line use attaches to its
// parent terminal before printing.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod tray;
mod ui;

use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use clap::{Parser, Subcommand};
use ui24r_midi_mapper::{headless, profile};

#[derive(Parser)]
#[command(version, about = "Control a Soundcraft Ui24R from MIDI controllers")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Run a profile without a window, for example on a Raspberry Pi
    Run {
        /// Profile name (default: the one used last)
        profile: Option<String>,
    },
    /// List saved profiles
    Profiles,
}

#[cfg(all(windows, not(debug_assertions)))]
fn attach_console() {
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(process_id: u32) -> i32;
    }
    // SAFETY: AttachConsole takes a process identifier and fails harmlessly without a console.
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn main() -> ExitCode {
    #[cfg(all(windows, not(debug_assertions)))]
    if std::env::args_os().len() > 1 {
        attach_console();
    }
    let result = match Cli::parse().command {
        None => open_window(),
        Some(Command::Run { profile }) => run_headless(profile),
        Some(Command::Profiles) => list_profiles(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn settings_folder() -> Result<std::path::PathBuf, String> {
    profile::root().ok_or_else(|| {
        "no settings folder was found on this system. Set UI24R_CONFIG_DIR to one".to_string()
    })
}

fn open_window() -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("UI24R MIDI Mapper")
            .with_inner_size([820.0, 600.0])
            .with_min_inner_size([680.0, 460.0]),
        ..Default::default()
    };
    eframe::run_native(
        "UI24R MIDI Mapper",
        options,
        Box::new(|cc| Ok(Box::new(ui::App::new(cc)))),
    )
    .map_err(|e| e.to_string())
}

fn run_headless(name: Option<String>) -> Result<(), String> {
    let root = settings_folder()?;
    profile::migrate_legacy(&root);
    let name = name.unwrap_or_else(|| profile::startup_name(&root));
    let config = profile::open(&root, &name).map_err(|e| e.to_string())?;

    let stop = Arc::new(AtomicBool::new(false));
    let handler_stop = Arc::clone(&stop);
    ctrlc::set_handler(move || handler_stop.store(true, Ordering::Relaxed))
        .map_err(|e| format!("couldn't listen for Ctrl-C: {e}"))?;

    headless::run(&name, &config, &stop, &mut |line| println!("{line}"))
}

fn list_profiles() -> Result<(), String> {
    let root = settings_folder()?;
    profile::migrate_legacy(&root);
    let names = profile::list(&root);
    if names.is_empty() {
        println!("No profiles yet. Open the app and your settings are saved as \"default\".");
        return Ok(());
    }
    let last = profile::startup_name(&root);
    println!("Profiles in {}:", profile::profiles_dir(&root).display());
    for name in names {
        println!("{} {name}", if name == last { "*" } else { " " });
    }
    Ok(())
}
