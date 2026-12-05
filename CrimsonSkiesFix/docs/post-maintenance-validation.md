# Post-maintenance validation and remaining limitations

Maintenance baseline: 3a34ef1f8ba209216cf714bfedb863663397ebac. The published v1.2 release is unchanged; its source tag points to 03eeabe3147e8727aad5953d94ad54cd32b821f4 and the published CrimsonSkiesFix-1.2.0.zip is 3,792,168 bytes with SHA-256 f69e1355a160fee4d46060bce797e39270a875aa06c32ea536535ceae4669421.

## Last validated software build

- PR #82, commit 9b3814c5d292abd3edd51fcb494b93e108ca33d9, CI run [47485632613](https://github.com/legluondunet/CrimsonSkiesFix/actions/runs/47485632613).
- Windows x86: 405 runtime tests and 90 installer tests passed. Installer emits zero compiler warnings in test and release builds. Package verification, synthetic Wine32 smoke tests and temporary transport removal succeeded.
- One retained maintenance ZIP: artifact 15918621586 (3,792,144 bytes). It is a test-only package, not a new release. Subsequent commits changed maintenance automation and developer documentation only.
- No new real-game test was performed. Synthetic tests do not establish full native Windows gameplay coverage.

## Maintenance automation

The branch cleanup workflow [47486020130](https://github.com/legluondunet/CrimsonSkiesFix/actions/runs/47486020130) passed 16 unit tests and its read-only inventory before deleting five obsolete maintenance branches. The Actions history cleanup workflow [47486020125](https://github.com/legluondunet/CrimsonSkiesFix/actions/runs/47486020125) passed 14 unit tests and deleted seven completed runs, with zero skipped changed attempts and zero errors. The two official release runs 47439845656 and 47442220883 remain protected.

The verified post-cleanup inventory was three branches (main and the two explicitly protected research branches), five Actions runs, three artifacts totalling 11,376,464 bytes, and no open issue or PR. The third artifact, 15916949902, is an old test ZIP with null workflow_run metadata. It is intentionally left to normal GitHub artifact expiration rather than deleting an unassociated object. Counts are a point-in-time observation. Artifact retention expiration remains independent of run preservation.

## Remaining compiler diagnostics

The runtime still reports 73 warnings in the production build and 87 in the unit-test build. The majority are function-item-to-integer conversions in native interop code. Some warnings concern externally specified names, intentionally retained state, or SDL3 paths that are disabled in unit tests but active during gameplay. Do not equate these warnings with dead code. There is no demonstrated gameplay bug attributable to these diagnostics. Avoid blanket warning suppression or a mechanical rewrite of native hooks. Any future ABI or input changes require a separate scoped review and full validation.

The installer still contains historical feature aliases and configuration branches. Their full simplification is not a release requirement; active installation, original-media verification, migration, restoration, and dependency behavior were deliberately left intact. The dead-code audit is not exhaustive per-symbol proof. No source-history rewrite or public release publication was performed.

## Maintenance policy

Use one validated PR build for changes affecting the compiled software, retain one distribution test artifact, and preserve the released source and package. Developer documentation changes alone do not justify another Windows build. Keep useful diagnostics, historical references and the protected research branches. Further cleanup should be driven by demonstrated unused code or concrete maintenance benefit rather than a zero-warning target.
