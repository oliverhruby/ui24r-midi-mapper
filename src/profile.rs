//! Named setups ("profiles"): one settings file each.
//!
//! Spec: `specs/profiles.md`.
//!
//! ```text
//! <settings folder>/
//!   profiles/default.json, stage.json, ...
//!   last-profile            name of the profile used last
//! ```

use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::config::{self, Config};
use crate::mapping::Mapping;
use crate::midi::{Kind, Source};
use crate::protocol::{Param, Strip, Target};

/// The profile used when nothing else was chosen.
pub const DEFAULT: &str = "default";
const MAX_NAME_LEN: usize = 40;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidName,
    NotFound {
        name: String,
        available: Vec<String>,
    },
    Exists(String),
    Unreadable {
        name: String,
        reason: String,
    },
    UnknownTemplate(String),
    Io(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidName => write!(
                f,
                "profile names use letters, numbers, spaces, - and _ (up to {MAX_NAME_LEN} characters)"
            ),
            Error::NotFound { name, available } if available.is_empty() => write!(
                f,
                "no profile named \"{name}\", and none are saved yet. Open the app to create one"
            ),
            Error::NotFound { name, available } => write!(
                f,
                "no profile named \"{name}\". Available: {}",
                available.join(", ")
            ),
            Error::Exists(name) => write!(f, "a profile named \"{name}\" already exists"),
            Error::Unreadable { name, reason } => {
                write!(f, "profile \"{name}\" can't be read: {reason}")
            }
            Error::UnknownTemplate(name) => write!(f, "unknown built-in template \"{name}\""),
            Error::Io(reason) => write!(f, "{reason}"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Clone, Copy, Debug)]
pub struct Template {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub suggested_profile_name: &'static str,
    mappings: fn() -> Vec<Mapping>,
}

impl Template {
    pub fn config(self) -> Config {
        Config {
            mappings: (self.mappings)(),
            ..Config::default()
        }
    }
}

const TEMPLATES: [Template; 1] = [Template {
    id: "korg-nanokontrol2-native",
    name: "Korg nanoKONTROL2 (KORG Native Mode)",
    description:
        "Eight faders, eight pan knobs, and eight mute buttons; KORG Native Mode, channel 16.",
    suggested_profile_name: "nanoKONTROL2",
    mappings: nanokontrol2_mappings,
}];

/// Read-only controller templates included with the application.
pub fn templates() -> &'static [Template] {
    &TEMPLATES
}

pub fn template(id: &str) -> Option<Template> {
    templates()
        .iter()
        .find(|template| template.id == id)
        .copied()
}

/// Copy a bundled template into an ordinary user profile, keeping local connection settings.
pub fn create_from_template(
    root: &Path,
    name: &str,
    template_id: &str,
    current: &Config,
) -> Result<(), Error> {
    let template =
        template(template_id).ok_or_else(|| Error::UnknownTemplate(template_id.into()))?;
    let mut config = template.config();
    config.mixer_host = current.mixer_host.clone();
    config.midi_port = current.midi_port.clone();
    create(root, name, &config)
}

fn nanokontrol2_mappings() -> Vec<Mapping> {
    // KORG's Native Mode MIDI implementation assigns faders 0-7, knobs 16-23, and mute
    // buttons 48-55 on channel 16.
    let channel = 16;
    let mut mappings = Vec::with_capacity(24);
    for strip in 1..=8 {
        mappings.push(Mapping::new(
            Source {
                kind: Kind::Cc,
                channel,
                number: strip - 1,
            },
            Target::new(Strip::Input, strip, Param::Fader),
        ));
        mappings.push(Mapping::new(
            Source {
                kind: Kind::Cc,
                channel,
                number: strip + 15,
            },
            Target::new(Strip::Input, strip, Param::Pan),
        ));
        mappings.push(Mapping::new(
            Source {
                kind: Kind::Cc,
                channel,
                number: strip + 47,
            },
            Target::new(Strip::Input, strip, Param::Mute),
        ));
    }
    mappings
}

