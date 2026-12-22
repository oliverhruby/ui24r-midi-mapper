# Profiles

## Purpose

Keep several complete setups (mixer address, controller, mappings), for example one per venue
or band, and switch between them with a click or a command.

## Requirements

### Requirement: Profile files
A profile SHALL be one settings file named `<name>.json` in the `profiles` folder inside the
app's settings folder. Other files in that folder are not profiles.

#### Scenario: List profiles
- **GIVEN** the profiles folder holds `work.json`, `Default.json` and `notes.txt`
- **WHEN** profiles are listed
- **THEN** the result is `Default` and `work`, sorted without regard to case

### Requirement: Profile names
A name SHALL be 1 to 40 characters of letters, digits, spaces, `-` and `_`, with no space at either end.
This keeps every name safe to use as a file name.

#### Scenario: Plain names are accepted
- **WHEN** `Sunday service`, `band_2` and `Café-1` are checked
- **THEN** all are accepted

#### Scenario: Names that could escape the folder are refused
- **WHEN** `../x`, `a/b`, an empty name, `.hidden`, ` padded ` and a 41-character name are checked
- **THEN** all are refused

### Requirement: Opening a profile
Opening a profile SHALL either give its settings or say exactly what is wrong. It SHALL NOT change any file.

#### Scenario: Unknown profile is reported
- **GIVEN** the profiles `a` and `b`
- **WHEN** `nosuch` is opened
- **THEN** the error names `nosuch` and lists `a, b`

#### Scenario: Damaged profile is reported
- **GIVEN** a profile file that is not valid JSON
- **WHEN** it is opened
- **THEN** the error names the profile and the file is unchanged

### Requirement: Saving as a new profile
The system SHALL create a new profile as a copy of the current settings, and SHALL NOT overwrite an existing profile.

#### Scenario: Save as copies the current settings
- **GIVEN** settings with a mapping
- **WHEN** they are saved as `stage`
- **THEN** opening `stage` gives the same settings

#### Scenario: Existing profile is not overwritten
- **GIVEN** a profile `stage`
- **WHEN** another is saved as `stage`
- **THEN** the system refuses and `stage` is unchanged

### Requirement: Deleting
The system SHALL delete a profile by removing its file.

#### Scenario: Delete removes the file
- **GIVEN** the profiles `a` and `b`
- **WHEN** `a` is deleted
- **THEN** only `b` is listed

### Requirement: Last used profile
The system SHALL remember the last used profile and start with it, falling back to `default`.

#### Scenario: Last used profile is remembered
- **GIVEN** the profile `stage` was last used and still exists
- **WHEN** the start-up profile is chosen
- **THEN** it is `stage`

#### Scenario: Forgotten profile falls back to default
- **GIVEN** the last used profile no longer exists
- **WHEN** the start-up profile is chosen
- **THEN** it is `default`

### Requirement: Earlier settings are kept
Settings saved by an earlier version as `config.json` SHALL become the `default` profile, once, and only when there are no profiles yet.

#### Scenario: Existing settings become the default profile
- **GIVEN** a `config.json` and no profiles
- **WHEN** the app starts
- **THEN** the settings are the `default` profile and `config.json` is gone

### Requirement: Settings folder
The settings folder SHALL be `ui24r-midi-mapper` inside the user's configuration directory, unless the
environment variable `UI24R_CONFIG_DIR` names another folder.

#### Scenario: Folder can be overridden
- **WHEN** `UI24R_CONFIG_DIR` is `/srv/mapper`
- **THEN** the settings folder is `/srv/mapper`

#### Scenario: Normal settings folder
- **WHEN** the variable is not set and the configuration directory is `/home/pi/.config`
- **THEN** the settings folder is `/home/pi/.config/ui24r-midi-mapper`
