//! What goes to an assistant for the text of a new pull request: the commits and the changes of the branch against its base, the
//! template of the repository, and the labels and milestones it offers. The reply is one JSON object that is read back into a title, a
//! description and the labels and the milestone that are among those offered.

use atlas_core::assist_left_out::{LeftOutReason, left_out_line, left_out_reason, left_out_text};
use atlas_core::assist_prompt::{PATCH_BUDGET, PATCH_PER_FILE, fit_patches, split_patch};
use atlas_core::diff_files::read_diff_files;
use atlas_core::text::tl;
use atlas_core::{Git, tlf, tlnf};
use serde_json::Value;

/// The most commits whose messages are sent, and the length of each message and of all of them.
const MAX_COMMITS: usize = 50;
const MAX_COMMIT_TEXT: usize = 1_000;
const MAX_ALL_COMMITS: usize = 8_000;
const MAX_TEMPLATE_TEXT: usize = 6_000;
const MAX_TITLE: usize = 256;

pub struct PullTextRequest<'a> {
    pub remote: &'a str,
    pub base: &'a str,
    pub branch: &'a str,
    pub template: Option<&'a str>,
    /// (name, description) of each label the repository offers; empty when the person cannot set labels.
    pub labels: &'a [(String, String)],
    pub milestones: &'a [String],
    /// The first line of the question before it is sent: who gets the text.
    pub sending: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullTextJob {
    pub prompt: String,
    pub consent: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullDraft {
    pub title: String,
    pub body: String,
    /// Only names the repository offers, spelled as it does.
    pub labels: Vec<String>,
    pub milestone: Option<String>,
}

fn plain_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('-') && !name.chars().any(char::is_control)
}

fn cut(text: &str, limit: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.len() <= limit {
        return text.to_string();
    }
    format!("{}...", String::from_utf16_lossy(&units[..limit]))
}

struct Commit {
    subject: String,
    body: String,
}

fn read_commits(git: &Git, range: &str) -> Result<(Vec<Commit>, usize), String> {
    let count_limit = format!("--max-count={MAX_COMMITS}");
    let text = git
        .run(&["log", "--reverse", &count_limit, "--format=%s%x1f%b%x1e", range, "--"])
        .map_err(|error| error.message())?;
    let total =
        git.probe(&["rev-list", "--count", range, "--"]).and_then(|count| count.trim().parse().ok()).unwrap_or(0);
    let commits = text
        .split('\u{1e}')
        .filter_map(|entry| {
            let (subject, body) = entry.trim_matches('\n').split_once('\u{1f}')?;
            Some(Commit { subject: subject.trim().to_string(), body: body.trim().to_string() })
        })
        .filter(|commit| !commit.subject.is_empty())
        .collect();
    Ok((commits, total))
}

const RULES: [&str; 7] = [
    "You write the title and the description of a pull request for the changes below.",
    "Reply with one JSON object and nothing else, in this form: {\"title\": string, \"body\": string, \"labels\": [string], \"milestone\": string or null}.",
    "The title is a summary in the imperative mood, at most 72 characters, without a final period.",
    "The body is Markdown. Say what changes for someone using or reviewing the project and why, not which files it touches.",
    "When a template is given, keep its headings and fill each one in; leave a section out only when it does not apply.",
    "Choose labels only from the list of labels, and only those that clearly apply; use an empty list when none does.",
    "Choose a milestone only from the list of milestones, or null.",
];

fn build_prompt(
    request: &PullTextRequest,
    commits: &[Commit],
    more: usize,
    files: &[String],
    diff: &str,
    omitted: usize,
) -> String {
    let mut lines: Vec<String> = RULES.iter().map(|rule| rule.to_string()).collect();
    lines.extend([String::new(), format!("Branch: {} into {}", request.branch, request.base)]);
    if let Some(template) = request.template.map(str::trim).filter(|text| !text.is_empty()) {
        lines.extend([String::new(), "Template of the description:".into(), cut(template, MAX_TEMPLATE_TEXT)]);
    }
    if !request.labels.is_empty() {
        lines.extend([String::new(), "Labels:".into()]);
        lines.extend(request.labels.iter().map(|(name, description)| {
            if description.is_empty() { format!("- {name}") } else { format!("- {name}: {description}") }
        }));
    }
    if !request.milestones.is_empty() {
        lines.extend([String::new(), "Milestones:".into()]);
        lines.extend(request.milestones.iter().map(|title| format!("- {title}")));
    }
    lines.extend([String::new(), format!("Commits ({}):", commits.len() + more)]);
    let mut used = 0;
    for commit in commits {
        let text = if commit.body.is_empty() {
            format!("- {}", commit.subject)
        } else {
            format!("- {}\n  {}", commit.subject, cut(&commit.body, MAX_COMMIT_TEXT).replace('\n', "\n  "))
        };
        used += text.encode_utf16().count();
        if used > MAX_ALL_COMMITS {
            lines.push("- ...".into());
            break;
        }
        lines.push(text);
    }
    if more > 0 {
        lines.push(format!("({more} older commits are not listed)"));
    }
    lines.extend([String::new(), format!("Files ({}):", files.len())]);
    lines.extend(files.iter().cloned());
    lines.extend([String::new(), "Diff:".into(), diff.to_string()]);
    if omitted > 0 {
        lines.push(format!("({omitted} more {} not shown)", if omitted == 1 { "file is" } else { "files are" }));
    }
    lines.join("\n")
}

