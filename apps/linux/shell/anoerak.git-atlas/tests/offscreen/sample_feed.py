import json, os, sys, time
# ATLAS_SAMPLE_NOW (epoch seconds) pins the clock, so the demo site builds the same feed every time.
now = int(os.environ.get("ATLAS_SAMPLE_NOW") or time.time())
feed = {
  "version": 1, "running": True, "signedIn": True, "login": "mira", "generatedAt": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(now)),
  "needs": {"total": 4, "reviews": 2, "failing": 1, "changesRequested": 1}, "inbox": {"unread": 3, "reviewRequested": 1, "ciFailures": 1},
  "pulls": [
    {"number": 778, "title": "Add a bucket policy check to the deploy job", "repo": "acme/harbor", "url": "https://github.com/acme/harbor/pull/778", "author": "devon-t", "section": "review", "checks": "pending", "review": "none", "updatedAt": "2026-12-23T10:00:00Z"},
    {"number": 771, "title": "Move the retry budget into the client", "repo": "acme/harbor", "url": "https://github.com/acme/harbor/pull/771", "author": "priya", "section": "review", "checks": "success", "review": "none", "updatedAt": "2026-12-23T09:00:00Z"},
    {"number": 421, "title": "Retry budget for the billing client", "repo": "acme/billing", "url": "https://github.com/acme/billing/pull/421", "author": "mira", "section": "mine", "checks": "failure", "review": "changes", "updatedAt": "2026-12-23T08:00:00Z"},
    {"number": 409, "title": "Drop the old export route", "repo": "acme/harbor", "url": "https://github.com/acme/harbor/pull/409", "author": "mira", "section": "mine", "checks": "success", "review": "approved", "updatedAt": "2026-12-22T08:00:00Z"},
  ],
  "threads": [
    {"id": "1", "repo": "acme/harbor", "title": "Add a bucket policy check to the deploy job", "reason": "review_requested", "subjectType": "PullRequest", "unread": True, "updatedAt": "2026-12-23T10:00:00Z", "url": "https://github.com/acme/harbor/pull/778"},
    {"id": "2", "repo": "acme/billing", "title": "Retry budget for the billing client", "reason": "ci_activity", "subjectType": "CheckSuite", "unread": True, "updatedAt": "2026-12-23T09:30:00Z", "url": "https://github.com/acme/billing/pull/421"},
    {"id": "3", "repo": "acme/harbor", "title": "Flaky snapshot test on arm", "reason": "mention", "subjectType": "Issue", "unread": False, "updatedAt": "2026-12-22T09:30:00Z", "url": "https://github.com/acme/harbor/issues/402"},
  ],
  "activities": [
    {"id": "op:harbor", "kind": "operation", "repo": "harbor", "repoPath": "/work/harbor", "title": "Rebase stopped", "subtitle": "retry-budget onto main", "icon": "operation", "count": "1", "tint": "alert", "urgency": 100, "body": {"operation": "rebase", "files": ["src/client.rs"], "step": 2, "total": 5, "branch": "retry-budget", "onto": "main", "stoppedHash": "f05b48d", "stoppedSubject": "Add the retry budget", "reason": "conflict"}},
    {"id": "checks:421", "kind": "checks", "repo": "billing", "title": "Checks running", "subtitle": "#421 Retry budget for the billing client", "icon": "checks", "count": "3/5", "tint": "running", "urgency": 60, "body": {"number": 421, "title": "Retry budget for the billing client", "repo": "acme/billing", "url": "https://github.com/acme/billing/pull/421", "passed": 3, "failed": 1, "pending": 1}},
  ],
  "repos": [
    {"name": "harbor", "path": "/work/harbor", "branch": "retry-budget", "ahead": 2, "behind": 0, "changes": 6, "staged": 2, "headHash": "f05b48d99aa", "headSubject": "Add the retry budget", "fetchedAt": (now - 300) * 1000,
     "operation": "rebase", "step": 2, "total": 5, "conflicts": ["src/client.rs"],
     "files": [
       {"path": "src/client.rs", "group": "conflicted", "status": "U", "additions": 14, "deletions": 3},
       {"path": "src/budget.rs", "group": "staged", "status": "A", "additions": 88, "deletions": 0},
       {"path": "README.md", "group": "staged", "status": "M", "additions": 4, "deletions": 1},
       {"path": "src/retry.rs", "group": "changed", "status": "M", "additions": 21, "deletions": 9},
       {"path": "tests/old_retry.rs", "group": "changed", "status": "D", "additions": 0, "deletions": 40},
       {"path": "notes/budget.md", "group": "untracked", "status": "?"},
     ],
     "commits": [
       {"hash": "f05b48d99aa", "subject": "Add the retry budget", "author": "Mira", "time": now - 3600, "refs": ["retry-budget", "origin/retry-budget"], "column": 0, "color": 0, "merge": False},
       {"hash": "a91c0e1b2c3", "subject": "Split the client into transport and policy", "author": "Mira", "time": now - 86400, "refs": [], "column": 0, "color": 0, "merge": False},
       {"hash": "77de01aa5b2", "subject": "Merge pull request #409 from acme/export-route", "author": "Priya", "time": now - 2 * 86400, "refs": ["main"], "column": 1, "color": 1, "merge": True},
       {"hash": "3c4a9a0d118", "subject": "Drop the old export route", "author": "Priya", "time": now - 3 * 86400, "refs": [], "column": 2, "color": 2, "merge": False},
       {"hash": "09bb77c4e01", "subject": "Bump the arm runners to the new image", "author": "Devon", "time": now - 5 * 86400, "refs": ["v0.8.0"], "column": 1, "color": 1, "merge": False},
     ]},
    {"name": "billing", "path": "/work/billing", "branch": "main", "ahead": 0, "behind": 3, "changes": 0, "staged": 0, "headHash": "5be11c0a9d2", "headSubject": "Cache the plan lookups", "fetchedAt": (now - 60) * 1000, "files": [], "commits": []},
  ],
}
# The lines of a graph with a branch off and a merge back, and the long names of a repository with bots, as a real one has them.
T, I, O = 0, 1, 2
def c(hash, subject, author, ago, refs, column, color, merge, lanes):
    return {"hash": hash, "subject": subject, "author": author, "time": now - ago, "refs": refs, "column": column, "color": color, "merge": merge, "lanes": lanes}
