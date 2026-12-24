//! The menu of the tray icon, as the dbusmenu protocol the hosts speak: a flat list of entries under a root, each of which runs an
//! action of the app. The words are the view's, so the counts in them follow what needs the user.

use std::collections::HashMap;

use gtk::gio::{self, prelude::*};
use gtk::glib::{self, Variant};

use super::view::View;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: i32,
    pub label: String,
    /// The action of the app it runs; none for a separator.
    pub action: Option<&'static str>,
}

pub fn entries(view: &View) -> Vec<Entry> {
    let item = |id, label: &str, action| Entry { id, label: label.to_string(), action: Some(action) };
    vec![
        item(1, "Open Git Atlas", "open-repository"),
        item(2, &view.pulls, "open-pulls"),
        item(3, &view.inbox, "open-inbox"),
        Entry { id: 4, label: String::new(), action: None },
        item(5, "Settings", "open-settings"),
        item(6, "Quit Git Atlas", "quit"),
    ]
}

type Props = HashMap<String, Variant>;
type Node = (i32, Props, Vec<Variant>);

fn props(entry: &Entry) -> Props {
    let mut map = Props::new();
    if entry.action.is_none() {
        map.insert("type".into(), "separator".to_variant());
    } else {
        map.insert("label".into(), entry.label.to_variant());
        map.insert("enabled".into(), true.to_variant());
    }
    map
}

fn root(entries: &[Entry]) -> Node {
    let mut map = Props::new();
    map.insert("children-display".into(), "submenu".to_variant());
    let children = entries.iter().map(|entry| (entry.id, props(entry), Vec::<Variant>::new()).to_variant()).collect();
    (0, map, children)
}

/// The layout under `parent`: the whole menu for the root, a lone entry for an entry, nothing for an id that is not one.
pub fn layout(entries: &[Entry], parent: i32) -> Option<Variant> {
    if parent == 0 {
        return Some(root(entries).to_variant());
    }
    entries.iter().find(|entry| entry.id == parent).map(|entry| (entry.id, props(entry), Vec::<Variant>::new()).to_variant())
}

fn group(entries: &[Entry], ids: &[i32]) -> Vec<(i32, Props)> {
    entries.iter().filter(|entry| ids.is_empty() || ids.contains(&entry.id)).map(|entry| (entry.id, props(entry))).collect()
}

/// The action a click on an entry runs.
pub fn action_of(entries: &[Entry], id: i32, event: &str) -> Option<&'static str> {
    if event != "clicked" {
        return None;
    }
    entries.iter().find(|entry| entry.id == id).and_then(|entry| entry.action)
}

pub fn register(
    connection: &gio::DBusConnection,
    view: impl Fn() -> View + 'static,
    revision: impl Fn() -> u32 + 'static,
    run: impl Fn(&'static str) + 'static,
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
                    match layout(&entries, parent) {
                        Some(layout) => invocation.return_value(Some(&Variant::tuple_from_iter([revision().to_variant(), layout]))),
                        None => invocation.return_dbus_error("org.freedesktop.DBus.Error.InvalidArgs", "no such menu entry"),
                    }
                }
                "GetGroupProperties" => {
                    let ids = params.child_value(0).get::<Vec<i32>>().unwrap_or_default();
                    invocation.return_value(Some(&Variant::tuple_from_iter([group(&entries, &ids).to_variant()])));
                }
                "GetProperty" => {
                    let (id, name) = params.get::<(i32, String)>().unwrap_or((0, String::new()));
                    match entries.iter().find(|entry| entry.id == id).and_then(|entry| props(entry).remove(&name)) {
                        Some(value) => invocation.return_value(Some(&Variant::tuple_from_iter([Variant::from_variant(&value)]))),
                        None => invocation.return_dbus_error("org.freedesktop.DBus.Error.InvalidArgs", "no such property"),
                    }
                }
                "Event" => {
                    let id = params.child_value(0).get::<i32>().unwrap_or(-1);
                    let event = params.child_value(1).get::<String>().unwrap_or_default();
                    if let Some(action) = action_of(&entries, id, &event) {
                        run(action);
                    }
                    invocation.return_value(None);
                }
                "EventGroup" => {
                    for event in params.child_value(0).iter() {
                        let id = event.child_value(0).get::<i32>().unwrap_or(-1);
                        let name = event.child_value(1).get::<String>().unwrap_or_default();
                        if let Some(action) = action_of(&entries, id, &name) {
                            run(action);
                        }
                    }
                    invocation.return_value(Some(&Variant::tuple_from_iter([Vec::<i32>::new().to_variant()])));
                }
                "AboutToShow" => invocation.return_value(Some(&Variant::tuple_from_iter([false.to_variant()]))),
                "AboutToShowGroup" => {
                    invocation.return_value(Some(&Variant::tuple_from_iter([Vec::<i32>::new().to_variant(), Vec::<i32>::new().to_variant()])))
                }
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
mod tests {
    use super::*;

    fn all() -> Vec<Entry> {
        entries(&View::nothing())
    }

    #[test]
    fn the_xml_parses_and_the_layout_has_the_shape_the_protocol_names() {
        gio::DBusNodeInfo::for_xml(XML).expect("the XML parses");
        let whole = layout(&all(), 0).expect("the root");
        assert_eq!(whole.type_().as_str(), "(ia{sv}av)");
        assert_eq!(whole.child_value(2).n_children(), 6, "six entries under the root");
        let one = layout(&all(), 5).expect("an entry");
        assert_eq!(one.type_().as_str(), "(ia{sv}av)");
        assert!(layout(&all(), 99).is_none());
    }

    #[test]
    fn a_click_runs_the_action_of_the_entry_and_nothing_else_does() {
        let menu = all();
        assert_eq!(action_of(&menu, 1, "clicked"), Some("open-repository"));
        assert_eq!(action_of(&menu, 2, "clicked"), Some("open-pulls"));
        assert_eq!(action_of(&menu, 3, "clicked"), Some("open-inbox"));
        assert_eq!(action_of(&menu, 5, "clicked"), Some("open-settings"));
        assert_eq!(action_of(&menu, 6, "clicked"), Some("quit"));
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
        assert_eq!(group(&all(), &[]).len(), 6);
        let two = group(&all(), &[2, 99]);
        assert_eq!(two.len(), 1);
        assert_eq!(two[0].0, 2);
        assert_eq!(group(&all(), &[]).to_variant().type_().as_str(), "a(ia{sv})");
    }
}
