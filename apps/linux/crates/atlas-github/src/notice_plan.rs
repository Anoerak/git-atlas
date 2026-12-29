//! The five notices as text: what each says, how urgent it is and where its buttons lead. Port of notification-plan.swift. The macOS plan
//! also carries a thread (one stack per repository) and the view that would already show the event (for the notch); the shell's daemon has
//! no stacks and Linux has no notch, so they are left out.

use atlas_core::operation::OperationKind;
use atlas_core::text::tl;
use atlas_core::{tlf, tlnf};

use crate::hosts::open_on;
use crate::notice_events::NoticeEvent;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    TimeSensitive,
    Active,
    Passive,
}

/// Where a click or a button goes. Open actions only: never abort a rebase or merge a pull request from a banner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Changes(String),
    Graph(String),
    Editor(String),
    Pull(String),
    Web(String),
}

impl Target {
    /// One line, `kind|value`, to carry in the parameter of an action.
    pub fn encode(&self) -> String {
        match self {
            Self::Changes(path) => format!("changes|{path}"),
            Self::Graph(path) => format!("graph|{path}"),
            Self::Editor(path) => format!("editor|{path}"),
            Self::Pull(url) => format!("pull|{url}"),
            Self::Web(url) => format!("web|{url}"),
        }
    }

