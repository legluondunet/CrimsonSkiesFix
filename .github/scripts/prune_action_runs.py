#!/usr/bin/env python3
"""Prune completed GitHub Actions workflow runs; keep the latest usable x86 build.

This removes workflow-run history (not merely the associated artifacts).
No changes to source, PRs, releases, tags or branches.
"""
import argparse
import json
import os
import sys
import time
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen
import unittest

REPO = "legluondunet/CrimsonSkiesFix"
BUILD_NAME = "CrimsonSkiesFix-UNIFIED-X86-TEST-ONLY"
ORIGINAL_PROTECTED_ARTIFACT = 14343959078
ORIGINAL_PROTECTED_RUN = 44119944628
RELEASE_BUILD_COMMIT = "03eeabe3147e8727aad5953d94ad54cd32b821f4"
RELEASE_BUILD_ARTIFACT = 15897086157
RELEASE_BUILD_RUN = 47439845656
RELEASE_PUBLISH_RUN = 47442220883
RELEASE_PROTECTED_RUNS = frozenset({RELEASE_BUILD_RUN, RELEASE_PUBLISH_RUN})

def choose_build(artifacts, successful_run_ids=None):
    """Choose a nonempty, associated candidate; production calls require successful CI."""
    matches = [
        a for a in artifacts
        if a.get("name") == BUILD_NAME
        and not a.get("expired", True)
        and isinstance(a.get("workflow_run"), dict)
        and a["workflow_run"].get("id")
        and (successful_run_ids is None or a["workflow_run"]["id"] in successful_run_ids)
        and int(a.get("size_in_bytes") or 0) > 0
    ]
    if not matches:
        return None
    latest = max(matches, key=lambda a: (a.get("created_at", ""), a["id"]))
    # Prefer the actual released archive over a redundant rebuild of its commit.
    if latest.get("workflow_run", {}).get("head_sha") == RELEASE_BUILD_COMMIT:
        official = next((a for a in matches if a["id"] == RELEASE_BUILD_ARTIFACT
                         and a["workflow_run"]["id"] == RELEASE_BUILD_RUN
                         and a["workflow_run"].get("head_sha") == RELEASE_BUILD_COMMIT), None)
        if official is not None:
            return official
    return latest

def deletion_targets(runs, protected_run_ids):
    """Only completed, non-protected workflow runs are deletable."""
    return [
        run for run in runs
        if run.get("status") == "completed" and
        run["id"] not in protected_run_ids
    ]

def open_pr_identities(prs):
    """Treat missing head identity as an unsafe inventory, not as a closed PR."""
    numbers, branches, shas = set(), set(), set()
    for pr in prs:
        if not isinstance(pr, dict) or pr.get("state") != "open":
            raise RuntimeError("Unexpected PR inventory entry; no deletion")
        number = pr.get("number")
        head = pr.get("head") or {}
        branch, sha = head.get("ref"), head.get("sha")
        if (type(number) is not int or number <= 0 or number in numbers
                or not isinstance(branch, str) or not branch
                or not isinstance(sha, str) or len(sha) != 40
                or any(c not in "0123456789abcdef" for c in sha.lower())):
            raise RuntimeError("Missing or duplicate open PR identity; no deletion")
        numbers.add(number)
        branches.add(branch)
        shas.add(sha.lower())
    return numbers, branches, shas

def belongs_to_open_pr(run, identities):
    """PR association can be absent in Actions metadata; match SHA/ref as well."""
    numbers, branches, shas = identities
    if not numbers:
        return False
    links = run.get("pull_requests") or []
    if not isinstance(links, list) or any(not isinstance(link, dict) for link in links):
        return True
    if any(link.get("number") in numbers for link in links):
        return True
    branch = run.get("head_branch")
    sha = run.get("head_sha")
    if branch in branches or (isinstance(sha, str) and sha.lower() in shas):
        return True
    # Incomplete PR-run metadata is ambiguous. Never delete on that basis.
    return run.get("event") in ("pull_request", "pull_request_target") and (
        not isinstance(branch, str) or not branch or not isinstance(sha, str) or not sha)

