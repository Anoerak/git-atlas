//! The assistant: what writes commit messages and the text of pull requests, and whether it asks before it sends anything.

use adw::prelude::*;
use atlas_core::assist_run::find_tool;
use atlas_core::assist_tools::Provider;

use crate::i18n::{n_, tr, tr_f};
use crate::settings::Settings;
use crate::settings::rows::{Persist, choice, switch};

fn entry(title: &str, initial: String, set: impl Fn(String) + 'static, persist: &Persist) -> adw::EntryRow {
    let row = adw::EntryRow::builder().title(title).text(initial).show_apply_button(true).build();
    let persist = persist.clone();
    row.connect_apply(move |row| {
        set(row.text().to_string());
        persist();
    });
    row
}

fn tool_status(provider: Provider, path: &str) -> String {
    let Some(name) = provider.tool() else { return String::new() };
    match find_tool(name, path) {
        Some(found) => tr_f!("Found at {path}", path = found.display()),
        None => tr_f!("Not found. Install it and {step}, or set its path.", step = tr(provider.sign_in())),
    }
}

/// What the row under the provider says: how far a tool is kept to text, or how a command of the person's own is run.
fn how_it_runs(provider: Provider) -> String {
    match provider.tool() {
        Some(_) => {
            tr_f!("{limits} The tool uses its own sign-in, so nothing is stored here.", limits = tr(provider.limits()))
        }
        None => tr(
            "Words as in a shell, without one: no expansion and no pipes. It gets the prompt on its standard input and prints the answer. It runs in an empty folder, so no file of a repository is in reach.",
        ),
    }
}

pub fn group(settings: &Settings, persist: &Persist) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("Assistant"))
        .description(tr("Writes commit messages and the title, text, labels and milestone of a pull request. The changes and a few commit subjects go to the tool you pick, which uses its own sign-in. Lock files and files that may hold secrets stay out."))
        .build();
    group.add(&switch(
        n_("Show the Write buttons"),
        n_("In the commit box and in the forms of a pull request"),
        settings.assist_enabled(),
        {
            let s = settings.clone();
            move |on| s.set_assist_enabled(on)
        },
        persist,
    ));
    group.add(&switch(
        n_("Ask before sending"),
        n_("Shows what is sent, and to whom, each time"),
        settings.assist_confirm(),
        {
            let s = settings.clone();
            move |on| s.set_assist_confirm(on)
        },
        persist,
    ));
    let current = Provider::from_id(&settings.assist_provider());
    let names: Vec<&str> = Provider::ALL.iter().map(|provider| provider.label()).collect();
    let selected = Provider::ALL.iter().position(|provider| *provider == current).unwrap_or(0) as u32;
    let provider = choice(
        n_("Provider"),
        n_("The tool that writes the text. It uses its own sign-in"),
        &names,
        selected,
        {
            let s = settings.clone();
            move |index| {
                s.set_assist_provider(Provider::ALL.get(index as usize).map_or("copilot", |provider| provider.id()))
            }
        },
        persist,
    );
    group.add(&provider);

    let model = entry(
        &tr("Model (the tool's own when empty)"),
        settings.assist_model(current.id()),
        {
            let s = settings.clone();
            move |text| s.set_assist_model(&s.assist_provider(), &text)
        },
        persist,
    );
    let status = adw::ActionRow::builder()
        .title(tr("Tool"))
        .subtitle(tool_status(current, &settings.assist_path(current.id())))
        .build();
    let path = entry(
        &tr("Path of the tool (found automatically when empty)"),
        settings.assist_path(current.id()),
        {
            let (s, status) = (settings.clone(), status.clone());
            move |text| {
                let id = s.assist_provider();
                s.set_assist_path(&id, &text);
                status.set_subtitle(&tool_status(Provider::from_id(&id), &s.assist_path(&id)));
            }
        },
        persist,
    );
    let command = entry(
        &tr("Command"),
        settings.assist_command(),
        {
            let s = settings.clone();
            move |text| s.set_assist_command(text)
        },
        persist,
    );
    let hint = adw::ActionRow::builder().title(tr("How it is run")).subtitle(how_it_runs(current)).build();
    hint.set_subtitle_lines(0);
    for row in [
        model.upcast_ref::<gtk::Widget>(),
        status.upcast_ref(),
        path.upcast_ref(),
        command.upcast_ref(),
        hint.upcast_ref(),
    ] {
        group.add(row);
    }
    let show = {
        let (settings, model, path, status, command, hint) = (settings.clone(), model, path, status, command, hint);
        move |provider: Provider| {
            let tool = provider.tool().is_some();
            for row in [&model, &path] {
                row.set_visible(tool);
            }
            status.set_visible(tool);
            command.set_visible(!tool);
            model.set_text(&settings.assist_model(provider.id()));
            path.set_text(&settings.assist_path(provider.id()));
            status.set_subtitle(&tool_status(provider, &settings.assist_path(provider.id())));
            hint.set_subtitle(&how_it_runs(provider));
        }
    };
    show(current);
    provider.connect_selected_notify(move |row| {
        show(Provider::ALL.get(row.selected() as usize).copied().unwrap_or_default())
    });
    group
}
