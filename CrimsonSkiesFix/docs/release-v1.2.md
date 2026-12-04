# CrimsonSkiesFix 1.2.0

Modern compatibility patch and standalone launcher for the original Crimson Skies (2000) PC game.

## What's new since v1.0

- Consolidated installer and compatibility runtime for five supported original CD editions.
- Automatic installation, verification and repair from supported original media; earlier CD editions require the official Microsoft 1.02 update supplied separately.
- SDL3 3.4.18 gamepad support: automatic device selection, hot-plug, menu navigation, fixed flight controls and cinematic skipping. Native input remains available for flight sticks and unmapped devices.
- Localized Xbox and PlayStation controller diagrams integrated with the original menu design.
- Borderless fullscreen, widescreen 3D with adapted FOV/HUD, original 4:3 menus and movies, optional 4:3 gameplay and FPS limiting.
- Improved focus handling, Wine compatibility and installer diagnostics.

## Installation

Download **CrimsonSkiesFix-1.2.0.zip**, extract it to a new writable directory and follow the [installation instructions](https://github.com/legluondunet/CrimsonSkiesFix/blob/03eeabe3147e8727aad5953d94ad54cd32b821f4/README.md). Place the required original CD image and, for earlier editions, the official 1.02 updater next to CrimsonSkiesFix.exe. No game files or proprietary updater are distributed. Existing v1.0 installations are not automatically migrated.

## Validation

Final automated tests: 404 runtime and 90 installer tests passed on Windows x86, plus synthetic Wine32 smoke tests. Real-game RC1 tests under Wine 11.19 with logging enabled and disabled were accepted. Final manual native Windows testing was waived because hardware was unavailable. The final build only changes version, documentation and notice collection relative to RC1. Not all devices, systems or multiplayer modes have been tested.

## Source and licenses

The included README was frozen before publication; this release supersedes its pending-publication status. The ZIP is the exact final CI artifact, not a rebuild.

- [Exact source and build scripts](https://github.com/legluondunet/CrimsonSkiesFix/tree/03eeabe3147e8727aad5953d94ad54cd32b821f4)
- [Build instructions](https://github.com/legluondunet/CrimsonSkiesFix/blob/03eeabe3147e8727aad5953d94ad54cd32b821f4/CrimsonSkiesFix/docs/build-candidate.md)
- [Pinned Git dependency source](https://github.com/legluondunet/unsafedisk/tree/a869653e85f3786fdb82f9f9856d7b14bd25d585)
- [SDL3 source](https://github.com/libsdl-org/SDL/tree/release-3.4.18)
- [Final CI run](https://github.com/legluondunet/CrimsonSkiesFix/actions/runs/47439845656)

The archive contains LICENSE, SDL3-LICENSE.txt, THIRD-PARTY-NOTICES.txt and SOURCE-INFO.txt. The locked Cargo manifests identify the exact registry dependencies. The technical notice review is not a legal determination.

ZIP SHA-256: `f69e1355a160fee4d46060bce797e39270a875aa06c32ea536535ceae4669421`

EXE SHA-256: `801a45a2e267ff0fde0b7614aef332b3430bc405fd8101553686ef06b2cae2e0`

Developed by legluondunet with ChatGPT (OpenAI).
