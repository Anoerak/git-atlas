//! What the tray icon says, from the feed: its status, its tooltip and the labels of its menu. The words are the widget's, so the two
//! agree. Nothing here touches a bus, so it is tested without one.

use crate::i18n::{n_, tr, tr_f, tr_nf};
use atlas_github::feed::{Feed, Pull, Thread};
use atlas_github::pull_request::{ChecksState, ReviewState};

/// How many pull requests and how many threads the menu lists: a menu that grows with the inbox is no menu.
pub const MAX_ITEMS: usize = 5;
/// The longest a title gets in an entry, in characters.
const MAX_TITLE: usize = 48;

/// A pull request that needs me, as one entry of the menu: its words, and what its own menu works on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullItem {
    pub label: String,
    pub url: String,
    /// `owner/repo#number`, what Copy Reference puts on the clipboard.
    pub reference: String,
}

/// An unread thread of the inbox, as one entry of the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadItem {
    pub label: String,
    pub id: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    // A quiet hour is on: the menu offers to end it instead of starting it.
    pub quiet: bool,
    pub attention: bool,
    pub tooltip: String,
    pub pulls: String,
    pub inbox: String,
    pub pull_items: Vec<PullItem>,
    pub thread_items: Vec<ThreadItem>,
}

/// One line, without the control characters a title may carry, and no longer than `max`.
fn clip(text: &str, max: usize) -> String {
    let words: Vec<String> =
        text.split_whitespace().map(|word| word.chars().filter(|c| !c.is_control()).collect()).collect();
    let flat = words.join(" ");
    if flat.chars().count() <= max {
        return flat;
    }
    let mut cut: String = flat.chars().take(max.saturating_sub(1)).collect();
    cut.truncate(cut.trim_end().len());
    cut.push('\u{2026}');
    cut
}

/// Why a pull request is in the menu, in the words of the widget; none when it is not: one of mine that nothing waits on.
fn why(pull: &Pull) -> Option<&'static str> {
    if pull.section == "review" {
        Some(n_("review asked"))
    } else if pull.checks == ChecksState::Failure {
        Some(n_("checks failing"))
    } else if pull.review == ReviewState::ChangesRequested {
        Some(n_("changes requested"))
    } else {
        None
    }
}

fn pull_items(feed: &Feed) -> Vec<PullItem> {
    feed.pulls
        .iter()
        .filter_map(|pull| {
            let why = tr(why(pull)?);
            Some(PullItem {
                label: format!("#{} {} ({why})", pull.number, clip(&pull.title, MAX_TITLE)),
                url: pull.url.clone(),
                reference: format!("{}#{}", pull.repo, pull.number),
            })
        })
        .take(MAX_ITEMS)
        .collect()
}

fn thread_items(feed: &Feed) -> Vec<ThreadItem> {
    feed.threads
        .iter()
        .filter(|thread: &&Thread| thread.unread && !thread.id.is_empty())
        .map(|thread| {
            let repo = thread.repo.rsplit('/').next().unwrap_or(&thread.repo);
            ThreadItem {
                label: format!("{} \u{b7} {}", clip(&thread.title, MAX_TITLE), clip(repo, 24)),
                id: thread.id.clone(),
                url: thread.url.clone(),
            }
        })
        .take(MAX_ITEMS)
        .collect()
}

impl View {
    pub fn nothing() -> Self {
        Self {
            quiet: false,
            attention: false,
            tooltip: tr("Nothing needs you"),
            pulls: tr("Pull requests"),
            inbox: tr("Inbox"),
            pull_items: Vec::new(),
            thread_items: Vec::new(),
        }
    }

