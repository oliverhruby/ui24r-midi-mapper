# Headless operation

Run a saved profile with no window, for example on a Raspberry Pi in a rack that starts with the power.

## Windows release command line
Text commands launched from a terminal SHALL attach to that terminal and show their output in
Windows release builds, which otherwise do not create a console window.

Scenario: Windows release CLI prints in the terminal [manual]
- Given: a Windows release executable is started from a terminal
- When: `--help`, `profiles`, or `run` is invoked
- Then: help, profile, or run output is visible in that terminal

## Run command
`ui24r-midi-mapper run [PROFILE]` SHALL run the named profile without opening a window.
Without a name it SHALL use the profile used last, or `default`.

Scenario: Run a saved profile
- Given: a profile with a mixer address and one mapping
- When: it is run
- Then: the run reports the profile and one mapping, then connects to the mixer

Scenario: Omitted profile name uses the last used one
- Given: the last used profile is `stage`
- When: `run` is given no name
- Then: it runs `stage`

## Clear failures
When it cannot run, the command SHALL print one line starting with `error:` on stderr, exit with
status 1 and leave every profile file as it was.

Scenario: Unknown profile
- Given: the profiles `a` and `b`
- When: `run nosuch` is used
- Then: the error names `nosuch` and lists `a, b`

Scenario: Profile without a mixer address
- Given: a profile with no mixer address
- When: it is run
- Then: the error says the profile has no mixer address

Scenario: Damaged profile stops the run
- Given: a profile file that is not valid JSON
- When: it is run
- Then: the command fails and the file is unchanged

## Status lines
The command SHALL print one line when the controller or mixer state changes, and nothing else while it runs.

Scenario: Mixer connection is reported
- When: the mixer accepts the connection
- Then: the line `Mixer: connected` is printed

Scenario: Lost connection is reported once
- Given: a connected mixer
- When: the connection is lost and several retries fail
- Then: `Mixer: connection lost, retrying` is printed once

Scenario: Waiting controller is reported
- Given: a profile for a controller that is not plugged in
- When: it is run
- Then: the line `Controller: waiting for <name>` is printed

Scenario: Profile without mappings warns
- Given: a profile with no mappings
- When: it is run
- Then: a line starting `warning:` says nothing will happen

## Clean stop
The command SHALL stop promptly and successfully on Ctrl-C or a termination signal.

Scenario: Stop request ends the run
- Given: a running profile
- When: a stop is requested
- Then: the run ends with success within a second

## Listing profiles
`ui24r-midi-mapper profiles` SHALL list the saved profiles and mark the last used one with `*`.

Scenario: Profiles command lists names
- Given: the profiles `a` and `b`, with `b` last used
- When: the command runs
- Then: it prints `  a` and `* b`

## Runs as a service
The command SHALL be suitable for a service manager: no prompts, no window, exit status 1 on failure.

Scenario: Starts on boot as a service [manual]
- Given: the example systemd unit from the README
- When: the Raspberry Pi boots
- Then: the mixer follows the controller without anyone logging in
