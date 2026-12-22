# Configuration

## Purpose

Remember the mixer address, the controller and the mappings, with no Save button.

## Requirements

### Requirement: Format
The system SHALL keep each profile's settings as readable JSON. Where the files live is
specified in `profiles`.

#### Scenario: First launch
- **GIVEN** no settings file
- **WHEN** settings are loaded
- **THEN** the defaults are used and no notice is shown

### Requirement: Changes are kept
The system SHALL save every change automatically.

#### Scenario: Settings survive restart
- **GIVEN** settings with an address, a controller and a mapping
- **WHEN** they are saved and loaded again
- **THEN** they are identical

#### Scenario: Save leaves no temporary file
- **WHEN** settings are saved
- **THEN** only `config.json` remains in the folder

### Requirement: Damaged files are never lost
If the settings file cannot be read, the system SHALL keep it as `config.json.bak`,
start with defaults and tell the person.

#### Scenario: Corrupt file is kept
- **GIVEN** a settings file that is not valid JSON
- **WHEN** settings are loaded
- **THEN** defaults are used, a notice is returned and the old file is kept as `config.json.bak`

### Requirement: Forward and backward compatibility
The system SHALL read files that lack newer fields or contain unknown ones.

#### Scenario: Older file with missing fields
- **GIVEN** a file that contains only a mixer address
- **WHEN** settings are loaded
- **THEN** the address is kept and everything else is default

#### Scenario: Unknown fields are ignored
- **GIVEN** a file with an extra field
- **WHEN** settings are loaded
- **THEN** loading succeeds

### Requirement: Valid targets after loading
The system SHALL correct impossible targets in a loaded file.

#### Scenario: Out-of-range target in file
- **GIVEN** a mapping to Input 99
- **WHEN** settings are loaded
- **THEN** the mapping targets Input 24
