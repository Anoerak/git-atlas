mod support;

use std::collections::HashSet;

use atlas_core::buckets::{bucket_of, local_offset};
use atlas_core::git::RunOptions;
use atlas_core::list_rows::{ListContext, ListRow, ViewOptions, build_list_rows};
use atlas_core::{GraphFilter, GraphRow, read_graph};
use support::list_rows_parity::{self, Case};
use support::{Repo, busy};

// 2023-12-23 12:00:00 UTC.
const NOON: i64 = 1_703_332_800;
const DAY: i64 = 86_400;

fn utc(_: i64) -> i64 {
    0
}

// The root commit, then these commits one after another on main, the times given oldest first. The last one is the tip.
fn line(times: &[i64]) -> Repo {
    let repo = Repo::new();
    repo.commit_file("root", "a.txt", "a\n");
    let mut stream = String::new();
    for (index, time) in times.iter().enumerate() {
        let message = format!("plain {index}");
        stream += &format!(
            "commit refs/heads/main\nauthor Ada Lovelace <ada@example.com> {time} +0000\ncommitter Ada Lovelace <ada@example.com> {time} +0000\ndata {}\n{message}\n",
            message.len()
        );
        if index == 0 {
            stream += "from refs/heads/main^0\n";
        }
        stream += "\n";
    }
    let options = RunOptions { stdin: Some(stream.into_bytes()), ..RunOptions::default() };
    repo.git().run_with(&["fast-import", "--quiet"], options).unwrap();
    repo.sh(&["reset", "-q", "--hard"]);
    repo
}

fn commits(repo: &Repo) -> Vec<GraphRow> {
    read_graph(&repo.git(), &GraphFilter::default(), 100)
        .unwrap()
        .rows
        .into_iter()
        .filter(|row| row.wip.is_none())
        .collect()
}

