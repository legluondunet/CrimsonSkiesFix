# Unified runtime cleanup (maintenance)

Baseline: 6fbdef6f3359bfe0a448b8c0793848dbf5a846ee. The retired standalone DirectDraw and WinMM crates no longer have a build entrypoint on main. The unified runtime always enables unified-fix-dll and its existing implied feature chain, with SDL3 enabled in CI. The build script now rejects deliberately non-unified feature combinations rather than allowing obsolete partial builds. The existing supported default and SDL3 configurations are unchanged.

Remove the old module declarations and legacy-only wrapper exports from lib.rs, then retire the five files used by those declarations and the historical DirectDraw export definition. Retain the unified backend, active DirectDraw COM hooks, active export verifier, all runtime authentication and initialization logic, installer sources, dependencies, lockfiles, and all supported configuration behavior. The historical feature aliases remain until a separate complete cfg audit; SDL3 optionality is unchanged. No release or tag changes. Historical files remain in v1.2 and Git history.

Validation gate: existing locked Windows x86 build and tests, exact PE exports, Wine32 synthetic smoke and one retained test artifact before merge. No claim of exhaustive per-symbol dead-code analysis or real-game testing.