fn consent_text(
    request: &PullTextRequest,
    commits: usize,
    shown: usize,
    chars: usize,
    left_out: &[LeftOutReason],
) -> String {
    let kilobytes = ((chars as f64 / 1024.0).round() as usize).max(1);
    let mut lines = vec![
        request.sending.to_string(),
        tlnf!(
            "- the changes of {count} file between {base} and {branch} (about {size} KB)",
            "- the changes of {count} files between {base} and {branch} (about {size} KB)",
            shown,
            base = request.base,
            branch = request.branch,
            size = kilobytes
        ),
        tlnf!("- the messages of its {count} commit", "- the messages of its {count} commits", commits),
    ];
    if !request.labels.is_empty() || !request.milestones.is_empty() {
        lines.push(tl("- the names of the labels and milestones of the repository"));
    }
    if request.template.is_some_and(|text| !text.trim().is_empty()) {
        lines.push(tl("- the template of the description"));
    }
    if !left_out.is_empty() {
        lines.extend([String::new(), left_out_line(left_out)]);
    }
    lines.extend([String::new(), tl("Nothing else leaves your computer.")]);
    lines.join("\n")
}

/// Reads the commits and the changes of the branch against `remote/base`. The refusal says what to do.
pub fn prepare_pull_text(git: &Git, request: &PullTextRequest) -> Result<PullTextJob, String> {
    for name in [request.remote, request.base, request.branch] {
        if !plain_name(name) {
            return Err(tl("That is not a branch."));
        }
    }
    let base = format!("{}/{}", request.remote, request.base);
    let (commits, total) = read_commits(git, &format!("{base}..{}", request.branch))
        .map_err(|text| tlf!("{base} is not known here ({error}). Fetch first.", base = base, error = text))?;
    if commits.is_empty() {
        return Err(tlf!(
            "{branch} has no commit that {base} lacks, so there is nothing to describe.",
            branch = request.branch,
            base = base
        ));
    }
    let range = format!("{base}...{}", request.branch);
    let files = read_diff_files(git, &[range.as_str()]).map_err(|error| error.message())?;
    let mut left_out: Vec<LeftOutReason> = Vec::new();
    let mut included: Vec<&atlas_core::status::FileChange> = Vec::new();
    for file in &files {
        match left_out_reason(&file.path) {
            Some(reason) => left_out.push(reason),
            None => included.push(file),
        }
    }
    let mut lines: Vec<String> = included.iter().map(|file| format!("{:?} {}", file.status, file.path)).collect();
    lines.extend(
        files
            .iter()
            .filter(|file| left_out_reason(&file.path).is_some())
            .map(|file| format!("{:?} {} (changes not shown)", file.status, file.path)),
    );
    let patches = if included.is_empty() {
        Vec::new()
    } else {
        let paths: Vec<String> = included
            .iter()
            .take(300)
            .flat_map(|file| file.old_path.iter().chain(std::iter::once(&file.path)).cloned())
            .collect();
        let mut args =
            vec!["--literal-pathspecs", "diff", "--no-color", "--no-ext-diff", "-M", "-U2", range.as_str(), "--"];
        args.extend(paths.iter().map(String::as_str));
        split_patch(&git.run(&args).map_err(|error| error.message())?)
    };
    if patches.is_empty() && !files.is_empty() {
        return Err(tlf!(
            "Git Atlas does not send {what}, and that is all this branch changes. Write the pull request yourself.",
            what = tl(left_out_text(&left_out))
        ));
    }
    let fitted = fit_patches(&patches, PATCH_BUDGET, PATCH_PER_FILE);
    let more = total.saturating_sub(commits.len());
    let prompt = build_prompt(request, &commits, more, &lines, &fitted.text, fitted.omitted);
    let consent =
        consent_text(request, commits.len() + more, fitted.shown, fitted.text.encode_utf16().count(), &left_out);
    Ok(PullTextJob { prompt, consent })
}

