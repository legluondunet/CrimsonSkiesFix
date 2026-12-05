# GitHub Actions run-history cleanup

The [Prune old GitHub Actions runs (preserve latest build)](workflows/prune-action-runs.yml)
workflow deletes **completed GitHub Actions workflow executions**, not merely
the ZIP build artifacts attached to them.

## Preservation and scope

- Always preserve the workflow run containing the **newest unexpired**
  `CrimsonSkiesFix-UNIFIED-X86-TEST-ONLY` artifact from completed successful CI.
  It must be a nonempty ZIP artifact with a valid workflow-run association.
  Artifacts with missing or null workflow-run metadata are not candidates.
- Permanently preserve the official v1.2 build run `47439845656` and
  publication run `47442220883`. Prefer the actual official build artifact
  over redundant builds of its exact release commit.
- Preserve the currently executing cleanup workflow run (which cannot
  safely delete itself).
- Preserve runs associated with open PRs, even if their CI jobs completed. Match the PR association, head commit or branch name; recheck current PRs before deleting a candidate. Malformed PR inventories stop deletion.
- Leave any other queued or running workflow jobs untouched until they are
  completed. They can be cleaned at the next scheduled pass.
- Delete all other **completed** workflow runs (successful, failed, canceled,
  skipped), including their old logs and associated archives.
- Do not change repository source code, `main`, branches, pull requests,
  tags, issues, releases or the preserved build ZIP.

On 17 Nov 2026 the explicitly protected Windows x86 build was artifact
`14343959078` in run `44119944628`, from commit `be4e88da`.
The historical one-shot branch policy is now retired. The current main policy
selects the newest successful build while keeping both official v1.2 runs.
A missing or incomplete inventory stops deletion.

## Execution

- The historical one-shot branch trigger is removed. Apply is restricted to `main` and follows passing policy tests.
- On `main`, the workflow schedules a purge every Sunday at **04:53 UTC**.
- Use **Actions → Prune old GitHub Actions runs → Run workflow** to inspect
  a `dry_run=true` (default) inventory, or `dry_run=false` to apply a
  cleanup manually.
- The deletion job has `actions:write` and read-only `pull-requests:read` permissions to protect active reviews.
- The script inventories all runs before deleting, refuses partial/duplicated
  inventories, handles GitHub rate limits, skips runs that were restarted after inventory, and verifies the protected artifact
  and run again at completion. Progress and exact deletion counts are printed
  in the workflow logs and Job Summary.

**Caution:** deleting workflow runs removes their CI logs and checks from
GitHub Actions history. New builds are unaffected, and each workflow's YAML
file remains in the repository. If there are no valid unified x86 build
artifacts, the job stops instead of deleting the last known working
compilation.
