//! The assistants a person can pick: which command line tool each one is, how it is called for a run that only writes text, and what it
//! is called in the questions and the errors. Every tool uses its own sign-in, so the app holds no key and no token for any of them.
//! Nothing here runs anything; `assist_run` does.

use crate::text::n_;

/// A prompt handed over as an argument can be at most this long: the system refuses a single argument of 128 KiB. The prompt is mostly
/// the diff, kept to 48 000 characters, plus a list of the files that is not capped, so a very large change can pass it.
pub const ARGUMENT_LIMIT: usize = 100_000;

/// An older Copilot does not know this flag and refuses the whole run over it, so `assist_run` then runs it once more without.
pub const COPILOT_TELEMETRY_FLAG: &str = "--disable-client-telemetry";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Provider {
    /// The `copilot` command line tool (GitHub Copilot).
    #[default]
    Copilot,
    /// The `claude` command line tool (Claude Code).
    Claude,
    /// The `codex` command line tool (OpenAI Codex).
    OpenAi,
    /// The `gemini` command line tool (Gemini CLI).
    Gemini,
    /// A command the person sets: the prompt on its standard input, the answer on its standard output.
    Custom,
}

impl Provider {
    /// In the order the list in Settings shows them.
    pub const ALL: [Provider; 5] = [Self::Claude, Self::OpenAi, Self::Gemini, Self::Copilot, Self::Custom];

    pub fn id(self) -> &'static str {
        match self {
            Self::Copilot => "copilot",
            Self::Claude => "claude",
            Self::OpenAi => "openai",
            Self::Gemini => "gemini",
            Self::Custom => "custom",
        }
    }

    /// What was saved, or Copilot, which is what an empty or an unknown value has always meant.
    pub fn from_id(id: &str) -> Self {
        Self::ALL.into_iter().find(|provider| provider.id() == id.trim()).unwrap_or_default()
    }

    /// The name in the list in Settings.
    pub fn label(self) -> &'static str {
        match self {
            Self::Copilot => "GitHub Copilot",
            Self::Claude => "Claude",
            Self::OpenAi => "OpenAI",
            Self::Gemini => "Gemini",
            Self::Custom => n_("Other"),
        }
    }

    /// The command line tool, or none for a command of the person's own.
    pub fn tool(self) -> Option<&'static str> {
        match self {
            Self::Copilot => Some("copilot"),
            Self::Claude => Some("claude"),
            Self::OpenAi => Some("codex"),
            Self::Gemini => Some("gemini"),
            Self::Custom => None,
        }
    }

    /// The tool as a person knows it, for a sentence.
    pub fn product(self) -> &'static str {
        match self {
            Self::Copilot => "GitHub Copilot",
            Self::Claude => "Claude Code",
            Self::OpenAi => "OpenAI Codex",
            Self::Gemini => "Gemini CLI",
            Self::Custom => n_("The command"),
        }
    }

    /// What to do in a terminal when the tool says it is not signed in.
    pub fn sign_in(self) -> &'static str {
        match self {
            Self::Copilot => n_("run `copilot login` in a terminal"),
            Self::Claude => n_("run `claude auth login` in a terminal"),
            Self::OpenAi => n_("run `codex login` in a terminal"),
            Self::Gemini => n_("run `gemini` once in a terminal and sign in"),
            Self::Custom => n_("check the command in Settings"),
        }
    }

    /// How far the tool lets the app keep it to text, said where the provider is chosen. Claude and Copilot take a list of tools that
    /// is empty; Codex runs in a sandbox that cannot write; Gemini has no switch for its tools.
    pub fn limits(self) -> &'static str {
        match self {
            Self::Copilot => n_(
                "Every tool of Copilot is off, and it has no servers or instructions of its own. It may keep its own history of a run on this computer.",
            ),
            Self::Claude => n_("Every tool of Claude Code is off, and it has no servers, skills or saved session."),
            Self::OpenAi => n_(
                "Codex runs in its read-only sandbox, which cannot write, and keeps no session. It has no switch to turn its tools off.",
            ),
            Self::Gemini => n_(
                "Gemini CLI has no switch to turn its tools off, and a run has no way to approve one. It may keep its own history of a run on this computer. Use Other with your own command if that matters.",
            ),
            Self::Custom => n_("It runs in an empty folder, so no file of a repository is in reach."),
        }
    }
}

