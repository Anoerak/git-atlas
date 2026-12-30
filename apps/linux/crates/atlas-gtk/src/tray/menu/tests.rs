use super::*;

fn pull(number: i64, title: &str) -> PullItem {
    PullItem {
        label: format!("#{number} {title} (review asked)"),
        url: format!("https://github.com/o/r/pull/{number}"),
        reference: format!("o/r#{number}"),
    }
}

fn thread(id: &str, title: &str, url: &str) -> ThreadItem {
    ThreadItem { label: format!("{title} \u{b7} r"), id: id.into(), url: url.into() }
}

fn busy() -> View {
    let mut view = View::nothing();
    view.pulls = "Pull requests (2 need you)".into();
    view.inbox = "Inbox (3 unread)".into();
    view.pull_items = vec![pull(12, "Add the views"), pull(7, "Fix_the_thing")];
    view.thread_items =
        vec![thread("t1", "A thread", "https://github.com/o/r/issues/3"), thread("t2", "No address", "")];
    view
}

fn all() -> Vec<Entry> {
    entries(&View::nothing())
}

fn labels(entries: &[Entry]) -> Vec<&str> {
    entries.iter().filter(|entry| !entry.is_separator()).map(|entry| entry.label.as_str()).collect()
}

// The children of a node are an array of variants: each is boxed, and the node is in the box.
fn root_children(whole: &Variant) -> Vec<Variant> {
    whole.child_value(2).iter().map(|boxed| boxed.as_variant().expect("a boxed node")).collect()
}

#[test]
fn the_xml_parses_and_the_layout_has_the_shape_the_protocol_names() {
    gio::DBusNodeInfo::for_xml(XML).expect("the XML parses");
    let whole = layout(&all(), 0, -1).expect("the root");
    assert_eq!(whole.type_().as_str(), "(ia{sv}av)");
    assert_eq!(whole.child_value(2).n_children(), 7, "seven entries under the root when nothing needs the user");
    let one = layout(&all(), 5, -1).expect("an entry");
    assert_eq!(one.type_().as_str(), "(ia{sv}av)");
    assert!(layout(&all(), 99, -1).is_none());
}

#[test]
fn a_click_runs_the_action_of_the_entry_and_nothing_else_does() {
    let menu = all();
    assert_eq!(action_of(&menu, 1, "clicked"), Some(Run::Action("open-repository")));
    assert_eq!(action_of(&menu, 2, "clicked"), Some(Run::Action("open-pulls")));
    assert_eq!(action_of(&menu, 3, "clicked"), Some(Run::Action("open-inbox")));
    assert_eq!(action_of(&menu, 5, "clicked"), Some(Run::Action("open-settings")));
    assert_eq!(action_of(&menu, 6, "clicked"), Some(Run::Action("quit")));
    assert_eq!(action_of(&menu, 4, "clicked"), None, "a separator does nothing");
    assert_eq!(action_of(&menu, 1, "hovered"), None);
    assert_eq!(action_of(&menu, 77, "clicked"), None);
}

#[test]
fn the_labels_carry_the_counts_of_the_view() {
    let mut view = View::nothing();
    view.pulls = "Pull requests (2 need you)".into();
    view.inbox = "Inbox (3 unread)".into();
    let labels: Vec<String> = entries(&view).into_iter().map(|entry| entry.label).collect();
    assert_eq!(labels[1..3], ["Pull requests (2 need you)", "Inbox (3 unread)"]);
}

#[test]
fn the_group_of_properties_answers_for_the_ids_asked_or_for_all() {
    assert_eq!(group(&all(), &[]).len(), 7);
    let two = group(&all(), &[2, 99]);
    assert_eq!(two.len(), 1);
    assert_eq!(two[0].0, 2);
    assert_eq!(group(&all(), &[]).to_variant().type_().as_str(), "a(ia{sv})");
}

#[test]
fn what_needs_the_user_is_listed_between_the_fixed_entries_each_with_a_submenu() {
    let menu = entries(&busy());
    assert_eq!(
        labels(&menu),
        [
            "Open Git Atlas",
            "Pull requests (2 need you)",
            "Inbox (3 unread)",
            "#12 Add the views (review asked)",
            "#7 Fix_the_thing (review asked)",
            "A thread \u{b7} r",
            "No address \u{b7} r",
            "Quiet for 1 hour",
            "Settings",
            "Quit Git Atlas"
        ]
    );
    let separators: Vec<i32> = menu.iter().filter(|entry| entry.is_separator()).map(|entry| entry.id).collect();
    assert_eq!(separators, [4, 7], "one before the lists and one after");
    let whole = layout(&menu, 0, -1).expect("the root");
    let children = root_children(&whole);
    assert_eq!(children.len(), 12);
    let first_item = &children[4];
    assert_eq!(
        first_item.child_value(2).n_children(),
        5,
        "a pull request's submenu is in the layout when all levels are asked"
    );
    let props: Props = first_item.child_value(1).get().expect("properties");
    assert_eq!(props["children-display"].get::<String>().as_deref(), Some("submenu"));
}

