mod support;

use atlas_github::attention::{Attention, summarize_attention, unread_threads};
use atlas_github::endpoints::{Endpoints, normalize_host};
use atlas_github::json::Lenient;
use atlas_github::notification::{Notification, map_notification, newest_first, reason_text, type_text};
use atlas_github::notification_view::NotificationView;
use atlas_github::pr_view::PrView;
use atlas_github::pull_request::{ChecksState, PullRequest, ReviewState};
use atlas_github::pull_request_mapper::map_search_node;
use atlas_github::pull_request_state::{PrState, pr_state};
use atlas_github::repo_names::{matches_repo_pattern, parse_remote_url, repo_labels};
use atlas_github::search_queries::{SearchKind, SearchScope, build_search_jobs};
use atlas_github::sections::{SectionId, SectionMap, group_pull_requests, summarize_counts};
use atlas_github::time::{format_age, parse_timestamp_ms};
use serde_json::{Value, json};
use support::parity::{dump, notification_texts, pull_conversations, pull_details, strip};

macro_rules! needs_dump {
    () => {
        match dump() {
            Some(dump) => dump,
            None => {
                eprintln!("skipped: needs node and the extension in apps/vscode");
                return;
            }
        }
    };
}

fn strings(value: &Value) -> Vec<String> {
    value.items().iter().filter_map(|v| v.text().map(str::to_string)).collect()
}

#[test]
fn search_nodes_map_to_the_same_pull_requests() {
    let dump = needs_dump!();
    for (which, count) in [("mine", 7), ("review", 6)] {
        let ours: Vec<Value> =
            dump["input"][which].items().iter().filter_map(map_search_node).map(|pr| pr.to_json()).collect();
        assert_eq!(ours.len(), count, "the odd nodes (an issue, a node with no url, null) are dropped from {which}");
        assert_eq!(strip(&Value::Array(ours)), strip(&dump["prs"][which]), "{which}");
    }
}

#[test]
fn the_search_queries_match() {
    let dump = needs_dump!();
    assert!(!dump["jobs"].items().is_empty());
    for entry in dump["jobs"].items() {
        let scope = SearchScope { repos: strings(&entry["scope"]["repos"]), orgs: strings(&entry["scope"]["orgs"]) };
        let ours: Vec<String> = build_search_jobs(&scope)
            .iter()
            .map(|job| format!("{}: {}", if job.kind == SearchKind::Mine { "mine" } else { "review" }, job.query))
            .collect();
        let theirs: Vec<String> = entry["jobs"]
            .items()
            .iter()
            .map(|job| format!("{}: {}", job["kind"].text().unwrap_or(""), job["query"].text().unwrap_or("")))
            .collect();
        if scope.repos.is_empty() && scope.orgs.is_empty() {
            // The extension has no unscoped search; ours is the same query without qualifiers.
            assert_eq!(
                ours,
                [
                    "mine: is:pr is:open sort:updated-desc author:@me",
                    "review: is:pr is:open -is:draft sort:updated-desc review-requested:@me"
                ]
            );
        } else {
            assert_eq!(ours, theirs, "{entry}");
        }
    }
}

#[test]
fn hosts_and_endpoints_match() {
    let dump = needs_dump!();
    assert!(dump["endpoints"].items().len() >= 5);
    for entry in dump["endpoints"].items() {
        let host = entry["host"].text().unwrap_or("");
        assert_eq!(Some(normalize_host(host).as_str()), entry["normalized"].text(), "{host:?}");
        let endpoints = Endpoints::new(host, None);
        assert_eq!(Some(endpoints.graphql.as_str()), entry["graphql"].text(), "{host:?}");
        assert_eq!(Some(endpoints.rest.as_str()), entry["rest"].text(), "{host:?}");
    }
}

#[test]
fn repository_patterns_match() {
    let dump = needs_dump!();
    assert!(dump["patterns"].items().len() >= 5);
    for entry in dump["patterns"].items() {
        let (slug, pattern) = (entry["slug"].text().unwrap_or(""), entry["pattern"].text().unwrap_or(""));
        assert_eq!(Some(matches_repo_pattern(slug, pattern)), entry["matches"].flag(), "{slug} against {pattern}");
    }
}

const NOW: &str = "2026-12-16T09:00:00Z";

fn mapped(dump: &Value, which: &str) -> Vec<PullRequest> {
    dump["input"][which].items().iter().filter_map(map_search_node).collect()
}

