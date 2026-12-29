//! The prompt for a commit message, the share of a diff that fits in it, and the reply cleaned into a message. Lengths are counted in
//! UTF-16 units, as the extension does. Port of commit-prompt.swift.

/// A character budget stands in for tokens: about three characters of code make a token, so these leave the model room to answer.
pub const PATCH_BUDGET: usize = 48_000;
pub const PATCH_PER_FILE: usize = 6_000;
pub const RECENT_SUBJECTS: usize = 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilePatch {
    /// What follows "diff --git " on its first line, such as "a/src/x.ts b/src/x.ts".
    pub header: String,
    pub patch: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FittedPatches {
    pub text: String,
    pub shown: usize,
    pub omitted: usize,
}

#[derive(Debug, Clone)]
pub struct PromptInput<'a> {
    pub branch: Option<&'a str>,
    pub recent: &'a [String],
    /// One line per staged file, such as "M src/x.ts"; a file that is left out is marked.
    pub files: &'a [String],
    pub patches: &'a FittedPatches,
    /// The message of the commit being amended; None for a new commit.
    pub amending: Option<&'a str>,
}

/// The output of `git diff` as one entry per file.
pub fn split_patch(output: &str) -> Vec<FilePatch> {
    let marker = "diff --git ";
    let mut starts: Vec<usize> = Vec::new();
    for (index, _) in output.match_indices(marker) {
        if index == 0 || output.as_bytes()[index - 1] == b'\n' {
            starts.push(index);
        }
    }
    starts
        .iter()
        .enumerate()
        .map(|(position, start)| {
            let end = starts.get(position + 1).copied().unwrap_or(output.len());
            let patch = output[*start..end].trim_end_matches('\n');
            let header = patch[marker.len()..].lines().next().unwrap_or("");
            FilePatch { header: header.to_string(), patch: patch.to_string() }
        })
        .collect()
}

fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

/// As many patches as fit the budget, each cut to its share; the rest are counted.
pub fn fit_patches(patches: &[FilePatch], budget: usize, per_file: usize) -> FittedPatches {
    let mut parts: Vec<String> = Vec::new();
    let mut used = 0;
    for file in patches {
        let length = units(&file.patch);
        let cut = if length > per_file {
            let kept: Vec<u16> = file.patch.encode_utf16().take(per_file).collect();
            format!(
                "{}\n... ({} more characters of this file are not shown)",
                String::from_utf16_lossy(&kept),
                length - per_file
            )
        } else {
            file.patch.clone()
        };
        let cut_length = units(&cut);
        if !parts.is_empty() && used + cut_length > budget {
            break;
        }
        used += cut_length;
        parts.push(cut);
    }
    FittedPatches { shown: parts.len(), omitted: patches.len() - parts.len(), text: parts.join("\n") }
}

const RULES: [&str; 6] = [
    "You write the commit message for the changes below.",
    "Reply with the commit message only: no quotes, no code fences and no explanation.",
    "The first line is a summary in the imperative mood, at most 72 characters, without a final period.",
    "Add a body, wrapped at 72 characters and separated by a blank line, only when the change needs its reason explained.",
    "Say what the change does for someone reading the history, not which files it touches.",
    "When the recent commits follow a convention, such as Conventional Commits, follow it too.",
];

pub fn build_commit_prompt(input: &PromptInput) -> String {
    let mut lines: Vec<String> = RULES.iter().map(|rule| rule.to_string()).collect();
    lines.push(String::new());
    if let Some(amending) = input.amending {
        lines.extend([
            "These changes are the commit being amended plus anything newly staged. Its current message is:"
                .to_string(),
            amending.to_string(),
            String::new(),
        ]);
    }
    if let Some(branch) = input.branch.filter(|branch| !branch.is_empty()) {
        lines.push(format!("Branch: {branch}"));
    }
    if !input.recent.is_empty() {
        lines.push("Recent commit subjects:".into());
        lines.extend(input.recent.iter().map(|subject| format!("- {subject}")));
    }
    lines.extend([String::new(), format!("Files ({}):", input.files.len())]);
    lines.extend(input.files.iter().cloned());
    lines.extend([String::new(), "Diff:".to_string(), input.patches.text.clone()]);
    let omitted = input.patches.omitted;
    if omitted > 0 {
        lines.push(format!("({omitted} more {} not shown)", if omitted == 1 { "file is" } else { "files are" }));
    }
    lines.join("\n")
}

// The inside of a reply that is one fenced block: ``` and a language, a line break, the text and the closing fence.
fn unfence(text: &str) -> Option<String> {
    let rest = text.strip_prefix("```")?.strip_suffix("```")?;
    let after_language = rest.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    let inner = after_language.strip_prefix('\n')?;
    Some(inner.strip_suffix('\n').unwrap_or(inner).trim().to_string())
}

// "Commit message:" or "Message:" in front of the text, in any case.
fn without_label(text: &str) -> &str {
    // ASCII only, so that the lower-case copy has the bytes of the text and the same offsets.
    let lower = text.to_ascii_lowercase();
    for label in ["commit message", "message"] {
        if let Some(rest) = lower.strip_prefix(label) {
            let after = rest.trim_start();
            if let Some(after_colon) = after.strip_prefix(':') {
                let kept = after_colon.trim_start();
                return &text[text.len() - kept.len()..];
            }
        }
    }
    text
}