#[test]
fn the_depth_the_host_asks_for_is_the_depth_it_gets() {
    let menu = entries(&busy());
    let flat_root = layout(&menu, 0, 1).expect("one level");
    assert!(
        root_children(&flat_root).iter().all(|child| child.child_value(2).n_children() == 0),
        "no grandchildren at depth one"
    );
    let none = layout(&menu, 0, 0).expect("no level");
    assert_eq!(none.child_value(2).n_children(), 0);
    let item = menu.iter().find(|entry| !entry.children.is_empty()).expect("an item").id;
    assert_eq!(layout(&menu, item, 1).expect("its submenu").child_value(2).n_children(), 5);
    assert_eq!(layout(&menu, item, 0).expect("itself").child_value(2).n_children(), 0);
}

#[test]
fn a_pull_request_has_the_entries_of_its_row_and_each_runs_what_the_app_runs() {
    let menu = entries(&busy());
    let item = menu.iter().find(|entry| entry.label.starts_with("#12")).expect("the pull request");
    assert!(item.run.is_none(), "the item itself opens its submenu and runs nothing");
    assert_eq!(labels(&item.children), ["Open on GitHub", "Show in Git Atlas", "Copy Link", "Copy Reference"]);
    let url = "https://github.com/o/r/pull/12".to_string();
    let run = |position: usize| item.children[position].run.clone();
    assert_eq!(run(0), Some(Run::Notice(Target::Web(url.clone()))));
    assert_eq!(run(1), Some(Run::Notice(Target::Pull(url.clone()))));
    assert_eq!(run(3), Some(Run::Copy(url)));
    assert_eq!(run(4), Some(Run::Copy("o/r#12".into())));
    assert_eq!(action_of(&menu, item.children[0].id, "clicked"), run(0), "found by id from the root");
}

#[test]
fn a_thread_has_done_and_mute_and_only_what_its_address_allows() {
    let menu = entries(&busy());
    let with = menu.iter().find(|entry| entry.label.starts_with("A thread")).expect("a thread with an address");
    assert_eq!(labels(&with.children), ["Open on GitHub", "Done", "Mute", "Copy Link"]);
    let done = with.children.iter().find(|entry| entry.label == "Done").expect("Done");
    let mute = with.children.iter().find(|entry| entry.label == "Mute").expect("Mute");
    assert_eq!(done.run, Some(Run::Thread { id: "t1".into(), mute: false }));
    assert_eq!(mute.run, Some(Run::Thread { id: "t1".into(), mute: true }));
    let without = menu.iter().find(|entry| entry.label.starts_with("No address")).expect("a thread without one");
    assert_eq!(labels(&without.children), ["Done", "Mute"], "nothing to open or copy");
}

#[test]
fn the_id_of_an_item_follows_what_it_is_and_an_old_one_names_nothing() {
    let before = entries(&busy());
    let mut moved = busy();
    moved.pull_items.reverse();
    let after = entries(&moved);
    let id_of =
        |menu: &[Entry], text: &str| menu.iter().find(|entry| entry.label.starts_with(text)).expect("the item").id;
    assert_eq!(id_of(&before, "#12"), id_of(&after, "#12"), "the list moved, the pull request kept its id");
    assert_eq!(id_of(&before, "A thread"), id_of(&after, "A thread"));
    let mut gone = busy();
    gone.thread_items.remove(0);
    let done = before.iter().find(|entry| entry.label.starts_with("A thread")).expect("the thread").children[2].id;
    assert!(
        action_of(&entries(&gone), done, "clicked").is_none(),
        "a click on Done of a thread that has left does nothing"
    );
}

#[test]
fn every_id_in_the_menu_is_its_own() {
    let mut view = busy();
    view.pull_items = (1..=5).map(|n| pull(n, "T")).collect();
    view.thread_items = (1..=5).map(|n| thread(&format!("t{n}"), "T", "https://github.com/o/r/issues/1")).collect();
    let menu = entries(&view);
    let mut ids: Vec<i32> = flat(&menu).into_iter().map(|entry| entry.id).collect();
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count);
    assert!(ids.iter().all(|id| *id > 0));
    let mut taken = vec![];
    let first = item_id("same", &mut taken);
    let second = item_id("same", &mut taken);
    assert_ne!(first, second, "two items that hash alike are told apart");
}

#[test]
fn an_underscore_in_a_title_is_written_twice_so_the_host_shows_it() {
    let menu = entries(&busy());
    let item = menu.iter().find(|entry| entry.label.starts_with("#7")).expect("the item");
    let props = props(item);
    assert_eq!(props["label"].get::<String>().as_deref(), Some("#7 Fix__the__thing (review asked)"));
    assert_eq!(plain("no underscore"), "no underscore");
}

#[test]
fn a_separator_has_no_label_and_a_submenu_names_its_display() {
    let separator = props(&Entry::separator(4));
    assert_eq!(separator["type"].get::<String>().as_deref(), Some("separator"));
    assert!(!separator.contains_key("label"));
    let plain_entry = props(&leaf(1, "Open", Run::Action("x")));
    assert!(!plain_entry.contains_key("children-display"));
}

#[test]
fn the_quiet_entry_starts_the_hour_and_then_ends_it() {
    let mut view = View::nothing();
    assert!(labels(&entries(&view)).contains(&"Quiet for 1 hour"));
    view.quiet = true;
    let on = entries(&view);
    assert!(labels(&on).contains(&"End the quiet hour") && !labels(&on).contains(&"Quiet for 1 hour"));
    assert_eq!(action_of(&on, 8, "clicked"), Some(Run::Action("quiet-hour")));
}
