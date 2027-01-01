//! The top of the page: the state, the title, who wants to merge what into what, and the labels.

use std::cell::RefCell;
use std::collections::HashSet;

use atlas_github::conversation_view::{StateMark, assigned_line, headline, state_mark};
use atlas_github::html_body::Inline;
use atlas_github::pull_conversation::{PullConversation, PullLabel};
use gtk::gdk;
use gtk::prelude::*;

use super::body_view::text_label;
use super::markup::escape;
use crate::i18n::{fill, tr, trc};

thread_local! {
    static COLORS: RefCell<HashSet<String>> = RefCell::default();
}

/// Black or white text, whichever reads on the colour of a label. `hex` is six hex digits.
fn text_on(hex: &str) -> &'static str {
    let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).map_or(0.0, f64::from);
    let light = 0.299 * channel(0) + 0.587 * channel(2) + 0.114 * channel(4);
    if light > 150.0 { "#1f2328" } else { "#ffffff" }
}

/// A label as GitHub colours it. The colour is set by a class made for it, once.
pub(super) fn chip(label: &PullLabel) -> gtk::Label {
    let chip = gtk::Label::builder().label(&label.name).css_classes(["convo-chip"]).build();
    if label.color.len() == 6 && label.color.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        let class = format!("label-{}", label.color.to_ascii_lowercase());
        let fresh = COLORS.with(|colors| colors.borrow_mut().insert(class.clone()));
        if let (true, Some(display)) = (fresh, gdk::Display::default()) {
            let provider = gtk::CssProvider::new();
            provider.load_from_string(&format!(
                ".{class} {{ background: #{}; color: {}; }}",
                label.color,
                text_on(&label.color)
            ));
            gtk::style_context_add_provider_for_display(&display, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        }
        chip.add_css_class(&class);
    }
    chip
}

pub fn build(conversation: &PullConversation, web_base: &str) -> gtk::Widget {
    let top = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(6).build();
    let mark = state_mark(conversation);
    let class = match mark {
        StateMark::Draft => "convo-state-draft",
        StateMark::Merged => "convo-state-merged",
        StateMark::Closed => "convo-state-closed",
        StateMark::Open => "convo-state-open",
    };
    // "Open" is also a button, which is another word in most languages.
    let state = if mark == StateMark::Open { trc("state", "Open") } else { tr(mark.text()) };
    let title = gtk::Box::builder().spacing(8).build();
    title.append(
        &gtk::Label::builder().label(state).valign(gtk::Align::Center).css_classes(["convo-state", class]).build(),
    );
    title.append(&text_label(&[Inline::Text(conversation.title.clone())], web_base, true, &["convo-title"]));
    title.append(
        &gtk::Label::builder()
            .label(format!("#{}", conversation.number))
            .valign(gtk::Align::Start)
            .css_classes(["convo-number"])
            .build(),
    );
    top.append(&title);
    let said = headline(conversation);
    let meta = fill(
        escape(&said.sentence),
        &[
            ("author", format!("<b>{}</b>", escape(&said.author))),
            ("base", format!("<tt>{}</tt>", escape(&said.base))),
            ("branch", format!("<tt>{}</tt>", escape(&said.branch))),
        ],
    );
    top.append(
        &gtk::Label::builder().use_markup(true).xalign(0.0).wrap(true).label(meta).css_classes(["convo-meta"]).build(),
    );
    if let Some(line) = assigned_line(conversation) {
        top.append(&gtk::Label::builder().xalign(0.0).wrap(true).label(line).css_classes(["convo-meta"]).build());
    }
    if !conversation.labels.is_empty() {
        let labels = gtk::FlowBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .column_spacing(4)
            .row_spacing(4)
            .max_children_per_line(30)
            .homogeneous(false)
            .build();
        for label in &conversation.labels {
            labels.append(&chip(label));
        }
        top.append(&labels);
    }
    top.upcast()
}
