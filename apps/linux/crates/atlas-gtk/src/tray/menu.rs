//! The menu of the tray icon, as the dbusmenu protocol the hosts speak: entries under a root, each of which runs an action of the app,
//! and the pull requests and threads that need the user, each with a submenu of the entries its row has in the app. The words are the
//! view's, so the counts in them follow what needs the user.

use std::collections::HashMap;

use atlas_github::notice_plan::Target;
use gtk::gio::{self, prelude::*};
use gtk::glib::{self, Variant};

use super::view::{PullItem, ThreadItem, View};
use crate::i18n::tr;

pub const XML: &str = r#"<node>
  <interface name="com.canonical.dbusmenu">
    <property name="Version" type="u" access="read"/>
    <property name="TextDirection" type="s" access="read"/>
    <property name="Status" type="s" access="read"/>
    <property name="IconThemePath" type="as" access="read"/>
    <method name="GetLayout">
      <arg type="i" name="parentId" direction="in"/>
      <arg type="i" name="recursionDepth" direction="in"/>
      <arg type="as" name="propertyNames" direction="in"/>
      <arg type="u" name="revision" direction="out"/>
      <arg type="(ia{sv}av)" name="layout" direction="out"/>
    </method>
    <method name="GetGroupProperties">
      <arg type="ai" name="ids" direction="in"/>
      <arg type="as" name="propertyNames" direction="in"/>
      <arg type="a(ia{sv})" name="properties" direction="out"/>
    </method>
    <method name="GetProperty">
      <arg type="i" name="id" direction="in"/>
      <arg type="s" name="name" direction="in"/>
      <arg type="v" name="value" direction="out"/>
    </method>
    <method name="Event">
      <arg type="i" name="id" direction="in"/>
      <arg type="s" name="eventId" direction="in"/>
      <arg type="v" name="data" direction="in"/>
      <arg type="u" name="timestamp" direction="in"/>
    </method>
    <method name="EventGroup">
      <arg type="a(isvu)" name="events" direction="in"/>
      <arg type="ai" name="idErrors" direction="out"/>
    </method>
    <method name="AboutToShow">
      <arg type="i" name="id" direction="in"/>
      <arg type="b" name="needUpdate" direction="out"/>
    </method>
    <method name="AboutToShowGroup">
      <arg type="ai" name="ids" direction="in"/>
      <arg type="ai" name="updatesNeeded" direction="out"/>
      <arg type="ai" name="idErrors" direction="out"/>
    </method>
    <signal name="ItemsPropertiesUpdated">
      <arg type="a(ia{sv})" name="updatedProps"/>
      <arg type="a(ias)" name="removedProps"/>
    </signal>
    <signal name="LayoutUpdated">
      <arg type="u" name="revision"/>
      <arg type="i" name="parent"/>
    </signal>
    <signal name="ItemActivationRequested">
      <arg type="i" name="id"/>
      <arg type="u" name="timestamp"/>
    </signal>
  </interface>
</node>"#;

