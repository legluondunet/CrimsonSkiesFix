# CrimsonSkiesFix 1.2 — draft release notes

**Release candidate; not published.** Stable v1.0 remains available. The 1.2 candidate includes the consolidated five-edition installation work from the unreleased 1.1 branch.

## Changes since v1.0

- Single Windows x86 launcher with automatic installation, verification and repair from five authenticated CD profiles. Version 1.0 discs require the separately supplied official 1.02 updater; 1.02 discs do not.
- Integrated compatibility DLL, native WinMM, no additional proxy DLL required. Preserve saves and settings during repair; no automatic migration of the old layout.
- Borderless desktop-resolution fullscreen, widescreen FOV/HUD, 4:3 menus and movies, FPS limit and focus handling.
- SDL3 3.4.18 support for mapped gamepads, automatic activation, hot-plug, fixed flight mappings and throttle, menu navigation and cinematic skipping. Native input remains available for flight sticks and unsupported devices.
- Localized EN/FR/DE controller diagrams with approved weathered-metal Xbox and PlayStation artwork embedded directly in the launcher.
- Native error dialogs and terminal diagnostics for missing or invalid sources. Separate installer and runtime logs; optional SDL3 selection diagnostics with Log=1.
- One downloadable installer executable, included licenses, exact source/build recipe references and SHA-256 verification.

## Validation

The previous development head 00dd28b passed Windows x86 and synthetic Wine32 CI (run 46759872548). Real Wine 11.19 tests confirmed embedded artwork, both controller families, automatic selection and menu dismissal. One earlier intermittent Xbox activation problem cleared on reconnect; its cause remains unknown. No change to the selection algorithm in this RC. The release candidate still requires its own CI and real-game tests on Windows and Wine with Log=0, flight and throttle, hot-plug and focus changes.

## Distribution gates

Check the installed dependency and SDL3 notices, source availability, release identity and final archive hash. The official Microsoft updater and game files are not included. Applicable redistribution and legal review remain separate requirements. Do not tag or publish before the final test and maintainer decision.