feed["repos"][0]["commits"] = [
    c("70fce41aa01", "Merge branch 'main' into feature/linux/graph-changes-and-settings", "Anorak", 200, ["feature/linux/graph-changes-and-settings", "origin/feature/linux/graph-changes-and-settings", "HEAD"], 0, 0, True, [[O, 0, 0, 0, 0], [O, 0, 1, 1, 0]]),
    c("a5bf5a2b3c4", "Document the shell widget and what was run for it", "Anorak", 240, [], 0, 0, False, [[I, 0, 0, 0, 0], [T, 1, 1, 1, 0], [O, 0, 0, 0, 0]]),
    c("cc127c5d5e6", "Add the Omarchy shell widget with its card, checks and install script", "Anorak", 300, [], 0, 0, False, [[I, 0, 0, 0, 0], [T, 1, 1, 1, 0], [O, 0, 0, 0, 0]]),
    c("d308e14f7a8", "Let the shell start the app through D-Bus", "Anorak", 600, [], 0, 0, False, [[I, 0, 0, 0, 0], [T, 1, 1, 1, 0], [O, 0, 0, 0, 0]]),
    c("5c01d3a9b10", "Bump sass from 1.89.2 to 1.90.0 in /apps/vscode", "dependabot[bot]", 5 * 3600, ["origin/dependabot/npm_and_yarn/apps/vscode/sass-2.2.0", "origin/dependabot/npm_and_yarn/apps/vscode/types/node-26.6.0", "origin/dependabot/npm_and_yarn/apps/vscode/npm-minor-and-patch"], 2, 2, False, [[T, 0, 0, 0, 0], [T, 1, 1, 1, 0], [O, 2, 2, 2, 0]]),
    c("bbcbc36e0f1", "Merge pull request #1 from Anoerak/anorak/chore/internal/repository-ci", "Anørak", 5 * 3600, ["main"], 0, 0, True, [[I, 1, 0, 1, 0], [O, 0, 0, 0, 0], [T, 2, 2, 2, 0]]),
    c("00cde97a1b2", "Pin the time zone of the notification grouping test", "Anorak", 6 * 3600, [], 0, 0, False, [[I, 0, 0, 0, 0], [O, 0, 0, 0, 0]]),
]
json.dump(feed, sys.stdout)
