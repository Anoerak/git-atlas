//! Inline runs as Pango markup for a label. A link is made only for an address the app may open; the text of any other stays plain.

use atlas_github::html_body::{Inline, safe_href};
use gtk::glib;

use crate::i18n::{tr, tr_f};

/// Text made safe for markup. Control characters other than a new line and a tab are dropped: Pango refuses them, even as references.
pub fn escape(text: &str) -> String {
    let clean: String = text.chars().filter(|ch| !ch.is_control() || matches!(ch, '\n' | '\t')).collect();
    glib::markup_escape_text(&clean).to_string()
}

pub fn markup(inlines: &[Inline], web_base: &str) -> String {
    let mut out = String::new();
    push(&mut out, inlines, web_base, false);
    out
}

fn push(out: &mut String, inlines: &[Inline], web_base: &str, in_link: bool) {
    let wrap = |out: &mut String, tag: &str, children: &[Inline]| {
        out.push_str(&format!("<{tag}>"));
        push(out, children, web_base, in_link);
        out.push_str(&format!("</{tag}>"));
    };
    for inline in inlines {
        match inline {
            Inline::Text(text) => out.push_str(&escape(text)),
            Inline::Code(text) => out.push_str(&format!(
                r##"<span font_family="monospace" background="#808080" bgalpha="20%">{}</span>"##,
                escape(text)
            )),
            Inline::Strong(children) => wrap(out, "b", children),
            Inline::Emphasis(children) => wrap(out, "i", children),
            Inline::Strike(children) => wrap(out, "s", children),
            Inline::Link { href, children } => match safe_href(href, web_base).filter(|_| !in_link) {
                Some(url) => {
                    out.push_str(&format!("<a href=\"{}\">", escape(&url)));
                    push(out, children, web_base, true);
                    out.push_str("</a>");
                }
                None => push(out, children, web_base, in_link),
            },
            Inline::Image { src, alt } => {
                let text = if alt.is_empty() { tr("[image]") } else { tr_f!("[image: {alt}]", alt = alt) };
                match safe_href(src, web_base).filter(|_| !in_link) {
                    Some(url) => out.push_str(&format!("<a href=\"{}\">{}</a>", escape(&url), escape(&text))),
                    None => out.push_str(&escape(&text)),
                }
            }
            Inline::LineBreak => out.push('\n'),
        }
    }
}

/// Whether a label will take this markup. The links are GtkLabel's own and Pango does not know them, so they are taken out for the check.
pub fn takes(markup: &str) -> bool {
    let mut bare = String::with_capacity(markup.len());
    let mut rest = markup;
    while let Some(start) = rest.find("<a href=\"") {
        bare.push_str(&rest[..start]);
        match rest[start..].find("\">") {
            Some(end) => rest = &rest[start + end + 2..],
            None => {
                rest = "";
                break;
            }
        }
    }
    bare.push_str(rest);
    gtk::pango::parse_markup(&bare.replace("</a>", ""), '\0').is_ok()
}

/// The same text with no markup, for a label whose markup Pango would not take.
pub fn plain(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(text) | Inline::Code(text) => out.push_str(text),
            Inline::Strong(children)
            | Inline::Emphasis(children)
            | Inline::Strike(children)
            | Inline::Link { children, .. } => out.push_str(&plain(children)),
            Inline::Image { alt, .. } => {
                out.push_str(&if alt.is_empty() { tr("[image]") } else { tr_f!("[image: {alt}]", alt = alt) })
            }
            Inline::LineBreak => out.push('\n'),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> Inline {
        Inline::Text(value.to_string())
    }

    #[test]
    fn text_is_escaped_and_control_characters_go() {
        assert_eq!(escape("a < b & \"c\" 'd'"), "a &lt; b &amp; &quot;c&quot; &apos;d&apos;");
        assert_eq!(escape("a\u{1}b\u{0}c\u{7f}d\te\nf"), "abcd\te\nf");
    }

    #[test]
    fn runs_become_tags_and_a_link_only_when_it_may_be_followed() {
        let link = |href: &str| Inline::Link { href: href.to_string(), children: vec![text("x")] };
        assert_eq!(
            markup(
                &[Inline::Strong(vec![text("a")]), Inline::Emphasis(vec![text("b")]), Inline::Strike(vec![text("c")])],
                "https://github.com"
            ),
            "<b>a</b><i>b</i><s>c</s>"
        );
        assert_eq!(
            markup(&[link("https://x.test/a?b=1&c=2")], "https://github.com"),
            "<a href=\"https://x.test/a?b=1&amp;c=2\">x</a>"
        );
        assert_eq!(
            markup(&[link("/o/r/issues/1")], "https://github.com"),
            "<a href=\"https://github.com/o/r/issues/1\">x</a>"
        );
        for refused in ["javascript:alert(1)", "http://x.test", "mailto:a@b.test", "#frag", ""] {
            assert_eq!(markup(&[link(refused)], "https://github.com"), "x", "{refused:?}");
        }
    }

    #[test]
    fn an_image_is_a_bracketed_name_and_a_link_inside_a_link_does_not_nest() {
        let image = Inline::Image { src: "https://camo.test/b.png".into(), alt: "badge".into() };
        assert_eq!(
            markup(std::slice::from_ref(&image), "https://github.com"),
            "<a href=\"https://camo.test/b.png\">[image: badge]</a>"
        );
        let inside = Inline::Link { href: "https://x.test".into(), children: vec![image] };
        assert_eq!(markup(&[inside], "https://github.com"), "<a href=\"https://x.test\">[image: badge]</a>");
        assert_eq!(
            markup(&[Inline::Image { src: "https://a.test/i.png".into(), alt: String::new() }], "https://github.com"),
            "<a href=\"https://a.test/i.png\">[image]</a>"
        );
        assert_eq!(
            markup(&[Inline::Image { src: "data:image/png;base64,AA".into(), alt: "x".into() }], "https://github.com"),
            "[image: x]"
        );
    }

    #[test]
    fn code_and_line_breaks_and_the_plain_text_of_a_run() {
        let runs = [text("a "), Inline::Code("x<y".into()), Inline::LineBreak, Inline::Strong(vec![text("b")])];
        assert_eq!(
            markup(&runs, "https://github.com"),
            "a <span font_family=\"monospace\" background=\"#808080\" bgalpha=\"20%\">x&lt;y</span>\n<b>b</b>"
        );
        assert_eq!(plain(&runs), "a x<y\nb");
    }

    #[test]
    fn what_this_writes_is_markup_pango_takes() {
        let runs = [
            text("t & <u>"),
            Inline::Code("c\u{1}".into()),
            Inline::Link {
                href: "https://x.test/?a=1&b=\"2\"".into(),
                children: vec![Inline::Emphasis(vec![text("e")])],
            },
            Inline::Strike(vec![Inline::Strong(vec![text("both")])]),
            Inline::Image { src: "https://x.test/i.png".into(), alt: "a<b".into() },
        ];
        assert!(takes(&markup(&runs, "https://github.com")));
        assert!(takes("<a href=\"https://x.test/\">link</a> and <b>bold</b>"));
        assert!(!takes("<b>unclosed"));
        assert!(!takes("<a href=\"https://x.test/\">link</a> <i>x</b>"));
    }
}