/// How a tool is called: its arguments, and what goes to its standard input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub arguments: Vec<String>,
    pub input: Option<Vec<u8>>,
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|word| word.to_string()).collect()
}

/// Flags that keep a Copilot run to text: no questions, no tools that read or write, no telemetry where the
/// tool has the flag for it, no custom instructions or servers.
pub fn copilot_arguments(prompt: &str, model: &str) -> Vec<String> {
    let mut args = words(&[
        "-p",
        prompt,
        "-s",
        "--no-ask-user",
        "--no-custom-instructions",
        "--no-auto-update",
        "--no-color",
        "--disable-builtin-mcps",
        COPILOT_TELEMETRY_FLAG,
        "--log-level",
        "none",
        "--available-tools=get_context_remaining",
        "--deny-tool=shell",
        "--deny-tool=write",
        "--deny-tool=read",
        "--deny-tool=url",
        "--deny-tool=memory",
    ]);
    add_model(&mut args, "--model", model);
    args
}

fn add_model(args: &mut Vec<String>, flag: &str, model: &str) {
    let model = model.trim();
    if !model.is_empty() {
        args.extend([flag.to_string(), model.to_string()]);
    }
}

/// Claude Code in print mode: the prompt on its standard input, every built-in tool off (an empty list), no MCP server, no skill, and
/// no session saved.
fn claude_arguments(model: &str) -> Vec<String> {
    let mut args =
        words(&["-p", "--tools", "", "--strict-mcp-config", "--disable-slash-commands", "--no-session-persistence"]);
    add_model(&mut args, "--model", model);
    args
}

/// `codex exec` in its read-only sandbox, outside a git repository (a run is in an empty folder), without keeping the session; the prompt
/// is the last argument and what it prints is the final message alone.
fn codex_arguments(prompt: &str, model: &str) -> Vec<String> {
    let mut args = words(&["exec", "--skip-git-repo-check", "--sandbox", "read-only", "--ephemeral"]);
    add_model(&mut args, "--model", model);
    args.push(prompt.to_string());
    args
}

/// Gemini CLI headless, with the prompt as its `-p` text.
fn gemini_arguments(prompt: &str, model: &str) -> Vec<String> {
    let mut args = words(&["-p", prompt]);
    add_model(&mut args, "-m", model);
    args
}