fn matching(wanted: &str, offered: &[String]) -> Option<String> {
    let wanted = wanted.trim().to_lowercase();
    offered.iter().find(|name| name.to_lowercase() == wanted).cloned()
}

/// Reads the reply: the object from the first `{` to the last `}` (a reply may come wrapped in a fence or a sentence). Labels and the
/// milestone that the repository does not offer are dropped.
pub fn parse_pull_text(reply: &str, labels: &[String], milestones: &[String]) -> Result<PullDraft, String> {
    let (Some(first), Some(last)) = (reply.find('{'), reply.rfind('}')) else {
        return Err(tl("The assistant did not answer in the form asked for. Try again."));
    };
    let value: Value = serde_json::from_str(&reply[first..=last])
        .map_err(|_| tl("The assistant did not answer in the form asked for. Try again."))?;
    let text = |key: &str| value.get(key).and_then(Value::as_str).map(|text| text.replace("\r\n", "\n"));
    let title: String = text("title")
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MAX_TITLE)
        .collect();
    if title.is_empty() {
        return Err(tl("The assistant sent no title. Try again."));
    }
    let mut picked: Vec<String> = Vec::new();
    for name in value.get("labels").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
        if let Some(found) = matching(name, labels).filter(|found| !picked.contains(found)) {
            picked.push(found);
        }
    }
    let milestone = value.get("milestone").and_then(Value::as_str).and_then(|title| matching(title, milestones));
    Ok(PullDraft { title, body: text("body").unwrap_or_default().trim().to_string(), labels: picked, milestone })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn a_reply_becomes_a_title_a_body_and_only_the_labels_and_milestone_the_repository_offers() {
        let offered = names(&["bug", "Feature", "docs"]);
        let milestones = names(&["v1.0", "v2.0"]);
        let reply = "Here you go:\n```json\n{\"title\": \"  Add the\\nrate limiter \", \"body\": \"Why.\\r\\n\\r\\n- one\\n\", \"labels\": [\"FEATURE\", \"nope\", \"feature\", \"docs\"], \"milestone\": \"V2.0\"}\n```\nHope it helps.";
        let draft = parse_pull_text(reply, &offered, &milestones).unwrap();
        assert_eq!(draft.title, "Add the rate limiter");
        assert_eq!(draft.body, "Why.\n\n- one");
        assert_eq!(draft.labels, ["Feature", "docs"]);
        assert_eq!(draft.milestone.as_deref(), Some("v2.0"));
        let bare =
            parse_pull_text("{\"title\": \"T\", \"body\": \"B\", \"labels\": [], \"milestone\": null}", &[], &[])
                .unwrap();
        assert_eq!((bare.title.as_str(), bare.body.as_str(), bare.labels.len(), bare.milestone), ("T", "B", 0, None));
        let long = parse_pull_text(&format!("{{\"title\": \"{}\"}}", "x".repeat(400)), &[], &[]).unwrap();
        assert_eq!(long.title.chars().count(), 256);
    }

    #[test]
    fn a_reply_that_is_not_the_form_asked_for_is_refused_with_a_reason() {
        for reply in [
            "",
            "Add the limiter",
            "{not json}",
            "{\"body\": \"only a body\"}",
            "{\"title\": \"   \"}",
            "{\"title\": 4}",
        ] {
            assert!(parse_pull_text(reply, &[], &[]).is_err(), "{reply}");
        }
        assert_eq!(
            parse_pull_text("Add it", &[], &[]),
            Err("The assistant did not answer in the form asked for. Try again.".into())
        );
        assert_eq!(
            parse_pull_text("{\"title\": \"\"}", &[], &[]),
            Err("The assistant sent no title. Try again.".into())
        );
    }

    #[test]
    fn the_consent_text_names_what_is_sent_and_only_what_is() {
        let request = PullTextRequest {
            remote: "origin",
            base: "main",
            branch: "feature/x",
            template: Some("## Why"),
            labels: &[("bug".into(), String::new())],
            milestones: &[],
            sending: "Git Atlas sends these to a GitHub Copilot model to write the pull request:",
        };
        let text = consent_text(&request, 3, 2, 3000, &[LeftOutReason::Lock]);
        assert_eq!(
            text,
            "Git Atlas sends these to a GitHub Copilot model to write the pull request:\n- the changes of 2 files between main and feature/x (about 3 KB)\n- the messages of its 3 commits\n- the names of the labels and milestones of the repository\n- the template of the description\n\n1 file left out: lock files and minified files.\n\nNothing else leaves your computer."
        );
        let plain = PullTextRequest { template: None, labels: &[], milestones: &[], ..request };
        let text = consent_text(&plain, 1, 1, 10, &[]);
        assert!(!text.contains("template") && !text.contains("labels") && !text.contains("left out"), "{text}");
    }
}
