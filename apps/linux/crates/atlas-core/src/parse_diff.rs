// Port of parse-diff.swift: one file's `git diff` output as hunks. Combined diffs (`@@@`, a conflicted file) have no hunks here.

use crate::diff_model::{DiffHunk, DiffLine, DiffLineKind, FileDiff};
use crate::text::{n_, tl};

pub const MAX_DIFF_LINES: usize = 5000;

struct Start {
    old: u32,
    new: u32,
    header: String,
    section: String,
}

fn hunk_start(line: &str) -> Option<Start> {
    let rest = line.get(3..)?;
    let end = rest.find(" @@")?;
    let ranges: Vec<&str> = rest[..end].split(' ').filter(|part| !part.is_empty()).collect();
    if ranges.len() != 2 || !ranges[0].starts_with('-') || !ranges[1].starts_with('+') {
        return None;
    }
    let first = |range: &str| range[1..].split(',').next().and_then(|digits| digits.parse::<u32>().ok());
    Some(Start {
        old: first(ranges[0])?,
        new: first(ranges[1])?,
        header: format!("@@ {}", &rest[..end + 3]),
        section: rest[end + 3..].trim().to_string(),
    })
}

pub fn parse_diff(text: &str, path: &str, old_path: Option<&str>, limit: usize) -> FileDiff {
    let mut diff = FileDiff::new(path, old_path.map(String::from));
    let mut lines: Vec<&str> = text.split('\n').collect();
    if text.ends_with('\n') {
        lines.pop();
    }
    let mut hunk: Option<DiffHunk> = None;
    let (mut old, mut new, mut shown) = (0u32, 0u32, 0usize);
    let (mut renamed, mut mode_only) = (false, false);

    for line in lines {
        if line.starts_with("diff --git") {
            diff.hunks.extend(hunk.take());
            continue;
        }
        if line.starts_with("@@ ") {
            diff.hunks.extend(hunk.take());
            if let Some(start) = hunk_start(line) {
                (old, new) = (start.old, start.new);
                hunk = Some(DiffHunk { header: start.header, section: start.section, lines: Vec::new() });
            }
            continue;
        }
        let Some(current) = hunk.as_mut() else {
            if line.starts_with("Binary files ") || line.starts_with("GIT binary patch") {
                diff.binary = true;
            }
            renamed |= line.starts_with("rename from ");
            mode_only |= line.starts_with("old mode ");
            continue;
        };
        shown += 1;
        if shown > limit {
            diff.truncated = true;
            break;
        }
        let first = line.chars().next();
        let text = first.map_or("", |c| &line[c.len_utf8()..]).to_string();
        let (kind, old_number, new_number) = match first {
            Some('+') => {
                diff.additions += 1;
                new += 1;
                (DiffLineKind::Added, None, Some(new - 1))
            }
            Some('-') => {
                diff.deletions += 1;
                old += 1;
                (DiffLineKind::Removed, Some(old - 1), None)
            }
            Some('\\') => {
                // The note is the text after "\ ".
                current.lines.push(DiffLine {
                    kind: DiffLineKind::Note,
                    old_number: None,
                    new_number: None,
                    text: line.chars().skip(2).collect(),
                });
                continue;
            }
            // A context line, or a blank one whose single space an editor stripped.
            _ => {
                old += 1;
                new += 1;
                (DiffLineKind::Context, Some(old - 1), Some(new - 1))
            }
        };
        current.lines.push(DiffLine { kind, old_number, new_number, text });
    }
    diff.hunks.extend(hunk.take());

    if diff.binary {
        diff.note = Some(tl("Binary file, not shown"));
    } else if diff.hunks.is_empty() {
        let why = if renamed {
            n_("Renamed, the content is the same")
        } else if mode_only {
            n_("Only the file mode changed")
        } else {
            n_("No differences")
        };
        diff.note = Some(tl(why));
    }
    diff
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "diff --git a/src/a.ts b/src/a.ts\nindex 1111111..2222222 100644\n--- a/src/a.ts\n+++ b/src/a.ts\n@@ -1,4 +1,5 @@ function first()\n one\n-two\n+TWO\n+two and a half\n three\n@@ -20,2 +21,2 @@\n twenty\n-old\n\\ No newline at end of file\n+new\n";

    fn parse(text: &str) -> FileDiff {
        parse_diff(text, "x", None, MAX_DIFF_LINES)
    }

    #[test]
    fn hunks_keep_their_numbers_kinds_and_section() {
        let diff = parse_diff(SAMPLE, "src/a.ts", None, MAX_DIFF_LINES);
        assert_eq!(diff.hunks.len(), 2);
        assert_eq!(
            (diff.hunks[0].header.as_str(), diff.hunks[0].section.as_str()),
            ("@@ -1,4 +1,5 @@", "function first()")
        );
        assert_eq!((diff.hunks[1].header.as_str(), diff.hunks[1].section.as_str()), ("@@ -20,2 +21,2 @@", ""));
        let kinds: Vec<_> = diff.hunks[0].lines.iter().map(|l| l.kind).collect();
        use DiffLineKind::*;
        assert_eq!(kinds, [Context, Removed, Added, Added, Context]);
        assert_eq!(
            diff.hunks[0].lines.iter().map(|l| l.old_number).collect::<Vec<_>>(),
            [Some(1), Some(2), None, None, Some(3)]
        );
        assert_eq!(
            diff.hunks[0].lines.iter().map(|l| l.new_number).collect::<Vec<_>>(),
            [Some(1), None, Some(2), Some(3), Some(4)]
        );
        let texts: Vec<_> = diff.hunks[1].lines.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(texts, ["twenty", "old", "No newline at end of file", "new"]);
        assert_eq!((diff.hunks[1].lines[1].old_number, diff.hunks[1].lines[3].new_number), (Some(21), Some(22)));
        assert_eq!((diff.additions, diff.deletions, diff.truncated, diff.note), (3, 2, false, None));
    }

    #[test]
    fn a_blank_context_line_with_its_space_stripped_stays_in_the_hunk() {
        let diff = parse("@@ -1,3 +1,3 @@\n a\n\n-b\n+c\n");
        use DiffLineKind::*;
        assert_eq!(diff.hunks[0].lines.iter().map(|l| l.kind).collect::<Vec<_>>(), [Context, Context, Removed, Added]);
        assert_eq!((diff.hunks[0].lines[1].old_number, diff.hunks[0].lines[2].old_number), (Some(2), Some(3)));
    }

    #[test]
    fn nothing_to_show_says_why() {
        let note = |text: &str, old: Option<&str>| parse_diff(text, "p", old, MAX_DIFF_LINES).note;
        assert_eq!(
            note("diff --git a/i.png b/i.png\nBinary files a/i.png and b/i.png differ\n", None).as_deref(),
            Some("Binary file, not shown")
        );
        assert_eq!(
            note("diff --git a/a b/b\nsimilarity index 100%\nrename from a\nrename to b\n", Some("a")).as_deref(),
            Some("Renamed, the content is the same")
        );
        assert_eq!(
            note("diff --git a/a b/a\nold mode 100644\nnew mode 100755\n", None).as_deref(),
            Some("Only the file mode changed")
        );
        assert_eq!(note("", None).as_deref(), Some("No differences"));
    }

    #[test]
    fn a_long_file_is_cut_at_the_limit_and_says_so() {
        let body: Vec<String> = (1..=50).map(|n| format!("+line {n}")).collect();
        let diff = parse_diff(&format!("@@ -0,0 +1,50 @@\n{}\n", body.join("\n")), "big", None, 20);
        assert!(diff.truncated);
        assert_eq!(diff.hunks[0].lines.len(), 20);
    }

    #[test]
    fn odd_hunk_headers_and_multibyte_lines_do_not_panic_or_slip() {
        // A malformed range is no hunk; the lines after it are ignored, not read as part of the last one.
        assert!(parse("@@ -x +y @@\n+a\n").hunks.is_empty());
        assert!(parse("@@ -1 +1\n+a\n").hunks.is_empty());
        assert!(parse("@@ ").hunks.is_empty());
        let diff = parse("@@ -1 +1 @@\n-caf\u{e9}\n+\u{4e16}\u{754c}\n \u{1f600}\n");
        let texts: Vec<_> = diff.hunks[0].lines.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(texts, ["caf\u{e9}", "\u{4e16}\u{754c}", "\u{1f600}"]);
        // A combined diff has no hunks here.
        assert!(parse("diff --cc f\n@@@ -1,2 -1,2 +1,3 @@@\n  a\n++b\n").hunks.is_empty());
    }
}
