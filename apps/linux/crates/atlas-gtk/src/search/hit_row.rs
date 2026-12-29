//! A hit of the search: the commit as the graph names it, the line of the message that matched when the subject did not, and the files
//! and lines of a content or file search.

use atlas_core::search_matches::match_ranges;
use atlas_core::search_model::{SearchHit, SearchQuery};
use gtk::glib;
use gtk::prelude::*;

use crate::commit_line::{self, Who};

/// `text` as Pango markup with the parts the query matched in bold.
fn marked(text: &str, query: &SearchQuery) -> String {
    let mut out = String::new();
    let mut at = 0;
    for range in match_ranges(text, query) {
        out.push_str(&glib::markup_escape_text(&text[at..range.start]));
        out.push_str(&format!("<b>{}</b>", glib::markup_escape_text(&text[range.clone()])));
        at = range.end;
    }
    out.push_str(&glib::markup_escape_text(&text[at..]));
    out
}

fn line(markup: &str, classes: &[&str]) -> gtk::Label {
    let label = gtk::Label::builder()
        .use_markup(true)
        .label(markup)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build();
    for class in classes {
        label.add_css_class(class);
    }
    label
}

pub fn build(hit: &SearchHit, query: &SearchQuery) -> gtk::Box {
    let column = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(2)
        .margin_start(14)
        .margin_end(14)
        .margin_top(5)
        .margin_bottom(5)
        .build();
    let first = gtk::Box::builder().spacing(10).build();
    let who = Who { name: &hit.author_name, avatar: &hit.avatar, hash: &hit.hash, time: hit.author_time };
    first.append(&commit_line::avatar(&who));
    let subject = line(&marked(&hit.subject, query), &[]);
    subject.set_hexpand(true);
    first.append(&subject);
    commit_line::tail(&first, &who);
    column.append(&first);
    let indent = 28;
    if let Some(snippet) = &hit.snippet {
        let label = line(&marked(snippet, query), &["dim-label"]);
        label.set_margin_start(indent);
        column.append(&label);
    }
    for found in &hit.matches {
        let row = gtk::Box::builder().spacing(8).margin_start(indent).build();
        row.append(&line(&glib::markup_escape_text(&found.path), &["monospace"]));
        if let Some(text) = &found.line {
            let label = line(&marked(text, query), &["monospace", "dim-label"]);
            label.set_hexpand(true);
            row.append(&label);
        }
        column.append(&row);
    }
    column
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_matched_parts_are_bold_and_the_rest_is_escaped() {
        let query = SearchQuery { text: "fix".into(), ..SearchQuery::default() };
        assert_eq!(marked("Fix <b> and fix", &query), "<b>Fix</b> &lt;b&gt; and <b>fix</b>");
        assert_eq!(marked("nothing", &query), "nothing");
        let none = SearchQuery::default();
        assert_eq!(marked("a & b", &none), "a &amp; b");
    }
}
