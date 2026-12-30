use atlas_github::attention::{UnreadThread, summarize_attention, summarize_pulls};
use atlas_github::notice_events::watched;
use atlas_github::pr_view::PrView;
use atlas_github::pull_request::{CheckCounts, ChecksState, MergeableState, PullRequest, ReviewState};
use atlas_github::pull_request_state::{PrState, needs_attention, pr_state};
use atlas_github::repo_names::{parse_remote_url, repo_labels};
use atlas_github::scopes::{PullsScope, all_pulls, base_groups, count, groups, scope_of};
use atlas_github::sections::{SectionId, filter_sections, group_pull_requests, summarize_counts};
use atlas_github::time::parse_timestamp_ms;

const NOW: &str = "2026-12-16T09:00:00Z";

fn now() -> i64 {
    parse_timestamp_ms(NOW).unwrap()
}

fn pr(number: i64, repo: &str, updated: &str) -> PullRequest {
    PullRequest {
        number,
        title: format!("Change {number}"),
        url: format!("https://github.com/{repo}/pull/{number}"),
        repo: repo.into(),
        is_draft: false,
        created_at: "2026-11-01T00:00:00Z".into(),
        updated_at: updated.into(),
        author: "mira-k".into(),
        author_is_bot: false,
        branch: "work".into(),
        is_cross_repository: false,
        labels: vec![],
        mergeable: MergeableState::Mergeable,
        checks: ChecksState::None,
        check_counts: None::<CheckCounts>,
        review: ReviewState::None,
        has_pending_review_requests: false,
        author_avatar: None,
    }
}

fn numbers(prs: &[PullRequest]) -> Vec<i64> {
    prs.iter().map(|pr| pr.number).collect()
}

#[test]
fn a_section_is_newest_first_then_the_higher_number() {
    let mine = [
        pr(1, "a/x", "2026-12-15T00:00:00Z"),
        pr(2, "a/x", "2026-12-16T00:00:00Z"),
        pr(3, "a/x", "2026-12-15T00:00:00Z"),
        pr(4, "a/x", "2026-12-15T00:00:00.500Z"),
    ];
    let sections = group_pull_requests(&mine, &[], 30, false, now());
    assert_eq!(numbers(sections.prs(SectionId::Mine)), [2, 4, 3, 1]);
}

#[test]
fn a_timestamp_that_cannot_be_read_sorts_last_and_counts_as_stale() {
    let mine = [pr(1, "a/x", "garbage"), pr(2, "a/x", "2026-12-16T00:00:00Z")];
    let sections = group_pull_requests(&mine, &[], 30, false, now());
    assert_eq!(numbers(sections.prs(SectionId::Mine)), [2]);
    assert_eq!(numbers(sections.prs(SectionId::Old)), [1]);
}

#[test]
fn the_sections_split_mine_by_draft_staleness_and_waiting() {
    let mut waiting = pr(10, "a/x", "2026-12-16T00:00:00Z");
    waiting.has_pending_review_requests = true;
    let mut required = pr(11, "a/x", "2026-12-15T00:00:00Z");
    required.review = ReviewState::Required;
    let mut draft = pr(12, "a/x", "2026-12-16T00:00:00Z");
    draft.is_draft = true;
    let stale = pr(13, "a/x", "2026-10-01T00:00:00Z");
    let mut stale_waiting = pr(14, "a/x", "2026-10-01T00:00:00Z");
    stale_waiting.has_pending_review_requests = true;
    let sections = group_pull_requests(&[waiting, required, draft, stale, stale_waiting], &[], 30, false, now());
    assert_eq!(numbers(sections.prs(SectionId::Mine)), [10, 11]);
    assert_eq!(numbers(sections.prs(SectionId::Waiting)), [10, 11]);
    assert_eq!(numbers(sections.prs(SectionId::Drafts)), [12]);
    assert_eq!(numbers(sections.prs(SectionId::Old)), [14, 13], "the same time, so the higher number first");
    assert!(sections.prs(SectionId::Review).is_empty());
}

