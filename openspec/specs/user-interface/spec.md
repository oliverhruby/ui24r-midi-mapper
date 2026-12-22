# User interface

## Purpose

One window that explains itself. Plug in, type the mixer's address, move a control.

## Requirements

### Requirement: One screen
The window SHALL show the controller, the mixer, the mapping list and the Learn button
together, with no tabs, menus or dialogs.

#### Scenario: Everything is visible at once [manual]
- **WHEN** the app opens
- **THEN** controller, mixer, mappings and Learn are all on screen

### Requirement: Visible status
The window SHALL always show, in words and colour, whether the controller and the mixer are connected.

#### Scenario: Status is always visible [manual]
- **WHEN** the mixer is switched off
- **THEN** the mixer line says it is not connected, and says so in text, not only colour

### Requirement: Connects by itself
On launch the app SHALL reconnect to the saved controller and mixer.

#### Scenario: Launch reconnects automatically [manual]
- **GIVEN** a saved controller and mixer address
- **WHEN** the app opens
- **THEN** both connect without any click

#### Scenario: Controller is unplugged and plugged back in [manual]
- **WHEN** the controller is unplugged and plugged in again
- **THEN** the app notices within two seconds and reconnects

### Requirement: Learn
A person SHALL create a mapping by clicking Learn and moving a control.

#### Scenario: Learn a fader [manual]
- **WHEN** Learn is clicked and a fader is moved
- **THEN** a row appears with a sensible target and Learn turns off

#### Scenario: Cancel learning [manual]
- **WHEN** Learn is on and Escape is pressed
- **THEN** Learn turns off and nothing is added

### Requirement: Edit in place
Every mapping SHALL be editable in its row, and every change SHALL take effect at once.

#### Scenario: Edit a mapping in place [manual]
- **WHEN** the channel number in a row is changed
- **THEN** the very next move of that control drives the new channel

### Requirement: Live feedback
Each row SHALL show the control's latest value, and the window SHALL show the last MIDI message.

#### Scenario: See a control move [manual]
- **WHEN** a mapped fader is moved
- **THEN** its row's level bar follows it

### Requirement: Helpful empty state
With no mappings the window SHALL say what to do next.

#### Scenario: Empty list explains the next step [manual]
- **GIVEN** no mappings
- **WHEN** the window is shown
- **THEN** it tells the person to click Learn and move a control

### Requirement: Responsiveness
Turning a MIDI message into a mixer command SHALL NOT wait for the window to redraw.

#### Scenario: Busy window does not delay MIDI [manual]
- **WHEN** the window is being resized while a fader is moved
- **THEN** the mixer follows the fader without stutter

### Requirement: Profiles in the window
The window SHALL show the current profile and let a person switch, save as new, and delete,
without dialogs.

#### Scenario: Switch profile [manual]
- **GIVEN** the profiles `rehearsal` and `show`
- **WHEN** `show` is picked
- **THEN** its mixer address, controller and mappings are in use at once

#### Scenario: Edits are not lost when switching [manual]
- **WHEN** a mapping is edited and another profile is picked a moment later
- **THEN** switching back shows the edit

#### Scenario: Save the setup as a new profile [manual]
- **WHEN** Save as is clicked, a name is typed and Enter is pressed
- **THEN** a new profile with the same settings is created and selected

#### Scenario: Delete a profile [manual]
- **WHEN** Delete is clicked and then confirmed
- **THEN** the profile is gone and another one is selected
