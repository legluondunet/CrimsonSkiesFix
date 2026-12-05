# Unified runtime cfg cleanup

Baseline 827b46b5c02af9d6fe040dc550a155f2c17fb12d. The unified runtime build script rejects non-unified configurations. Therefore unified-fix-dll, import-alias-bootstrap, winmm-split-runtime and winmm-bootstrap are always true in every supported runtime build. This patch simplifies their use in four modules only, removes inactive legacy logging paths, preserves the active DirectDraw export ABI and all runtime checks, and retains optional SDL3 and test cfgs. No dependency, installer, asset or release changes. Keep feature aliases for remaining modules; no per-symbol dead-code claim.

Validation: full existing locked Windows x86/Wine32 CI with one test artifact; no merge until success. No release publication. The v1.2 tag stays unchanged.
