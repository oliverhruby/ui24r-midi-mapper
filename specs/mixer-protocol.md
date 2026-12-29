# Mixer protocol

How the app writes commands for, and reads updates from, a Soundcraft Ui24R.
The protocol is not officially published. This spec follows the behaviour of the
open-source clients `fmalcher/soundcraft-ui` and `jonathanslenders/ui24r-client`.

## Command frames
The system SHALL send each parameter change as the text frame `3:::SETD^<path>^<value>`.

Scenario: Set an input fader
- Given: the target is the fader of Input 1
- When: the value 0.5 is sent
- Then: the frame is `3:::SETD^i.0.mix^0.5`

Scenario: Set a mute
- Given: the target is the mute of Aux 2
- When: the value 1 is sent
- Then: the frame is `3:::SETD^a.1.mute^1`

Scenario: Master has no channel number
- Given: the target is the Master fader
- When: the value 0.75 is sent
- Then: the frame is `3:::SETD^m.mix^0.75`

## Channel numbering
The system SHALL show channels counting from 1 and put them on the wire counting from 0.

Scenario: Last input channel
- Given: the target is the pan of Input 24
- When: its path is built
- Then: the path is `i.23.pan`

## Value format
The system SHALL round values to three decimals and drop trailing zeros.

Scenario: Whole numbers have no decimals
- When: the value 1.0 is formatted
- Then: the result is `1`

Scenario: Long values are rounded
- When: the value 0.33333 is formatted
- Then: the result is `0.333`

## Valid targets
The system SHALL only produce targets that exist on a Ui24R.

Scenario: Channel number is clamped
- Given: a target for Input 99
- When: it is normalized
- Then: it becomes Input 24

Scenario: Master cannot be muted
- Given: a mute target on Master
- When: it is normalized
- Then: it becomes the Master fader

## Mixer updates
The system SHALL read `SETD^<path>^<number>` lines from frames that start with `3:::`
and ignore every other message.

Scenario: Single update
- When: the frame `3:::SETD^i.0.mute^1` arrives
- Then: one update is read: path `i.0.mute`, value 1

Scenario: Several updates in one frame
- When: one frame carries two `SETD` lines separated by a newline
- Then: both updates are read

Scenario: Meters and text are ignored
- When: frames with `VU2^`, `RTA^` or `SETS^` lines arrive
- Then: no updates are read
