# MIDI input

Understand what a controller sends and pick the right controller without fuss.

## Understood messages
The system SHALL understand Control Change and Note On messages and ignore all others.

Scenario: Control change
- When: the bytes `B2 07 64` arrive
- Then: the event is CC 7, channel 3, value 100

Scenario: Note on
- When: the bytes `90 3C 7F` arrive
- Then: the event is Note 60, channel 1, velocity 127

Scenario: Note on with zero velocity
- When: the bytes `90 3C 00` arrive
- Then: there is no event, because this is a note release

Scenario: Other messages are ignored
- When: a pitch bend or program change arrives
- Then: there is no event

## Stable controller names
The system SHALL identify a controller by a name that stays the same across restarts,
even when the operating system changes the numbers it appends.

Scenario: Address suffix is removed
- When: the port is called `nanoKONTROL2 MIDI 1 24:0`
- Then: its stable name is `nanoKONTROL2 MIDI 1`

Scenario: Plain name is kept
- When: the port is called `Launch Control XL`
- Then: its stable name is `Launch Control XL`

## Default controller
When no controller has been chosen, the system SHALL pick the first real controller.

Scenario: First real controller is chosen
- Given: the ports `Midi Through` and `nanoKONTROL2`
- When: a default is picked
- Then: it is `nanoKONTROL2`

Scenario: Only the system port exists
- Given: only the port `Midi Through`
- When: a default is picked
- Then: nothing is chosen

## Controller connection
The system SHALL keep itself connected to the wanted controller: drop it when it is unplugged,
reconnect when it returns, and use the default only when no controller was ever chosen.

Scenario: Unplugged controller is dropped
- Given: `A` is connected
- When: `A` is no longer listed
- Then: the connection is dropped

Scenario: Saved controller returns
- Given: the wanted controller `A` is not connected
- When: `A` appears in the list
- Then: it is connected

Scenario: Missing saved controller is waited for
- Given: the wanted controller `A` is missing and `B` is listed
- When: the ports are checked
- Then: nothing is connected

Scenario: Default is used only when nothing was chosen
- Given: no wanted controller and the ports `Midi Through` and `B`
- When: the ports are checked
- Then: `B` is connected

Scenario: Connected controller is kept
- Given: `A` is wanted and connected and still listed
- When: the ports are checked
- Then: nothing changes
