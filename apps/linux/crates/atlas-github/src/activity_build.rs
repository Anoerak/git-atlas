//! The six activities from what the app holds, ported from the macOS Kit (`operation-activity.swift`, `checks-activity.swift`,
//! `push-processes.swift`). Pure: the same inputs give the same activities.

use atlas_core::operation::OperationKind;
use atlas_core::rebase_progress::RebaseReason;
use atlas_core::status::ParsedStatus;
use atlas_core::text::{n_, tl};
use atlas_core::tlf;

use crate::activity::{Activity, Body, ChecksBody, Kind, OperationBody, PullBody, PushBody, Tint};
use crate::notice_plan::short_repo;
use crate::pull_detail::PullRequestDetail;
use crate::pull_request::{ChecksState, PullRequest};
use crate::remote_process::{RemoteProcess, Verb};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Standing {
    Failed,
    WaitingForEdit,
    Ready,
    Stopped,
}

fn operation_title(kind: OperationKind, standing: Standing) -> String {
    use OperationKind::{CherryPick, Merge, Rebase, Revert};
    match (kind, standing) {
        (Rebase, Standing::Failed) => tl("Rebase failed"),
        (Rebase, Standing::WaitingForEdit) => tl("Rebase waiting for an edit"),
        (Rebase, Standing::Ready) => tl("Rebase ready to continue"),
        (Rebase, Standing::Stopped) => tl("Rebase stopped"),
        (Merge, Standing::Ready) => tl("Merge ready to continue"),
        (Merge, _) => tl("Merge stopped"),
        (CherryPick, Standing::Ready) => tl("Cherry-pick ready to continue"),
        (CherryPick, _) => tl("Cherry-pick stopped"),
        (Revert, Standing::Ready) => tl("Revert ready to continue"),
        (Revert, _) => tl("Revert stopped"),
    }
}

/// A rebase, merge, cherry-pick or revert that git has stopped. It lasts until the operation is finished, whatever the files say.
pub fn operation_activity(repo_name: &str, repo_path: &str, status: &ParsedStatus) -> Option<Activity> {
    let kind = status.operation?;
    let files: Vec<String> = status.conflicted.iter().map(|file| file.path.clone()).collect();
    let rebase = status.rebase.as_ref();
    let stopped = match rebase.map(|rebase| rebase.reason) {
        Some(RebaseReason::Failed) => Standing::Failed,
        Some(RebaseReason::Edit) => Standing::WaitingForEdit,
        _ if files.is_empty() => Standing::Ready,
        _ => Standing::Stopped,
    };
    // During a rebase HEAD is detached; the branch being rebased is in git's own state files.
    let branch = status.branch.clone().or_else(|| rebase.and_then(|rebase| rebase.branch.clone()));
    let onto = rebase.map(|rebase| rebase.onto.clone()).filter(|onto| !onto.is_empty());
    let subtitle = match (kind, &branch, &onto) {
        (OperationKind::Rebase, Some(branch), Some(onto)) => tlf!("{branch} onto {onto}", branch = branch, onto = onto),
        _ => branch.clone().unwrap_or_else(|| tl("detached HEAD")),
    };
    let body = OperationBody {
        kind,
        step: rebase.map(|rebase| rebase.step),
        total: rebase.map(|rebase| rebase.total),
        branch,
        onto,
        stopped_hash: rebase.and_then(|rebase| rebase.stopped_hash.clone()),
        stopped_subject: rebase.map(|rebase| rebase.stopped_subject.clone()).filter(|subject| !subject.is_empty()),
        files: files.clone(),
        reason: rebase.map(|rebase| rebase.reason),
    };
    Some(Activity {
        id: format!("operation:{repo_path}"),
        kind: Kind::Operation,
        repo_name: repo_name.to_string(),
        repo_path: Some(repo_path.to_string()),
        title: operation_title(kind, stopped),
        subtitle,
        icon: "operation",
        count: (!files.is_empty()).then(|| files.len().to_string()),
        tint: if files.is_empty() { Tint::Running } else { Tint::Alert },
        urgency: 100,
        lasts: None,
        until_ms: None,
        body: Body::Operation(body),
    })
}

