# Source layout maintenance and diagnostic audit

Baseline 6c08a6e48fead5fb9d9a24a6608bf23e6207ff50. The old loader directories contained four live files after the previous retirement. Move all four by exact Git blob identity:

- `CrimsonSkiesFix/loader-winmm/src/bin/alias_import_launcher.rs` → `CrimsonSkiesFix/installer/src/alias_import_launcher.rs`
- `CrimsonSkiesFix/loader-winmm/src/bin/alias_import_fixture.rs` → `CrimsonSkiesFix/installer/tests/fixtures/alias_import_fixture.rs`
- `CrimsonSkiesFix/loader-alias/tools/verify_alias_pe.py` → `CrimsonSkiesFix/tools/verify_alias_pe.py`
- `CrimsonSkiesFix/loader-alias/tools/test_verify_alias_pe.py` → `CrimsonSkiesFix/tools/test_verify_alias_pe.py`

Update the installer module declaration, CI paths, and generated BuildRecipe reference. Rename the maintained workflow to build.yml and its display name to Build and validate CrimsonSkiesFix (x86). Its test-only artifact name remains unchanged for existing cleanup automation. The original published archive, tag and exact source recipe stay unchanged.

## Dead code

The complete runtime source inventory (64 modules) was searched for com_surface4_roundtrip and real_ddraw. The standalone round-trip prototype was not referenced; its earlier probe was retired in PR 73 and the 2026-11-04 code audit documents its removal from the main module graph. Remove the orphan file and uncalled real_ddraw helper. Keep active DirectDraw provider resolution unchanged. Preserve historical tests in the v1.2 source tag.

## Diagnostic classification

Keep opt-in runtime diagnostics (system/hardware inventory, surface usage, bounded Blt crash trace, frame time trace, HUD/operand audits). Their disabled-by-default status does not establish dead code. Retain the cursor, DirectInput, ROFFILE and GOS modules: source review confirms their repair, routing, lighting or menu roles are not limited to Log=1. Preserve all INI parsing and migration tests. Do not remove diagnostics without a demonstrated redundant implementation or a deliberate support policy.

The installer still contains historical feature variants. Its three main feature-conditioned modules require a separate scope review; no behavior or dependencies are altered here. Historical documents remain in place and are indexed instead of relocated so existing links continue to work.

Validation gate: one locked Windows x86 and synthetic Wine32 run, exact exports, one test package. No new public release.
