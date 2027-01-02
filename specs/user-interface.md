# User interface

The mapping workflow stays on one screen. Plug in, type the mixer's address, move a control.
An About dialog is available for app identity and project information.

## One-screen mapping
The main window SHALL show the controller, the mixer, the mapping list and the Learn button
together without navigation or workflow dialogs.

Scenario: Everything is visible at once [manual]
- When: the app opens
- Then: controller, mixer, mappings and Learn are all on screen

## About
The main window SHALL provide a clearly labeled About action. The About dialog SHALL show
the app logo, name, version, author, and the project repository URL as selectable plain
text, not a hyperlink.

Scenario: About dialog shows app identity and repository URL [manual]
- Given: the main window is open
- When: About is selected
- Then: the dialog shows the app logo, name, version, author, and a copyable repository URL

## Visible status
The window SHALL always show, in words and colour, whether the controller and the mixer are connected.

Scenario: Status is always visible [manual]
- When: the mixer is switched off
- Then: the mixer line says it is not connected, and says so in text, not only colour

## Connects by itself
On launch the app SHALL reconnect to the saved controller and mixer.

Scenario: Launch reconnects automatically [manual]
- Given: a saved controller and mixer address
- When: the app opens
- Then: both connect without any click

Scenario: Controller is unplugged and plugged back in [manual]
- When: the controller is unplugged and plugged in again
- Then: the app notices within two seconds and reconnects

## Learn
A person SHALL create a mapping by clicking Learn and moving a control.

Scenario: Learn a fader [manual]
- When: Learn is clicked and a fader is moved
- Then: a row appears with a sensible target and Learn turns off

Scenario: Cancel learning [manual]
- When: Learn is on and Escape is pressed
- Then: Learn turns off and nothing is added

## Edit in place
Every mapping SHALL be editable in its row, and every change SHALL take effect at once.

Scenario: Edit a mapping in place [manual]
- When: the channel number in a row is changed
- Then: the very next move of that control drives the new channel

## Live feedback
Each row SHALL show the control's latest value, and the window SHALL show the last MIDI message.

Scenario: See a control move [manual]
- When: a mapped fader is moved
- Then: its row's level bar follows it

## Helpful empty state
With no mappings the window SHALL say what to do next.

Scenario: Empty list explains the next step [manual]
- Given: no mappings
- When: the window is shown
- Then: it tells the person to click Learn and move a control

## Responsiveness
Turning a MIDI message into a mixer command SHALL NOT wait for the window to redraw.

Scenario: Busy window does not delay MIDI [manual]
- When: the window is being resized while a fader is moved
- Then: the mixer follows the fader without stutter

## Profiles in the window
The window SHALL show the current profile and let a person switch, save as new, and delete,
without dialogs.

Scenario: Switch profile [manual]
- Given: the profiles `rehearsal` and `show`
- When: `show` is picked
- Then: its mixer address, controller and mappings are in use at once

Scenario: Edits are not lost when switching [manual]
- When: a mapping is edited and another profile is picked a moment later
- Then: switching back shows the edit

Scenario: Save the setup as a new profile [manual]
- When: Save as is clicked, a name is typed and Enter is pressed
- Then: a new profile with the same settings is created and selected

Scenario: Delete a profile [manual]
- When: Delete is clicked and then confirmed
- Then: the profile is gone and another one is selected

The profile controls SHALL offer the bundled controller templates. Choosing a template SHALL
prompt for a profile name and create an editable user profile from its mappings without
replacing the current mixer address or controller selection.

Scenario: Create a user profile from a built-in template [manual]
- Given: the nanoKONTROL2 template is available
- When: it is chosen and saved under a new profile name
- Then: the new profile is selected, contains the template mappings, and can be edited normally

## System tray
When a system tray is available, choosing **Minimize to tray** SHALL hide the window without
stopping the app. Closing the window SHALL exit the app. The tray icon SHALL reopen the window
and offer an explicit Quit action. If the tray is unavailable, the minimize action SHALL be disabled.

Scenario: Minimize button hides the window to the tray [manual]
- Given: the system tray icon is available
- When: Minimize to tray is clicked
- Then: the window hides and the app keeps running

Scenario: Closing the window exits the app [manual]
- Given: the system tray icon is available
- When: the window is closed
- Then: the app exits normally

Scenario: Quitting from the tray exits instead of hiding [manual]
- Given: the app is hidden in the tray
- When: Quit is selected from the tray menu
- Then: the app exits

Scenario: The tray menu resolves open and quit actions
- When: Open or Quit is selected from the tray menu
- Then: the corresponding window action is requested

Scenario: Tray menu actions reach a hidden app
- Given: the window is hidden to the tray
- When: Open or Quit is selected from the tray menu
- Then: the hidden app processes the action and restores the window or exits

Scenario: Open from tray restores the hidden window [manual]
- Given: the app is running in the system tray
- When: Open is selected from the tray menu
- Then: the window becomes visible, unminimized and focused

Scenario: Clicking the tray icon restores the hidden window [manual]
- Given: the app is running in the system tray
- When: the tray icon is clicked
- Then: the window becomes visible, unminimized and focused

Scenario: Right-clicking the tray icon opens its menu without restoring the window
- Given: the app is hidden in the tray
- When: the tray icon is right-clicked and the pointer moves over the menu
- Then: the window stays hidden until Open is selected
