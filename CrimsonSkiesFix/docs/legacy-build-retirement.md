# Retire standalone legacy build entrypoints

Maintenance-only change; release v1.2 remains at 03eeabe3147e8727aad5953d94ad54cd32b821f4. No changes to the runtime or installer production source or Cargo feature graph. The unified runtime and installer are the sole supported build recipe on main. The old standalone DirectDraw, split WinMM and standalone alias build entrypoints are removed from the working tree; retrieve their exact sources and old developer scripts from the immutable v1.2 source tag if needed.

## Retained shared helpers

- winmm-prototype/src/lib.rs remains because the shared src/lib.rs conditionally includes it. Do not remove it independently of the feature graph.
- loader-winmm/src/bin/alias_import_launcher.rs and alias_import_fixture.rs remain at their original paths.
- loader-alias/tools/verify_alias_pe.py and test_verify_alias_pe.py remain active CI dependencies.
- All shared runtime modules, installer sources, profiles, notices, active manifests and lockfiles, controller assets and reproducible generation tools remain untouched.
- The standalone windowed probe and older smoke target are retired with their old build manifest. Their historical code and tests remain accessible at the release tag; this does not assert equivalent replacement coverage for every old probe.

## Retired files (40, 201082 bytes)

- `CrimsonSkiesFix/Cargo.lock`
- `CrimsonSkiesFix/Cargo.toml`
- `CrimsonSkiesFix/build.rs`
- `CrimsonSkiesFix/loader-alias/Cargo.toml`
- `CrimsonSkiesFix/loader-alias/src/lib.rs`
- `CrimsonSkiesFix/loader-winmm/Cargo.toml`
- `CrimsonSkiesFix/loader-winmm/build.rs`
- `CrimsonSkiesFix/loader-winmm/src/bin/split_dllmain_client_smoke.rs`
- `CrimsonSkiesFix/loader-winmm/src/bin/split_loader_smoke.rs`
- `CrimsonSkiesFix/loader-winmm/src/lib.rs`
- `CrimsonSkiesFix/loader-winmm/tests/fixtures/csfix_alias_fixture.rs`
- `CrimsonSkiesFix/loader-winmm/tests/fixtures/dllmain_winmm_client.rs`
- `CrimsonSkiesFix/loader-winmm/tools/test_verify_split_exports.py`
- `CrimsonSkiesFix/loader-winmm/tools/verify_split_exports.py`
- `CrimsonSkiesFix/loader-winmm/winmm_loader_exports.def`
- `CrimsonSkiesFix/runtime-split/Cargo.toml`
- `CrimsonSkiesFix/runtime-split/build.rs`
- `CrimsonSkiesFix/runtime-winmm/Cargo.lock`
- `CrimsonSkiesFix/runtime-winmm/Cargo.toml`
- `CrimsonSkiesFix/runtime-winmm/README.md`
- `CrimsonSkiesFix/runtime-winmm/build.rs`
- `CrimsonSkiesFix/runtime-winmm/src/bin/app_local_winmm_smoke.rs`
- `CrimsonSkiesFix/runtime-winmm/src/winmm_full_exports.def`
- `CrimsonSkiesFix/runtime-winmm/tools/audit_game_winmm_imports.py`
- `CrimsonSkiesFix/runtime-winmm/tools/audit_system_winmm_abi.py`
- `CrimsonSkiesFix/runtime-winmm/tools/test_audit_game_winmm_imports.py`
- `CrimsonSkiesFix/runtime-winmm/tools/verify_runtime_exports.py`
- `CrimsonSkiesFix/src/bin/ddraw_loader_smoke.rs`
- `CrimsonSkiesFix/src/bin/windowed_ddraw_probe.rs`
- `CrimsonSkiesFix/tools/build_linux_windows_x86.sh`
- `CrimsonSkiesFix/tools/build_windows_local.ps1`
- `CrimsonSkiesFix/tools/verify_ddraw_exports.py`
- `CrimsonSkiesFix/tools/verify_release_candidate.py`
- `CrimsonSkiesFix/winmm-prototype/Cargo.lock`
- `CrimsonSkiesFix/winmm-prototype/Cargo.toml`
- `CrimsonSkiesFix/winmm-prototype/README.md`
- `CrimsonSkiesFix/winmm-prototype/build.rs`
- `CrimsonSkiesFix/winmm-prototype/src/bin/winmm_loader_smoke.rs`
- `CrimsonSkiesFix/winmm-prototype/src/winmm_exports.def`
- `CrimsonSkiesFix/winmm-prototype/tools/verify_winmm_exports.py`

## Validation

Run the existing locked Windows x86 and Wine32 CI recipe, retain a single installer artifact and remove temporary transport. Do not merge until successful. No release publication or tag change. This is checkout cleanup, not Git-history rewriting. Further conditional-code or per-symbol removal is a separate task.
