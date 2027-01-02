# Profiles

Keep several complete setups (mixer address, controller, mappings), for example one per venue
or band, and switch between them with a click or a command.

## Profile files
A profile SHALL be one settings file named `<name>.json` in the `profiles` folder inside the
app's settings folder. Other files in that folder are not profiles.

Scenario: List profiles
- Given: the profiles folder holds `work.json`, `Default.json` and `notes.txt`
- When: profiles are listed
- Then: the result is `Default` and `work`, sorted without regard to case

## Built-in templates
The app SHALL include a catalog of read-only controller templates that works offline. A
template SHALL never be saved over or edited directly; using one SHALL create a regular,
editable user profile with the template's mappings and the current mixer address and MIDI
controller selection.

Scenario: Built-in nanoKONTROL2 template is available offline
- When: built-in templates are listed
- Then: the Korg nanoKONTROL2 Native Mode template is available with eight fader, eight pan, and eight mute mappings

Scenario: Copying a template preserves local connection settings
- Given: current settings with a mixer address and selected MIDI controller
- When: the nanoKONTROL2 template is copied to a new profile
- Then: the new user profile has the template mappings and retains the current address and controller

Scenario: Built-in template copy is editable
- Given: a profile created from the nanoKONTROL2 template
- When: a mapping is changed and the profile is saved
- Then: only the user profile changes; the built-in template remains unchanged

## Profile names
A name SHALL be 1 to 40 characters of letters, digits, spaces, `-` and `_`, with no space at either end.
This keeps every name safe to use as a file name.

Scenario: Plain names are accepted
- When: `Sunday service`, `band_2` and `Café-1` are checked
- Then: all are accepted

Scenario: Names that could escape the folder are refused
- When: `../x`, `a/b`, an empty name, `.hidden`, ` padded ` and a 41-character name are checked
- Then: all are refused

## Opening a profile
Opening a profile SHALL either give its settings or say exactly what is wrong. It SHALL NOT change any file.

Scenario: Unknown profile is reported
- Given: the profiles `a` and `b`
- When: `nosuch` is opened
- Then: the error names `nosuch` and lists `a, b`

Scenario: Damaged profile is reported
- Given: a profile file that is not valid JSON
- When: it is opened
- Then: the error names the profile and the file is unchanged

## Saving as a new profile
The system SHALL create a new profile as a copy of the current settings, and SHALL NOT overwrite an existing profile.

Scenario: Save as copies the current settings
- Given: settings with a mapping
- When: they are saved as `stage`
- Then: opening `stage` gives the same settings

Scenario: Existing profile is not overwritten
- Given: a profile `stage`
- When: another is saved as `stage`
- Then: the system refuses and `stage` is unchanged

## Deleting
The system SHALL delete a profile by removing its file.

Scenario: Delete removes the file
- Given: the profiles `a` and `b`
- When: `a` is deleted
- Then: only `b` is listed

## Last used profile
The system SHALL remember the last used profile and start with it, falling back to `default`.

Scenario: Last used profile is remembered
- Given: the profile `stage` was last used and still exists
- When: the start-up profile is chosen
- Then: it is `stage`

Scenario: Forgotten profile falls back to default
- Given: the last used profile no longer exists
- When: the start-up profile is chosen
- Then: it is `default`

## Earlier settings are kept
Settings saved by an earlier version as `config.json` SHALL become the `default` profile, once, and only when there are no profiles yet.

Scenario: Existing settings become the default profile
- Given: a `config.json` and no profiles
- When: the app starts
- Then: the settings are the `default` profile and `config.json` is gone

## Settings folder
The settings folder SHALL be `ui24r-midi-mapper` inside the user's configuration directory, unless the
environment variable `UI24R_CONFIG_DIR` names another folder.

Scenario: Folder can be overridden
- When: `UI24R_CONFIG_DIR` is `/srv/mapper`
- Then: the settings folder is `/srv/mapper`

Scenario: Normal settings folder
- When: the variable is not set and the configuration directory is `/home/pi/.config`
- Then: the settings folder is `/home/pi/.config/ui24r-midi-mapper`