    pub fn from_feed(feed: &Feed) -> Self {
        let needs = &feed.needs;
        let alert = feed.activities.iter().any(|activity| activity.tint == atlas_github::activity::Tint::Alert);
        let tooltip = if let Some(first) = feed.activities.first() {
            if first.subtitle.is_empty() {
                first.title.clone()
            } else {
                format!("{} \u{b7} {}", first.title, first.subtitle)
            }
        } else if needs.total == 0 {
            tr("Nothing needs you")
        } else {
            let mut parts = Vec::new();
            if needs.reviews > 0 {
                parts.push(tr_nf!("{count} review asked", "{count} reviews asked", needs.reviews));
            }
            if needs.failing > 0 {
                parts.push(tr_nf!("{count} pull request failing", "{count} pull requests failing", needs.failing));
            }
            if needs.changes_requested > 0 {
                parts.push(tr_f!("{count} with changes requested", count = needs.changes_requested));
            }
            if feed.inbox.unread > 0 {
                parts.push(tr_f!("{count} unread", count = feed.inbox.unread));
            }
            let head = tr_nf!("{count} thing needs you", "{count} things need you", needs.total);
            if parts.is_empty() { head } else { format!("{head}: {}", parts.join(", ")) }
        };
        Self {
            quiet: false,
            attention: needs.total > 0 || alert,
            tooltip,
            pulls: if needs.total > 0 {
                tr_f!("Pull requests ({count} need you)", count = needs.total)
            } else {
                tr("Pull requests")
            },
            inbox: if feed.inbox.unread > 0 {
                tr_f!("Inbox ({count} unread)", count = feed.inbox.unread)
            } else {
                tr("Inbox")
            },
            pull_items: pull_items(feed),
            thread_items: thread_items(feed),
        }
    }

    pub fn status(&self) -> &'static str {
        if self.attention { "NeedsAttention" } else { "Active" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_github::activity::{Activity, Body, Kind, PushBody, Tint};
    use atlas_github::feed::{Inbox, Needs};

    fn feed(needs: Needs, unread: usize, activities: Vec<Activity>) -> Feed {
        Feed {
            running: true,
            widget: true,
            generated_at: String::new(),
            signed_in: true,
            login: None,
            needs,
            pulls: vec![],
            inbox: Inbox { unread, ..Inbox::default() },
            threads: vec![],
            activities,
            repos: vec![],
        }
    }

    fn activity(tint: Tint, title: &str, subtitle: &str) -> Activity {
        Activity {
            id: "a".into(),
            kind: Kind::Checks,
            repo_name: String::new(),
            repo_path: None,
            title: title.into(),
            subtitle: subtitle.into(),
            icon: "checks",
            count: None,
            tint,
            urgency: 0,
            lasts: None,
            until_ms: None,
            body: Body::Push(PushBody { branch: None, remote: None, started_ms: 0 }),
        }
    }

    #[test]
    fn nothing_needing_you_is_quiet() {
        let view = View::from_feed(&feed(Needs { total: 0, reviews: 0, failing: 0, changes_requested: 0 }, 0, vec![]));
        assert_eq!(
            (view.status(), view.tooltip.as_str(), view.pulls.as_str(), view.inbox.as_str()),
            ("Active", "Nothing needs you", "Pull requests", "Inbox")
        );
    }

    #[test]
    fn what_needs_you_turns_the_icon_amber_and_is_counted_in_the_words_of_the_widget() {
        let needs = Needs { total: 4, reviews: 2, failing: 1, changes_requested: 1 };
        let view = View::from_feed(&feed(needs, 3, vec![]));
        assert_eq!(view.status(), "NeedsAttention");
        assert_eq!(
            view.tooltip,
            "4 things need you: 2 reviews asked, 1 pull request failing, 1 with changes requested, 3 unread"
        );
        assert_eq!((view.pulls.as_str(), view.inbox.as_str()), ("Pull requests (4 need you)", "Inbox (3 unread)"));
        let one = View::from_feed(&feed(Needs { total: 1, reviews: 1, failing: 0, changes_requested: 0 }, 0, vec![]));
        assert_eq!(one.tooltip, "1 thing needs you: 1 review asked");
    }

    fn pull(number: i64, title: &str, section: &'static str, checks: ChecksState, review: ReviewState) -> Pull {
        Pull {
            number,
            title: title.into(),
            repo: "octo/harbor".into(),
            url: format!("https://github.com/octo/harbor/pull/{number}"),
            author: "mira".into(),
            section,
            checks,
            review,
            updated_at: String::new(),
        }
    }

    fn thread(id: &str, title: &str, unread: bool) -> Thread {
        Thread {
            id: id.into(),
            repo: "octo/harbor".into(),
            title: title.into(),
            reason: "mention".into(),
            subject_type: "Issue".into(),
            unread,
            updated_at: String::new(),
            url: format!("https://github.com/octo/harbor/issues/{id}"),
        }
    }

    fn with(pulls: Vec<Pull>, threads: Vec<Thread>) -> View {
        let quiet = Needs { total: 0, reviews: 0, failing: 0, changes_requested: 0 };
        View::from_feed(&Feed { pulls, threads, ..feed(quiet, 0, vec![]) })
    }

    #[test]
    fn the_menu_lists_the_pull_requests_that_need_me_and_why() {
        let view = with(
            vec![
                pull(1, "Asked of me", "review", ChecksState::Success, ReviewState::None),
                pull(2, "Mine, failing", "mine", ChecksState::Failure, ReviewState::None),
                pull(3, "Mine, changes", "mine", ChecksState::Success, ReviewState::ChangesRequested),
                pull(4, "Mine, waiting", "mine", ChecksState::Pending, ReviewState::Required),
                pull(5, "Mine, passing", "mine", ChecksState::Success, ReviewState::Approved),
            ],
            vec![],
        );
        let labels: Vec<&str> = view.pull_items.iter().map(|item| item.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "#1 Asked of me (review asked)",
                "#2 Mine, failing (checks failing)",
                "#3 Mine, changes (changes requested)"
            ]
        );
        assert_eq!(view.pull_items[0].url, "https://github.com/octo/harbor/pull/1");
        assert_eq!(view.pull_items[0].reference, "octo/harbor#1");
    }

