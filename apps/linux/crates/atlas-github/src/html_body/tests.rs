use super::*;

fn text(value: &str) -> Inline {
    Inline::Text(value.to_string())
}

fn paragraph(inlines: Vec<Inline>) -> Block {
    Block::Paragraph(inlines)
}

fn blocks(html: &str) -> Vec<Block> {
    parse_body(html).blocks
}

#[test]
fn the_standin_description_becomes_headings_lists_code_quotes_and_links() {
    let html = "<h2>What</h2><p>Adds a <strong>sliding-window</strong> rate limiter to the token and device routes.</p>\n\
        <ul class=\"contains-task-list\"><li class=\"task-list-item\"><input type=\"checkbox\" disabled checked> limiter and Redis store</li>\n\
        <li class=\"task-list-item\"><input type=\"checkbox\" disabled> docs for the quota table</li></ul>\n\
        <h2>How to try it</h2><pre><code>npm run dev\ncurl -i localhost:8080/token</code></pre>\n\
        <blockquote><p>Quotas are read at startup.</p></blockquote>\n\
        <p>Closes <a href=\"https://github.com/lumen-labs/harbor-api/issues/402\">#402</a>.</p>";
    let found = blocks(html);
    assert_eq!(found.len(), 7);
    assert_eq!(found[0], Block::Heading { level: 2, inlines: vec![text("What")] });
    assert_eq!(
        found[1],
        paragraph(vec![
            text("Adds a "),
            Inline::Strong(vec![text("sliding-window")]),
            text(" rate limiter to the token and device routes.")
        ])
    );
    let Block::List { start: None, items } = &found[2] else { panic!("a task list: {:?}", found[2]) };
    assert_eq!((items[0].task, items[1].task), (Some(true), Some(false)));
    assert_eq!(items[0].blocks, vec![paragraph(vec![text("limiter and Redis store")])]);
    assert_eq!(
        found[4],
        Block::Code { lang: String::new(), text: "npm run dev\ncurl -i localhost:8080/token".to_string() }
    );
    assert_eq!(found[5], Block::Quote(vec![paragraph(vec![text("Quotas are read at startup.")])]));
    assert_eq!(
        found[6],
        paragraph(vec![
            text("Closes "),
            Inline::Link {
                href: "https://github.com/lumen-labs/harbor-api/issues/402".into(),
                children: vec![text("#402")]
            },
            text(".")
        ])
    );
}

#[test]
fn white_space_is_one_space_and_none_at_the_ends_of_a_block() {
    assert_eq!(
        blocks("<p>  a \n b <strong> c </strong>d </p>"),
        vec![paragraph(vec![text("a b "), Inline::Strong(vec![text("c ")]), text("d")])]
    );
    assert_eq!(
        blocks("<p>x <em>y</em> <code>z</code></p>"),
        vec![paragraph(vec![text("x "), Inline::Emphasis(vec![text("y")]), text(" "), Inline::Code("z".into())])]
    );
    assert_eq!(blocks("<p> </p>\n\n  <p></p>"), Vec::<Block>::new(), "nothing but white space makes no paragraph");
    assert_eq!(
        blocks("<p>a&nbsp;&nbsp;b</p>"),
        vec![paragraph(vec![text("a\u{a0}\u{a0}b")])],
        "a no-break space is kept"
    );
}

#[test]
fn a_line_break_ends_the_line_and_the_spaces_around_it_go() {
    assert_eq!(
        blocks("<p>one <br> two<br><br>three</p>"),
        vec![paragraph(vec![
            text("one"),
            Inline::LineBreak,
            text("two"),
            Inline::LineBreak,
            Inline::LineBreak,
            text("three")
        ])]
    );
    assert_eq!(blocks("<p><br>a<br></p>"), vec![paragraph(vec![text("a")])], "none at the start or the end");
}

#[test]
fn text_between_blocks_and_in_a_div_makes_its_own_paragraph() {
    assert_eq!(
        blocks("loose<div>in a div <b>bold</b></div>after"),
        vec![
            paragraph(vec![text("loose")]),
            paragraph(vec![text("in a div "), Inline::Strong(vec![text("bold")])]),
            paragraph(vec![text("after")])
        ]
    );
}

#[test]
fn lists_nest_and_a_numbered_one_keeps_its_first_number() {
    let found = blocks("<ol start=\"3\"><li>a<ul><li>b</li></ul></li><li><p>c</p></li></ol>");
    let Block::List { start: Some(3), items } = &found[0] else { panic!("{found:?}") };
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].blocks[0], paragraph(vec![text("a")]));
    assert!(
        matches!(&items[0].blocks[1], Block::List { start: None, items } if items.len() == 1 && items[0].blocks == vec![paragraph(vec![text("b")])])
    );
    assert_eq!(items[1].blocks, vec![paragraph(vec![text("c")])]);
    let Block::List { start: Some(1), .. } = &blocks("<ol><li>x</li></ol>")[0] else {
        panic!("an ol without start counts from 1")
    };
}