#[test]
fn the_review_list_leaves_out_drafts_my_own_and_with_the_setting_bots() {
    let mine = [pr(1, "a/x", "2026-12-16T00:00:00Z")];
    let mut draft = pr(2, "a/y", "2026-12-16T00:00:00Z");
    draft.is_draft = true;
    let mut bot = pr(3, "a/y", "2026-12-16T00:00:00Z");
    bot.author_is_bot = true;
    let review = [
        pr(1, "a/x", "2026-12-16T00:00:00Z"),
        draft,
        bot,
        pr(4, "a/y", "2026-12-15T00:00:00Z"),
        pr(4, "a/y", "2026-12-15T00:00:00Z"),
    ];
    assert_eq!(numbers(group_pull_requests(&mine, &review, 30, false, now()).prs(SectionId::Review)), [3, 4]);
    assert_eq!(numbers(group_pull_requests(&mine, &review, 30, true, now()).prs(SectionId::Review)), [4]);
}

#[test]
fn a_duplicate_in_mine_is_listed_once() {
    let one = pr(1, "a/x", "2026-12-16T00:00:00Z");
    assert_eq!(group_pull_requests(&[one.clone(), one], &[], 30, false, now()).prs(SectionId::Mine).len(), 1);
}

#[test]
fn repositories_group_newest_first_inside_and_by_label_between() {
    let mine = [
        pr(1, "zeta/ui", "2026-12-16T00:00:00Z"),
        pr(2, "acme/api", "2026-12-14T00:00:00Z"),
        pr(3, "zeta/ui", "2026-12-15T00:00:00Z"),
        pr(4, "Beta/api", "2026-12-13T00:00:00Z"),
    ];
    let sections = group_pull_requests(&mine, &[], 30, false, now());
    let groups: Vec<(String, String, Vec<i64>)> = sections
        .get(SectionId::Mine)
        .repos
        .iter()
        .map(|group| (group.repo.clone(), group.label.clone(), numbers(&group.prs)))
        .collect();
    assert_eq!(
        groups,
        [
            ("acme/api".into(), "acme/api".into(), vec![2]),
            ("Beta/api".into(), "Beta/api".into(), vec![4]),
            ("zeta/ui".into(), "ui".into(), vec![1, 3])
        ]
    );
}

#[test]
fn labels_are_short_unless_two_repositories_share_a_short_name() {
    let labels = repo_labels(&["a/api".into(), "b/api".into(), "a/ui".into(), "A/UI2".into(), "a/api".into()]);
    assert_eq!(
        (labels["a/api"].as_str(), labels["b/api"].as_str(), labels["a/ui"].as_str(), labels["A/UI2"].as_str()),
        ("a/api", "b/api", "ui", "UI2")
    );
}

#[test]
fn filtering_keeps_the_sections_and_their_order() {
    let mut failing = pr(1, "a/x", "2026-12-16T00:00:00Z");
    failing.checks = ChecksState::Failure;
    let sections = group_pull_requests(&[failing, pr(2, "a/y", "2026-12-15T00:00:00Z")], &[], 30, false, now());
    let kept = filter_sections(&sections, |pr| pr.checks == ChecksState::Failure);
    assert_eq!(
        (numbers(kept.prs(SectionId::Mine)), kept.get(SectionId::Mine).repos.len(), kept.prs(SectionId::Drafts).len()),
        (vec![1], 1, 0)
    );
    let counts = summarize_counts(&sections);
    assert_eq!((counts.mine, counts.failing, counts.review), (2, 1, 0));
}

#[test]
fn the_state_of_a_pull_request_goes_draft_then_review_then_waiting_then_open() {
    let mut p = pr(1, "a/x", "2026-12-16T00:00:00Z");
    assert_eq!(pr_state(&p), PrState::Open);
    p.has_pending_review_requests = true;
    assert_eq!(pr_state(&p), PrState::Waiting);
    p.review = ReviewState::Approved;
    assert_eq!(pr_state(&p), PrState::Approved);
    p.review = ReviewState::ChangesRequested;
    assert_eq!(pr_state(&p), PrState::ChangesRequested);
    p.is_draft = true;
    assert_eq!(pr_state(&p), PrState::Draft);
}

#[test]
fn a_red_build_a_change_request_or_a_conflict_needs_attention() {
    let mut p = pr(1, "a/x", "2026-12-16T00:00:00Z");
    assert!(!needs_attention(&p));
    p.checks = ChecksState::Failure;
    assert!(needs_attention(&p));
    p.checks = ChecksState::Pending;
    p.mergeable = MergeableState::Conflicting;
    assert!(needs_attention(&p));
    p.mergeable = MergeableState::Unknown;
    p.review = ReviewState::ChangesRequested;
    assert!(needs_attention(&p));
}