def same_completed_attempt(snapshot, current):
    """Do not delete a run that was re-run after the inventory snapshot."""
    return (snapshot.get("id") == current.get("id")
            and snapshot.get("status") == current.get("status") == "completed"
            and type(snapshot.get("run_attempt")) is int
            and snapshot["run_attempt"] > 0
            and snapshot["run_attempt"] == current.get("run_attempt"))

def complete_inventory(items, expected_count):
    ids = [item["id"] for item in items]
    return expected_count >= 0 and len(ids) == len(set(ids)) and len(ids) >= expected_count

def valid_inventory(runs, expected_count, protected):
    return complete_inventory(runs, expected_count) and any(r["id"] == protected for r in runs)

class GitHub:
    def __init__(self, token):
        self.token = token
    def call(self, method, endpoint, max_attempts=14):
        url = f"https://api.github.com/repos/{REPO}{endpoint}"
        headers = {
            "Authorization": f"Bearer {self.token}",
            "Accept": "application/vnd.github+json",
            "X-GitHub-Api-Version": "2022-11-28",
            "User-Agent": "CrimsonSkiesFix-actions-run-cleanup",
        }
        for attempt in range(max_attempts):
            try:
                with urlopen(Request(url, headers=headers, method=method),
                             timeout=80) as response:
                    body = response.read()
                    return json.loads(body) if body else None
            except HTTPError as exc:
                raw = exc.read().decode("utf-8", errors="replace")
                if method == "DELETE" and exc.code == 404:
                    # Another cleanup could have removed this run.
                    return None
                remaining = exc.headers.get("X-RateLimit-Remaining")
                reset = int(exc.headers.get("X-RateLimit-Reset", 0) or 0)
                retry_after = int(exc.headers.get("Retry-After", 0) or 0)
                limited = exc.code in (403, 429) and (
                    remaining == "0" or retry_after or "rate limit" in raw.lower()
                )
                if limited:
                    delay = max(retry_after, max(reset - int(time.time()) + 3, 0), 45)
                    delay = min(delay, 3700)
                    print(f"RATE_LIMIT: {method} {endpoint}, sleeping {delay}s", flush=True)
                    time.sleep(delay)
                    continue
                if exc.code in (500, 502, 503, 504):
                    delay = min(2 ** attempt, 75)
                    time.sleep(delay)
                    continue
                raise RuntimeError(f"{method} {endpoint}: HTTP {exc.code} {raw[:300]}") from exc
            except (URLError, TimeoutError) as exc:
                time.sleep(min(2 ** attempt, 75))
                continue
        raise RuntimeError(f"API request retry limit reached: {method} {endpoint}")

    def open_prs(self):
        items = []
        for page in range(1, 101):
            batch = self.call("GET", f"/pulls?state=open&per_page=100&page={page}")
            if not isinstance(batch, list):
                raise RuntimeError("Malformed open PR inventory; no deletion")
            items.extend(batch)
            if len(batch) < 100:
                return open_pr_identities(items)
        raise RuntimeError("Open PR pagination safety stop; no deletion")

    def list_all(self, resource):
        items = []
        total = None
        for page in range(1, 151):
            response = self.call("GET", f"{resource}?per_page=100&page={page}")
            if not isinstance(response, dict):
                raise RuntimeError(f"Malformed GitHub response at {resource}: {page}")
            key = "workflow_runs" if resource == "/actions/runs" else "artifacts"
            if total is None:
                total = int(response.get("total_count", -1))
            batch = response.get(key)
            if not isinstance(batch, list):
                raise RuntimeError(f"Missing {key} at page {page}")
            items.extend(batch)
            if len(batch) < 100:
                return items, total
        raise RuntimeError(f"Pagination safety stop for {resource}: no runs deleted")

def summary(lines):
    message = "\n".join(lines)
    print(message, flush=True)
    destination = os.getenv("GITHUB_STEP_SUMMARY")
    if destination:
        with open(destination, "a", encoding="utf-8") as f:
            f.write(message + "\n")