fn urls(prs: &[PullRequest]) -> Vec<String> {
    prs.iter().map(|pr| pr.url.clone()).collect()
}

#[test]
fn the_state_of_every_pull_request_matches() {
    let dump = needs_dump!();
    assert!(dump["states"].items().len() >= 10);
    let prs: Vec<PullRequest> = [mapped(dump, "mine"), mapped(dump, "review")].concat();
    for entry in dump["states"].items() {
        let url = entry["url"].text().unwrap_or("");
        let pr = prs.iter().find(|pr| pr.url == url).unwrap_or_else(|| panic!("{url}"));
        assert_eq!(Some(pr_state(pr).key()), entry["state"].text(), "{url}");
    }
}

fn projection(sections: &SectionMap) -> Value {
    let list = |prs: &[PullRequest]| Value::from(urls(prs));
    Value::Object(
        SectionId::ALL
            .iter()
            .map(|id| {
                let section = sections.get(*id);
                let groups: Vec<Value> = section
                    .repos
                    .iter()
                    .map(
                        |group| serde_json::json!({"repo": group.repo, "label": group.label, "urls": list(&group.prs)}),
                    )
                    .collect();
                (id.key().to_string(), serde_json::json!({"urls": list(&section.prs), "groups": groups}))
            })
            .collect(),
    )
}

#[test]
fn the_sections_the_counts_and_the_attention_match_for_every_option_set() {
    let dump = needs_dump!();
    let (mine, review) = (mapped(dump, "mine"), mapped(dump, "review"));
    let now = parse_timestamp_ms(NOW).unwrap();
    assert_eq!(dump["groupings"].items().len(), 3);
    for entry in dump["groupings"].items() {
        let stale = entry["options"]["staleDays"].as_i64().unwrap() as u32;
        let ignore_bots = entry["options"]["ignoreBots"].as_bool().unwrap();
        let sections = group_pull_requests(&mine, &review, stale, ignore_bots, now);
        assert_eq!(projection(&sections), entry["sections"], "{}", entry["options"]);
        let counts = summarize_counts(&sections);
        assert_eq!(
            (counts.mine as i64, counts.failing as i64, counts.review as i64),
            (
                entry["counts"]["mine"].as_i64().unwrap(),
                entry["counts"]["failing"].as_i64().unwrap(),
                entry["counts"]["review"].as_i64().unwrap()
            )
        );
        let attention = summarize_attention(Some(&sections), &[]);
        let theirs = &entry["attentionNoNotifications"];
        assert_eq!(
            (
                attention.total as i64,
                attention.review_requests as i64,
                attention.needs_attention as i64,
                attention.other_unread as i64
            ),
            (
                theirs["total"].as_i64().unwrap(),
                theirs["reviewRequests"].as_i64().unwrap(),
                theirs["needsAttention"].as_i64().unwrap(),
                theirs["otherUnread"].as_i64().unwrap()
            )
        );
    }
}

#[test]
fn the_table_filters_match() {
    let dump = needs_dump!();
    let prs: Vec<PullRequest> = [mapped(dump, "mine"), mapped(dump, "review")].concat();
    assert_eq!(dump["prViews"].items().len(), 5);
    for entry in dump["prViews"].items() {
        let view = &entry["view"];
        let keys = |name: &str| strings(&view[name]);
        let ours = PrView {
            attention_only: view["attentionOnly"].as_bool().unwrap(),
            checks: keys("checks").iter().filter_map(|key| ChecksState::from_key(key)).collect(),
            reviews: keys("reviews").iter().filter_map(|key| ReviewState::from_key(key)).collect(),
            states: vec![],
            repos: keys("repos"),
            authors: keys("authors"),
        };
        let kept: Vec<String> = prs.iter().filter(|pr| ours.matches(pr)).map(|pr| pr.url.clone()).collect();
        assert_eq!(kept, strings(&entry["urls"]), "{view}");
    }
    assert_eq!(PrState::from_key("changesRequested"), Some(PrState::ChangesRequested));
}

