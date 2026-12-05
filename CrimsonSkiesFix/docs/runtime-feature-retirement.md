# Retire obsolete runtime feature aliases

Baseline 3c23b47716b42b6747ca5759cca770c22883114c. Static review covered all 64 tracked runtime Rust modules. The twelve remaining modules containing fixed historical architecture conditions were simplified to the existing unified behavior. The old runtime feature aliases winmm-bootstrap, winmm-split-runtime and import-alias-bootstrap are removed from the runtime manifest. The default unified build and explicit SDL3 build remain supported. Installer features are intentionally unchanged.

Preserve runtime behavior, active guards, native/Wine distinctions, default lighting and configuration migration, game and DLL paths, and optional logging. Replace the old standalone log-routing test with a unified-path regression including rejection of legacy layout and a directory masquerading as the launcher. No changes to lockfiles, dependencies, assets, public tag, game data or publication.

Validation: existing full locked Windows x86 and Wine32 CI before merge, one distribution test artifact; no new public release. The static feature audit is not proof of every per-symbol diagnostic being unreachable.