def prune(apply):
    if os.getenv("GITHUB_REPOSITORY") != REPO:
        raise RuntimeError("Repository identity mismatch")
    token = os.getenv("GH_TOKEN")
    if not token:
        raise RuntimeError("GitHub Actions token required")
    this_id = int(os.getenv("GITHUB_RUN_ID", 0))
    if not this_id:
        raise RuntimeError("This workflow run ID is unknown")
    if apply:
        if os.getenv("ALLOW_RUN_DELETION") != "YES":
            raise RuntimeError("Explicit workflow authorization missing")
        if os.getenv("GITHUB_REF") != "refs/heads/main":
            raise RuntimeError("Deletion is only permitted from main")

    api = GitHub(token)
    artifact_list, artifact_total = api.list_all("/actions/artifacts")
    if not complete_inventory(artifact_list, artifact_total):
        raise RuntimeError("Incomplete/duplicated artifact inventory; no deletion")
    all_runs, total = api.list_all("/actions/runs")
    if not valid_inventory(all_runs, total, this_id):
        raise RuntimeError("Incomplete/duplicated run inventory or missing cleanup run; no deletion")
    successful_run_ids = {run["id"] for run in all_runs
                          if run.get("status") == "completed" and run.get("conclusion") == "success"}
    protected_artifact = choose_build(artifact_list, successful_run_ids)
    if protected_artifact is None:
        raise RuntimeError("No unexpired unified Windows x86 build from successful CI to preserve; no deletion")
    build_run_id = int(protected_artifact["workflow_run"]["id"])

    if not valid_inventory(all_runs, total, build_run_id):
        raise RuntimeError("Incomplete/duplicated run inventory or missing build run; no deletion")
    indexed = {run["id"]: run for run in all_runs}
    for release_run_id in RELEASE_PROTECTED_RUNS:
        run = indexed.get(release_run_id)
        if not run or run.get("status") != "completed" or run.get("conclusion") != "success":
            raise RuntimeError(f"Missing successful official release run {release_run_id}; no deletion")
    identities = api.open_prs()
    review_ids = {run["id"] for run in all_runs if belongs_to_open_pr(run, identities)}
    protected_ids = {build_run_id, this_id} | RELEASE_PROTECTED_RUNS | review_ids
    targets = deletion_targets(all_runs, protected_ids)
    active_count = sum(r.get("status") != "completed" for r in all_runs)
    lines = [
        "## GitHub Actions run-history cleanup",
        f"- Mode: **{'DELETE' if apply else 'DRY RUN'}**",
        f"- Workflow runs inventoried: **{len(all_runs)}**",
        f"- Old completed runs eligible for deletion: **{len(targets)}**",
        f"- Still-active runs skipped: **{active_count}**",
        f"- Runs associated with open PRs preserved: **{len(review_ids)}**",
        f"- Protected build artifact: \u0060{protected_artifact['id']}\u0060, "
        f"run \u0060{build_run_id}\u0060 (\u0060{BUILD_NAME}\u0060)",
        f"- Current cleanup run: \u0060{this_id}\u0060 (cannot delete itself)",
        f"- Permanently protected release 1.2 build/publication runs: {RELEASE_BUILD_RUN}, {RELEASE_PUBLISH_RUN}",
        "",
    ]
    if not apply:
        summary(lines + ["**Dry run complete. Zero workflow runs deleted.**"])
        return
    summary(lines + ["Deletion started; progress is recorded in the run log."])

    deleted = 0
    skipped = []
    failed = []
    for index, run in enumerate(targets, start=1):
        try:
            current = api.call("GET", f"/actions/runs/{run['id']}")
            if not isinstance(current, dict) or not same_completed_attempt(run, current):
                skipped.append(run["id"])
                print(f"RUN_CLEANUP_SKIP run={run['id']}: no longer the same completed attempt", flush=True)
                continue
            if belongs_to_open_pr(current, api.open_prs()):
                skipped.append(run["id"])
                print(f"RUN_CLEANUP_SKIP run={run['id']}: associated with an open PR", flush=True)
                continue
            api.call("DELETE", f"/actions/runs/{run['id']}")
            deleted += 1
            if deleted % 100 == 0:
                print(f"RUN_CLEANUP_PROGRESS deleted={deleted}/{len(targets)} "
                      f"last={run['id']}", flush=True)
            time.sleep(0.08)
        except Exception as exc:
            failed.append((run["id"], str(exc)))
            print(f"RUN_CLEANUP_FAILURE run={run['id']}: {exc}", flush=True)
            if len(failed) >= 25:
                print("RUN_CLEANUP_STOP: too many failures", flush=True)
                break

    # Recheck the most important guarantee before reporting success.
    kept_artifact = api.call("GET", f"/actions/artifacts/{protected_artifact['id']}")
    if kept_artifact is None or kept_artifact.get("expired"):
        raise RuntimeError("Protected compilation could not be verified after cleanup")
    if not isinstance(kept_artifact.get("workflow_run"), dict) or kept_artifact["workflow_run"].get("id") != build_run_id:
        raise RuntimeError("Protected build's workflow-run identity changed")
    api.call("GET", f"/actions/runs/{build_run_id}")
    for release_run_id in RELEASE_PROTECTED_RUNS:
        api.call("GET", f"/actions/runs/{release_run_id}")

    final = [
        "## GitHub Actions cleanup result",
        f"- Deleted runs: **{deleted}**",
        f"- Changed attempts or open-PR runs skipped: **{len(skipped)}**",
        f"- Errors: **{len(failed)}**",
        f"- Protected build run preserved: \u0060{build_run_id}\u0060",
        f"- Protected build artifact preserved: \u0060{protected_artifact['id']}\u0060",
    ]
    if failed:
        final.append("Failures (first 25): " +
                     ", ".join(f"{item}: {reason}" for item, reason in failed[:25]))
    summary(final)
    print(f"RUN_CLEANUP_RESULT deleted={deleted} failed={len(failed)} "
          f"protected_run={build_run_id} protected_artifact={protected_artifact['id']}",
          flush=True)
    if failed:
        sys.exit(1)