#[test]
fn the_view_ands_its_kinds_and_ors_the_values_of_one_kind() {
    let mut p = pr(1, "a/x", "2026-12-16T00:00:00Z");
    p.checks = ChecksState::Pending;
    p.author = "devon-t".into();
    let view = PrView {
        checks: vec![ChecksState::Failure, ChecksState::Pending],
        authors: vec!["devon-t".into(), "tomas-r".into()],
        ..PrView::default()
    };
    assert!(view.is_filtering() && view.matches(&p));
    assert!(!PrView { repos: vec!["a/y".into()], ..view.clone() }.matches(&p));
    assert!(!PrView { attention_only: true, ..view }.matches(&p));
    assert!(!PrView::default().is_filtering() && PrView::default().matches(&p));
}

#[test]
fn attention_counts_a_thread_once_and_other_unread_one_by_one() {
    let mut red = pr(5, "a/x", "2026-12-16T00:00:00Z");
    red.checks = ChecksState::Failure;
    let sections = group_pull_requests(
        &[red, pr(6, "a/x", "2026-12-16T00:00:00Z")],
        &[pr(7, "a/y", "2026-12-16T00:00:00Z")],
        30,
        false,
        now(),
    );
    let unread = [
        UnreadThread { id: "1".into(), repo: "a/y".into(), number: Some(7) },
        UnreadThread { id: "2".into(), repo: "a/y".into(), number: Some(8) },
        UnreadThread { id: "3".into(), repo: "a/y".into(), number: Some(8) },
        UnreadThread { id: "4".into(), repo: "a/y".into(), number: None },
        UnreadThread { id: "4".into(), repo: "a/y".into(), number: None },
    ];
    let attention = summarize_attention(Some(&sections), &unread);
    assert_eq!(
        (attention.review_requests, attention.needs_attention, attention.other_unread, attention.total),
        (1, 1, 2, 4)
    );
    let summary = summarize_pulls(Some(&sections), &attention);
    assert_eq!((summary.open, summary.need_you, summary.failing, summary.changes_requested), (3, 2, 1, 0));
    assert!(summarize_pulls(None, &attention).is_empty());
    assert_eq!(summarize_attention(None, &[]).total, 0);
}

#[test]
fn each_scope_lists_its_groups_and_the_table_filters_leave_out_empty_ones() {
    let mut red = pr(1, "a/x", "2026-12-16T00:00:00Z");
    red.checks = ChecksState::Failure;
    let mut draft = pr(3, "a/x", "2026-12-16T00:00:00Z");
    draft.is_draft = true;
    let sections = group_pull_requests(
        &[red, pr(2, "a/x", "2026-12-15T00:00:00Z"), draft, pr(4, "a/x", "2026-09-01T00:00:00Z")],
        &[pr(9, "b/y", "2026-12-16T00:00:00Z")],
        30,
        false,
        now(),
    );
    let titles = |scope| {
        base_groups(&sections, scope).into_iter().map(|group| (group.title, numbers(&group.prs))).collect::<Vec<_>>()
    };
    assert_eq!(
        titles(PullsScope::NeedsYou),
        [("WAITING FOR MY REVIEW".to_string(), vec![9]), ("MY PULL REQUESTS NEEDING ATTENTION".to_string(), vec![1])]
    );
    assert_eq!(titles(PullsScope::Mine), [("MY PULL REQUESTS".to_string(), vec![1, 2])]);
    assert_eq!(titles(PullsScope::Drafts), [("DRAFTS".to_string(), vec![3])]);
    assert_eq!(
        titles(PullsScope::AllOpen).iter().map(|(title, _)| title.as_str()).collect::<Vec<_>>(),
        ["WAITING FOR MY REVIEW", "MY PULL REQUESTS", "NO UPDATES FOR 30+ DAYS", "DRAFTS"]
    );
    assert_eq!((count(&sections, PullsScope::AllOpen), count(&sections, PullsScope::Mine)), (5, 2));
    let shown = groups(&sections, PullsScope::AllOpen, &PrView::default(), " #9 ");
    assert_eq!(shown.iter().map(|group| numbers(&group.prs)).collect::<Vec<_>>(), [vec![9]]);
    assert_eq!(
        groups(&sections, PullsScope::Mine, &PrView { attention_only: true, ..PrView::default() }, "")[0].prs.len(),
        1
    );
    assert!(groups(&sections, PullsScope::Mine, &PrView::default(), "nothing like this").is_empty());
    assert_eq!(all_pulls(&sections).len(), 5, "the waiting list repeats mine, so it is not part of it");
}

