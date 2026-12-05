# Retired installer diagnostics

Baseline 89aa10b9a6c059aeec8345ae9f08841ee98023b8. The public CLI no longer exposes the old short-name audit commands. The compiler confirms the two audit entry points and their report formatter are unused. Remove those three functions from the installer, retaining test-only reference traversal, candidate selection and chapter-count fixtures. Do not modify the active CAB expansion, canonical filename mappings, manifest checks or original-media verification.

The supported installer requires the full 1.2 feature chain. Remove six tests that exclusively compiled for the discontinued standalone WinMM architecture. Keep and clarify the active unified-layout test, including preservation of logs, absence of legacy DLLs and separation of documentation. The former tests and diagnostics are available from the published v1.2 source and the baseline commit.

Use the existing fixed 1.2 names game.rebuilding and game.previous for staging directories and the existing GAME_FOLDER constant in relevant test fixtures. All active transactional behavior is unchanged. No alteration to executable validation, game launch, updater handling or dependency versions. The remaining feature aliases around install/verification/migration are deliberately outside this patch.

Validation gate: 405 runtime tests, 90 installer tests and existing x86/Wine32 CI. No publication or tag change. No real-game retest is implied.