#[test]
fn remote_addresses_repository_labels_and_ages_match() {
    let dump = needs_dump!();
    assert!(dump["remotes"].items().len() >= 9);
    for entry in dump["remotes"].items() {
        let url = entry["url"].text().unwrap_or("");
        let ours = parse_remote_url(url)
            .map(|remote| serde_json::json!({"host": remote.host, "owner": remote.owner, "name": remote.name}));
        assert_eq!(ours.unwrap_or(Value::Null), entry["ref"], "{url:?}");
    }
    for entry in dump["labels"].items() {
        let repos = strings(&entry["repos"]);
        let ours: serde_json::Map<String, Value> =
            repo_labels(&repos).into_iter().map(|(repo, label)| (repo, Value::from(label))).collect();
        assert_eq!(Value::Object(ours), entry["labels"], "{repos:?}");
    }
    let now = parse_timestamp_ms(NOW).unwrap();
    assert!(dump["ages"].items().len() >= 7);
    for entry in dump["ages"].items() {
        let timestamp = entry["timestamp"].text().unwrap_or("");
        assert_eq!(Some(format_age(timestamp, now).as_str()), entry["age"].text(), "{timestamp:?}");
    }
}

fn notifications(dump: &Value) -> Vec<Notification> {
    dump["input"]["notifications"].items().iter().filter_map(map_notification).collect()
}

fn same_attention(ours: Attention, theirs: &Value) {
    let figures = |name: &str| theirs[name].as_i64().unwrap();
    assert_eq!(
        (ours.total as i64, ours.review_requests as i64, ours.needs_attention as i64, ours.other_unread as i64),
        (figures("total"), figures("reviewRequests"), figures("needsAttention"), figures("otherUnread")),
        "{theirs}"
    );
}

#[test]
fn notifications_map_to_the_same_threads() {
    let dump = needs_dump!();
    let ours: Vec<Value> = notifications(dump).iter().map(Notification::to_json).collect();
    assert_eq!(dump["input"]["notifications"].items().len(), 11);
    assert_eq!(ours.len(), 9, "the two nodes that are not threads (no repository, null) are dropped");
    assert_eq!(strip(&Value::Array(ours)), strip(&dump["notifications"]));
}

#[test]
fn the_inbox_filters_and_their_order_match() {
    let dump = needs_dump!();
    let all = notifications(dump);
    assert_eq!(dump["notificationViews"].items().len(), 4);
    for entry in dump["notificationViews"].items() {
        let view = &entry["view"];
        let ours = NotificationView {
            unread_only: view["unreadOnly"].as_bool().unwrap(),
            participating_only: false,
            reasons: strings(&view["reasons"]),
            types: strings(&view["types"]),
            repos: strings(&view["repos"]),
        };
        let kept: Vec<String> = ours.filter(&all).into_iter().map(|item| item.id).collect();
        assert_eq!(kept, strings(&entry["ids"]), "{view}");
    }
    let mut sorted = all.clone();
    sorted.sort_by(newest_first);
    let order = NotificationView::default().filter(&all);
    assert_eq!(sorted, order);
}

#[test]
fn the_attention_count_with_the_inbox_matches_for_every_option_set() {
    let dump = needs_dump!();
    let (mine, review) = (mapped(dump, "mine"), mapped(dump, "review"));
    let now = parse_timestamp_ms(NOW).unwrap();
    let unread = unread_threads(&notifications(dump));
    assert_eq!(unread.len(), 6, "the unread threads of the board, and the one with no number counts by its id");
    for entry in dump["groupings"].items() {
        let sections = group_pull_requests(
            &mine,
            &review,
            entry["options"]["staleDays"].as_i64().unwrap() as u32,
            entry["options"]["ignoreBots"].as_bool().unwrap(),
            now,
        );
        same_attention(summarize_attention(Some(&sections), &unread), &entry["attention"]);
        same_attention(summarize_attention(None, &unread), &entry["attentionUndefined"]);
    }
}

#[test]
fn the_words_for_a_reason_and_a_type_match_and_the_one_rule_that_differs_is_known() {
    let Some(texts) = notification_texts() else {
        return eprintln!("skipped: needs node and the extension in apps/vscode");
    };
    assert_eq!(texts["reasons"].items().len(), 15);
    for entry in texts["reasons"].items() {
        let reason = entry["reason"].text().unwrap();
        assert_eq!(Some(reason_text(reason).as_str()), entry["text"].text(), "{reason:?}");
        // The extension also keeps a thread subscribed by hand out of "participating"; the macOS app, which is followed, does not.
        let ours = NotificationView { participating_only: true, ..Default::default() }
            .matches(&Notification { reason: reason.into(), ..notifications_sample() });
        let theirs = entry["participating"].as_bool().unwrap();
        assert_eq!(ours, theirs || reason == "manual", "{reason:?}");
    }
    for entry in texts["types"].items() {
        let kind = entry["type"].text().unwrap();
        assert_eq!(Some(type_text(kind).as_str()), entry["text"].text(), "{kind:?}");
    }
}

