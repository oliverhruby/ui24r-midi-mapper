# Headless operation

## Purpose

Run a saved profile with no window, for example on a Raspberry Pi in a rack that starts with the power.

## Requirements

### Requirement: Run command
`ui24r-midi-mapper run [PROFILE]` SHALL run the named profile without opening a window.
Without a name it SHALL use the profile used last, or `default`.

#### Scenario: Run a saved profile
- **GIVEN** a profile with a mixer address and one mapping
- **WHEN** it is run
- **THEN** the run reports the profile and one mapping, then connects to the mixer

#### Scenario: Omitted profile name uses the last used one
- **GIVEN** the last used profile is `stage`
- **WHEN** `run` is given no name
- **THEN** it runs `stage`

### Requirement: Clear failures
When it cannot run, the command SHALL print one line starting with `error:` on stderr, exit with
status 1 and leave every profile file as it was.

#### Scenario: Unknown profile
- **GIVEN** the profiles `a` and `b`
- **WHEN** `run nosuch` is used
- **THEN** the error names `nosuch` and lists `a, b`

#### Scenario: Profile without a mixer address
- **GIVEN** a profile with no mixer address
- **WHEN** it is run
- **THEN** the error says the profile has no mixer address

#### Scenario: Damaged profile stops the run
- **GIVEN** a profile file that is not valid JSON
- **WHEN** it is run
- **THEN** the command fails and the file is unchanged

### Requirement: Status lines
The command SHALL print one line when the controller or mixer state changes, and nothing else while it runs.

#### Scenario: Mixer connection is reported
- **WHEN** the mixer accepts the connection
- **THEN** the line `Mixer: connected` is printed

#### Scenario: Lost connection is reported once
- **GIVEN** a connected mixer
- **WHEN** the connection is lost and several retries fail
- **THEN** `Mixer: connection lost, retrying` is printed once

#### Scenario: Waiting controller is reported
- **GIVEN** a profile for a controller that is not plugged in
- **WHEN** it is run
- **THEN** the line `Controller: waiting for <name>` is printed

#### Scenario: Profile without mappings warns
- **GIVEN** a profile with no mappings
- **WHEN** it is run
- **THEN** a line starting `warning:` says nothing will happen

### Requirement: Clean stop
The command SHALL stop promptly and successfully on Ctrl-C or a termination signal.

#### Scenario: Stop request ends the run
- **GIVEN** a running profile
- **WHEN** a stop is requested
- **THEN** the run ends with success within a second

### Requirement: Listing profiles
`ui24r-midi-mapper profiles` SHALL list the saved profiles and mark the last used one with `*`.

#### Scenario: Profiles command lists names
- **GIVEN** the profiles `a` and `b`, with `b` last used
- **WHEN** the command runs
- **THEN** it prints `  a` and `* b`

### Requirement: Runs as a service
The command SHALL be suitable for a service manager: no prompts, no window, exit status 1 on failure.

#### Scenario: Starts on boot as a service [manual]
- **GIVEN** the example systemd unit from the README
- **WHEN** the Raspberry Pi boots
- **THEN** the mixer follows the controller without anyone logging in