/// Checks that are still running on a pull request of yours.
pub fn checks_activity(pr: &PullRequest) -> Option<Activity> {
    if pr.checks != ChecksState::Pending {
        return None;
    }
    let counts = pr.check_counts;
    let failed = counts.is_some_and(|counts| counts.failed > 0);
    Some(Activity {
        id: format!("checks:{}", pr.url),
        kind: Kind::Checks,
        repo_name: short_repo(&pr.repo).to_string(),
        repo_path: None,
        title: if failed { tl("Checks failing") } else { tl("Checks running") },
        subtitle: format!("#{} {}", pr.number, pr.title),
        icon: "checks",
        count: counts.map(|counts| {
            format!("{}/{}", counts.passed + counts.failed, counts.passed + counts.failed + counts.pending)
        }),
        tint: if failed { Tint::Alert } else { Tint::Running },
        urgency: if failed { 70 } else { 60 },
        lasts: None,
        until_ms: None,
        body: Body::Checks(ChecksBody {
            number: pr.number,
            title: pr.title.clone(),
            repo: pr.repo.clone(),
            url: pr.url.clone(),
            counts,
        }),
    })
}

/// Every check of a pull request of his has passed: a tick and a short message, for 5 seconds.
pub fn checks_passed_activity(pr: &PullRequest) -> Activity {
    let counts = pr.check_counts;
    Activity {
        id: format!("checks-passed:{}", pr.url),
        kind: Kind::Checks,
        repo_name: short_repo(&pr.repo).to_string(),
        repo_path: None,
        title: tl("Checks passed"),
        subtitle: format!("#{} {}", pr.number, pr.title),
        icon: "passed",
        count: counts.filter(|counts| counts.passed > 0).map(|counts| format!("{0}/{0}", counts.passed)),
        tint: Tint::Success,
        // Above the checks that were running and the push, below a stopped operation: the success is what he is waiting to see.
        urgency: 80,
        lasts: Some(5),
        until_ms: None,
        body: Body::Checks(ChecksBody {
            number: pr.number,
            title: pr.title.clone(),
            repo: pr.repo.clone(),
            url: pr.url.clone(),
            counts,
        }),
    }
}

pub fn merged_activity(detail: &PullRequestDetail) -> Activity {
    Activity {
        id: format!("merged:{}", detail.url),
        kind: Kind::Merged,
        repo_name: short_repo(&detail.repo).to_string(),
        repo_path: None,
        title: tl("Merged"),
        subtitle: tlf!("#{number} into {base}", number = detail.number, base = detail.base),
        icon: "merged",
        count: None,
        tint: Tint::Success,
        urgency: 20,
        lasts: Some(6),
        until_ms: None,
        body: Body::Pull(PullBody {
            number: detail.number,
            title: detail.title.clone(),
            repo: detail.repo.clone(),
            url: detail.url.clone(),
            author: Some(detail.author.clone()),
            branch: Some(detail.branch.clone()),
        }),
    }
}

pub fn review_requested_activity(pr: &PullRequest) -> Activity {
    Activity {
        id: format!("review:{}", pr.url),
        kind: Kind::ReviewRequested,
        repo_name: short_repo(&pr.repo).to_string(),
        repo_path: None,
        title: tl("Review requested"),
        subtitle: tlf!("{author} asked for #{number}", author = pr.author, number = pr.number),
        icon: "review",
        count: None,
        tint: Tint::Info,
        urgency: 30,
        lasts: Some(6),
        until_ms: None,
        body: Body::Pull(PullBody {
            number: pr.number,
            title: pr.title.clone(),
            repo: pr.repo.clone(),
            url: pr.url.clone(),
            author: Some(pr.author.clone()),
            branch: Some(pr.branch.clone()),
        }),
    }
}