/// Pick the settings folder: the override if there is one, else inside the platform's config directory.
pub fn root_from(override_dir: Option<OsString>, platform_dir: Option<PathBuf>) -> Option<PathBuf> {
    match override_dir.filter(|d| !d.is_empty()) {
        Some(dir) => Some(PathBuf::from(dir)),
        None => platform_dir.map(|d| d.join("ui24r-midi-mapper")),
    }
}

/// The settings folder on this machine. `UI24R_CONFIG_DIR` overrides it.
pub fn root() -> Option<PathBuf> {
    root_from(std::env::var_os("UI24R_CONFIG_DIR"), dirs::config_dir())
}

pub fn profiles_dir(root: &Path) -> PathBuf {
    root.join("profiles")
}

pub fn path(root: &Path, name: &str) -> PathBuf {
    profiles_dir(root).join(format!("{name}.json"))
}

/// Names are safe to use as file names: no separators, no dots, no padding.
pub fn is_valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.chars().count() <= MAX_NAME_LEN
        && name == name.trim()
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
}

/// Saved profile names, sorted without regard to case.
pub fn list(root: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(profiles_dir(root)) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension()? != "json" {
                return None;
            }
            let stem = path.file_stem()?.to_str()?.to_string();
            is_valid_name(&stem).then_some(stem)
        })
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

/// Open a profile strictly: it either loads or the error says why. No file is changed.
pub fn open(root: &Path, name: &str) -> Result<Config, Error> {
    if !is_valid_name(name) {
        return Err(Error::InvalidName);
    }
    let file = path(root, name);
    if !file.is_file() {
        return Err(Error::NotFound {
            name: name.to_string(),
            available: list(root),
        });
    }
    config::read(&file).map_err(|reason| Error::Unreadable {
        name: name.to_string(),
        reason,
    })
}

pub fn save(root: &Path, name: &str, config: &Config) -> io::Result<()> {
    config::save(&path(root, name), config)
}

/// Create a new profile from `config`. Never overwrites.
pub fn create(root: &Path, name: &str, config: &Config) -> Result<(), Error> {
    if !is_valid_name(name) {
        return Err(Error::InvalidName);
    }
    if path(root, name).exists() {
        return Err(Error::Exists(name.to_string()));
    }
    save(root, name, config).map_err(|e| Error::Io(e.to_string()))
}

pub fn delete(root: &Path, name: &str) -> Result<(), Error> {
    if !is_valid_name(name) {
        return Err(Error::InvalidName);
    }
    fs::remove_file(path(root, name)).map_err(|e| Error::Io(e.to_string()))
}

pub fn last_used(root: &Path) -> Option<String> {
    let text = fs::read_to_string(root.join("last-profile")).ok()?;
    let name = text.trim();
    (!name.is_empty()).then(|| name.to_string())
}

pub fn set_last_used(root: &Path, name: &str) -> io::Result<()> {
    fs::create_dir_all(root)?;
    fs::write(root.join("last-profile"), name)
}

/// The profile to start with: the last used one if it still exists, otherwise `default`.
pub fn startup_name(root: &Path) -> String {
    last_used(root)
        .filter(|n| is_valid_name(n) && path(root, n).is_file())
        .unwrap_or_else(|| DEFAULT.to_string())
}