    pub fn decode(text: &str) -> Option<Self> {
        let (kind, value) = text.split_once('|')?;
        let value = value.to_string();
        Some(match kind {
            "changes" => Self::Changes(value),
            "graph" => Self::Graph(value),
            "editor" => Self::Editor(value),
            "pull" => Self::Pull(value),
            "web" => Self::Web(value),
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    pub id: &'static str,
    pub title: String,
    pub target: Target,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub id: String,
    pub title: String,
    pub body: String,
    pub level: Level,
    pub open: Target,
    pub actions: Vec<Action>,
}

fn operation_title(kind: OperationKind) -> String {
    match kind {
        OperationKind::Merge => tl("Merge stopped on a conflict"),
        OperationKind::Rebase => tl("Rebase stopped on a conflict"),
        OperationKind::CherryPick => tl("Cherry-pick stopped on a conflict"),
        OperationKind::Revert => tl("Revert stopped on a conflict"),
    }
}

/// `name` of `owner/name`.
pub fn short_repo(repo: &str) -> &str {
    repo.split('/').rfind(|part| !part.is_empty()).unwrap_or(repo)
}

pub fn plan_for(event: &NoticeEvent) -> Plan {
    match event {
        NoticeEvent::OperationStopped { repo_name, repo_path, kind, files, step, total, branch } => {
            let place = match branch {
                Some(branch) => tlf!("{branch} in {repo}", branch = branch, repo = repo_name),
                None => tlf!("in {repo}", repo = repo_name),
            };
            let body = match (step, total) {
                (Some(step), Some(total)) => tlnf!(
                    "{place}. {count} file in conflict at step {step} of {total}.",
                    "{place}. {count} files in conflict at step {step} of {total}.",
                    *files,
                    place = place,
                    step = step,
                    total = total
                ),
                _ => tlnf!(
                    "{place}. {count} file in conflict.",
                    "{place}. {count} files in conflict.",
                    *files,
                    place = place
                ),
            };
            Plan {
                id: format!("operation:{repo_path}"),
                title: operation_title(*kind),
                body,
                level: Level::TimeSensitive,
                open: Target::Changes(repo_path.clone()),
                actions: vec![
                    Action { id: "editor", title: tl("Open in VS Code"), target: Target::Editor(repo_path.clone()) },
                    Action { id: "graph", title: tl("Show in graph"), target: Target::Graph(repo_path.clone()) },
                ],
            }
        }
        NoticeEvent::ReviewRequested(pr) => Plan {
            id: format!("review:{}", pr.url),
            title: tlf!("{author} requested your review", author = pr.author),
            body: format!("{} #{}: {}", short_repo(&pr.repo), pr.number, pr.title),
            level: Level::Active,
            open: Target::Pull(pr.url.clone()),
            actions: vec![
                Action { id: "open", title: tl("Open"), target: Target::Pull(pr.url.clone()) },
                Action { id: "web", title: open_on(), target: Target::Web(pr.url.clone()) },
            ],
        },
        NoticeEvent::ChecksFailed(pr) => {
            let how = match pr.check_counts {
                Some(counts) => tlf!(
                    "{failed} of {total} failed.",
                    failed = counts.failed,
                    total = counts.passed + counts.failed + counts.pending
                ),
                None => tl("A check failed."),
            };
            Plan {
                id: format!("checks:{}", pr.url),
                title: tlf!("Checks failed on #{number}", number = pr.number),
                body: format!("{}: {how}", short_repo(&pr.repo)),
                level: Level::Active,
                open: Target::Pull(pr.url.clone()),
                actions: vec![Action {
                    id: "checks",
                    title: tl("Open checks"),
                    target: Target::Web(format!("{}/checks", pr.url)),
                }],
            }
        }
        // Never delivered (the notch shows it for a few seconds), but the plan is what a settings preview or a test can read.
        NoticeEvent::ChecksPassed(pr) => Plan {
            id: format!("checks-passed:{}", pr.url),
            title: tlf!("Checks passed on #{number}", number = pr.number),
            body: format!("{}: {}", short_repo(&pr.repo), pr.title),
            level: Level::Passive,
            open: Target::Pull(pr.url.clone()),
            actions: vec![],
        },
        NoticeEvent::Merged(detail) => Plan {
            id: format!("merged:{}", detail.url),
            title: tlf!("#{number} merged into {base}", number = detail.number, base = detail.base),
            body: format!("{}: {}", short_repo(&detail.repo), detail.title),
            level: Level::Passive,
            open: Target::Pull(detail.url.clone()),
            actions: vec![],
        },
        NoticeEvent::PushFinished { repo_name, repo_path, branch, remote, commits } => {
            let title = if *commits > 0 {
                tlnf!("Pushed {count} commit", "Pushed {count} commits", *commits)
            } else {
                tl("Push finished")
            };
            let to: Vec<String> = [branch.clone(), remote.as_ref().map(|remote| tlf!("to {remote}", remote = remote))]
                .into_iter()
                .flatten()
                .collect();
            Plan {
                id: format!("push:{}", repo_path.as_deref().unwrap_or(repo_name)),
                title,
                body: to.join(" "),
                level: Level::Passive,
                open: repo_path.as_ref().map_or(Target::Web(String::new()), |path| Target::Graph(path.clone())),
                actions: vec![],
            }
        }
    }
}

/// A notice is skipped while a Git Atlas window has the focus: the person is looking at the app already. (The macOS app also skips one
/// that the open notch shows; there is no notch here.)
pub fn should_present(window_front: bool) -> bool {
    !window_front
}

#[cfg(test)]
mod tests {
    use atlas_core::operation::OperationKind;

    use super::*;
    use crate::notice_events::tests::pull;
    use crate::pull_detail::{Lifecycle, PullRequestDetail};
    use crate::pull_request::{CheckCounts, ChecksState, MergeableState, ReviewState};

    fn stopped(
        files: usize,
        step: Option<u32>,
        total: Option<u32>,
        branch: Option<&str>,
        kind: OperationKind,
        name: &str,
    ) -> NoticeEvent {
        NoticeEvent::OperationStopped {
            repo_name: name.into(),
            repo_path: "/r".into(),
            kind,
            files,
            step,
            total,
            branch: branch.map(String::from),
        }
    }

    fn merged() -> PullRequestDetail {
        PullRequestDetail {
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
        }
    }

    #[test]
    fn a_conflict_is_time_sensitive_with_open_actions_only() {
        let plan = plan_for(&stopped(2, Some(2), Some(4), Some("feature/x"), OperationKind::Rebase, "harbor-api"));
        assert_eq!(plan.level, Level::TimeSensitive);
        assert_eq!(plan.title, "Rebase stopped on a conflict");
        assert_eq!(plan.body, "feature/x in harbor-api. 2 files in conflict at step 2 of 4.");
        assert_eq!(
            plan.actions.iter().map(|action| action.title.as_str()).collect::<Vec<_>>(),
            ["Open in VS Code", "Show in graph"]
        );
        assert!(
            plan.actions.iter().all(|action| !action.title.to_lowercase().contains("abort")
                && !action.title.to_lowercase().contains("merge"))
        );
        assert_eq!(plan.open, Target::Changes("/r".into()));
        assert_eq!(plan.id, "operation:/r");
    }

    #[test]
    fn one_file_and_no_step_read_cleanly() {
        let plan = plan_for(&stopped(1, None, None, None, OperationKind::Merge, "r"));
        assert_eq!(plan.body, "in r. 1 file in conflict.");
        assert_eq!(plan.title, "Merge stopped on a conflict");
    }

    #[test]
    fn the_four_kinds_of_operation_have_their_word() {
        let word = |kind| plan_for(&stopped(1, None, None, None, kind, "r")).title;
        assert_eq!(word(OperationKind::CherryPick), "Cherry-pick stopped on a conflict");
        assert_eq!(word(OperationKind::Revert), "Revert stopped on a conflict");
    }

    #[test]
    fn a_review_request_is_active_and_leads_to_the_pull_request_or_the_web() {
        let plan = plan_for(&NoticeEvent::ReviewRequested(pull(231, ChecksState::Success)));
        assert_eq!(
            (plan.level, plan.title.as_str(), plan.body.as_str()),
            (Level::Active, "devon requested your review", "r #231: Title 231")
        );
        assert_eq!(plan.open, Target::Pull("https://github.com/o/r/pull/231".into()));
        assert_eq!(
            plan.actions.iter().map(|action| action.title.as_str()).collect::<Vec<_>>(),
            ["Open", "Open on GitHub"]
        );
        assert_eq!(plan.actions[1].target, Target::Web("https://github.com/o/r/pull/231".into()));
    }

    #[test]
    fn failing_checks_say_how_many_and_lead_to_the_checks_page() {
        let mut counted = pull(88, ChecksState::Failure);
        counted.check_counts = Some(CheckCounts { passed: 3, failed: 1, pending: 0 });
        let plan = plan_for(&NoticeEvent::ChecksFailed(counted));
        assert_eq!(
            (plan.level, plan.title.as_str(), plan.body.as_str()),
            (Level::Active, "Checks failed on #88", "r: 1 of 4 failed.")
        );
        assert_eq!(plan.actions[0].target, Target::Web("https://github.com/o/r/pull/88/checks".into()));
        let uncounted = plan_for(&NoticeEvent::ChecksFailed(pull(89, ChecksState::Failure)));
        assert_eq!(uncounted.body, "r: A check failed.");
    }

    #[test]
    fn a_merge_is_passive_and_has_no_buttons() {
        let plan = plan_for(&NoticeEvent::Merged(merged()));
        assert_eq!(
            (plan.level, plan.title.as_str(), plan.body.as_str()),
            (Level::Passive, "#41 merged into main", "r: Add the bucket")
        );
        assert!(plan.actions.is_empty());
        assert_eq!(plan.open, Target::Pull("https://github.com/o/r/pull/41".into()));
    }

    #[test]
    fn a_push_says_how_many_commits_and_where() {
        let pushed = |commits, branch: Option<&str>, remote: Option<&str>| {
            plan_for(&NoticeEvent::PushFinished {
                repo_name: "r".into(),
                repo_path: Some("/r".into()),
                branch: branch.map(String::from),
                remote: remote.map(String::from),
                commits,
            })
        };
        let plan = pushed(2, Some("x"), Some("origin"));
        assert_eq!(
            (plan.level, plan.title.as_str(), plan.body.as_str()),
            (Level::Passive, "Pushed 2 commits", "x to origin")
        );
        assert_eq!(pushed(1, None, None).title, "Pushed 1 commit");
        assert_eq!(
            (pushed(0, None, Some("origin")).title, pushed(0, None, Some("origin")).body),
            ("Push finished".to_string(), "to origin".to_string())
        );
        assert_eq!(plan.open, Target::Graph("/r".into()));
    }

    #[test]
    fn a_target_survives_the_line_it_travels_in_even_with_a_bar_in_the_value() {
        for target in [
            Target::Changes("/a b/c".into()),
            Target::Graph("/r".into()),
            Target::Editor("/r|x".into()),
            Target::Pull("https://github.com/o/r/pull/1".into()),
            Target::Web(String::new()),
        ] {
            assert_eq!(Target::decode(&target.encode()), Some(target));
        }
        assert_eq!(Target::decode("nothing"), None);
        assert_eq!(Target::decode("shell|rm -rf"), None, "an unknown kind is refused");
    }

    #[test]
    fn the_short_name_of_a_repository_is_the_part_after_the_last_slash() {
        assert_eq!((short_repo("o/r"), short_repo("plain"), short_repo("a/b/")), ("r", "plain", "b"));
    }

    #[test]
    fn a_notice_is_skipped_while_a_window_has_the_focus() {
        assert!(should_present(false));
        assert!(!should_present(true));
    }
}
