# Mixer protocol

## Purpose

How the app writes commands for, and reads updates from, a Soundcraft Ui24R.
The protocol is not officially published. This spec follows the behaviour of the
open-source clients `fmalcher/soundcraft-ui` and `jonathanslenders/ui24r-client`.

## Requirements

### Requirement: Command frames
The system SHALL send each parameter change as the text frame `3:::SETD^<path>^<value>`.

#### Scenario: Set an input fader
- **GIVEN** the target is the fader of Input 1
- **WHEN** the value 0.5 is sent
- **THEN** the frame is `3:::SETD^i.0.mix^0.5`

#### Scenario: Set a mute
- **GIVEN** the target is the mute of Aux 2
- **WHEN** the value 1 is sent
- **THEN** the frame is `3:::SETD^a.1.mute^1`

#### Scenario: Master has no channel number
- **GIVEN** the target is the Master fader
- **WHEN** the value 0.75 is sent
- **THEN** the frame is `3:::SETD^m.mix^0.75`

### Requirement: Channel numbering
The system SHALL show channels counting from 1 and put them on the wire counting from 0.

#### Scenario: Last input channel
- **GIVEN** the target is the pan of Input 24
- **WHEN** its path is built
- **THEN** the path is `i.23.pan`

### Requirement: Value format
The system SHALL round values to three decimals and drop trailing zeros.

#### Scenario: Whole numbers have no decimals
- **WHEN** the value 1.0 is formatted
- **THEN** the result is `1`

#### Scenario: Long values are rounded
- **WHEN** the value 0.33333 is formatted
- **THEN** the result is `0.333`

### Requirement: Valid targets
The system SHALL only produce targets that exist on a Ui24R.

#### Scenario: Channel number is clamped
- **GIVEN** a target for Input 99
- **WHEN** it is normalized
- **THEN** it becomes Input 24

#### Scenario: Master cannot be muted
- **GIVEN** a mute target on Master
- **WHEN** it is normalized
- **THEN** it becomes the Master fader

### Requirement: Mixer updates
The system SHALL read `SETD^<path>^<number>` lines from frames that start with `3:::`
and ignore every other message.

#### Scenario: Single update
- **WHEN** the frame `3:::SETD^i.0.mute^1` arrives
- **THEN** one update is read: path `i.0.mute`, value 1

#### Scenario: Several updates in one frame
- **WHEN** one frame carries two `SETD` lines separated by a newline
- **THEN** both updates are read

#### Scenario: Meters and text are ignored
- **WHEN** frames with `VU2^`, `RTA^` or `SETS^` lines arrive
- **THEN** no updates are read