#[test]
fn a_task_box_inside_a_loose_item_counts_but_one_in_a_nested_list_does_not() {
    let found = blocks(
        "<ul><li><p><input type=\"checkbox\" checked> done</p><ul><li><input type=\"checkbox\"> inner</li></ul></li><li>plain <input type=\"text\"></li></ul>",
    );
    let Block::List { items, .. } = &found[0] else { panic!() };
    assert_eq!(items[0].task, Some(true));
    let Block::List { items: inner, .. } = &items[0].blocks[1] else { panic!("{:?}", items[0].blocks) };
    assert_eq!(inner[0].task, Some(false));
    assert_eq!(items[1].task, None);
}

#[test]
fn code_takes_its_language_from_the_pre_the_code_or_the_highlight_div_and_loses_one_final_newline() {
    assert_eq!(
        blocks("<pre lang=\"rust\"><code>fn a() {}\n</code></pre>"),
        vec![Block::Code { lang: "rust".into(), text: "fn a() {}".into() }]
    );
    assert_eq!(
        blocks("<pre><code class=\"language-ts\">let a\n\n</code></pre>"),
        vec![Block::Code { lang: "ts".into(), text: "let a\n".into() }]
    );
    assert_eq!(
        blocks(
            "<div class=\"highlight highlight-source-js\"><pre><span class=\"pl-k\">const</span> a = <span class=\"pl-c1\">1</span>\n</pre></div>"
        ),
        vec![Block::Code { lang: "js".into(), text: "const a = 1".into() }]
    );
    assert_eq!(
        blocks("<pre>  indented\n    more</pre>"),
        vec![Block::Code { lang: String::new(), text: "  indented\n    more".into() }],
        "white space inside pre stays"
    );
}

#[test]
fn a_table_has_a_header_aligned_cells_and_rows() {
    let found = blocks(
        "<table><thead><tr><th>Key</th><th align=\"center\">Quota</th></tr></thead><tbody><tr><td><code>a</code></td><td align=\"right\">120</td></tr><tr><td>b</td></tr></tbody></table>",
    );
    let Block::Table(table) = &found[0] else { panic!("{found:?}") };
    assert_eq!(table.header.len(), 2);
    assert_eq!((table.header[0].align, table.header[1].align), (Align::Start, Align::Center));
    assert_eq!(table.rows.len(), 2);
    assert_eq!(table.rows[0][0].inlines, vec![Inline::Code("a".into())]);
    assert_eq!(table.rows[0][1].align, Align::End);
    assert_eq!(table.rows[1].len(), 1);
}

#[test]
fn a_table_without_thead_takes_a_row_of_th_as_its_header_and_a_cell_with_blocks_is_flattened() {
    let found = blocks(
        "<table><tr><th>a</th><th>b</th></tr><tr><td><p>one</p><p>two</p></td><td><ul><li>x</li><li>y</li></ul></td></tr></table>",
    );
    let Block::Table(table) = &found[0] else { panic!("{found:?}") };
    assert_eq!(table.header.len(), 2);
    assert_eq!(table.rows[0][0].inlines, vec![text("one"), Inline::LineBreak, text("two")]);
    assert_eq!(table.rows[0][1].inlines, vec![text("x"), Inline::LineBreak, text("y")]);
    let Block::Table(headless) = &blocks("<table><tr><td>a</td></tr></table>")[0] else { panic!() };
    assert_eq!((headless.header.len(), headless.rows.len()), (0, 1));
    assert_eq!(blocks("<table></table>"), Vec::<Block>::new());
}

#[test]
fn details_keep_their_summary_state_and_content() {
    let found = blocks(
        "<details open><summary>Logs <b>here</b></summary><p>line</p></details><details><p>no summary</p></details>",
    );
    assert_eq!(
        found[0],
        Block::Details {
            summary: vec![text("Logs "), Inline::Strong(vec![text("here")])],
            open: true,
            blocks: vec![paragraph(vec![text("line")])]
        }
    );
    assert_eq!(
        found[1],
        Block::Details {
            summary: vec![text("Details")],
            open: false,
            blocks: vec![paragraph(vec![text("no summary")])]
        }
    );
}

