# Configuration

Remember the mixer address, the controller and the mappings, with no Save button.

## Format
The system SHALL keep each profile's settings as readable JSON. Where the files live is
specified in `profiles`.

Scenario: First launch
- Given: no settings file
- When: settings are loaded
- Then: the defaults are used and no notice is shown

## Changes are kept
The system SHALL save every change automatically.

Scenario: Settings survive restart
- Given: settings with an address, a controller and a mapping
- When: they are saved and loaded again
- Then: they are identical

Scenario: Save leaves no temporary file
- When: settings are saved
- Then: only `config.json` remains in the folder

Scenario: Failed save is retried [manual]
- Given: the settings folder cannot be written
- When: a change is made and the folder later becomes writable
- Then: the change is saved without another edit

## Damaged files are never lost
If the settings file cannot be read, the system SHALL keep it under its original name with `.bak` added,
start with defaults and tell the person.

Scenario: Corrupt file is kept
- Given: a settings file that is not valid JSON
- When: settings are loaded
- Then: defaults are used, a notice is returned and the old file is kept as `config.json.bak`

Scenario: Backup notice names the damaged profile file
- Given: a damaged settings file named `stage.json`
- When: settings are loaded
- Then: the notice names `stage.json.bak`

## Forward and backward compatibility
The system SHALL read files that lack newer fields or contain unknown ones.

Scenario: Older file with missing fields
- Given: a file that contains only a mixer address
- When: settings are loaded
- Then: the address is kept and everything else is default

Scenario: Unknown fields are ignored
- Given: a file with an extra field
- When: settings are loaded
- Then: loading succeeds

## Valid targets after loading
The system SHALL correct impossible targets in a loaded file.

Scenario: Out-of-range target in file
- Given: a mapping to Input 99
- When: settings are loaded
- Then: the mapping targets Input 24
