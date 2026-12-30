//! The icons Adwaita does not have, drawn for the app and bundled in the binary: branch, cloud, tag, archive, changes, compare, the bottom panel and
//! the arrows of fetch, pull and push, and the sliders of the view options. They are symbolic, so they take the colour of the text around them.
//!
//! Eight stock icons are bundled too, under their stock names, for an icon theme that has them neither itself nor through Adwaita (a theme
//! without an `Inherits=` line, such as many Plasma themes): the sidebar toggles, the new message, edit, drag handle, show and hide, and the
//! pin. A theme that has one keeps it: the bundle is only looked at for a name the theme does not have.

use gtk::{gdk, gio, glib};

pub const ARCHIVE: &str = "atlas-archive-symbolic";
pub const BRANCH: &str = "atlas-branch-symbolic";
pub const CHANGES: &str = "atlas-changes-symbolic";
pub const CLOUD: &str = "atlas-cloud-symbolic";
pub const COMPARE: &str = "atlas-compare-symbolic";
pub const FETCH: &str = "atlas-fetch-symbolic";
pub const PANEL_BOTTOM: &str = "atlas-panel-bottom-symbolic";
pub const PULL: &str = "atlas-pull-symbolic";
pub const PUSH: &str = "atlas-push-symbolic";
pub const TAG: &str = "atlas-tag-symbolic";
pub const VIEW_OPTIONS: &str = "atlas-view-options-symbolic";

const BUNDLE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icons.gresource"));
const PATH: &str = "/dev/gitatlas/GitAtlas/icons";

/// Makes the bundled icons known to the icon theme. Called once, at start up.
pub fn register() {
    match gio::Resource::from_data(&glib::Bytes::from_static(BUNDLE)) {
        Ok(resource) => gio::resources_register(&resource),
        Err(error) => return eprintln!("git-atlas: icons: {error}"),
    }
    if let Some(display) = gdk::Display::default() {
        gtk::IconTheme::for_display(&display).add_resource_path(PATH);
    }
}

pub fn image(name: &str, size: i32) -> gtk::Image {
    gtk::Image::builder().icon_name(name).pixel_size(size).build()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The stock icons that are bundled as a fallback, under the names the code asks for.
    const FALLBACKS: [&str; 8] = [
        "chat-message-new-symbolic",
        "document-edit-symbolic",
        "list-drag-handle-symbolic",
        "sidebar-show-right-symbolic",
        "sidebar-show-symbolic",
        "view-conceal-symbolic",
        "view-pin-symbolic",
        "view-reveal-symbolic",
    ];

    #[test]
    fn every_icon_name_has_its_file_in_the_bundle() {
        let resource = gio::Resource::from_data(&glib::Bytes::from_static(BUNDLE)).expect("the bundle is a resource");
        let own = [ARCHIVE, BRANCH, CHANGES, CLOUD, COMPARE, FETCH, PANEL_BOTTOM, PULL, PUSH, TAG, VIEW_OPTIONS];
        for name in own.into_iter().chain(FALLBACKS) {
            let bytes =
                resource.lookup_data(&format!("{PATH}/scalable/actions/{name}.svg"), gio::ResourceLookupFlags::NONE);
            let text = bytes.unwrap_or_else(|error| panic!("{name}: {error}"));
            assert!(std::str::from_utf8(&text).unwrap().contains("<svg"), "{name} is not an svg");
        }
    }
}