/// Models sometimes wrap the message in a fence or quotes, or label it; the commit gets the message alone.
pub fn clean_commit_message(reply: &str) -> String {
    let normal = reply.replace("\r\n", "\n");
    let mut text = normal.trim().to_string();
    if let Some(inner) = unfence(&text) {
        text = inner;
    }
    text = without_label(&text).to_string();
    if !text.contains('\n') && units(&text) >= 2 {
        let mut chars = text.chars();
        if let (Some(first), Some(last)) = (chars.next(), chars.next_back())
            && "\"'`".contains(first)
            && first == last
            && !text[first.len_utf8()..text.len() - last.len_utf8()].contains(first)
        {
            text = text[first.len_utf8()..text.len() - last.len_utf8()].to_string();
        }
    }
    let joined = text.split('\n').map(str::trim_end).collect::<Vec<_>>().join("\n");
    let mut collapsed = joined;
    while collapsed.contains("\n\n\n") {
        collapsed = collapsed.replace("\n\n\n", "\n\n");
    }
    collapsed.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_diff_is_split_by_file_and_the_header_is_the_first_line() {
        let output = "diff --git a/a.txt b/a.txt\nindex 1..2\n--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-x\n+y\n\ndiff --git a/b.txt b/b.txt\nnew file\n";
        let files = split_patch(output);
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].header, "a/a.txt b/a.txt");
        assert!(
            files[0].patch.ends_with("+y")
                && files[1].patch.starts_with("diff --git a/b.txt")
                && files[1].patch.ends_with("new file")
        );
        assert!(split_patch("").is_empty());
        // A line inside a patch that only contains the words is not a new file.
        assert_eq!(split_patch("diff --git a b\n+text diff --git c d\n").len(), 1);
    }

    #[test]
    fn patches_are_cut_to_their_share_and_what_does_not_fit_is_counted() {
        let big = FilePatch { header: "a".into(), patch: format!("diff --git a b\n{}", "x".repeat(100)) };
        let small = FilePatch { header: "c".into(), patch: "diff --git c d".into() };
        let fitted = fit_patches(&[big.clone(), small.clone()], 1000, 50);
        assert_eq!((fitted.shown, fitted.omitted), (2, 0));
        assert!(fitted.text.contains("more characters of this file are not shown"));
        let tight = fit_patches(&[big.clone(), small.clone(), small], 80, 50);
        assert_eq!(
            (tight.shown, tight.omitted),
            (1, 2),
            "the first always goes in, the next is checked against the budget"
        );
        let emoji = FilePatch { header: "e".into(), patch: "😀".repeat(30) };
        assert!(fit_patches(&[emoji], 1000, 5).text.starts_with('😀'), "a cut inside a pair does not panic");
    }

    #[test]
    fn the_prompt_names_the_branch_recent_subjects_files_and_the_diff() {
        let patches = FittedPatches { text: "diff --git a b".into(), shown: 1, omitted: 2 };
        let recent = vec!["Fix the thing".to_string()];
        let files = vec!["M a.txt".to_string()];
        let text = build_commit_prompt(&PromptInput {
            branch: Some("main"),
            recent: &recent,
            files: &files,
            patches: &patches,
            amending: Some("Old message"),
        });
        assert!(text.starts_with("You write the commit message for the changes below."));
        for part in [
            "Its current message is:\nOld message",
            "Branch: main",
            "Recent commit subjects:\n- Fix the thing",
            "Files (1):\nM a.txt",
            "Diff:\ndiff --git a b",
            "(2 more files are not shown)",
        ] {
            assert!(text.contains(part), "{part}\n{text}");
        }
        let plain = build_commit_prompt(&PromptInput {
            branch: None,
            recent: &[],
            files: &files,
            patches: &FittedPatches { omitted: 1, ..patches },
            amending: None,
        });
        assert!(
            !plain.contains("Branch:")
                && !plain.contains("Recent commit")
                && !plain.contains("amended")
                && plain.contains("(1 more file is not shown)")
        );
    }

    #[test]
    fn a_reply_is_cleaned_of_fences_labels_and_quotes() {
        assert_eq!(clean_commit_message("```text\nAdd the thing\n\nBecause.\n```"), "Add the thing\n\nBecause.");
        assert_eq!(clean_commit_message("```\nAdd it\n```"), "Add it");
        assert_eq!(clean_commit_message("Commit message: Add it"), "Add it");
        assert_eq!(clean_commit_message("MESSAGE:   Add it"), "Add it");
        assert_eq!(clean_commit_message("\"Add it\""), "Add it");
        assert_eq!(clean_commit_message("`Add it`"), "Add it");
        assert_eq!(clean_commit_message("  Add it  \r\n\r\n\r\n\r\nBody  \r\n"), "Add it\n\nBody");
        assert_eq!(clean_commit_message("Messages are kept"), "Messages are kept");
        assert_eq!(clean_commit_message("\"A\" and \"B\""), "\"A\" and \"B\"");
        assert_eq!(clean_commit_message("\"two\nlines\""), "\"two\nlines\"");
        assert_eq!(clean_commit_message(""), "");
        assert_eq!(clean_commit_message("```"), "```");
    }
}
