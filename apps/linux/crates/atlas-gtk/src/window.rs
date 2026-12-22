use std::path::{Path, PathBuf};

use adw::prelude::*;
use atlas_core::{Git, read_refs};
use gtk::{gio, glib};

use crate::page::refs_page;

#[derive(Clone)]
struct Ui {
    window: adw::ApplicationWindow,
    view: adw::ToolbarView,
    title: adw::WindowTitle,
}

pub fn build(app: &adw::Application, repo: Option<PathBuf>) {
    let title = adw::WindowTitle::new("Git Atlas", "");
    let header = adw::HeaderBar::builder().title_widget(&title).build();
    let open = gtk::Button::builder().icon_name("folder-open-symbolic").tooltip_text("Open a repository").build();
    header.pack_start(&open);
    let view = adw::ToolbarView::new();
    view.add_top_bar(&header);
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Git Atlas")
        .default_width(720)
        .default_height(640)
        .content(&view)
        .build();
    let ui = Ui { window: window.clone(), view, title };
    open.connect_clicked(glib::clone!(
        #[strong]
        ui,
        move |_| choose(&ui)
    ));
    match repo {
        Some(path) => show(&ui, &path),
        None => empty(&ui),
    }
    window.present();
}

fn empty(ui: &Ui) {
    ui.title.set_title("Git Atlas");
    ui.title.set_subtitle("");
    let page = adw::StatusPage::builder()
        .icon_name("folder-symbolic")
        .title("Open a repository")
        .description("Choose a folder that holds a git repository, or start Git Atlas with its path.")
        .build();
    ui.view.set_content(Some(&page));
}

fn choose(ui: &Ui) {
    let dialog = gtk::FileDialog::builder().title("Open a repository").build();
    let parent = ui.window.clone();
    let ui = ui.clone();
    dialog.select_folder(Some(&parent), gio::Cancellable::NONE, move |result| {
        if let Some(path) = result.ok().and_then(|file| file.path()) {
            show(&ui, &path);
        }
    });
}

fn show(ui: &Ui, path: &Path) {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    ui.title.set_title(&name);
    match read_refs(&Git::new(path)) {
        Ok(data) => {
            ui.title.set_subtitle(data.head.name.as_deref().unwrap_or("detached HEAD"));
            ui.view.set_content(Some(&refs_page(&data)));
        }
        Err(error) => {
            ui.title.set_subtitle("");
            let page = adw::StatusPage::builder()
                .icon_name("dialog-warning-symbolic")
                .title("Not a git repository")
                .description(glib::markup_escape_text(&error.to_string()))
                .build();
            ui.view.set_content(Some(&page));
        }
    }
}