#[test]
fn a_click_on_a_notice_lands_in_the_first_scope_that_lists_the_pull_request() {
    let mut red = pr(1, "a/x", "2026-12-16T00:00:00Z");
    red.checks = ChecksState::Failure;
    let mut draft = pr(3, "a/x", "2026-12-16T00:00:00Z");
    draft.is_draft = true;
    let sections = group_pull_requests(
        &[red, pr(2, "a/x", "2026-12-15T00:00:00Z"), draft, pr(4, "a/x", "2026-09-01T00:00:00Z")],
        &[pr(9, "b/y", "2026-12-16T00:00:00Z")],
        30,
        false,
        now(),
    );
    let url = |number: i64, repo: &str| format!("https://github.com/{repo}/pull/{number}");
    assert_eq!(scope_of(&sections, &url(9, "b/y")), Some(PullsScope::NeedsYou), "a review asked of him");
    assert_eq!(scope_of(&sections, &url(1, "a/x")), Some(PullsScope::NeedsYou), "his own with red checks needs him");
    assert_eq!(scope_of(&sections, &url(2, "a/x")), Some(PullsScope::Mine));
    assert_eq!(scope_of(&sections, &url(3, "a/x")), Some(PullsScope::Drafts));
    assert_eq!(scope_of(&sections, &url(4, "a/x")), Some(PullsScope::AllOpen), "a stale one is only in all open");
    assert_eq!(scope_of(&sections, &url(5, "a/x")), None, "a merged one is in no list");
}

#[test]
fn the_notice_trackers_watch_his_pull_requests_and_drafts_and_the_reviews_asked_of_him() {
    let mut draft = pr(3, "a/x", "2026-12-16T00:00:00Z");
    draft.is_draft = true;
    let sections = group_pull_requests(
        &[pr(2, "a/x", "2026-12-15T00:00:00Z"), draft],
        &[pr(9, "b/y", "2026-12-16T00:00:00Z")],
        30,
        false,
        now(),
    );
    let (mine, review) = watched(&sections);
    let mut mine = numbers(&mine);
    mine.sort_unstable();
    assert_eq!((mine, numbers(&review)), (vec![2, 3], vec![9]));
}

#[test]
fn a_remote_address_names_a_host_an_owner_and_a_repository() {
    let some = |host: &str, owner: &str, name: &str| Some((host.to_string(), owner.to_string(), name.to_string()));
    let parsed = |url: &str| parse_remote_url(url).map(|remote| (remote.host, remote.owner, remote.name));
    assert_eq!(parsed("git@github.com:lumen-labs/harbor-api.git"), some("github.com", "lumen-labs", "harbor-api"));
    assert_eq!(
        parsed(" https://www.github.com/lumen-labs/harbor-api.git/ "),
        some("github.com", "lumen-labs", "harbor-api")
    );
    assert_eq!(parsed("ssh://git@ssh.github.com:443/a/b.git"), some("github.com", "a", "b"));
    assert_eq!(parsed("git@acme.ghe.com:team/tool"), some("acme.ghe.com", "team", "tool"));
    assert_eq!(parsed("https://x@Git.Example.org/a/my.git.repo"), some("git.example.org", "a", "my.git.repo"));
    assert_eq!(parsed("host.example.com:/a/b.git"), some("host.example.com", "a", "b"));
    for text in [
        "C:/repo/thing",
        "/Users/me/repo",
        "harbor:api",
        "",
        "https://github.com/onlyowner",
        "https://github.com/a/b/c",
        "https://nodot/a/b",
        "https://h.com:xx/a/b",
        "git@github.com:a",
    ] {
        assert_eq!(parsed(text), None, "{text:?}");
    }
}
