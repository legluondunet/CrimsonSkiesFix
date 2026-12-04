# Post-release architecture and dead-code audit — 1.2

Baseline main: 1efa5143355a0cb3f08ae6de0073d0e9288a547d. Published tag v1.2 and exact build source 03eeabe3147e8727aad5953d94ad54cd32b821f4 must remain unchanged.

## Scope and evidence

Static review of the complete tracked-path inventory, current CI recipe, Cargo manifests, runtime and installer build scripts, shared lib.rs, installer entry point and selected nested modules. Not a complete per-symbol reachability or linker analysis; no new compilation or source deletion in this audit. File naming alone is not evidence of dead code.

## Active release build

The unified Windows x86 CI compiles runtime-unified with sdl3-probe, which enables unified-fix-dll -> import-alias-bootstrap -> winmm-split-runtime -> winmm-bootstrap. The installer uses sdl3-probe-install -> native-usde-updater -> native-fr-cd -> unified-fix-install -> import-alias-install -> winmm-split-install -> winmm-installer. These feature names describe historical layers, not a set of independently removable features. The current artifacts use the single launcher and fix.dll.

Evidence: .github/workflows/unified-fix-prototype.yml, CrimsonSkiesFix/runtime-unified/Cargo.toml, CrimsonSkiesFix/installer/Cargo.toml.

## Must keep

- runtime-unified and installer (including locked dependencies, build scripts, profiles, INI template and third-party notices).
- src/lib.rs and shared DirectDraw/COM/rendering code, including legacy_ddraw_hooks.rs, com_surface4_forward.rs, d3d3_hooks.rs.
- src/winmm_bootstrap_split.rs: the unified backend is selected through its active feature chain.
- loader-winmm/src/bin/alias_import_launcher.rs: installer path module plus CI synthetic target. alias_import_fixture.rs: CI synthetic target.
- loader-alias/tools/verify_alias_pe.py and test_verify_alias_pe.py: current unified PE validation.
- native_winmm_resolution_text.rs and lighting_default.rs: selected by active feature chain.
- sdl3_input_probe.rs includes sdl3_flight.rs. Keep both; the word probe is historical.
- native_widescreen.rs includes startup_selector.rs, native_widescreen_full.rs, aspect_reference_audit.rs, hud_render_branch_audit.rs and camera_aspect_fix.rs. The last three are selected by winmm-bootstrap.
- assets/controls source inputs and generator, frozen pack and pack verifier. Runtime embeds the pack and verifies its hash at build time.
- Diagnostics that remain reachable through active configuration, including disabled-by-default traces. Do not equate Log=0 with dead code. Config regression tests also deliberately check retired settings.

## Candidate retirement groups, not deletion authorization

| Group | Tracked files | Bytes | Reason / caveat |
|---|---:|---:|---|
| runtime-split | 2 | 1463 | Separate historical runtime manifest and build script |
| runtime-winmm | 10 | 44450 | Standalone historic WinMM crate and tools |
| winmm-prototype | 8 | 18305 | Old standalone crate; its lib.rs is still conditionally included by shared source for non-split WinMM builds |
| loader-alias standalone | 2 | 5060 | Historical standalone alias DLL, excluding the active PE verifier and tests |
| loader-winmm excluding alias_import_launcher.rs and alias_import_fixture.rs | 10 | 27286 | Old standalone loader and split smoke/test tooling; preserve active alias sources |
| old DirectDraw entrypoints | 9 | 113319 | Root crate manifest/lock/build.rs, standalone probes, old local build scripts and old package/export verifiers |

The six disjoint groups total 41 files and 209883 bytes. This is potential checkout simplification, not a measured reduction in Git object storage or Actions storage. Files remain recoverable via release tags and history. The root DirectDraw crate and both local build scripts still describe an old build path, even though no active CI workflow uses it. Rewrite or explicitly retire that path before removal. Installer legacy README files remain conditionally embedded for older features; do not remove independently.

Conditional legacy modules in shared src/lib.rs (ddraw_forward.rs, winmm_bootstrap.rs, winmm_compat.rs and the old prototype inclusion) are not selected in current unified builds, but still belong to alternate supported-by-source build configurations. Remove only after explicitly retiring those entrypoints and checking the full reference graph. Likewise the standalone windowed probe includes shared renderer modules and com_surface4_roundtrip.rs; retain test evidence until alternative coverage is checked.

## Recommended sequence

1. Decide to keep only the current unified release build on main. Keep all release tags, exact source and dependency retention refs.
2. Remove/retire old standalone crate entrypoints and stale local scripts in one coherent maintenance change. Preserve active shared code, CI helpers, test fixtures and license information. Update docs.
3. Review all feature gates and path/includes across every source file, including tests and build tooling; no blanket rename or deletion of WinMM or DirectDraw code. Do not alter the game's compatibility logic in a housekeeping patch.
4. Only then consider simplifying obsolete conditional branches; preserve configuration migration behavior and useful diagnostics. Use compiler dead-code diagnostics plus a full locked Windows x86/Wine32 CI validation of any source change, with one distribution artifact. Do not publish a new release solely for housekeeping.

Limitations: a complete bulk source-reference scan exceeded the connector call limit. This report is an evidence-based first architecture pass, not a certification of every function or candidate file as dead. No production code, build settings, tags or binaries changed by this report.
