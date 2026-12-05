# Developer documentation

The public installation and usage instructions are in the [root README](../../README.md). The published 1.2 source is preserved at [v1.2](https://github.com/legluondunet/CrimsonSkiesFix/tree/v1.2). Current development uses the unified runtime and standalone installer only. All build-affecting changes must use a validated pull request. The main branch does not automatically recompile a commit already validated in its PR; use the build workflow manually if a direct rebuild is needed.

## Current maintenance references

- [Build the unified candidate](build-candidate.md) and [current CI recipe](../../.github/workflows/build.yml).
- [Released version 1.2 notes](release-v1.2.md).
- [Distribution review](distribution-review-1.2.md) — technical review, not a legal determination.
- [Post-release maintenance](post-release-1.2.md), [architecture audit](dead-code-audit-1.2.md), [legacy entrypoint retirement](legacy-build-retirement.md), [runtime cleanup](unified-runtime-cleanup.md), [cfg cleanup](unified-runtime-cfg-cleanup.md) and [runtime feature retirement](runtime-feature-retirement.md).
- [Current source layout and diagnostic audit](source-layout-maintenance.md).
- [Installer 1.2 maintenance audit](installer-maintenance-audit.md).
- [Registry FFI and retired process probe](ffi-and-obsolete-probe-audit.md).
- [Retired diagnostics and historical installer tests](retired-installer-diagnostics.md).
- [Installer warning cleanup](installer-warning-cleanup.md).
- [Post-maintenance validation and remaining limitations](post-maintenance-validation.md).
- The standalone smoke executable is compiled by CI only; its CLI entry points are not compiled in the installer. Changes to the embedded root README and LICENSE trigger the same validation as the shared INI.
- The shared INI template is [CrimsonSkiesFix.ini.example](../CrimsonSkiesFix/CrimsonSkiesFix.ini.example). Both the runtime and installer embed it directly; preserve LF line endings and review default changes together.

## Technical background and historical records

Other documents in this directory record earlier experiments, installation research, rendering and input analysis, validation and release preparation. They are retained at their original paths to avoid breaking historic PR and issue links. They may describe discontinued workflows, obsolete feature names or build targets; do not use them as current build instructions. The installer now requires the complete 1.2 configuration and embeds the root README. Old installer README variants remain as historical records. Other historical feature aliases are still used in the installer source and are intentionally not removed in this pass.

No proprietary game content is distributed in these docs or build artifacts.
