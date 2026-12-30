//! The StatusNotifierItem of the tray icon: the properties a host reads and the three calls it may make. What the icon shows comes
//! from the view; a click is handed to `on_call`.

use gtk::gio::{self, prelude::*};
use gtk::glib::{self, Variant};

use super::view::View;

pub const PATH: &str = "/StatusNotifierItem";
pub const MENU_PATH: &str = "/MenuBar";
pub const ICON: &str = "dev.gitatlas.GitAtlas";
pub const ATTENTION_ICON: &str = "dev.gitatlas.GitAtlas-attention";

pub const XML: &str = r#"<node>
  <interface name="org.kde.StatusNotifierItem">
    <property name="Category" type="s" access="read"/>
    <property name="Id" type="s" access="read"/>
    <property name="Title" type="s" access="read"/>
    <property name="Status" type="s" access="read"/>
    <property name="WindowId" type="i" access="read"/>
    <property name="IconName" type="s" access="read"/>
    <property name="IconPixmap" type="a(iiay)" access="read"/>
    <property name="OverlayIconName" type="s" access="read"/>
    <property name="OverlayIconPixmap" type="a(iiay)" access="read"/>
    <property name="AttentionIconName" type="s" access="read"/>
    <property name="AttentionIconPixmap" type="a(iiay)" access="read"/>
    <property name="AttentionMovieName" type="s" access="read"/>
    <property name="ToolTip" type="(sa(iiay)ss)" access="read"/>
    <property name="ItemIsMenu" type="b" access="read"/>
    <property name="Menu" type="o" access="read"/>
    <method name="ContextMenu"><arg type="i" name="x" direction="in"/><arg type="i" name="y" direction="in"/></method>
    <method name="Activate"><arg type="i" name="x" direction="in"/><arg type="i" name="y" direction="in"/></method>
    <method name="SecondaryActivate"><arg type="i" name="x" direction="in"/><arg type="i" name="y" direction="in"/></method>
    <method name="Scroll"><arg type="i" name="delta" direction="in"/><arg type="s" name="orientation" direction="in"/></method>
    <signal name="NewTitle"/>
    <signal name="NewIcon"/>
    <signal name="NewAttentionIcon"/>
    <signal name="NewOverlayIcon"/>
    <signal name="NewToolTip"/>
    <signal name="NewStatus"><arg type="s" name="status"/></signal>
  </interface>
</node>"#;

fn no_pixmaps() -> Variant {
    Vec::<(i32, i32, Vec<u8>)>::new().to_variant()
}

/// The value of a property of the item, for the view as it is now.
pub fn property(name: &str, view: &View) -> Variant {
    match name {
        "Category" => "ApplicationStatus".to_variant(),
        "Id" => ICON.to_variant(),
        "Title" => "Git Atlas".to_variant(),
        "Status" => view.status().to_variant(),
        "WindowId" => 0i32.to_variant(),
        "IconName" => ICON.to_variant(),
        "AttentionIconName" => ATTENTION_ICON.to_variant(),
        "OverlayIconName" | "AttentionMovieName" => "".to_variant(),
        "IconPixmap" | "OverlayIconPixmap" | "AttentionIconPixmap" => no_pixmaps(),
        "ToolTip" => (ICON, Vec::<(i32, i32, Vec<u8>)>::new(), "Git Atlas", view.tooltip.as_str()).to_variant(),
        // A click on the icon calls Activate; the menu is for the right button.
        "ItemIsMenu" => false.to_variant(),
        "Menu" => glib::variant::ObjectPath::try_from(MENU_PATH).expect("a valid object path").to_variant(),
        _ => 0i32.to_variant(),
    }
}

/// The calls a host makes on the icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    Open,
    Pulls,
}

pub fn call_of(method: &str) -> Option<Call> {
    match method {
        "Activate" => Some(Call::Open),
        "SecondaryActivate" => Some(Call::Pulls),
        _ => None,
    }
}

pub fn register(
    connection: &gio::DBusConnection,
    view: impl Fn() -> View + 'static,
    on_call: impl Fn(Call) + 'static,
) -> Result<gio::RegistrationId, glib::Error> {
    let info = gio::DBusNodeInfo::for_xml(XML)?;
    let interface = info.lookup_interface("org.kde.StatusNotifierItem").expect("the interface is in the XML");
    connection
        .register_object(PATH, &interface)
        .method_call(move |_, _, _, _, method, _, invocation| {
            // ContextMenu and Scroll have nothing to do: the host draws the menu from the menu object.
            if let Some(call) = call_of(method) {
                on_call(call);
            }
            invocation.return_value(None);
        })
        .property(move |_, _, _, _, name| property(name, &view()))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    // The properties the XML declares, as (name, type), read from the text itself.
    fn declared() -> Vec<(String, String)> {
        XML.split("<property ")
            .skip(1)
            .map(|piece| {
                let value = |key: &str| {
                    piece
                        .split(&format!("{key}=\""))
                        .nth(1)
                        .and_then(|rest| rest.split('"').next())
                        .expect("the attribute")
                        .to_string()
                };
                (value("name"), value("type"))
            })
            .collect()
    }

    #[test]
    fn the_xml_is_a_valid_interface_with_every_property_the_host_reads() {
        let info = gio::DBusNodeInfo::for_xml(XML).expect("the XML parses");
        let interface = info.lookup_interface("org.kde.StatusNotifierItem").expect("the interface");
        let names: Vec<String> = declared().into_iter().map(|(name, _)| name).collect();
        for name in [
            "Category",
            "Id",
            "Title",
            "Status",
            "IconName",
            "IconPixmap",
            "AttentionIconName",
            "ToolTip",
            "ItemIsMenu",
            "Menu",
        ] {
            assert!(names.iter().any(|known| known == name), "{name}");
            assert!(interface.lookup_property(name).is_some(), "{name}");
        }
        for method in ["Activate", "SecondaryActivate", "ContextMenu", "Scroll"] {
            assert!(interface.lookup_method(method).is_some(), "{method}");
        }
    }

    #[test]
    fn every_property_has_the_type_the_xml_declares() {
        let view = View::nothing();
        for (name, declared) in declared() {
            assert_eq!(property(&name, &view).type_().as_str(), declared, "{name}");
        }
    }

    #[test]
    fn a_click_opens_the_app_and_a_middle_click_the_pull_requests() {
        assert_eq!(call_of("Activate"), Some(Call::Open));
        assert_eq!(call_of("SecondaryActivate"), Some(Call::Pulls));
        assert_eq!(call_of("ContextMenu"), None);
        assert_eq!(call_of("Scroll"), None);
    }
}