class UnitTests(unittest.TestCase):
    def setUp(self):
        self.last = {"id": ORIGINAL_PROTECTED_ARTIFACT,
                     "name": BUILD_NAME, "expired": False,
                     "size_in_bytes": 739449,
                     "created_at": "2026-11-17T15:57:52Z",
                     "workflow_run": {"id": ORIGINAL_PROTECTED_RUN}}
    def test_open_pr_association_preserves_review_runs_without_explicit_links(self):
        sha = "a" * 40
        ids = open_pr_identities([{"state": "open", "number": 83,
                                  "head": {"ref": "maintenance/review", "sha": sha}}])
        self.assertTrue(belongs_to_open_pr({"head_branch": "maintenance/review",
                                           "head_sha": "b" * 40, "pull_requests": []}, ids))
        self.assertTrue(belongs_to_open_pr({"head_sha": sha, "head_branch": "other"}, ids))
        self.assertTrue(belongs_to_open_pr({"pull_requests": [{"number": 83}]}, ids))
        self.assertTrue(belongs_to_open_pr({"event": "pull_request"}, ids))
        self.assertFalse(belongs_to_open_pr({"head_branch": "old", "head_sha": "c" * 40,
                                            "event": "pull_request"}, ids))
        self.assertFalse(belongs_to_open_pr({"event": "pull_request"}, open_pr_identities([])))
    def test_open_pr_inventory_rejects_missing_or_duplicate_identity(self):
        pr = {"state": "open", "number": 83, "head": {"ref": "review", "sha": "a" * 40}}
        for items in ([pr, pr], [dict(pr, state="closed")], [dict(pr, head={})]):
            with self.assertRaises(RuntimeError):
                open_pr_identities(items)
    def test_recheck_refuses_rerun_or_incomplete_metadata(self):
        snapshot = {"id": 10, "status": "completed", "run_attempt": 1}
        self.assertTrue(same_completed_attempt(snapshot, dict(snapshot)))
        self.assertFalse(same_completed_attempt(snapshot, dict(snapshot, status="queued")))
        self.assertFalse(same_completed_attempt(snapshot, dict(snapshot, run_attempt=2)))
        self.assertFalse(same_completed_attempt(snapshot, {"id": 10, "status": "completed"}))
        self.assertFalse(same_completed_attempt(snapshot, dict(snapshot, id=11)))
    def test_protects_latest_unified_build(self):
        old = dict(self.last, id=1, created_at="2026-10-01T00:00:00Z")
        self.assertEqual(choose_build([old, self.last])["id"], self.last["id"])
    def test_skips_smoke_and_expired(self):
        smoke = dict(self.last, id=10, name="CrimsonSkiesFix-UNIFIED-SYNTHETIC-WINE-SMOKE")
        expired = dict(self.last, id=20, expired=True)
        self.assertEqual(choose_build([smoke, expired, self.last])["id"], self.last["id"])
    def test_null_or_missing_workflow_run_is_ignored(self):
        null = dict(self.last, id=99, workflow_run=None, created_at="2026-12-10")
        missing = dict(self.last, id=100)
        missing.pop("workflow_run")
        malformed = dict(self.last, id=101, workflow_run="invalid")
        self.assertIsNone(choose_build([null, missing, malformed]))
        self.assertEqual(choose_build([null, missing, malformed, self.last])["id"], self.last["id"])
    def test_only_successful_completed_build_can_be_selected(self):
        newer = dict(self.last, id=99, created_at="2026-12-10", workflow_run={"id": 123})
        self.assertEqual(choose_build([self.last, newer], {ORIGINAL_PROTECTED_RUN})["id"], self.last["id"])
        self.assertIsNone(choose_build([newer], set()))
    def test_artifact_inventory_must_be_complete_and_unique(self):
        self.assertFalse(complete_inventory([{"id": 1}], 2))
        self.assertFalse(complete_inventory([{"id": 1}, {"id": 1}], 2))
        self.assertFalse(complete_inventory([], -1))
        self.assertTrue(complete_inventory([{"id": 1}, {"id": 2}], 2))
    def test_missing_protected_build_blocks_prune(self):
        self.assertIsNone(choose_build([]))
    def test_protected_run_excluded(self):
        runs = [{"id": ORIGINAL_PROTECTED_RUN, "status": "completed"},
                {"id": 2, "status": "completed"}]
        self.assertEqual([r["id"] for r in deletion_targets(runs, {ORIGINAL_PROTECTED_RUN})], [2])
    def test_current_or_active_run_not_deleted(self):
        runs = [{"id": 9, "status": "in_progress"}, {"id": 8, "status": "queued"},
                {"id": 7, "status": "completed"}]
        self.assertEqual(deletion_targets(runs, {7}), [])
    def test_inventory_must_be_complete(self):
        runs = [{"id": 10}, {"id": 11}]
        self.assertFalse(valid_inventory(runs, 3, 10))
        self.assertFalse(valid_inventory(runs, 2, 50))
        self.assertTrue(valid_inventory(runs, 2, 10))
    def test_duplicate_inventory_blocked(self):
        self.assertFalse(valid_inventory([{"id":1},{"id":1}], 2, 1))
    def test_release_archive_preferred_to_duplicate_rebuild(self):
        official = dict(self.last, id=RELEASE_BUILD_ARTIFACT,
                        workflow_run={"id": RELEASE_BUILD_RUN, "head_sha": RELEASE_BUILD_COMMIT})
        duplicate = dict(official, id=99999999999, created_at="2026-12-05T00:00:00Z",
                         workflow_run={"id": 99, "head_sha": RELEASE_BUILD_COMMIT})
        self.assertEqual(choose_build([official, duplicate])["id"], RELEASE_BUILD_ARTIFACT)
        newer = dict(duplicate, id=999999999999, workflow_run={"id": 100, "head_sha": "different"})
        self.assertEqual(choose_build([official, duplicate, newer])["id"], newer["id"])
    def test_release_runs_never_deleted(self):
        runs = [{"id": n, "status": "completed"} for n in
                (RELEASE_BUILD_RUN, RELEASE_PUBLISH_RUN, 99)]
        self.assertEqual([r["id"] for r in deletion_targets(runs, RELEASE_PROTECTED_RUNS)], [99])
    def test_newer_build_wins(self):
        future = dict(self.last, id=99999, created_at="2026-12-10T08:10:00Z")
        self.assertEqual(choose_build([self.last, future])["id"], 99999)

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--dry-run", action="store_true")
    group.add_argument("--apply", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        output = unittest.main(argv=[sys.argv[0]], exit=False).result
        sys.exit(0 if output.wasSuccessful() else 1)
    prune(args.apply)