/// The call that gives `prompt` to the tool of `provider`; none for a command of the person's own, which is run as written.
pub fn call(provider: Provider, prompt: &str, model: &str) -> Option<Call> {
    let (arguments, input) = match provider {
        Provider::Copilot => (copilot_arguments(prompt, model), None),
        Provider::Claude => (claude_arguments(model), Some(prompt.as_bytes().to_vec())),
        Provider::OpenAi => (codex_arguments(prompt, model), None),
        Provider::Gemini => (gemini_arguments(prompt, model), None),
        Provider::Custom => return None,
    };
    Some(Call { arguments, input })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_has_the_four_tools_and_other_and_each_name_is_read_back() {
        assert_eq!(Provider::ALL.map(Provider::label), ["Claude", "OpenAI", "Gemini", "GitHub Copilot", "Other"]);
        assert_eq!(
            Provider::ALL.map(Provider::tool),
            [Some("claude"), Some("codex"), Some("gemini"), Some("copilot"), None]
        );
        for provider in Provider::ALL {
            assert_eq!(Provider::from_id(provider.id()), provider);
        }
        assert_eq!(
            (Provider::from_id(""), Provider::from_id("anything"), Provider::from_id(" claude ")),
            (Provider::Copilot, Provider::Copilot, Provider::Claude)
        );
        assert_eq!(Provider::default(), Provider::Copilot);
    }

    #[test]
    fn copilot_keeps_a_run_to_text_and_gets_the_model_only_when_one_is_set() {
        let plain = copilot_arguments("the prompt", "");
        assert_eq!(&plain[..3], ["-p", "the prompt", "-s"]);
        assert!(plain.windows(2).any(|pair| pair == ["--log-level", "none"]), "no log of the prompt");
        for flag in [
            "--no-ask-user",
            "--deny-tool=shell",
            "--deny-tool=write",
            "--deny-tool=read",
            "--deny-tool=url",
            "--disable-client-telemetry",
            "--available-tools=get_context_remaining",
        ] {
            assert!(plain.iter().any(|arg| arg == flag), "{flag}");
        }
        assert!(!plain.contains(&"--model".to_string()));
        assert_eq!(&copilot_arguments("p", " gpt-x ")[plain.len()..], ["--model", "gpt-x"]);
    }

    #[test]
    fn claude_gets_the_prompt_on_its_input_with_an_empty_list_of_tools() {
        let call = call(Provider::Claude, "the prompt", "").unwrap();
        assert_eq!(call.input.as_deref(), Some("the prompt".as_bytes()));
        assert!(!call.arguments.iter().any(|arg| arg == "the prompt"), "the prompt is not in the arguments");
        let tools = call.arguments.iter().position(|arg| arg == "--tools").unwrap();
        assert_eq!(call.arguments[tools + 1], "", "an empty list turns every tool off");
        for flag in ["-p", "--strict-mcp-config", "--disable-slash-commands", "--no-session-persistence"] {
            assert!(call.arguments.iter().any(|arg| arg == flag), "{flag}");
        }
        assert!(!call.arguments.contains(&"--model".to_string()));
        assert_eq!(
            &super::call(Provider::Claude, "p", "sonnet").unwrap().arguments[call.arguments.len()..],
            ["--model", "sonnet"]
        );
    }

    #[test]
    fn codex_gets_the_prompt_last_in_a_read_only_sandbox_and_keeps_no_session() {
        let call = call(Provider::OpenAi, "the prompt", "").unwrap();
        assert_eq!(call.input, None);
        assert_eq!(call.arguments.last().map(String::as_str), Some("the prompt"));
        assert_eq!(&call.arguments[..2], ["exec", "--skip-git-repo-check"]);
        let sandbox = call.arguments.iter().position(|arg| arg == "--sandbox").unwrap();
        assert_eq!(call.arguments[sandbox + 1], "read-only");
        assert!(call.arguments.iter().any(|arg| arg == "--ephemeral"));
        let with_model = super::call(Provider::OpenAi, "the prompt", "a-model").unwrap().arguments;
        assert_eq!(
            &with_model[with_model.len() - 3..],
            ["--model", "a-model", "the prompt"],
            "the model comes before the prompt"
        );
    }

    #[test]
    fn gemini_gets_the_prompt_as_its_text_and_the_model_with_the_short_flag() {
        let call = call(Provider::Gemini, "the prompt", "").unwrap();
        assert_eq!(
            (call.arguments.as_slice(), call.input),
            (["-p".to_string(), "the prompt".to_string()].as_slice(), None)
        );
        assert_eq!(super::call(Provider::Gemini, "p", "flash").unwrap().arguments, ["-p", "p", "-m", "flash"]);
    }

    #[test]
    fn a_command_of_the_persons_own_has_no_call_of_ours() {
        assert_eq!(call(Provider::Custom, "x", ""), None);
    }

    #[test]
    fn every_tool_says_what_to_do_when_it_is_not_signed_in_and_how_far_it_is_kept_to_text() {
        for provider in Provider::ALL {
            assert!(!provider.sign_in().is_empty() && !provider.limits().is_empty() && !provider.product().is_empty());
        }
        assert!(
            Provider::Copilot.sign_in().contains("copilot login") && Provider::OpenAi.sign_in().contains("codex login")
        );
        assert!(Provider::Gemini.limits().contains("no switch"), "the tool that cannot be shut off says so");
    }
}