/// One-time move of an earlier version's `config.json` to the `default` profile.
/// Does nothing if profiles already exist. Returns whether it moved the file.
pub fn migrate_legacy(root: &Path) -> bool {
    let legacy = root.join("config.json");
    if !legacy.is_file() || !list(root).is_empty() {
        return false;
    }
    fs::create_dir_all(profiles_dir(root)).is_ok()
        && fs::rename(&legacy, path(root, DEFAULT)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_mapping() -> Config {
        Config {
            mixer_host: "10.0.0.2".into(),
            mappings: vec![Mapping {
                source: Source {
                    kind: Kind::Cc,
                    channel: 1,
                    number: 7,
                },
                target: Target::new(Strip::Input, 1, Param::Fader),
                max_percent: 100,
            }],
            ..Config::default()
        }
    }

    fn touch(root: &Path, name: &str) {
        save(root, name, &Config::default()).unwrap();
    }

    #[test]
    fn list_profiles() {
        // Scenario: List profiles
        let dir = tempfile::tempdir().unwrap();
        touch(dir.path(), "work");
        touch(dir.path(), "Default");
        fs::write(profiles_dir(dir.path()).join("notes.txt"), "hi").unwrap();
        assert_eq!(list(dir.path()), vec!["Default", "work"]);
    }

    #[test]
    fn builtin_nanokontrol2_template_has_expected_controls() {
        // Scenario: Built-in nanoKONTROL2 template is available offline
        let template = template("korg-nanokontrol2-native").unwrap();
        let config = template.config();

        assert_eq!(config.mappings.len(), 24);
        for strip in 1..=8 {
            assert!(config.mappings.contains(&Mapping::new(
                Source {
                    kind: Kind::Cc,
                    channel: 16,
                    number: strip - 1,
                },
                Target::new(Strip::Input, strip, Param::Fader),
            )));
            assert!(config.mappings.contains(&Mapping::new(
                Source {
                    kind: Kind::Cc,
                    channel: 16,
                    number: strip + 15,
                },
                Target::new(Strip::Input, strip, Param::Pan),
            )));
            assert!(config.mappings.contains(&Mapping::new(
                Source {
                    kind: Kind::Cc,
                    channel: 16,
                    number: strip + 47,
                },
                Target::new(Strip::Input, strip, Param::Mute),
            )));
        }
    }

    #[test]
    fn copying_builtin_template_preserves_connection_settings() {
        // Scenario: Copying a template preserves local connection settings
        let dir = tempfile::tempdir().unwrap();
        let current = Config {
            mixer_host: "192.168.1.50".into(),
            midi_port: Some("nanoKONTROL2 MIDI 1".into()),
            ..Config::default()
        };
        create_from_template(
            dir.path(),
            "nanoKONTROL2",
            "korg-nanokontrol2-native",
            &current,
        )
        .unwrap();

        let copied = open(dir.path(), "nanoKONTROL2").unwrap();
        assert_eq!(copied.mixer_host, current.mixer_host);
        assert_eq!(copied.midi_port, current.midi_port);
        assert_eq!(
            copied.mappings,
            template("korg-nanokontrol2-native")
                .unwrap()
                .config()
                .mappings
        );
    }

    #[test]
    fn editing_template_copy_does_not_change_builtin() {
        // Scenario: Built-in template copy is editable
        let dir = tempfile::tempdir().unwrap();
        let template = template("korg-nanokontrol2-native").unwrap();
        create_from_template(dir.path(), "nanoKONTROL2", template.id, &Config::default()).unwrap();
        let mut copied = open(dir.path(), "nanoKONTROL2").unwrap();
        copied.mappings.pop();
        save(dir.path(), "nanoKONTROL2", &copied).unwrap();

        assert_eq!(open(dir.path(), "nanoKONTROL2").unwrap().mappings.len(), 23);
        assert_eq!(template.config().mappings.len(), 24);
    }

    #[test]
    fn plain_names_are_accepted() {
        // Scenario: Plain names are accepted
        for name in ["Sunday service", "band_2", "Café-1"] {
            assert!(is_valid_name(name), "{name}");
        }
    }

    #[test]
    fn names_that_could_escape_the_folder_are_refused() {
        // Scenario: Names that could escape the folder are refused
        let long = "x".repeat(41);
        for name in ["../x", "a/b", "", ".hidden", " padded ", long.as_str()] {
            assert!(!is_valid_name(name), "{name:?}");
        }
    }

    #[test]
    fn unknown_profile_is_reported() {
        // Scenario: Unknown profile is reported
        let dir = tempfile::tempdir().unwrap();
        touch(dir.path(), "a");
        touch(dir.path(), "b");
        let err = open(dir.path(), "nosuch").unwrap_err();
        let text = err.to_string();
        assert!(text.contains("nosuch") && text.contains("a, b"), "{text}");
    }

    #[test]
    fn damaged_profile_is_reported() {
        // Scenario: Damaged profile is reported
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(profiles_dir(dir.path())).unwrap();
        let file = path(dir.path(), "stage");
        fs::write(&file, "{ nope").unwrap();
        let err = open(dir.path(), "stage").unwrap_err();
        assert!(err.to_string().contains("stage"));
        assert_eq!(fs::read_to_string(&file).unwrap(), "{ nope");
        assert!(!profiles_dir(dir.path()).join("stage.json.bak").exists());
    }

    #[test]
    fn save_as_copies_the_current_settings() {
        // Scenario: Save as copies the current settings
        let dir = tempfile::tempdir().unwrap();
        create(dir.path(), "stage", &with_mapping()).unwrap();
        assert_eq!(open(dir.path(), "stage").unwrap(), with_mapping());
    }

    #[test]
    fn existing_profile_is_not_overwritten() {
        // Scenario: Existing profile is not overwritten
        let dir = tempfile::tempdir().unwrap();
        create(dir.path(), "stage", &with_mapping()).unwrap();
        let err = create(dir.path(), "stage", &Config::default()).unwrap_err();
        assert_eq!(err, Error::Exists("stage".into()));
        assert_eq!(open(dir.path(), "stage").unwrap(), with_mapping());
    }

    #[test]
    fn delete_removes_the_file() {
        // Scenario: Delete removes the file
        let dir = tempfile::tempdir().unwrap();
        touch(dir.path(), "a");
        touch(dir.path(), "b");
        delete(dir.path(), "a").unwrap();
        assert_eq!(list(dir.path()), vec!["b"]);
    }

    #[test]
    fn last_used_profile_is_remembered() {
        // Scenario: Last used profile is remembered
        let dir = tempfile::tempdir().unwrap();
        touch(dir.path(), "stage");
        set_last_used(dir.path(), "stage").unwrap();
        assert_eq!(startup_name(dir.path()), "stage");
    }

    #[test]
    fn forgotten_profile_falls_back_to_default() {
        // Scenario: Forgotten profile falls back to default
        let dir = tempfile::tempdir().unwrap();
        set_last_used(dir.path(), "gone").unwrap();
        assert_eq!(startup_name(dir.path()), "default");
    }

    #[test]
    fn existing_settings_become_the_default_profile() {
        // Scenario: Existing settings become the default profile
        let dir = tempfile::tempdir().unwrap();
        config::save(&dir.path().join("config.json"), &with_mapping()).unwrap();
        assert!(migrate_legacy(dir.path()));
        assert!(!dir.path().join("config.json").exists());
        assert_eq!(open(dir.path(), "default").unwrap(), with_mapping());
        // Only once: a later stray config.json must not replace existing profiles.
        config::save(&dir.path().join("config.json"), &Config::default()).unwrap();
        assert!(!migrate_legacy(dir.path()));
    }

    #[test]
    fn folder_can_be_overridden() {
        // Scenario: Folder can be overridden
        let got = root_from(Some("/srv/mapper".into()), Some("/home/pi/.config".into()));
        assert_eq!(got, Some(PathBuf::from("/srv/mapper")));
    }

    #[test]
    fn normal_settings_folder() {
        // Scenario: Normal settings folder
        let got = root_from(None, Some("/home/pi/.config".into()));
        assert_eq!(
            got,
            Some(PathBuf::from("/home/pi/.config/ui24r-midi-mapper"))
        );
        assert_eq!(root_from(Some("".into()), None), None);
    }
}
