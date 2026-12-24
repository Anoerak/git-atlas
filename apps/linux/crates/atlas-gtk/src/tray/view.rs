//! What the tray icon says, from the feed: its status, its tooltip and the labels of its menu. The words are the widget's, so the two
//! agree. Nothing here touches a bus, so it is tested without one.

use atlas_github::feed::Feed;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub attention: bool,
    pub tooltip: String,
    pub pulls: String,
    pub inbox: String,
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

impl View {
    pub fn nothing() -> Self {
        Self { attention: false, tooltip: "Nothing needs you".into(), pulls: "Pull requests".into(), inbox: "Inbox".into() }
    }

    pub fn from_feed(feed: &Feed) -> Self {
        let needs = &feed.needs;
        let alert = feed.activities.iter().any(|activity| activity.tint == atlas_github::activity::Tint::Alert);
        let tooltip = if let Some(first) = feed.activities.first() {
            if first.subtitle.is_empty() { first.title.clone() } else { format!("{} \u{b7} {}", first.title, first.subtitle) }
        } else if needs.total == 0 {
            "Nothing needs you".into()
        } else {
            let mut parts = Vec::new();
            if needs.reviews > 0 {
                parts.push(plural(needs.reviews, "review asked", "reviews asked"));
            }
            if needs.failing > 0 {
                parts.push(plural(needs.failing, "pull request failing", "pull requests failing"));
            }
            if needs.changes_requested > 0 {
                parts.push(format!("{} with changes requested", needs.changes_requested));
            }
            if feed.inbox.unread > 0 {
                parts.push(format!("{} unread", feed.inbox.unread));
            }
            let head = plural(needs.total, "thing needs you", "things need you");
            if parts.is_empty() { head } else { format!("{head}: {}", parts.join(", ")) }
        };
        Self {
            attention: needs.total > 0 || alert,
            tooltip,
            pulls: if needs.total > 0 { format!("Pull requests ({} need you)", needs.total) } else { "Pull requests".into() },
            inbox: if feed.inbox.unread > 0 { format!("Inbox ({} unread)", feed.inbox.unread) } else { "Inbox".into() },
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
        assert_eq!((view.status(), view.tooltip.as_str(), view.pulls.as_str(), view.inbox.as_str()), ("Active", "Nothing needs you", "Pull requests", "Inbox"));
    }

    #[test]
    fn what_needs_you_turns_the_icon_amber_and_is_counted_in_the_words_of_the_widget() {
        let needs = Needs { total: 4, reviews: 2, failing: 1, changes_requested: 1 };
        let view = View::from_feed(&feed(needs, 3, vec![]));
        assert_eq!(view.status(), "NeedsAttention");
        assert_eq!(view.tooltip, "4 things need you: 2 reviews asked, 1 pull request failing, 1 with changes requested, 3 unread");
        assert_eq!((view.pulls.as_str(), view.inbox.as_str()), ("Pull requests (4 need you)", "Inbox (3 unread)"));
        let one = View::from_feed(&feed(Needs { total: 1, reviews: 1, failing: 0, changes_requested: 0 }, 0, vec![]));
        assert_eq!(one.tooltip, "1 thing needs you: 1 review asked");
    }

    #[test]
    fn a_live_activity_is_the_tooltip_and_an_alert_one_calls_for_attention_by_itself() {
        let quiet = Needs { total: 0, reviews: 0, failing: 0, changes_requested: 0 };
        let running = View::from_feed(&feed(quiet.clone(), 0, vec![activity(Tint::Running, "Checks running", "#5 Add the views")]));
        assert_eq!((running.attention, running.tooltip.as_str()), (false, "Checks running \u{b7} #5 Add the views"));
        let stopped = View::from_feed(&feed(quiet, 0, vec![activity(Tint::Alert, "Rebase stopped", "")]));
        assert_eq!((stopped.attention, stopped.tooltip.as_str()), (true, "Rebase stopped"));
    }
}
