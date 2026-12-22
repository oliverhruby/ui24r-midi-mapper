# MIDI input

## Purpose

Understand what a controller sends and pick the right controller without fuss.

## Requirements

### Requirement: Understood messages
The system SHALL understand Control Change and Note On messages and ignore all others.

#### Scenario: Control change
- **WHEN** the bytes `B2 07 64` arrive
- **THEN** the event is CC 7, channel 3, value 100

#### Scenario: Note on
- **WHEN** the bytes `90 3C 7F` arrive
- **THEN** the event is Note 60, channel 1, velocity 127

#### Scenario: Note on with zero velocity
- **WHEN** the bytes `90 3C 00` arrive
- **THEN** there is no event, because this is a note release

#### Scenario: Other messages are ignored
- **WHEN** a pitch bend or program change arrives
- **THEN** there is no event

### Requirement: Stable controller names
The system SHALL identify a controller by a name that stays the same across restarts,
even when the operating system changes the numbers it appends.

#### Scenario: Address suffix is removed
- **WHEN** the port is called `nanoKONTROL2 MIDI 1 24:0`
- **THEN** its stable name is `nanoKONTROL2 MIDI 1`

#### Scenario: Plain name is kept
- **WHEN** the port is called `Launch Control XL`
- **THEN** its stable name is `Launch Control XL`

### Requirement: Default controller
When no controller has been chosen, the system SHALL pick the first real controller.

#### Scenario: First real controller is chosen
- **GIVEN** the ports `Midi Through` and `nanoKONTROL2`
- **WHEN** a default is picked
- **THEN** it is `nanoKONTROL2`

#### Scenario: Only the system port exists
- **GIVEN** only the port `Midi Through`
- **WHEN** a default is picked
- **THEN** nothing is chosen

### Requirement: Controller connection
The system SHALL keep itself connected to the wanted controller: drop it when it is unplugged,
reconnect when it returns, and use the default only when no controller was ever chosen.

#### Scenario: Unplugged controller is dropped
- **GIVEN** `A` is connected
- **WHEN** `A` is no longer listed
- **THEN** the connection is dropped

#### Scenario: Saved controller returns
- **GIVEN** the wanted controller `A` is not connected
- **WHEN** `A` appears in the list
- **THEN** it is connected

#### Scenario: Missing saved controller is waited for
- **GIVEN** the wanted controller `A` is missing and `B` is listed
- **WHEN** the ports are checked
- **THEN** nothing is connected

#### Scenario: Default is used only when nothing was chosen
- **GIVEN** no wanted controller and the ports `Midi Through` and `B`
- **WHEN** the ports are checked
- **THEN** `B` is connected

#### Scenario: Connected controller is kept
- **GIVEN** `A` is wanted and connected and still listed
- **WHEN** the ports are checked
- **THEN** nothing changes
