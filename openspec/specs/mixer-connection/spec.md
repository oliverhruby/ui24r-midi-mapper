# Mixer connection

## Purpose

Keep a live link to the mixer without the person having to think about it.

## Requirements

### Requirement: Address entry
The system SHALL accept an IP address or host name, with or without `http://`, a path
or a port, and use port 80 when none is given.

#### Scenario: Plain IP address
- **WHEN** `192.168.1.50` is entered
- **THEN** the host is `192.168.1.50:80`

#### Scenario: Pasted URL
- **WHEN** `http://10.0.0.5/` is entered
- **THEN** the host is `10.0.0.5:80`

#### Scenario: Explicit port
- **WHEN** `mixer.local:8080` is entered
- **THEN** the host is `mixer.local:8080`

#### Scenario: Empty address
- **WHEN** nothing, or only spaces, is entered
- **THEN** there is no host and no connection is attempted

### Requirement: Connecting
The system SHALL connect to `ws://<host>/socket.io/1/websocket` and, if the mixer
refuses that path, to `ws://<host>/`.

#### Scenario: Primary path works
- **GIVEN** a mixer that accepts `/socket.io/1/websocket`
- **WHEN** the link starts
- **THEN** the status becomes Connected

#### Scenario: Falls back to root path
- **GIVEN** a mixer that only accepts `/`
- **WHEN** the link starts
- **THEN** the status becomes Connected

### Requirement: Keepalive
While connected the system SHALL send the frame `3:::ALIVE` once per second.

#### Scenario: Keepalive is sent
- **GIVEN** a connected link
- **WHEN** a second passes
- **THEN** the mixer has received `3:::ALIVE`

### Requirement: Heartbeat
The system SHALL echo every heartbeat frame (`2::`) back to the mixer.

#### Scenario: Heartbeat is echoed
- **GIVEN** a connected link
- **WHEN** the mixer sends `2::`
- **THEN** the mixer receives `2::` back

### Requirement: Reconnect
The system SHALL keep trying to connect every two seconds until it succeeds,
including after the connection is lost.

#### Scenario: Mixer starts after the app
- **GIVEN** the app is running and nothing answers at the mixer address
- **WHEN** the mixer comes online
- **THEN** the status becomes Connected without any action

#### Scenario: Connection drops
- **GIVEN** a connected link
- **WHEN** the mixer closes the connection
- **THEN** the status becomes Connected again once the mixer accepts

### Requirement: No stale commands
The system SHALL drop commands while not connected and never replay them later.

#### Scenario: Command while disconnected is dropped
- **GIVEN** a link that is not connected
- **WHEN** a command is sent
- **THEN** it is refused and nothing is queued

### Requirement: Delivery
The system SHALL write each command to the mixer as soon as it is sent.

#### Scenario: Command reaches the mixer
- **GIVEN** a connected link
- **WHEN** the Input 1 fader is set to 0.5
- **THEN** the mixer receives `3:::SETD^i.0.mix^0.5`

### Requirement: Mixer state
The system SHALL remember the last known value of each parameter, from mixer updates
and from its own commands, and forget everything when the connection ends.

#### Scenario: Mixer change is remembered
- **GIVEN** a connected link
- **WHEN** the mixer sends `3:::SETD^i.0.mute^1`
- **THEN** the remembered value of `i.0.mute` is 1

#### Scenario: Own command is remembered
- **GIVEN** a connected link
- **WHEN** the Input 1 fader is set to 0.5
- **THEN** the remembered value of `i.0.mix` is 0.5

#### Scenario: State is cleared on disconnect
- **GIVEN** a connected link with remembered values
- **WHEN** the connection ends
- **THEN** no values are remembered

### Requirement: Changing the address
The system SHALL switch to a new address immediately, without restarting.

#### Scenario: Host changed while connected
- **GIVEN** a link connected to mixer A
- **WHEN** the address is changed to mixer B
- **THEN** the link connects to mixer B
