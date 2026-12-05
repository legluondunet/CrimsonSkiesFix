# Final installer warning cleanup

Baseline 98256daf383bd3180aafaa4e874c0f0ca73071a7. The previous full installer build emitted three warnings: one escaped-newline formatting warning in CLI help and two dead-code warnings for the standalone CI executable's CLI entry points. Remove the ignored blank source line without changing the displayed help. Compile the two CLI wrapper functions and their wrapper-only imports only when the existing standalone fixture is built by CI. Do not change the underlying launch function, authentication, CD support, game files, deployment, or test behavior. Register the cfg name for Cargo's check-cfg validation. Add root README and LICENSE to the PR build path filters because the installer embeds them.

Validation: full locked x86/Wine32 CI, existing 405 runtime and 90 installer tests, package checks, existing synthetic smoke checks and one retained test artifact. The published v1.2 tag and release are unchanged. No real-game retest is implied.