fn shape(rows: &[ListRow]) -> String {
    rows.iter()
        .map(|row| match row {
            ListRow::Commit(row) => format!("c:{}", row.subject),
            ListRow::Run { rows, .. } => format!("run:{}", rows.len()),
            ListRow::Sep { label, count, .. } => format!("sep:{label}:{count}"),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn context() -> ListContext {
    ListContext { now: NOON, ..ListContext::default() }
}

fn folding(length: usize) -> ViewOptions {
    ViewOptions { collapse_runs: true, run_length: length, separators: false }
}

#[test]
fn headings_name_the_day_the_week_and_the_month() {
    let at = |ago: i64| bucket_of(NOON - ago, NOON, &utc);
    let named = |rank: u32, label: &str| (rank, label.to_string());
    let of = |ago: i64| {
        let bucket = at(ago);
        (bucket.rank, bucket.label)
    };
    assert_eq!(of(-3600), named(0, "Today"), "an hour ahead of the clock is still today");
    assert_eq!(of(0), named(0, "Today"));
    assert_eq!(of(11 * 3600 + 59 * 60), named(0, "Today"), "just after midnight");
    assert_eq!(
        of(12 * 3600 + 1),
        named(1, "Yesterday"),
        "a second before midnight is yesterday, whatever the hours since"
    );
    assert_eq!(of(DAY + 12 * 3600), named(1, "Yesterday"));
    assert_eq!(of(DAY + 12 * 3600 + 1), named(2, "Last 7 days"));
    assert_eq!(of(6 * DAY), named(2, "Last 7 days"));
    assert_eq!(of(6 * DAY + 12 * 3600), named(2, "Last 7 days"));
    assert_eq!(
        of(6 * DAY + 12 * 3600 + 1),
        named(3, "Earlier in December"),
        "seven days back is the first day outside the week"
    );
    assert_eq!(of(22 * DAY), named(3, "Earlier in December"), "December 1st");
    assert_eq!(of(22 * DAY + 12 * 3600 + 1), named(4, "November"));
    assert_eq!(of(80 * DAY), named(5, "October"));
    assert_eq!(of(200 * DAY), named(9, "June"));
    assert_eq!(of(400 * DAY), named(16, "November 2022"), "another year carries the year");
}

#[test]
fn a_day_is_a_day_of_the_local_calendar() {
    // At noon UTC on the 23rd it is 21:00 in Tokyo and 07:00 in New York. A commit from 21:00 UTC the day before is 06:00 on the
    // 23rd in Tokyo, which is today, and 16:00 on the 22nd in New York, which is yesterday.
    let tokyo = |_: i64| 9 * 3600;
    let new_york = |_: i64| -5 * 3600;
    let at = NOON - 15 * 3600;
    assert_eq!(bucket_of(at, NOON, &tokyo).label, "Today", "06:00 on the 23rd in Tokyo");
    assert_eq!(bucket_of(at, NOON, &new_york).label, "Yesterday", "16:00 on the 22nd in New York");
    assert_eq!(bucket_of(at, NOON, &utc).label, "Yesterday");
}

#[test]
fn a_day_that_lasts_23_hours_still_counts_as_one_day() {
    // The clocks of a zone go forward at 12:00 UTC on one day: before it the offset is 0, after it 3600. The first local midnight
    // after the change is at 23:00 UTC that day, only 11 hours later than the change itself.
    let day_start = 1_700_000_000_i64.div_euclid(DAY) * DAY + 10 * DAY;
    let step = day_start + 12 * 3600;
    let zone = move |epoch: i64| if epoch < step { 0 } else { 3600 };
    let midnight = day_start + DAY - 3600;
    let now = midnight + 30 * 60;
    assert_eq!(bucket_of(midnight - 60, now, &zone).label, "Yesterday", "a minute before local midnight");
    assert_eq!(bucket_of(midnight + 60, now, &zone).label, "Today", "a minute after");
    // The day before lasted 24 hours and this one 23: a commit from 20 hours before local midnight is still yesterday's.
    assert_eq!(bucket_of(midnight - 20 * 3600, now, &zone).label, "Yesterday");
}

#[test]
fn the_months_of_a_year_and_across_a_new_year() {
    let mid_january = 1_705_320_000; // 2024-01-15 12:00 UTC
    assert_eq!(bucket_of(mid_january - 20 * DAY, mid_january, &utc).label, "December 2023");
    assert_eq!(bucket_of(mid_january - 12 * DAY, mid_january, &utc).label, "Earlier in January");
    assert_eq!(bucket_of(mid_january - 380 * DAY, mid_january, &utc).rank, 3 + 13);
}

#[test]
fn plain_commits_fold_into_one_run_but_the_tip_and_the_root_stay() {
    let repo = line(&(0..10).map(|index| NOON - 3 * DAY + index * 60).collect::<Vec<_>>());
    let rows = commits(&repo);
    let context = ListContext { head_hash: Some(rows[0].hash.clone()), ..context() };
    assert_eq!(shape(&build_list_rows(&rows, &folding(3), &context, &utc)), "c:plain 9 run:9 c:root");
    assert!(
        shape(&build_list_rows(&rows, &folding(10), &context, &utc)).starts_with("c:plain 9 c:plain 8"),
        "a longer threshold leaves them alone"
    );
    assert_eq!(build_list_rows(&rows, &ViewOptions::default(), &context, &utc).len(), rows.len(), "off: nothing folds");
}

#[test]
fn the_selected_pinned_and_opened_commits_break_or_open_a_run() {
    let repo = line(&(0..12).map(|index| NOON - 3 * DAY + index * 60).collect::<Vec<_>>());
    let rows = commits(&repo);
    let middle = rows[6].hash.clone();
    let broken = "c:plain 11 run:5 c:plain 5 run:5 c:root";
    assert_eq!(
        shape(&build_list_rows(&rows, &folding(3), &ListContext { selected: Some(middle.clone()), ..context() }, &utc)),
        broken
    );
    assert_eq!(
        shape(&build_list_rows(
            &rows,
            &folding(3),
            &ListContext { pinned: HashSet::from([middle]), ..context() },
            &utc
        )),
        broken
    );
    let opened = ListContext { expanded: HashSet::from([rows[1].hash.clone()]), ..context() };
    assert!(shape(&build_list_rows(&rows, &folding(3), &opened, &utc)).starts_with("c:plain 11 c:plain 10 c:plain 9"));
}

#[test]
fn a_run_is_named_by_its_first_commit_and_keeps_its_commits_in_order() {
    let repo = line(&(0..6).map(|index| NOON - 3 * DAY + index * 60).collect::<Vec<_>>());
    let rows = commits(&repo);
    let list = build_list_rows(&rows, &folding(2), &context(), &utc);
    let Some(ListRow::Run { id, rows: run }) = list.iter().find(|row| matches!(row, ListRow::Run { .. })) else {
        panic!("no run in {}", shape(&list))
    };
    assert_eq!(id, &run[0].hash);
    assert_eq!(
        run.iter().map(|row| row.subject.as_str()).collect::<Vec<_>>(),
        ["plain 4", "plain 3", "plain 2", "plain 1", "plain 0"],
        "newest first, the tip stays out"
    );
}

#[test]
fn headings_group_by_day_and_count_the_commits_under_them() {
    let repo = line(&[NOON - 40 * DAY, NOON - 40 * DAY + 60, NOON - 3 * DAY, NOON - DAY, NOON - 600]);
    let rows = commits(&repo);
    let list = build_list_rows(&rows, &ViewOptions { separators: true, ..ViewOptions::default() }, &context(), &utc);
    assert_eq!(
        shape(&list),
        "sep:Today:1 c:plain 4 sep:Yesterday:1 c:plain 3 sep:Last 7 days:1 c:plain 2 sep:November:3 c:plain 1 c:plain 0 c:root"
    );
    let counted: usize =
        list.iter().filter_map(|row| if let ListRow::Sep { count, .. } = row { Some(*count) } else { None }).sum();
    assert_eq!(counted, rows.len());
}

#[test]
fn a_heading_carries_the_lanes_that_go_on_below_the_row_before_it() {
    let repo = line(&[NOON - 3 * DAY, NOON - DAY]);
    let rows = commits(&repo);
    let list = build_list_rows(&rows, &ViewOptions { separators: true, ..ViewOptions::default() }, &context(), &utc);
    let segments: Vec<usize> = list
        .iter()
        .filter_map(|row| if let ListRow::Sep { segments, .. } = row { Some(segments.len()) } else { None })
        .collect();
    assert_eq!(segments[0], 0, "nothing above the first heading");
    assert!(segments[1..].iter().all(|count| *count == 1), "one lane goes on in a line of commits: {segments:?}");
}

#[test]
fn folding_does_not_cross_a_heading() {
    // Four commits this week and four from the week before, so that the two runs are under two headings.
    let times: Vec<i64> = (0..4)
        .map(|index| NOON - 10 * DAY + index * 60)
        .chain((0..4).map(|index| NOON - 3 * DAY + index * 60))
        .collect();
    let repo = line(&times);
    let rows = commits(&repo);
    let view = ViewOptions { collapse_runs: true, run_length: 3, separators: true };
    assert_eq!(
        shape(&build_list_rows(&rows, &view, &context(), &utc)),
        "sep:Last 7 days:4 c:plain 7 run:3 sep:Earlier in December:4 run:4 sep:November:1 c:root"
    );
    let joined = ViewOptions { separators: false, ..view };
    assert!(
        shape(&build_list_rows(&rows, &joined, &context(), &utc)).starts_with("c:plain 7 run:7"),
        "without headings the two runs are one"
    );
}

#[test]
fn the_uncommitted_row_is_dated_now_and_is_not_counted() {
    let repo = line(&[NOON - 3 * DAY]);
    repo.write("a.txt", "changed\n");
    let rows = read_graph(&repo.git(), &GraphFilter::default(), 100).unwrap().rows;
    assert!(rows[0].wip.is_some());
    let list =
        build_list_rows(&rows, &ViewOptions { separators: true, collapse_runs: true, run_length: 2 }, &context(), &utc);
    assert!(matches!(&list[0], ListRow::Sep { label, count: 0, .. } if label == "Today"), "{}", shape(&list));
    assert!(matches!(&list[1], ListRow::Commit(row) if row.wip.is_some()));
}

#[test]
fn the_extensions_headings_and_list_rows_are_the_same() {
    if !list_rows_parity::available() {
        return;
    }
    let repo = busy();
    let busy_graph = read_graph(&repo.git(), &GraphFilter::default(), 100).unwrap();
    let times: Vec<i64> = (0..6)
        .map(|index| NOON - 40 * DAY + index * 60)
        .chain((0..8).map(|index| NOON - 9 * DAY + index * 90))
        .chain((0..5).map(|index| NOON - 2 * DAY + index * 60))
        .chain([NOON - 600])
        .collect();
    let spread = line(&times);
    let spread_graph = read_graph(&spread.git(), &GraphFilter::default(), 100).unwrap();

    let cases = |graph: &atlas_core::GraphData| -> Vec<Case> {
        let hashes: Vec<String> = graph.rows.iter().map(|row| row.hash.clone()).collect();
        let at = |index: usize| hashes[index.min(hashes.len() - 1)].clone();
        let mut all = Vec::new();
        for (now_name, now) in [("noon", NOON), ("later", NOON + 9 * DAY + 7 * 3600), ("long after", NOON + 400 * DAY)]
        {
            for collapse in [false, true] {
                for length in [2usize, 3, 5] {
                    for separators in [false, true] {
                        let view = ViewOptions { collapse_runs: collapse, run_length: length, separators };
                        let contexts = [
                            ("plain", ListContext { now, ..ListContext::default() }),
                            ("head", ListContext { now, head_hash: graph.head_hash.clone(), ..ListContext::default() }),
                            (
                                "selected",
                                ListContext { now, selected: Some(at(hashes.len() / 2)), ..ListContext::default() },
                            ),
                            (
                                "pinned",
                                ListContext { now, pinned: HashSet::from([at(3), at(7)]), ..ListContext::default() },
                            ),
                            (
                                "opened",
                                ListContext {
                                    now,
                                    expanded: HashSet::from([at(1), at(2), at(4)]),
                                    ..ListContext::default()
                                },
                            ),
                        ];
                        for (name, context) in contexts {
                            all.push(Case {
                                name: format!("{now_name}-{collapse}-{length}-{separators}-{name}"),
                                view: view.clone(),
                                context,
                            });
                        }
                    }
                }
            }
        }
        all
    };
    let dates: Vec<(i64, i64)> = [
        -7200,
        0,
        600,
        43_200,
        43_201,
        86_400,
        129_600,
        4 * DAY,
        6 * DAY,
        6 * DAY + 43_200,
        7 * DAY,
        12 * DAY,
        16 * DAY,
        17 * DAY,
        45 * DAY,
        200 * DAY,
        400 * DAY,
        800 * DAY,
    ]
    .iter()
    .flat_map(|ago| [(NOON - ago, NOON), (NOON + 20 * DAY + 3 * 3600 - ago, NOON + 20 * DAY + 3 * 3600)])
    .collect();

    for (graph, name) in [(&busy_graph, "busy"), (&spread_graph, "spread")] {
        let cases = cases(graph);
        list_rows_parity::same_as_extension(graph, &cases, &dates, &utc, Some("UTC"), &format!("{name} in UTC"));
        list_rows_parity::same_as_extension(
            graph,
            &cases,
            &dates,
            &|_| 9 * 3600,
            Some("Etc/GMT-9"),
            &format!("{name} at +9"),
        );
        list_rows_parity::same_as_extension(
            graph,
            &cases,
            &dates,
            &|_| -5 * 3600,
            Some("Etc/GMT+5"),
            &format!("{name} at -5"),
        );
        list_rows_parity::same_as_extension(
            graph,
            &cases,
            &dates,
            &local_offset,
            None,
            &format!("{name} in the zone of this machine"),
        );
    }
}

#[test]
fn a_run_is_drawn_as_one_line_down_its_column_with_what_passes_by() {
    use atlas_core::SegmentKind;
    use atlas_core::list_rows::straight_through;
    let repo = busy();
    let graph = read_graph(&repo.git(), &GraphFilter::default(), 100).unwrap();
    for row in graph.rows.iter().filter(|row| row.wip.is_none()) {
        let stub = straight_through(&row.lane);
        assert_eq!(stub.column, row.lane.column);
        assert!(!stub.merge, "{}: a run has no merge node", row.subject);
        assert!(stub.segments.iter().all(|segment| segment.kind == SegmentKind::Through), "{}", row.subject);
        let passing = row.lane.segments.iter().filter(|segment| segment.kind == SegmentKind::Through).count();
        let has_own = row.lane.segments.iter().any(|segment| segment.kind != SegmentKind::Through);
        assert_eq!(stub.segments.len(), passing + usize::from(has_own), "{}", row.subject);
        if has_own {
            let line = stub.segments.last().unwrap();
            assert_eq!((line.from, line.to), (row.lane.column, row.lane.column), "{}", row.subject);
        }
    }
}

#[test]
fn a_run_takes_the_colour_of_the_lane_it_goes_down() {
    use atlas_core::list_rows::straight_through;
    let repo = line(&[NOON - 3 * DAY, NOON - 3 * DAY + 60, NOON - 3 * DAY + 120]);
    let rows = commits(&repo);
    let plain = &rows[1];
    let own = plain.lane.segments.iter().rev().find(|segment| segment.kind == atlas_core::SegmentKind::Out).unwrap();
    assert_eq!(straight_through(&plain.lane).segments.last().unwrap().color, own.color);
}
