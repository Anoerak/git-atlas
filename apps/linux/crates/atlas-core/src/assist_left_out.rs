//! Which staged files never go to an assistant: lock files, minified files and files that may hold secrets. The same rules as the
//! extension and the macOS app.

use crate::text::{n_, tl};
use crate::tlnf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftOutReason {
    Lock,
    Minified,
    Secret,
}

const LOCK_NAMES: [&str; 13] = [
    "package-lock.json",
    "npm-shrinkwrap.json",
    "yarn.lock",
    "pnpm-lock.yaml",
    "composer.lock",
    "Gemfile.lock",
    "Cargo.lock",
    "poetry.lock",
    "Pipfile.lock",
    "go.sum",
    "bun.lockb",
    "bun.lock",
    "flake.lock",
];

fn name_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn word(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

// `.env` or `.env.` and then word characters, dots and dashes.
fn is_env(name: &str) -> bool {
    name == ".env"
        || name.strip_prefix(".env.").is_some_and(|rest| {
            !rest.is_empty()
                && rest.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-'))
        })
}

fn is_env_sample(path: &str) -> bool {
    [".example", ".sample", ".template", ".dist"].iter().any(|suffix| path.ends_with(suffix))
}

fn is_key(name: &str) -> bool {
    let ends = [".pem", ".key", ".p12", ".pfx", ".jks", ".keystore"].iter().any(|suffix| name.ends_with(suffix));
    let id = name.strip_suffix(".pub").unwrap_or(name);
    ends || ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"].contains(&id)
}

// `.npmrc`, `.netrc`, `.pypirc`, and `credentials`, `secret` or `secrets` with at most one word after a dot; case does not matter.
fn is_credentials(name: &str) -> bool {
    let lower = name.to_lowercase();
    if [".npmrc", ".netrc", ".pypirc"].contains(&lower.as_str()) {
        return true;
    }
    let (base, extension) =
        lower.split_once('.').map_or((lower.as_str(), None), |(base, extension)| (base, Some(extension)));
    ["credentials", "secret", "secrets"].contains(&base) && extension.is_none_or(word)
}

/// Why a staged file is not sent; None when it is.
pub fn left_out_reason(path: &str) -> Option<LeftOutReason> {
    let name = name_of(path);
    if is_env(name) {
        return if is_env_sample(path) { None } else { Some(LeftOutReason::Secret) };
    }
    if is_key(name) || is_credentials(name) {
        return Some(LeftOutReason::Secret);
    }
    if LOCK_NAMES.contains(&name) || name.ends_with(".lock") {
        return Some(LeftOutReason::Lock);
    }
    if name.ends_with(".min.js") || name.ends_with(".min.css") || name.ends_with(".map") {
        return Some(LeftOutReason::Minified);
    }
    None
}

/// What is left out, in English: `tl` words it for the person.
pub fn left_out_text(reasons: &[LeftOutReason]) -> &'static str {
    let secret = reasons.contains(&LeftOutReason::Secret);
    let bulky = reasons.iter().any(|reason| *reason != LeftOutReason::Secret);
    match (secret, bulky) {
        (true, true) => n_("lock files, minified files and files that may hold secrets"),
        (true, false) => n_("files that may hold secrets"),
        _ => n_("lock files and minified files"),
    }
}

/// The line of the question before a request that says what stays out of it, one reason to each file left out.
pub fn left_out_line(reasons: &[LeftOutReason]) -> String {
    tlnf!(
        "{count} file left out: {what}.",
        "{count} files left out: {what}.",
        reasons.len(),
        what = tl(left_out_text(reasons))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use LeftOutReason::*;

    #[test]
    fn lock_minified_and_secret_files_are_kept_out_and_ordinary_ones_are_not() {
        for (path, reason) in [
            ("Cargo.lock", Some(Lock)),
            ("web/package-lock.json", Some(Lock)),
            ("deps/custom.lock", Some(Lock)),
            ("go.sum", Some(Lock)),
            ("dist/app.min.js", Some(Minified)),
            ("dist/app.js.map", Some(Minified)),
            (".env", Some(Secret)),
            ("api/.env.production", Some(Secret)),
            (".env.example", None),
            ("keys/server.pem", Some(Secret)),
            ("home/id_ed25519", Some(Secret)),
            ("home/id_rsa.pub", Some(Secret)),
            (".npmrc", Some(Secret)),
            ("config/Credentials.json", Some(Secret)),
            ("secrets", Some(Secret)),
            ("config/secrets.yml", Some(Secret)),
            ("src/main.rs", None),
            ("docs/unlock.md", None),
            ("src/secretary.rs", None),
            ("credentials.json.bak", None),
            ("my.envrc", None),
        ] {
            assert_eq!(left_out_reason(path), reason, "{path}");
        }
    }

    #[test]
    fn the_reasons_are_worded_for_the_person() {
        assert_eq!(left_out_text(&[Lock]), "lock files and minified files");
        assert_eq!(left_out_text(&[Secret]), "files that may hold secrets");
        assert_eq!(left_out_text(&[Lock, Secret]), "lock files, minified files and files that may hold secrets");
    }
}
