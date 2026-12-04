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

The previous development head 00dd28b passed Windows x86 and synthetic Wine32 CI (run 46759872548). Real Wine 11.19 tests confirmed embedded artwork, both controller families, automatic selection and menu dismissal. One earlier intermittent Xbox activation problem cleared on reconnect; its cause remains unknown. No change to the selection algorithm in this RC. RC1 6cd75d0 passed 404 runtime and 90 installer tests, Windows x86 and Wine32 CI (46841736933). Owner real-game Wine Log=1 evidence 20261204-221830 confirms flight, throttle and DS4 disconnect/Xbox takeover. Owner reported all checks OK with Log=0, including the requested Alt-Tab. Final manual Windows test waived by owner due to unavailable hardware; no exact RC1 native Windows gameplay claim. Final 1.2.0 build changes version, documentation and notice collection only; final CI remains required.

## Distribution gates

Check the installed dependency and SDL3 notices, source availability, release identity and final archive hash. The official Microsoft updater and game files are not included. Applicable redistribution and legal review remain separate requirements. Do not tag or publish before the final test and maintainer decision.
