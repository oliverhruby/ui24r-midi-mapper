# MIDI mapping

## Purpose

Turn what a person does on a controller into commands for the mixer.

## Requirements

### Requirement: Knobs and faders
A mapping to a fader or pan SHALL scale the control's value from 0..127 to 0..1.

#### Scenario: Knob at minimum
- **WHEN** CC value 0 arrives for a fader mapping
- **THEN** the value 0 is sent

#### Scenario: Knob at maximum
- **WHEN** CC value 127 arrives for a fader mapping
- **THEN** the value 1 is sent

#### Scenario: Knob at mid position
- **WHEN** CC value 64 arrives for a fader mapping
- **THEN** the value 0.504 is sent

### Requirement: Mute buttons
A mapping to a mute SHALL flip the channel's last known mute state when the button is
pressed. A press is a Note On, or a CC value of 64 or more.

#### Scenario: Press mutes
- **GIVEN** the channel is not muted
- **WHEN** the button is pressed
- **THEN** the value 1 is sent

#### Scenario: Press unmutes
- **GIVEN** the mixer reports the channel as muted
- **WHEN** the button is pressed
- **THEN** the value 0 is sent

#### Scenario: Release is ignored
- **WHEN** a CC value below 64 arrives for a mute mapping
- **THEN** nothing is sent

#### Scenario: Unknown state counts as unmuted
- **GIVEN** nothing is known about the channel
- **WHEN** the button is pressed
- **THEN** the value 1 is sent

### Requirement: Matching
A mapping SHALL react only to its own message type, MIDI channel and number.

#### Scenario: Same number on another channel
- **GIVEN** a mapping for CC 7 on MIDI channel 1
- **WHEN** CC 7 arrives on MIDI channel 2
- **THEN** nothing is sent

#### Scenario: Unmapped control
- **WHEN** a control arrives that has no mapping
- **THEN** nothing is sent

#### Scenario: One control, several targets
- **GIVEN** two mappings for the same control
- **WHEN** the control moves
- **THEN** both targets receive a command

### Requirement: No redundant commands
The system SHALL NOT send a value that equals the mixer's last known value.

#### Scenario: Repeated value is not resent
- **GIVEN** the mixer's Input 1 fader is already 0.504
- **WHEN** CC value 64 arrives for that fader
- **THEN** nothing is sent

### Requirement: Learning
When a person moves a control to learn it, the system SHALL create a mapping with a
sensible target: a CC goes to the first unmapped Input fader and a note goes to the
first unmapped Input mute. A control that is already mapped SHALL be reused, not duplicated.

#### Scenario: First fader goes to input 1
- **GIVEN** no mappings
- **WHEN** CC 7 is learned
- **THEN** it maps to the fader of Input 1

#### Scenario: Next fader goes to the next free input
- **GIVEN** CC 7 maps to the fader of Input 1
- **WHEN** CC 8 is learned
- **THEN** it maps to the fader of Input 2

#### Scenario: Button goes to a mute
- **GIVEN** no mappings
- **WHEN** Note 36 is learned
- **THEN** it maps to the mute of Input 1

#### Scenario: Already mapped control is reused
- **GIVEN** CC 7 is already mapped
- **WHEN** CC 7 is learned again
- **THEN** no mapping is added and the existing one is reported

### Requirement: End to end
Moving a mapped control SHALL send the matching command to the connected mixer straight away.

#### Scenario: Fader move reaches the mixer
- **GIVEN** CC 7 maps to the fader of Input 1 and the mixer is connected
- **WHEN** CC 7 arrives with value 127
- **THEN** the mixer receives `3:::SETD^i.0.mix^1`

#### Scenario: Mute button follows the mixer
- **GIVEN** a note maps to the mute of Input 1 and the mixer reports it as muted
- **WHEN** the note is pressed
- **THEN** the mixer receives `3:::SETD^i.0.mute^0`

### Requirement: Learning is safe
While a person is learning a control, the system SHALL NOT send commands to the mixer.

#### Scenario: Learning does not move the mixer
- **GIVEN** CC 7 maps to the fader of Input 1 and learning is on
- **WHEN** CC 7 arrives
- **THEN** nothing is sent, but the window is still told about the event