/// A push, a fetch or a pull while it runs (the macOS app shows the push only). A fetch and a pull in one repository share an id: the
/// pull starts a fetch of its own, and the one that is shown is the pull.
pub fn remote_activity(
    process: &RemoteProcess,
    repo_name: &str,
    repo_path: Option<&str>,
    branch: Option<&str>,
    now_ms: i64,
) -> Activity {
    let (prefix, kind, title, icon, outbound, urgency) = match process.verb {
        Verb::Push => ("push", Kind::Push, n_("Pushing"), "push", true, 40),
        Verb::Fetch => ("sync", Kind::Sync, n_("Fetching"), "fetch", false, 35),
        Verb::Pull => ("sync", Kind::Sync, n_("Pulling"), "pull", false, 36),
    };
    // A fetch is of a remote and not of a branch: the branch of the window is not what it brings.
    let named =
        if process.verb == Verb::Fetch { process.branch.as_deref() } else { process.branch.as_deref().or(branch) };
    let target = [
        named.map(str::to_string),
        process.remote.as_ref().map(|remote| {
            if outbound { tlf!("to {remote}", remote = remote) } else { tlf!("from {remote}", remote = remote) }
        }),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let started = now_ms - i64::try_from(process.seconds).unwrap_or(0) * 1000;
    Activity {
        id: format!("{prefix}:{}", repo_path.map_or_else(|| process.pid.to_string(), str::to_string)),
        kind,
        repo_name: repo_name.to_string(),
        repo_path: repo_path.map(str::to_string),
        title: tl(title),
        subtitle: target,
        icon,
        count: None,
        tint: Tint::Info,
        urgency,
        lasts: None,
        until_ms: None,
        body: Body::Push(PushBody {
            branch: named.map(str::to_string),
            remote: process.remote.clone(),
            started_ms: started - started.rem_euclid(5000),
        }),
    }
}

#[cfg(test)]
mod tests {
    use atlas_core::rebase_progress::RebaseProgress;
    use atlas_core::status::{ChangeStatus, FileChange};

    use super::*;
    use crate::activity::compact_pair;
    use crate::notice_events::tests::pull;
    use crate::pull_detail::Lifecycle;
    use crate::pull_request::{CheckCounts, MergeableState, ReviewState};

    fn status(
        operation: Option<OperationKind>,
        conflicted: &[&str],
        rebase: Option<RebaseProgress>,
        branch: Option<&str>,
    ) -> ParsedStatus {
        ParsedStatus {
            branch: branch.map(str::to_string),
            operation,
            rebase,
            conflicted: conflicted
                .iter()
                .map(|path| FileChange {
                    path: path.to_string(),
                    old_path: None,
                    status: ChangeStatus::U,
                    additions: None,
                    deletions: None,
                })
                .collect(),
            ..ParsedStatus::default()
        }
    }

    fn progress() -> RebaseProgress {
        RebaseProgress {
            step: 2,
            total: 4,
            branch: Some("feature/x".into()),
            onto: "main".into(),
            stopped_hash: Some("f05b48d".into()),
            stopped_subject: "Add bucket".into(),
            reason: RebaseReason::Conflict,
            autostash: false,
        }
    }

    #[test]
    fn a_rebase_in_conflict_is_the_urgent_activity_until_it_is_finished() {
        let stopped = operation_activity(
            "harbor-api",
            "/r",
            &status(Some(OperationKind::Rebase), &["a.ts", "b.ts"], Some(progress()), Some("feature/x")),
        )
        .unwrap();
        assert_eq!(
            (stopped.title.as_str(), stopped.count.as_deref(), stopped.tint),
            ("Rebase stopped", Some("2"), Tint::Alert)
        );
        assert_eq!(stopped.subtitle, "feature/x onto main");
        let resolved = operation_activity(
            "harbor-api",
            "/r",
            &status(Some(OperationKind::Rebase), &[], Some(progress()), Some("feature/x")),
        )
        .unwrap();
        assert_eq!(
            (resolved.title.as_str(), resolved.count.as_deref(), resolved.tint),
            ("Rebase ready to continue", None, Tint::Running)
        );
        // A rebase has no current branch: the branch being rebased comes from the rebase state.
        let detached = operation_activity(
            "harbor-api",
            "/r",
            &status(Some(OperationKind::Rebase), &["a.ts"], Some(progress()), None),
        )
        .unwrap();
        assert_eq!(detached.subtitle, "feature/x onto main");
        let Body::Operation(body) = &detached.body else { panic!("not an operation body") };
        assert_eq!(body.branch.as_deref(), Some("feature/x"));
        assert!(operation_activity("harbor-api", "/r", &status(None, &[], None, Some("main"))).is_none());
        let merge =
            operation_activity("h", "/r", &status(Some(OperationKind::Merge), &["a"], None, Some("main"))).unwrap();
        assert_eq!(merge.title, "Merge stopped");
        let failed = RebaseProgress { reason: RebaseReason::Failed, ..progress() };
        assert_eq!(
            operation_activity("h", "/r", &status(Some(OperationKind::Rebase), &["a"], Some(failed), None))
                .unwrap()
                .title,
            "Rebase failed"
        );
    }

    #[test]
    fn checks_show_only_while_they_are_running() {
        assert!(checks_activity(&pull(1, ChecksState::Success)).is_none());
        let mut running = pull(2, ChecksState::Pending);
        running.check_counts = Some(CheckCounts { passed: 2, failed: 0, pending: 3 });
        let running = checks_activity(&running).unwrap();
        assert_eq!(
            (running.title.as_str(), running.count.as_deref(), running.tint),
            ("Checks running", Some("2/5"), Tint::Running)
        );
        let mut failing = pull(3, ChecksState::Pending);
        failing.check_counts = Some(CheckCounts { passed: 1, failed: 1, pending: 2 });
        let failing = checks_activity(&failing).unwrap();
        assert_eq!((failing.title.as_str(), failing.tint), ("Checks failing", Tint::Alert));
        assert!(failing.urgency > running.urgency);
        assert_eq!(running.subtitle, "#2 Title 2");
    }

    #[test]
    fn the_toasts_say_what_happened_and_end_after_six_seconds() {
        let detail = crate::pull_detail::PullRequestDetail {
            number: 41,
            repo: "o/r".into(),
            title: "Add the bucket".into(),
            url: "https://github.com/o/r/pull/41".into(),
            lifecycle: Lifecycle::Merged,
            is_draft: false,
            author: "me".into(),
            created_at: "2026-12-15T10:00:00Z".into(),
            branch: "feature/bucket".into(),
            base: "main".into(),
            additions: 1,
            deletions: 0,
            changed_files: 1,
            review: ReviewState::None,
            mergeable: MergeableState::Unknown,
            requested_reviewers: vec![],
            checks: vec![],
            files: vec![],
        };
        let merged = merged_activity(&detail).expiring(10_000);
        assert_eq!(
            (merged.title.as_str(), merged.subtitle.as_str(), merged.tint, merged.until_ms),
            ("Merged", "#41 into main", Tint::Success, Some(16_000))
        );
        let review = review_requested_activity(&pull(7, ChecksState::Success)).expiring(1_000);
        assert_eq!(
            (review.title.as_str(), review.subtitle.as_str(), review.until_ms),
            ("Review requested", "devon asked for #7", Some(7_000))
        );
        let checks = checks_activity(&pull(5, ChecksState::Pending)).unwrap().expiring(1_000);
        assert_eq!(checks.until_ms, None);
    }

    #[test]
    fn a_push_names_its_branch_and_remote_and_keeps_a_steady_start() {
        let process = RemoteProcess {
            pid: 9,
            verb: Verb::Push,
            seconds: 12,
            remote: Some("origin".into()),
            branch: None,
            directory: None,
        };
        let push = remote_activity(&process, "harbor-api", Some("/r"), Some("main"), 100_000);
        assert_eq!(
            (push.title.as_str(), push.subtitle.as_str(), push.tint, push.urgency),
            ("Pushing", "main to origin", Tint::Info, 40)
        );
        let Body::Push(body) = &push.body else { panic!("not a push body") };
        assert_eq!(body.started_ms, 85_000);
        let again = remote_activity(
            &RemoteProcess { seconds: 14, ..process.clone() },
            "harbor-api",
            Some("/r"),
            Some("main"),
            102_100,
        );
        let Body::Push(next) = &again.body else { panic!("not a push body") };
        assert_eq!(next.started_ms, 85_000);
        assert_eq!(remote_activity(&process, "git", None, None, 100_000).id, "push:9");
    }

    #[test]
    fn a_fetch_and_a_pull_are_sync_activities_that_share_an_id_per_repository() {
        let fetch = RemoteProcess {
            pid: 3,
            verb: Verb::Fetch,
            seconds: 2,
            remote: Some("origin".into()),
            branch: None,
            directory: None,
        };
        let shown = remote_activity(&fetch, "harbor-api", Some("/r"), Some("main"), 100_000);
        assert_eq!(
            (shown.kind, shown.title.as_str(), shown.subtitle.as_str(), shown.icon, shown.id.as_str()),
            (Kind::Sync, "Fetching", "from origin", "fetch", "sync:/r")
        );
        let pull = RemoteProcess { verb: Verb::Pull, branch: Some("main".into()), ..fetch.clone() };
        let pulling = remote_activity(&pull, "harbor-api", Some("/r"), None, 100_000);
        assert_eq!(
            (pulling.kind, pulling.title.as_str(), pulling.subtitle.as_str(), pulling.icon, pulling.id.as_str()),
            (Kind::Sync, "Pulling", "main from origin", "pull", "sync:/r")
        );
        assert!(pulling.urgency > shown.urgency, "the pull is the one that shows when both run");
        let all = RemoteProcess { remote: None, ..fetch };
        assert_eq!(
            remote_activity(&all, "r", Some("/r"), Some("main"), 0).subtitle,
            "",
            "a fetch of every remote names none"
        );
    }

    #[test]
    fn the_compact_pair_is_the_urgent_one_then_the_next() {
        let operation =
            operation_activity("r", "/r", &status(Some(OperationKind::Merge), &["a"], None, Some("main"))).unwrap();
        let checks = checks_activity(&pull(2, ChecksState::Pending)).unwrap();
        let review = review_requested_activity(&pull(3, ChecksState::Success));
        let all = [review, checks, operation];
        let (left, right) = compact_pair(&all);
        assert_eq!((left.map(|a| a.kind), right.map(|a| a.kind)), (Some(Kind::Operation), Some(Kind::Checks)));
        assert_eq!(compact_pair(&[]), (None, None));
    }
}