#[test]
fn images_links_emoji_and_media_become_inline_runs() {
    let found = blocks(
        "<p><a href=\"https://x.test/a\"><img src=\"https://camo.test/b.png\" alt=\"badge\"></a> <g-emoji class=\"g-emoji\" alias=\"tada\">\u{1f389}</g-emoji> <img alt=\"no source\"> <video src=\"https://x.test/v.mp4\" controls></video></p>",
    );
    assert_eq!(
        found,
        vec![paragraph(vec![
            Inline::Link {
                href: "https://x.test/a".into(),
                children: vec![Inline::Image { src: "https://camo.test/b.png".into(), alt: "badge".into() }]
            },
            text(" \u{1f389} no source "),
            Inline::Link { href: "https://x.test/v.mp4".into(), children: vec![text("video")] },
        ])]
    );
}

#[test]
fn heading_anchors_scripts_styles_svg_and_forms_show_nothing() {
    let found = blocks(
        "<h3><a id=\"user-content-x\" class=\"anchor\" href=\"#x\"><svg class=\"octicon\"><path d=\"M0 0\"/></svg></a>Title</h3><script>alert(1)</script><style>p{}</style><form><input><button>go</button></form><iframe src=\"https://x.test\"></iframe><!-- note -->",
    );
    assert_eq!(found, vec![Block::Heading { level: 3, inlines: vec![text("Title")] }]);
    assert_eq!(blocks("<p>a<script>b</script>c<svg><text>d</text></svg></p>"), vec![paragraph(vec![text("ac")])]);
}

#[test]
fn strike_emphasis_and_unknown_tags_keep_their_text() {
    assert_eq!(
        blocks(
            "<p><del>old</del> <i>it</i> <span class=\"x\">span</span> <sup>1</sup> <kbd>Ctrl</kbd> <custom-tag>kept</custom-tag></p>"
        ),
        vec![paragraph(vec![
            Inline::Strike(vec![text("old")]),
            text(" "),
            Inline::Emphasis(vec![text("it")]),
            text(" span 1 "),
            Inline::Code("Ctrl".into()),
            text(" kept")
        ])]
    );
}

#[test]
fn a_rule_and_a_definition_list_and_a_figure_come_out_as_blocks() {
    let found = blocks(
        "<hr><dl><dt>Term</dt><dd>Meaning</dd></dl><figure><img src=\"https://x.test/f.png\" alt=\"f\"><figcaption>Caption</figcaption></figure>",
    );
    assert_eq!(found[0], Block::Rule);
    assert_eq!(found[1], paragraph(vec![text("Term")]));
    assert_eq!(found[2], paragraph(vec![text("Meaning")]));
    assert_eq!(found[3], paragraph(vec![Inline::Image { src: "https://x.test/f.png".into(), alt: "f".into() }]));
    assert_eq!(found[4], paragraph(vec![text("Caption")]));
}

#[test]
fn malformed_html_still_gives_blocks_and_never_panics() {
    for html in [
        "<p>unclosed <b>bold",
        "</p></div></li>stray ends",
        "<li>item outside a list<td>cell outside a table",
        "<table><tr><td>a<tr><td>b</table>after",
        "<ul><li>a<li>b</ul><ol><ul>direct</ul></ol>",
        "<template><p>in a template</p></template>text",
        "<p>a<table><tr><td>x</table>b",
        "<select><option>a</select><textarea><p>x</textarea>",
        "<a href=\"\">empty</a><a>nolink</a>",
        "&amp; &lt;b&gt; &#x1F600; &unknown; &#0;",
        "",
        "   \n  ",
    ] {
        let _ = blocks(html);
    }
    assert_eq!(
        blocks("<p>unclosed <b>bold"),
        vec![paragraph(vec![text("unclosed "), Inline::Strong(vec![text("bold")])])]
    );
    assert_eq!(blocks("<a href=\"\">empty</a> <a>nolink</a>"), vec![paragraph(vec![text("empty nolink")])]);
    assert_eq!(blocks("<p>&amp; &lt;b&gt; &#x1F600;</p>"), vec![paragraph(vec![text("& <b> \u{1f600}")])]);
}

#[test]
fn nesting_past_the_limit_is_left_out_and_the_rest_is_still_read() {
    let quotes = format!("<p>head</p>{}deep{}", "<blockquote>".repeat(20_000), "</blockquote>".repeat(20_000));
    let body = parse_body(&quotes);
    assert!(body.cut);
    assert_eq!(body.blocks[0], paragraph(vec![text("head")]));
    for html in [
        format!("{}x{}", "<div>".repeat(20_000), "</div>".repeat(20_000)),
        format!("<p>{}x{}</p>", "<b>".repeat(20_000), "</b>".repeat(20_000)),
        format!("{}x", "<ul><li>".repeat(50_000)),
        format!("{}x", "<div></x>".repeat(50_000)),
        format!("{}x", "<table><tr><td>".repeat(50_000)),
        format!("{}x", "<DIV>".repeat(50_000)),
    ] {
        let start = std::time::Instant::now();
        let body = parse_body(&html);
        assert!(body.cut, "{}", &html[..40]);
        assert!(start.elapsed().as_secs() < 2, "{:?}", start.elapsed());
    }
}