fn notifications_sample() -> Notification {
    Notification {
        id: "1".into(),
        unread: true,
        reason: String::new(),
        updated_at: String::new(),
        title: String::new(),
        subject_type: "Issue".into(),
        repo: "a/b".into(),
        web_url: String::new(),
        number: None,
    }
}

#[test]
fn the_detail_of_a_pull_request_maps_as_the_extension_does_on_the_board_and_on_odd_nodes() {
    use atlas_github::pull_detail::map_pull_request_detail;
    let Some(dump) = pull_details() else { return eprintln!("skipped: needs node and the extension in apps/vscode") };
    let cases = dump["cases"].as_array().unwrap();
    assert!(cases.len() >= 9, "the board's three and six odd nodes");
    let (mut mapped_count, mut dropped) = (0, 0);
    for case in cases {
        let (key, repo) = (case["key"].as_str().unwrap(), case["repo"].as_str().unwrap());
        let ours = map_pull_request_detail(&case["node"], repo);
        let theirs = &case["mapped"];
        if theirs.is_null() {
            assert!(ours.is_none(), "{key}: the extension drops it");
            dropped += 1;
            continue;
        }
        let ours = ours.unwrap_or_else(|| panic!("{key}: the extension maps it"));
        mapped_count += 1;
        let text = |name: &str| theirs[name].as_str().unwrap_or_default().to_string();
        assert_eq!(
            (ours.number, ours.title.as_str(), ours.url.as_str()),
            (theirs["number"].as_i64().unwrap(), text("title").as_str(), text("url").as_str()),
            "{key}"
        );
        assert_eq!(
            (ours.lifecycle.as_str(), ours.is_draft, ours.author.as_str()),
            (text("state").as_str(), theirs["isDraft"].as_bool().unwrap(), text("author").as_str()),
            "{key}"
        );
        assert_eq!(
            (ours.created_at.as_str(), ours.branch.as_str(), ours.base.as_str()),
            (text("createdAt").as_str(), text("branch").as_str(), text("base").as_str()),
            "{key}"
        );
        assert_eq!(
            (ours.additions, ours.deletions, ours.changed_files),
            (
                theirs["additions"].as_i64().unwrap(),
                theirs["deletions"].as_i64().unwrap(),
                theirs["changedFiles"].as_i64().unwrap()
            ),
            "{key}"
        );
        assert_eq!(
            (ours.review.as_str(), ours.mergeable.as_str()),
            (text("review").as_str(), text("mergeable").as_str()),
            "{key}"
        );
        let requested: Vec<&str> =
            theirs["requested"].as_array().unwrap().iter().map(|who| who.as_str().unwrap()).collect();
        assert_eq!(ours.requested_reviewers, requested, "{key}: reviewers");
        let checks: Vec<Value> = ours
            .checks
            .iter()
            .map(|check| json!({"name": check.name, "status": check.status.as_str(), "startedAt": check.started_at, "completedAt": check.completed_at}))
            .collect();
        assert_eq!(Value::Array(checks), theirs["checks"], "{key}: checks");
        let files: Vec<Value> = ours
            .files
            .iter()
            .map(|file| json!({"path": file.path, "status": format!("{:?}", file.status), "additions": file.additions.unwrap_or(0), "deletions": file.deletions.unwrap_or(0)}))
            .collect();
        assert_eq!(Value::Array(files), theirs["files"], "{key}: files");
    }
    assert_eq!(
        (mapped_count, dropped),
        (cases.len() - 2, 2),
        "two nodes lack a number or an address and are dropped by both"
    );
}

fn comment_json(comment: &atlas_github::pull_conversation::ConversationComment) -> Value {
    json!({"id": comment.id, "author": comment.author, "avatarUrl": comment.avatar_url, "association": comment.association, "createdAt": comment.created_at,
        "html": comment.html, "url": comment.url, "diffHunk": comment.diff_hunk})
}