/// What a click on an entry does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Run {
    /// An action of the app that takes nothing.
    Action(&'static str),
    /// Something shown or opened, as a click on a notice does it: the `notice` action with `kind|value`.
    Notice(Target),
    /// An inbox thread done, or muted.
    Thread { id: String, mute: bool },
    /// Text for the clipboard.
    Copy(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: i32,
    pub label: String,
    /// What it runs; none for a separator and for an entry that only opens its submenu.
    pub run: Option<Run>,
    pub children: Vec<Entry>,
}

impl Entry {
    fn separator(id: i32) -> Self {
        Self { id, label: String::new(), run: None, children: Vec::new() }
    }

    fn is_separator(&self) -> bool {
        self.run.is_none() && self.children.is_empty()
    }
}

const FIRST_ITEM: i32 = 0x1000;
const ITEM_SLOTS: u32 = 0x4_0000;
/// Each item has eight ids: its own and up to seven for its submenu.
const ITEM_SPAN: i32 = 8;

/// The id of an item from what it is, not from where it stands: when the list moves between a host reading the menu and a click, the
/// click names an item that is no longer there and does nothing, rather than marking another thread done.
fn item_id(key: &str, taken: &mut Vec<i32>) -> i32 {
    let hash = key.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    let mut id = FIRST_ITEM + (hash % ITEM_SLOTS) as i32 * ITEM_SPAN;
    while taken.contains(&id) {
        id += ITEM_SPAN;
    }
    taken.push(id);
    id
}

fn leaf(id: i32, label: &str, run: Run) -> Entry {
    Entry { id, label: label.to_string(), run: Some(run), children: Vec::new() }
}

/// What a pull request's row offers in the app that a menu can do without a window of its own.
fn pull_entry(item: &PullItem, taken: &mut Vec<i32>) -> Entry {
    let id = item_id(&item.url, taken);
    let children = vec![
        leaf(id + 1, &crate::github::open_on(), Run::Notice(Target::Web(item.url.clone()))),
        leaf(id + 2, &tr("Show in Git Atlas"), Run::Notice(Target::Pull(item.url.clone()))),
        Entry::separator(id + 3),
        leaf(id + 4, &tr("Copy Link"), Run::Copy(item.url.clone())),
        leaf(id + 5, &tr("Copy Reference"), Run::Copy(item.reference.clone())),
    ];
    Entry { id, label: item.label.clone(), run: None, children }
}

/// What an inbox row offers: open it, settle it, copy its link. A thread with no address has no way to open or copy.
fn thread_entry(item: &ThreadItem, taken: &mut Vec<i32>) -> Entry {
    let id = item_id(&item.id, taken);
    let mut children = Vec::new();
    if !item.url.is_empty() {
        children.push(leaf(id + 1, &crate::github::open_on(), Run::Notice(Target::Web(item.url.clone()))));
        children.push(Entry::separator(id + 2));
    }
    children.push(leaf(id + 3, &tr("Done"), Run::Thread { id: item.id.clone(), mute: false }));
    children.push(leaf(id + 4, &tr("Mute"), Run::Thread { id: item.id.clone(), mute: true }));
    if !item.url.is_empty() {
        children.push(Entry::separator(id + 5));
        children.push(leaf(id + 6, &tr("Copy Link"), Run::Copy(item.url.clone())));
    }
    Entry { id, label: item.label.clone(), run: None, children }
}

pub fn entries(view: &View) -> Vec<Entry> {
    let mut all = vec![
        leaf(1, &tr("Open Git Atlas"), Run::Action("open-repository")),
        leaf(2, &view.pulls, Run::Action("open-pulls")),
        leaf(3, &view.inbox, Run::Action("open-inbox")),
        Entry::separator(4),
    ];
    let mut taken = Vec::new();
    all.extend(view.pull_items.iter().map(|item| pull_entry(item, &mut taken)));
    all.extend(view.thread_items.iter().map(|item| thread_entry(item, &mut taken)));
    if !view.pull_items.is_empty() || !view.thread_items.is_empty() {
        all.push(Entry::separator(7));
    }
    all.push(leaf(
        8,
        &if view.quiet { tr("End the quiet hour") } else { tr("Quiet for 1 hour") },
        Run::Action("quiet-hour"),
    ));
    all.push(leaf(5, &tr("Settings"), Run::Action("open-settings")));
    all.push(leaf(6, &tr("Quit Git Atlas"), Run::Action("quit")));
    all
}

type Props = HashMap<String, Variant>;
type Node = (i32, Props, Vec<Variant>);

/// A `_` in a label marks the key of the entry, as in a menu bar: a literal one is written twice.
fn plain(label: &str) -> String {
    label.replace('_', "__")
}

fn props(entry: &Entry) -> Props {
    let mut map = Props::new();
    if entry.is_separator() {
        map.insert("type".into(), "separator".to_variant());
    } else {
        map.insert("label".into(), plain(&entry.label).to_variant());
        map.insert("enabled".into(), true.to_variant());
        if !entry.children.is_empty() {
            map.insert("children-display".into(), "submenu".to_variant());
        }
    }
    map
}

/// The node of an entry and, down to `depth` levels (all of them when it is negative), what is under it.
fn node(id: i32, props: Props, below: &[Entry], depth: i32) -> Node {
    let children = if depth == 0 {
        Vec::new()
    } else {
        below.iter().map(|entry| node(entry.id, self::props(entry), &entry.children, depth - 1).to_variant()).collect()
    };
    (id, props, children)
}

fn find(entries: &[Entry], id: i32) -> Option<&Entry> {
    entries.iter().find_map(|entry| if entry.id == id { Some(entry) } else { find(&entry.children, id) })
}

fn flat(entries: &[Entry]) -> Vec<&Entry> {
    entries.iter().flat_map(|entry| std::iter::once(entry).chain(flat(&entry.children))).collect()
}

/// The layout under `parent`, `depth` levels of it (all when negative): the whole menu for the root, an entry and what is under it for
/// an entry, nothing for an id that is not one.
pub fn layout(entries: &[Entry], parent: i32, depth: i32) -> Option<Variant> {
    if parent == 0 {
        let mut map = Props::new();
        map.insert("children-display".into(), "submenu".to_variant());
        return Some(node(0, map, entries, depth).to_variant());
    }
    find(entries, parent).map(|entry| node(entry.id, props(entry), &entry.children, depth).to_variant())
}

fn group(entries: &[Entry], ids: &[i32]) -> Vec<(i32, Props)> {
    flat(entries)
        .into_iter()
        .filter(|entry| ids.is_empty() || ids.contains(&entry.id))
        .map(|entry| (entry.id, props(entry)))
        .collect()
}

/// What a click on an entry runs.
pub fn action_of(entries: &[Entry], id: i32, event: &str) -> Option<Run> {
    if event != "clicked" {
        return None;
    }
    find(entries, id).and_then(|entry| entry.run.clone())
}

pub fn register(
    connection: &gio::DBusConnection,
    view: impl Fn() -> View + 'static,
    revision: impl Fn() -> u32 + 'static,
    run: impl Fn(Run) + 'static,
) -> Result<gio::RegistrationId, glib::Error> {
    let info = gio::DBusNodeInfo::for_xml(XML)?;
    let interface = info.lookup_interface("com.canonical.dbusmenu").expect("the interface is in the XML");
    let current = std::rc::Rc::new(view);
    let for_calls = current.clone();
    connection
        .register_object(super::item::MENU_PATH, &interface)
        .method_call(move |_, _, _, _, method, params, invocation| {
            let entries = entries(&for_calls());
            match method {
                "GetLayout" => {
                    let parent = params.child_value(0).get::<i32>().unwrap_or(0);
                    let depth = params.child_value(1).get::<i32>().unwrap_or(-1);
                    match layout(&entries, parent, depth) {
                        Some(layout) => {
                            invocation.return_value(Some(&Variant::tuple_from_iter([revision().to_variant(), layout])))
                        }
                        None => {
                            invocation.return_dbus_error("org.freedesktop.DBus.Error.InvalidArgs", "no such menu entry")
                        }
                    }
                }
                "GetGroupProperties" => {
                    let ids = params.child_value(0).get::<Vec<i32>>().unwrap_or_default();
                    invocation.return_value(Some(&Variant::tuple_from_iter([group(&entries, &ids).to_variant()])));
                }
                "GetProperty" => {
                    let (id, name) = params.get::<(i32, String)>().unwrap_or((0, String::new()));
                    match find(&entries, id).and_then(|entry| props(entry).remove(&name)) {
                        Some(value) => {
                            invocation.return_value(Some(&Variant::tuple_from_iter([Variant::from_variant(&value)])))
                        }
                        None => {
                            invocation.return_dbus_error("org.freedesktop.DBus.Error.InvalidArgs", "no such property")
                        }
                    }
                }
                "Event" => {
                    let id = params.child_value(0).get::<i32>().unwrap_or(-1);
                    let event = params.child_value(1).get::<String>().unwrap_or_default();
                    if let Some(call) = action_of(&entries, id, &event) {
                        run(call);
                    }
                    invocation.return_value(None);
                }
                "EventGroup" => {
                    for event in params.child_value(0).iter() {
                        let id = event.child_value(0).get::<i32>().unwrap_or(-1);
                        let name = event.child_value(1).get::<String>().unwrap_or_default();
                        if let Some(call) = action_of(&entries, id, &name) {
                            run(call);
                        }
                    }
                    invocation.return_value(Some(&Variant::tuple_from_iter([Vec::<i32>::new().to_variant()])));
                }
                "AboutToShow" => invocation.return_value(Some(&Variant::tuple_from_iter([false.to_variant()]))),
                "AboutToShowGroup" => invocation.return_value(Some(&Variant::tuple_from_iter([
                    Vec::<i32>::new().to_variant(),
                    Vec::<i32>::new().to_variant(),
                ]))),
                _ => invocation.return_dbus_error("org.freedesktop.DBus.Error.UnknownMethod", "no such method"),
            }
        })
        .property(move |_, _, _, _, name| match name {
            "Version" => 3u32.to_variant(),
            "TextDirection" => "ltr".to_variant(),
            "Status" => "normal".to_variant(),
            _ => Vec::<String>::new().to_variant(),
        })
        .build()
}

#[cfg(test)]
mod tests;