#[test]
fn nesting_that_is_deep_but_within_the_limit_is_kept_whole() {
    let quotes = format!("{}deep{}", "<blockquote>".repeat(100), "</blockquote>".repeat(100));
    let body = parse_body(&quotes);
    assert!(!body.cut);
    let mut block = &body.blocks[0];
    let mut levels = 0;
    while let Block::Quote(inner) = block {
        levels += 1;
        block = &inner[0];
    }
    assert!(levels >= 40, "past the build's own limit it turns to plain text: {levels}");
    let balanced = format!("{}x{}", "<p><b>a</b></p><br>".repeat(5_000), "");
    assert!(!parse_body(&balanced).cut, "many tags one after another are not nesting");
}

#[test]
fn a_body_over_the_cap_is_read_up_to_it_and_says_so() {
    let big = format!("<p>head</p>{}", "<p>é</p>".repeat(MAX_INPUT));
    let body = parse_body(&big);
    assert!(body.cut);
    assert_eq!(body.blocks[0], paragraph(vec![text("head")]));
    assert!(body.blocks.len() > 1000 && body.blocks.len() < MAX_INPUT, "{}", body.blocks.len());
    let small = parse_body("<p>x</p>");
    assert!(!small.cut);
}

#[test]
fn a_link_may_be_opened_only_when_it_is_https_or_a_path_on_github() {
    let base = "https://github.com/";
    assert_eq!(safe_href("https://example.com/a?b=c#d", base).as_deref(), Some("https://example.com/a?b=c#d"));
    assert_eq!(safe_href("HTTPS://example.com", base).as_deref(), Some("HTTPS://example.com"));
    assert_eq!(
        safe_href("/lumen-labs/harbor-api/issues/1", base).as_deref(),
        Some("https://github.com/lumen-labs/harbor-api/issues/1")
    );
    assert_eq!(safe_href("  https://example.com  ", base).as_deref(), Some("https://example.com"));
    for refused in [
        "http://example.com",
        "mailto:a@b.test",
        "javascript:alert(1)",
        "JaVaScRiPt:x",
        "data:text/html,x",
        "file:///etc/passwd",
        "ftp://x.test",
        "//evil.test/x",
        "#anchor",
        "relative/path",
        "",
        "  ",
        "https://a.test/\u{1}b",
        "vscode://x",
        "x-man-page://ls",
        "https:/",
        "é",
    ] {
        assert_eq!(safe_href(refused, base), None, "{refused:?}");
    }
}

#[test]
fn random_tag_soup_never_panics_and_always_finishes() {
    const TOKENS: [&str; 62] = [
        "<p>",
        "</p>",
        "<div>",
        "</div>",
        "<table>",
        "<tr>",
        "<td>",
        "<th>",
        "</table>",
        "</td>",
        "<ul>",
        "<li>",
        "</ul>",
        "<ol>",
        "</li>",
        "<b>",
        "</b>",
        "<i>",
        "</i>",
        "<a href=x>",
        "</a>",
        "<pre>",
        "</pre>",
        "<details open>",
        "<summary>",
        "</details>",
        "text ",
        " ",
        "\n",
        "&amp;",
        "&bogus;",
        "<br>",
        "<img src=a alt=b>",
        "<svg>",
        "</svg>",
        "<script>",
        "</script>",
        "<template>",
        "</template>",
        "<select>",
        "<option>",
        "<h1>",
        "</h1>",
        "<blockquote>",
        "</blockquote>",
        "<form>",
        "<input type=checkbox checked>",
        "<!--",
        "-->",
        "<![CDATA[",
        "]]>",
        "<math>",
        "<annotation-xml encoding='text/html'>",
        "<frameset>",
        "<caption>",
        "<col>",
        "<colgroup>",
        "<tbody>",
        "<textarea>",
        "<code>",
        "<video src=v>",
        "<\u{0}>",
    ];
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for round in 0..4000 {
        let count = (next() % 60) as usize + 1;
        let html: String = (0..count).map(|_| TOKENS[(next() % TOKENS.len() as u64) as usize]).collect();
        let body = parse_body(&html);
        assert!(!body.cut, "round {round}: {html:?}");
    }
}
