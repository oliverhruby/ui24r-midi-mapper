# Mixer connection

Keep a live link to the mixer without the person having to think about it.

## Address entry
The system SHALL accept an IP address or host name, with or without `http://`, a path
or a port, and use port 80 when none is given.

Scenario: Plain IP address
- When: `192.168.1.50` is entered
- Then: the host is `192.168.1.50:80`

Scenario: Pasted URL
- When: `http://10.0.0.5/` is entered
- Then: the host is `10.0.0.5:80`

Scenario: Explicit port
- When: `mixer.local:8080` is entered
- Then: the host is `mixer.local:8080`

Scenario: Empty address
- When: nothing, or only spaces, is entered
- Then: there is no host and no connection is attempted

## Connecting
The system SHALL connect to `ws://<host>/socket.io/1/websocket` and, if the mixer
refuses that path, to `ws://<host>/`.

Scenario: Primary path works
- Given: a mixer that accepts `/socket.io/1/websocket`
- When: the link starts
- Then: the status becomes Connected

Scenario: Falls back to root path
- Given: a mixer that only accepts `/`
- When: the link starts
- Then: the status becomes Connected

## Keepalive
While connected the system SHALL send the frame `3:::ALIVE` once per second.

Scenario: Keepalive is sent
- Given: a connected link
- When: a second passes
- Then: the mixer has received `3:::ALIVE`

## Heartbeat
The system SHALL echo every heartbeat frame (`2::`) back to the mixer.

Scenario: Heartbeat is echoed
- Given: a connected link
- When: the mixer sends `2::`
- Then: the mixer receives `2::` back

## Reconnect
The system SHALL keep trying to connect every two seconds until it succeeds,
including after the connection is lost.

Scenario: Mixer starts after the app
- Given: the app is running and nothing answers at the mixer address
- When: the mixer comes online
- Then: the status becomes Connected without any action

Scenario: Connection drops
- Given: a connected link
- When: the mixer closes the connection
- Then: the status becomes Connected again once the mixer accepts

## No stale commands
The system SHALL drop commands while not connected and never replay them later.

Scenario: Command while disconnected is dropped
- Given: a link that is not connected
- When: a command is sent
- Then: it is refused and nothing is queued

## Delivery
The system SHALL write each command to the mixer as soon as it is sent.
The WebSocket write buffer SHALL be limited to 16 KiB so a stalled mixer cannot consume
unbounded memory; buffer overflow SHALL drop the connection and trigger normal reconnection.

Scenario: Command reaches the mixer
- Given: a connected link
- When: the Input 1 fader is set to 0.5
- Then: the mixer receives `3:::SETD^i.0.mix^0.5`

Scenario: A stalled mixer cannot grow the send buffer without bound [manual]
- Given: the mixer stops accepting outgoing data
- When: commands continue to be generated
- Then: the bounded buffer drops the connection and the link reconnects

## Mixer state
The system SHALL remember the last known value of each parameter, from mixer updates
and from its own commands, and forget everything when the connection ends.

Scenario: Mixer change is remembered
- Given: a connected link
- When: the mixer sends `3:::SETD^i.0.mute^1`
- Then: the remembered value of `i.0.mute` is 1

Scenario: Own command is remembered
- Given: a connected link
- When: the Input 1 fader is set to 0.5
- Then: the remembered value of `i.0.mix` is 0.5

Scenario: State is cleared on disconnect
- Given: a connected link with remembered values
- When: the connection ends
- Then: no values are remembered

## Changing the address
The system SHALL switch to a new address immediately, without restarting.

Scenario: Host changed while connected
- Given: a link connected to mixer A
- When: the address is changed to mixer B
- Then: the link connects to mixer B
