# MIDI mapping

Turn what a person does on a controller into commands for the mixer.

## Knobs and faders
A mapping to a fader or pan SHALL scale the control's value from 0..127 to 0..1.

Scenario: Knob at minimum
- When: CC value 0 arrives for a fader mapping
- Then: the value 0 is sent

Scenario: Knob at maximum
- When: CC value 127 arrives for a fader mapping
- Then: the value 1 is sent

Scenario: Knob at mid position
- When: CC value 64 arrives for a fader mapping
- Then: the value 0.504 is sent

## Mute buttons
A mapping to a mute SHALL flip the channel's last known mute state when the button is
pressed. A press is a Note On, or a CC value of 64 or more.

Scenario: Press mutes
- Given: the channel is not muted
- When: the button is pressed
- Then: the value 1 is sent

Scenario: Press unmutes
- Given: the mixer reports the channel as muted
- When: the button is pressed
- Then: the value 0 is sent

Scenario: Release is ignored
- When: a CC value below 64 arrives for a mute mapping
- Then: nothing is sent

Scenario: Unknown state counts as unmuted
- Given: nothing is known about the channel
- When: the button is pressed
- Then: the value 1 is sent

## Matching
A mapping SHALL react only to its own message type, MIDI channel and number.

Scenario: Same number on another channel
- Given: a mapping for CC 7 on MIDI channel 1
- When: CC 7 arrives on MIDI channel 2
- Then: nothing is sent

Scenario: Unmapped control
- When: a control arrives that has no mapping
- Then: nothing is sent

Scenario: One control, several targets
- Given: two mappings for the same control
- When: the control moves
- Then: both targets receive a command

## No redundant commands
The system SHALL NOT send a value that equals the mixer's last known value.

Scenario: Repeated value is not resent
- Given: the mixer's Input 1 fader is already 0.504
- When: CC value 64 arrives for that fader
- Then: nothing is sent

## Learning
When a person moves a control to learn it, the system SHALL create a mapping with a
sensible target: a CC goes to the first unmapped Input fader and a note goes to the
first unmapped Input mute. A control that is already mapped SHALL be reused, not duplicated.

Scenario: First fader goes to input 1
- Given: no mappings
- When: CC 7 is learned
- Then: it maps to the fader of Input 1

Scenario: Next fader goes to the next free input
- Given: CC 7 maps to the fader of Input 1
- When: CC 8 is learned
- Then: it maps to the fader of Input 2

Scenario: Button goes to a mute
- Given: no mappings
- When: Note 36 is learned
- Then: it maps to the mute of Input 1

Scenario: Already mapped control is reused
- Given: CC 7 is already mapped
- When: CC 7 is learned again
- Then: no mapping is added and the existing one is reported

## End to end
Moving a mapped control SHALL send the matching command to the connected mixer straight away.

Scenario: Fader move reaches the mixer
- Given: CC 7 maps to the fader of Input 1 and the mixer is connected
- When: CC 7 arrives with value 127
- Then: the mixer receives `3:::SETD^i.0.mix^1`

Scenario: Mute button follows the mixer
- Given: a note maps to the mute of Input 1 and the mixer reports it as muted
- When: the note is pressed
- Then: the mixer receives `3:::SETD^i.0.mute^0`

## Learning is safe
While a person is learning a control, the system SHALL NOT send commands to the mixer.

Scenario: Learning does not move the mixer
- Given: CC 7 maps to the fader of Input 1 and learning is on
- When: CC 7 arrives
- Then: nothing is sent, but the window is still told about the event
