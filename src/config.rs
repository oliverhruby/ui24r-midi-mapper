//! Saving and loading settings.
//!
//! Spec: `specs/configuration.md`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::{fs, io};

use serde::{Deserialize, Serialize};

use crate::mapping::Mapping;

/// Everything the app remembers between runs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub version: u32,
    /// Mixer address as typed by the person, e.g. `192.168.1.50`.
    pub mixer_host: String,
    /// Stable name of the chosen MIDI controller, if any.
    pub midi_port: Option<String>,
    pub mappings: Vec<Mapping>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            mixer_host: String::new(),
            midi_port: None,
            mappings: Vec::new(),
        }
    }
}

/// The result of loading: the settings, and a message for the person if something went wrong.
#[derive(Debug)]
pub struct Loaded {
    pub config: Config,
    pub notice: Option<String>,
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name: OsString = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// Parse settings text, correcting targets a Ui24R does not have.
pub fn parse(text: &str) -> Result<Config, serde_json::Error> {
    let mut config: Config = serde_json::from_str(text)?;
    for m in &mut config.mappings {
        *m = m.normalized();
    }
    Ok(config)
}

/// Read settings strictly: any problem is an error and nothing on disk is touched.
pub fn read(path: &Path) -> Result<Config, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    parse(&text).map_err(|e| e.to_string())
}

/// Load settings. Never fails: problems become defaults plus a notice.
pub fn load(path: &Path) -> Loaded {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Loaded {
                config: Config::default(),
                notice: None,
            }
        }
        Err(e) => {
            return Loaded {
                config: Config::default(),
                notice: Some(format!("Your settings file couldn't be opened ({e}).")),
            }
        }
    };
    match parse(&text) {
        Ok(config) => Loaded {
            config,
            notice: None,
        },
        Err(_) => {
            let backup = with_suffix(path, ".bak");
            let kept = fs::rename(path, &backup).is_ok();
            let mut notice =
                String::from("Your settings file couldn't be read, so a fresh one was started.");
            if kept {
                if let Some(name) = backup.file_name() {
                    notice.push_str(&format!(
                        " The old file was kept as {}.",
                        name.to_string_lossy()
                    ));
                }
            }
            Loaded {
                config: Config::default(),
                notice: Some(notice),
            }
        }
    }
}

/// Save settings by writing a temporary file and renaming it over the real one.
pub fn save(path: &Path, config: &Config) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = with_suffix(path, ".tmp");
    let json = serde_json::to_string_pretty(config).map_err(io::Error::other)?;
    fs::write(&tmp, json)?;
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapping::{self, Memory};
    use crate::midi::{Kind, MidiEvent, Source};
    use crate::protocol::{Param, Strip, Target};

    fn sample() -> Config {
        Config {
            version: 1,
            mixer_host: "192.168.1.50".into(),
            midi_port: Some("nanoKONTROL2 MIDI 1".into()),
            mappings: vec![Mapping {
                source: Source {
                    kind: Kind::Cc,
                    channel: 1,
                    number: 7,
                },
                target: Target::new(Strip::Aux, 3, Param::Fader),
                max_percent: 100,
            }],
        }
    }

    #[test]
    fn first_launch() {
        // Scenario: First launch
        let dir = tempfile::tempdir().unwrap();
        let loaded = load(&dir.path().join("config.json"));
        assert_eq!(loaded.config, Config::default());
        assert!(loaded.notice.is_none());
    }

    #[test]
    fn settings_survive_restart() {
        // Scenario: Settings survive restart
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("config.json");
        save(&path, &sample()).unwrap();
        let loaded = load(&path);
        assert_eq!(loaded.config, sample());
        assert!(loaded.notice.is_none());
    }

    #[test]
    fn save_leaves_no_temporary_file() {
        // Scenario: Save leaves no temporary file
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        save(&path, &sample()).unwrap();
        save(&path, &sample()).unwrap();
        let files: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(files, vec!["config.json"]);
    }

    #[test]
    fn corrupt_file_is_kept() {
        // Scenario: Corrupt file is kept
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        fs::write(&path, "{ not json").unwrap();
        let loaded = load(&path);
        assert_eq!(loaded.config, Config::default());
        assert!(loaded.notice.is_some());
        assert_eq!(
            fs::read_to_string(dir.path().join("config.json.bak")).unwrap(),
            "{ not json"
        );
        assert!(!path.exists());
    }

    #[test]
    fn backup_notice_names_the_damaged_file() {
        // Scenario: Backup notice names the damaged profile file
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("stage.json");
        fs::write(&path, "{ not json").unwrap();
        let loaded = load(&path);
        assert!(loaded
            .notice
            .is_some_and(|notice| notice.contains("stage.json.bak")));
    }

    #[test]
    fn old_mappings_keep_the_full_control_range() {
        let config = parse(
            r#"{"mappings":[{"source":{"kind":"cc","channel":1,"number":7},
            "target":{"strip":"input","number":1,"param":"fader"}}]}"#,
        )
        .unwrap();
        assert_eq!(config.mappings[0].max_percent, 100);
    }

    #[test]
    fn legacy_note_to_level_is_loaded_as_mute() {
        // Scenario: A pad never drives a level
        let config = parse(
            r#"{"mappings":[{"source":{"kind":"note","channel":1,"number":36},
            "target":{"strip":"input","number":1,"param":"fader"}}]}"#,
        )
        .unwrap();
        let mapping = &config.mappings[0];
        assert_eq!(mapping.target.param, Param::Mute);

        let outputs = mapping::apply(
            &config.mappings,
            MidiEvent::NoteOn {
                channel: 1,
                note: 36,
                velocity: 100,
            },
            &mut Memory::default(),
            &|_| None,
        );
        assert_eq!(outputs.len(), 1);
        assert_eq!(outputs[0].path, "i.0.mute");
    }

    #[test]
    fn older_file_with_missing_fields() {
        // Scenario: Older file with missing fields
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        fs::write(&path, r#"{ "mixer_host": "10.0.0.2" }"#).unwrap();
        let loaded = load(&path);
        assert_eq!(loaded.config.mixer_host, "10.0.0.2");
        assert!(loaded.config.mappings.is_empty());
        assert!(loaded.notice.is_none());
    }

    #[test]
    fn unknown_fields_are_ignored() {
        // Scenario: Unknown fields are ignored
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        fs::write(
            &path,
            r#"{ "mixer_host": "10.0.0.2", "from_the_future": true }"#,
        )
        .unwrap();
        let loaded = load(&path);
        assert_eq!(loaded.config.mixer_host, "10.0.0.2");
        assert!(loaded.notice.is_none());
    }

    #[test]
    fn out_of_range_target_in_file() {
        // Scenario: Out-of-range target in file
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        fs::write(
            &path,
            r#"{ "mappings": [ { "source": { "kind": "cc", "channel": 1, "number": 7 },
                                  "target": { "strip": "input", "number": 99, "param": "fader" } } ] }"#,
        )
        .unwrap();
        let loaded = load(&path);
        assert_eq!(loaded.config.mappings[0].target.number, 24);
    }
}