#[test]
fn the_conversation_of_a_pull_request_maps_as_the_extension_does_on_the_board_and_on_odd_nodes() {
    use atlas_github::pull_conversation::{ReviewVerdict, map_pull_conversation};
    let Some(dump) = pull_conversations() else {
        return eprintln!("skipped: needs node and the extension in apps/vscode");
    };
    let cases = dump["cases"].as_array().unwrap();
    assert!(cases.len() >= 6, "the board's two and four odd nodes");
    let (mut mapped_count, mut dropped) = (0, 0);
    for case in cases {
        let (key, repo) = (case["key"].as_str().unwrap(), case["repo"].as_str().unwrap());
        let ours = map_pull_conversation(&case["node"], repo);
        let theirs = &case["mapped"];
        if theirs.is_null() {
            assert!(ours.is_none(), "{key}: the extension drops it");
            dropped += 1;
            continue;
        }
        let ours = ours.unwrap_or_else(|| panic!("{key}: the extension maps it"));
        mapped_count += 1;
        let text = |name: &str| theirs[name].as_str().unwrap_or_default().to_string();
        let optional = |name: &str| theirs[name].as_str().map(str::to_string);
        assert_eq!(
            (ours.number, ours.title.as_str(), ours.url.as_str()),
            (theirs["number"].as_i64().unwrap(), text("title").as_str(), text("url").as_str()),
            "{key}"
        );
        assert_eq!(
            (ours.lifecycle.as_str(), ours.is_draft, ours.author.as_str(), ours.avatar_url.as_str()),
            (
                text("state").as_str(),
                theirs["isDraft"].as_bool().unwrap(),
                text("author").as_str(),
                text("avatarUrl").as_str()
            ),
            "{key}"
        );
        assert_eq!(
            (ours.created_at.as_str(), ours.branch.as_str(), ours.base.as_str()),
            (text("createdAt").as_str(), text("branch").as_str(), text("base").as_str()),
            "{key}"
        );
        assert_eq!(
            (ours.merged_at, ours.closed_at, ours.merged_by),
            (optional("mergedAt"), optional("closedAt"), optional("mergedBy")),
            "{key}"
        );
        assert_eq!(
            (ours.commit_count, ours.description_html.as_str(), ours.merge_status.as_str()),
            (theirs["commitCount"].as_i64().unwrap(), text("descriptionHtml").as_str(), text("mergeStatus").as_str()),
            "{key}"
        );
        let labels: Vec<Value> =
            ours.labels.iter().map(|label| json!({"name": label.name, "color": label.color})).collect();
        assert_eq!(Value::Array(labels), theirs["labels"], "{key}: labels");
        assert_eq!(json!(ours.assignees), theirs["assignees"], "{key}: assignees");
        assert_eq!(
            (ours.comment_count, ours.review_count, ours.thread_count),
            (
                theirs["commentCount"].as_i64().unwrap(),
                theirs["reviewCount"].as_i64().unwrap(),
                theirs["threadCount"].as_i64().unwrap()
            ),
            "{key}: totals"
        );
        assert_eq!(
            Value::Array(ours.comments.iter().map(comment_json).collect()),
            theirs["comments"],
            "{key}: comments"
        );
        let reviews: Vec<Value> = ours
            .reviews
            .iter()
            .map(|review| {
                let verdict = match review.verdict {
                    ReviewVerdict::Approved => "approved",
                    ReviewVerdict::ChangesRequested => "changesRequested",
                    ReviewVerdict::Commented => "commented",
                    ReviewVerdict::Dismissed => "dismissed",
                    ReviewVerdict::Pending => "pending",
                };
                json!({"id": review.id, "author": review.author, "avatarUrl": review.avatar_url, "verdict": verdict, "submittedAt": review.submitted_at, "html": review.html, "url": review.url})
            })
            .collect();
        assert_eq!(Value::Array(reviews), theirs["reviews"], "{key}: reviews");
        let threads: Vec<Value> = ours
            .threads
            .iter()
            .map(|thread| json!({"id": thread.id, "path": thread.path, "line": thread.line, "isResolved": thread.is_resolved, "isOutdated": thread.is_outdated,
                "comments": thread.comments.iter().map(comment_json).collect::<Vec<_>>()}))
            .collect();
        assert_eq!(Value::Array(threads), theirs["threads"], "{key}: threads");
    }
    assert_eq!((mapped_count, dropped), (cases.len() - 1, 1), "one node has no number and is dropped by both");
}