    #[test]
    fn the_menu_lists_the_unread_threads_only_and_the_repository_by_its_short_name() {
        let view = with(
            vec![],
            vec![thread("a", "Unread one", true), thread("b", "Read one", false), thread("", "No id", true)],
        );
        assert_eq!(view.thread_items.len(), 1);
        assert_eq!(view.thread_items[0].label, "Unread one \u{b7} harbor");
        assert_eq!(
            (view.thread_items[0].id.as_str(), view.thread_items[0].url.as_str()),
            ("a", "https://github.com/octo/harbor/issues/a")
        );
    }

    #[test]
    fn the_menu_lists_five_of_each_at_most() {
        let pulls = (1..=9).map(|n| pull(n, "T", "review", ChecksState::None, ReviewState::None)).collect();
        let threads = (1..=9).map(|n| thread(&n.to_string(), "T", true)).collect();
        let view = with(pulls, threads);
        assert_eq!((view.pull_items.len(), view.thread_items.len()), (MAX_ITEMS, MAX_ITEMS));
        assert_eq!(view.pull_items[0].label, "#1 T (review asked)", "the first ones, in the order of the feed");
    }

    #[test]
    fn a_title_is_one_line_and_is_cut_on_a_character_with_an_ellipsis() {
        assert_eq!(clip("two\nlines\tand   gaps", 48), "two lines and gaps");
        assert_eq!(clip("bell\u{7}ing\u{0}", 48), "belling");
        assert_eq!(clip("short", 5), "short");
        let long = "\u{e9}".repeat(60);
        let cut = clip(&long, 10);
        assert_eq!(cut.chars().count(), 10);
        assert!(cut.ends_with('\u{2026}'));
        assert_eq!(clip("word end", 6), "word\u{2026}", "no space left before the ellipsis");
        let view = with(vec![pull(1, &"x".repeat(200), "review", ChecksState::None, ReviewState::None)], vec![]);
        assert_eq!(view.pull_items[0].label.chars().count(), "#1  (review asked)".chars().count() + MAX_TITLE);
    }

    #[test]
    fn a_live_activity_is_the_tooltip_and_an_alert_one_calls_for_attention_by_itself() {
        let quiet = Needs { total: 0, reviews: 0, failing: 0, changes_requested: 0 };
        let running = View::from_feed(&feed(
            quiet.clone(),
            0,
            vec![activity(Tint::Running, "Checks running", "#5 Add the views")],
        ));
        assert_eq!((running.attention, running.tooltip.as_str()), (false, "Checks running \u{b7} #5 Add the views"));
        let stopped = View::from_feed(&feed(quiet, 0, vec![activity(Tint::Alert, "Rebase stopped", "")]));
        assert_eq!((stopped.attention, stopped.tooltip.as_str()), (true, "Rebase stopped"));
    }
}
