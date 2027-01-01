//! Updates: which package of which release is newer than the running program and fits this system. The releases are the ones the Release
//! workflow publishes for the Linux app: a stable one when the version moves, a rolling pre-release "linux-edge" with the latest main.
//! Nothing here installs anything; the package is only named.

use std::cmp::Ordering;

use atlas_core::text::tl;
use atlas_core::tlf;
use serde_json::Value;

use crate::client::Client;
use crate::error::GitHubError;
use crate::hosts::service;
use crate::transport::Request;

pub const REPO: &str = "Anoerak/git-atlas";
/// A package larger than this is not offered: the real ones are a few megabytes, and the whole file is held in memory twice while it
/// is read.
pub const MAX_PACKAGE_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Arch,
    Fedora,
}

/// The system the program runs on, as far as choosing a package goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Platform {
    pub family: Family,
    pub arch: String,
    /// The Fedora release the RPM is built for ("45"); none for Arch.
    pub release: Option<String>,
}

fn os_release_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name.trim() == key).then(|| value.trim().trim_matches(|c| c == '"' || c == '\''))
    })
}

impl Platform {
    /// From the text of `/etc/os-release` and the architecture the program was built for. Bazzite says `fedora` in `ID_LIKE`, Omarchy and
    /// Arch Linux ARM say `arch`; anything else has no package here.
    pub fn read(os_release: &str, arch: &str) -> Option<Self> {
        let ids: Vec<&str> = os_release_value(os_release, "ID")
            .into_iter()
            .chain(os_release_value(os_release, "ID_LIKE").into_iter().flat_map(str::split_whitespace))
            .collect();
        let family = if ids.contains(&"fedora") {
            Family::Fedora
        } else if ids.contains(&"arch") || ids.contains(&"archarm") {
            Family::Arch
        } else {
            return None;
        };
        let release = (family == Family::Fedora)
            .then(|| os_release_value(os_release, "VERSION_ID").map(str::to_string))
            .flatten()
            .filter(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()));
        Some(Self { family, arch: arch.to_string(), release })
    }
}

/// What the file name of a package says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageName {
    pub version: String,
    /// The number that follows the package release (`1.102`): how many commits lay behind the build. None for a plain release.
    pub build: Option<u64>,
    pub family: Family,
    pub arch: String,
    /// The Fedora release an RPM is built for.
    pub fedora: Option<String>,
}

fn version_ok(text: &str) -> bool {
    !text.is_empty()
        && text.starts_with(|c: char| c.is_ascii_digit())
        && text.chars().all(|c| c.is_ascii_digit() || c == '.')
}

// "1" or "1.102": the package release, then the build number.
fn release_and_build(text: &str) -> Option<Option<u64>> {
    let (release, build) = match text.split_once('.') {
        Some((release, build)) => (release, Some(build)),
        None => (text, None),
    };
    if release.is_empty() || !release.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    match build {
        None => Some(None),
        Some(build) if !build.is_empty() && build.bytes().all(|b| b.is_ascii_digit()) => Some(build.parse().ok()),
        Some(_) => None,
    }
}

/// `git-atlas-0.1.0-1.102-aarch64.pkg.tar.zst` for Arch and `git-atlas-0.1.0-1.102.fc45.x86_64.rpm` for Fedora; the source RPM and any
/// other file are no package. The name is checked for characters too, since it becomes a file name.
pub fn parse_package_name(name: &str) -> Option<PackageName> {
    if !name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'+')) {
        return None;
    }
    let rest = name.strip_prefix("git-atlas-")?;
    if let Some(rest) = rest.strip_suffix(".pkg.tar.zst") {
        let (nvr, arch) = rest.rsplit_once('-')?;
        let (version, release) = nvr.rsplit_once('-')?;
        let build = release_and_build(release)?;
        let arch_ok =
            !arch.is_empty() && arch.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        return (version_ok(version) && arch_ok).then(|| PackageName {
            version: version.to_string(),
            build,
            family: Family::Arch,
            arch: arch.to_string(),
            fedora: None,
        });
    }
    let rest = rest.strip_suffix(".rpm").filter(|rest| !rest.ends_with(".src"))?;
    let (rest, arch) = rest.rsplit_once('.')?;
    let (nvr, dist) = rest.rsplit_once('.')?;
    let fedora =
        dist.strip_prefix("fc").filter(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))?;
    let (version, release) = nvr.rsplit_once('-')?;
    let build = release_and_build(release)?;
    let arch_ok = !arch.is_empty() && arch.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    (version_ok(version) && arch_ok).then(|| PackageName {
        version: version.to_string(),
        build,
        family: Family::Fedora,
        arch: arch.to_string(),
        fedora: Some(fedora.to_string()),
    })
}

/// Dot separated numbers, a missing one counting as zero: "0.2" is "0.2.0".
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    let numbers = |text: &str| -> Vec<u64> { text.split('.').map(|part| part.parse().unwrap_or(0)).collect() };
    let (a, b) = (numbers(a), numbers(b));
    (0..a.len().max(b.len()))
        .map(|at| a.get(at).unwrap_or(&0).cmp(b.get(at).unwrap_or(&0)))
        .find(|order| order.is_ne())
        .unwrap_or(Ordering::Equal)
}

/// The program that runs: its version, and the build number when the package that holds it was made with one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Running {
    pub version: String,
    pub build: Option<u64>,
}

/// Newer by version; at the same version by build number, and only when both are known: a program with no number (one built from
/// source) cannot tell, and is not nagged.
pub fn is_newer(version: &str, build: Option<u64>, running: &Running) -> bool {
    match compare_versions(version, &running.version) {
        Ordering::Greater => true,
        Ordering::Less => false,
        Ordering::Equal => matches!((build, running.build), (Some(found), Some(mine)) if found > mine),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub file: String,
    pub version: String,
    pub build: Option<u64>,
    pub size: u64,
    /// The address of the file in the API, which answers with a redirect to where the bytes are.
    pub api_url: String,
    /// What GitHub says the SHA-256 of the file is, in lower case hex.
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    pub tag: String,
    /// The page of the release on the web.
    pub page: String,
    pub prerelease: bool,
    pub package: Package,
}

fn sha256_of(asset: &Value) -> Option<String> {
    let hex = asset.get("digest")?.as_str()?.strip_prefix("sha256:")?;
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hex.to_ascii_lowercase())
}

fn fits(name: &PackageName, platform: &Platform) -> bool {
    name.family == platform.family
        && name.arch == platform.arch
        && match (&name.fedora, &platform.release) {
            (Some(built_for), Some(here)) => built_for == here,
            _ => true,
        }
}

/// The newest package that is newer than the running program and fits the system, from the list of releases of the repository. A draft
/// is never offered; a pre-release (the edge builds, a release candidate) only when `include_prereleases` says so; a release of another
/// app of the repository (its tag does not start with `linux-`) is not looked at.
pub fn newest_update(
    releases: &Value,
    platform: &Platform,
    include_prereleases: bool,
    running: &Running,
) -> Option<Update> {
    let mut best: Option<Update> = None;
    for release in releases.as_array()? {
        let tag = release.get("tag_name").and_then(Value::as_str).unwrap_or_default();
        let prerelease = release.get("prerelease").and_then(Value::as_bool).unwrap_or(false);
        if release.get("draft").and_then(Value::as_bool).unwrap_or(false)
            || !tag.starts_with("linux-")
            || (prerelease && !include_prereleases)
        {
            continue;
        }
        for asset in release.get("assets").and_then(Value::as_array).into_iter().flatten() {
            let file = asset.get("name").and_then(Value::as_str).unwrap_or_default();
            let Some(name) = parse_package_name(file).filter(|name| fits(name, platform)) else { continue };
            let size = asset.get("size").and_then(Value::as_u64).unwrap_or(0);
            let Some(api_url) = asset.get("url").and_then(Value::as_str) else { continue };
            if size == 0 || size > MAX_PACKAGE_BYTES || !is_newer(&name.version, name.build, running) {
                continue;
            }
            let better = best.as_ref().is_none_or(|best| {
                compare_versions(&name.version, &best.package.version).then(name.build.cmp(&best.package.build)).is_gt()
            });
            if better {
                best = Some(Update {
                    tag: tag.to_string(),
                    page: release.get("html_url").and_then(Value::as_str).unwrap_or_default().to_string(),
                    prerelease,
                    package: Package {
                        file: file.to_string(),
                        version: name.version,
                        build: name.build,
                        size,
                        api_url: api_url.to_string(),
                        sha256: sha256_of(asset),
                    },
                });
            }
        }
    }
    best
}

#[derive(Debug, Clone)]
pub struct Releases {
    pub body: Value,
    pub etag: Option<String>,
    /// The answer to a request that carried the ETag of the last one: nothing changed, and `body` is empty.
    pub not_modified: bool,
}

impl Releases {
    /// The text kept between runs: the ETag on the first line (empty for none), then the list.
    pub fn to_text(&self) -> String {
        format!("{}\n{}", self.etag.as_deref().unwrap_or(""), self.body)
    }

    pub fn from_text(text: &str) -> Option<Self> {
        let (etag, body) = text.split_once('\n')?;
        let body: Value = serde_json::from_str(body).ok()?;
        body.is_array().then(|| Self { etag: (!etag.is_empty()).then(|| etag.to_string()), body, not_modified: false })
    }
}

/// The list of releases, newest first, from what was kept of the last answer and a new request that carries its ETag: GitHub says "not
/// modified", which does not count against the limit, and the kept list is the answer.
pub fn refresh_releases(client: &Client, kept: Option<&Releases>) -> Result<Releases, GitHubError> {
    let fresh = fetch_releases(client, kept.and_then(|kept| kept.etag.as_deref()))?;
    match (fresh.not_modified, kept) {
        (true, Some(kept)) => Ok(kept.clone()),
        (true, None) => {
            Err(GitHubError::Api(tlf!("{service} said nothing changed, with nothing to compare", service = service())))
        }
        (false, _) => Ok(fresh),
    }
}

/// The list of releases, newest first. With the ETag of the last answer GitHub says "not modified" and does not count it against the limit.
pub fn fetch_releases(client: &Client, etag: Option<&str>) -> Result<Releases, GitHubError> {
    let page = client.rest_get(&client.resolve(&format!("/repos/{REPO}/releases?per_page=30")), etag)?;
    Ok(Releases { etag: page.headers.get("etag").cloned(), not_modified: page.not_modified, body: page.body })
}

const USER_AGENT: &str = "git-atlas-linux";
const MAX_ADDRESS: usize = 4096;

/// A redirect to the bytes of an asset: a web address with nothing in it that is not part of one. `https` always; `http` only when the
/// API itself is plain `http`, which is the local stand-in server of the tests.
fn checked_address(api_base: &str, address: &str) -> Result<String, GitHubError> {
    let address = address.trim();
    let scheme_ok =
        address.starts_with("https://") || (api_base.starts_with("http://") && address.starts_with("http://"));
    let clean = !address.is_empty()
        && address.len() <= MAX_ADDRESS
        && !address.chars().any(|c| c.is_control() || c.is_whitespace());
    if scheme_ok && clean {
        Ok(address.to_string())
    } else {
        Err(GitHubError::Api(tlf!("{service} sent the file to an address that was not accepted", service = service())))
    }
}

impl Client {
    /// Where the bytes of a release asset are. Asked with the token, the API answers with a redirect to a signed address on another
    /// host; the redirect is not followed here, so that the token does not go along with it.
    pub fn asset_location(&self, api_url: &str) -> Result<String, GitHubError> {
        let mut request = self.request(api_url, "GET", "application/octet-stream", None, None)?;
        request.no_redirect = true;
        let result = self.send(&request)?;
        match result.status {
            301 | 302 | 303 | 307 | 308 => match result.headers.get("location") {
                Some(address) => checked_address(&self.resolve(""), address),
                None => Err(GitHubError::Api(tlf!("{service} did not say where the file is", service = service()))),
            },
            200..=299 => Err(GitHubError::Api(tlf!(
                "{service} sent the file itself instead of its address",
                service = service()
            ))),
            _ => Err(self.failure(&result)),
        }
    }

    /// The bytes of a file at an address that carries its own permission, asked for with no credentials of ours and with no further
    /// redirect. Longer than `max` is refused.
    pub fn fetch_plain(&self, address: &str, max: u64) -> Result<Vec<u8>, GitHubError> {
        let address = checked_address(&self.resolve(""), address)?;
        let request = Request {
            method: "GET".into(),
            url: address,
            headers: vec![
                ("User-Agent".into(), USER_AGENT.into()),
                ("Accept".into(), "application/octet-stream".into()),
            ],
            body: None,
            no_redirect: true,
        };
        let result = self.send(&request)?;
        match result.status {
            200 if result.body.len() as u64 <= max => Ok(result.body),
            200 => Err(GitHubError::Api(tl("The file is larger than the package should be"))),
            301 | 302 | 303 | 307 | 308 => {
                Err(GitHubError::Api(tl("The file moved again; open the release page instead")))
            }
            status => Err(GitHubError::Api(tlf!("The download answered {status}", status = status))),
        }
    }
}

/// The text a person pastes to install the package, quoted for a shell. A system that updates as one image (Bazzite, Silverblue) layers
/// the package with `rpm-ostree` and starts again with it after a restart; any other Fedora uses `dnf`.
pub fn install_command(platform: &Platform, path: &str, image_based: bool) -> String {
    let safe = !path.is_empty() && path.bytes().all(|b| b.is_ascii_alphanumeric() || b"/._+-".contains(&b));
    let path = if safe { path.to_string() } else { format!("'{}'", path.replace('\'', "'\\''")) };
    match (platform.family, image_based) {
        (Family::Arch, _) => format!("sudo pacman -U {path}"),
        (Family::Fedora, true) => format!("rpm-ostree install {path}"),
        (Family::Fedora, false) => format!("sudo dnf install {path}"),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const BAZZITE: &str = "NAME=\"Bazzite\"\nID=bazzite\nID_LIKE=\"fedora\"\nVERSION_ID=45\n";
    const OMARCHY: &str = "NAME=\"Arch Linux ARM\"\nID=archarm\nID_LIKE=arch\n";

    fn fedora(release: &str) -> Platform {
        Platform { family: Family::Fedora, arch: "x86_64".into(), release: Some(release.into()) }
    }

    fn arch(arch: &str) -> Platform {
        Platform { family: Family::Arch, arch: arch.into(), release: None }
    }

    fn running(version: &str, build: Option<u64>) -> Running {
        Running { version: version.into(), build }
    }

    #[test]
    fn the_system_is_read_from_os_release() {
        assert_eq!(Platform::read(BAZZITE, "x86_64"), Some(fedora("45")));
        assert_eq!(Platform::read(OMARCHY, "aarch64"), Some(arch("aarch64")));
        assert_eq!(Platform::read("ID=arch\n", "x86_64"), Some(arch("x86_64")));
        assert_eq!(
            Platform::read("ID=fedora\nVERSION_ID=\"44\"\n", "aarch64").and_then(|p| p.release),
            Some("44".into())
        );
        assert_eq!(Platform::read("ID=ubuntu\nID_LIKE=debian\n", "x86_64"), None);
        assert_eq!(Platform::read("", "x86_64"), None);
        assert_eq!(Platform::read("ID=fedora\nVERSION_ID=rawhide\n", "x86_64").and_then(|p| p.release), None);
    }

    #[test]
    fn package_names_are_read_for_both_families_and_nothing_else_is_a_package() {
        let arch_name = parse_package_name("git-atlas-0.1.0-1.102-aarch64.pkg.tar.zst").expect("an Arch package");
        assert_eq!(
            arch_name,
            PackageName {
                version: "0.1.0".into(),
                build: Some(102),
                family: Family::Arch,
                arch: "aarch64".into(),
                fedora: None
            }
        );
        let plain = parse_package_name("git-atlas-0.2.1-1-x86_64.pkg.tar.zst").expect("a plain release");
        assert_eq!((plain.version.as_str(), plain.build, plain.arch.as_str()), ("0.2.1", None, "x86_64"));
        let rpm = parse_package_name("git-atlas-0.1.0-1.102.fc45.x86_64.rpm").expect("an RPM");
        assert_eq!(
            (rpm.version.as_str(), rpm.build, rpm.family, rpm.fedora.as_deref()),
            ("0.1.0", Some(102), Family::Fedora, Some("45"))
        );
        let plain_rpm = parse_package_name("git-atlas-0.1.0-1.fc44.aarch64.rpm").expect("a plain RPM");
        assert_eq!((plain_rpm.build, plain_rpm.arch.as_str()), (None, "aarch64"));
        for not in [
            "git-atlas-0.1.0-1.102.fc45.src.rpm",
            "git-atlas-0.1.0.tar.gz",
            "git-atlas-0.1.0-1.102-aarch64.pkg.tar.xz",
            "other-0.1.0-1.102-aarch64.pkg.tar.zst",
            "git-atlas-x.y-1-aarch64.pkg.tar.zst",
            "git-atlas-0.1.0-1.x-aarch64.pkg.tar.zst",
            "git-atlas-0.1.0-1.102.el9.x86_64.rpm",
            "git-atlas-0.1.0-1-aarch64.pkg.tar.zst/../x",
            "git-atlas-0.1.0-1 102-aarch64.pkg.tar.zst",
            "",
        ] {
            assert_eq!(parse_package_name(not), None, "{not}");
        }
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert_eq!(compare_versions("0.10.0", "0.9.9"), Ordering::Greater);
        assert_eq!(compare_versions("0.2", "0.2.0"), Ordering::Equal);
        assert_eq!(compare_versions("1.0.0", "1.0.1"), Ordering::Less);
    }

    #[test]
    fn newer_by_version_then_by_build_when_both_are_known() {
        assert!(is_newer("0.2.0", None, &running("0.1.0", Some(500))));
        assert!(!is_newer("0.0.9", Some(900), &running("0.1.0", Some(5))));
        assert!(is_newer("0.1.0", Some(103), &running("0.1.0", Some(102))));
        assert!(!is_newer("0.1.0", Some(102), &running("0.1.0", Some(102))));
        assert!(
            !is_newer("0.1.0", Some(900), &running("0.1.0", None)),
            "a program with no build number cannot tell, so it is not nagged"
        );
        assert!(!is_newer("0.1.0", None, &running("0.1.0", Some(5))));
    }

    fn asset(name: &str, id: u32, digest: Option<&str>) -> Value {
        let mut asset = json!({ "name": name, "url": format!("https://api.example/repos/Anoerak/git-atlas/releases/assets/{id}"), "size": 3_000_000 });
        if let Some(digest) = digest {
            asset["digest"] = json!(digest);
        }
        asset
    }

    fn releases() -> Value {
        let sum = format!("sha256:{}", "ab".repeat(32));
        json!([
            { "tag_name": "linux-edge", "draft": false, "prerelease": true, "html_url": "https://example/edge", "assets": [
                asset("git-atlas-0.1.0-1.900.fc45.x86_64.rpm", 1, Some(&sum)),
                asset("git-atlas-0.1.0-1.900.fc45.src.rpm", 2, None),
                asset("git-atlas-0.1.0-1.900-aarch64.pkg.tar.zst", 3, Some(&sum)),
                asset("git-atlas-0.1.0-1.900-x86_64.pkg.tar.zst", 4, None),
            ]},
            { "tag_name": "linux-v0.1.0", "draft": false, "prerelease": false, "html_url": "https://example/stable", "assets": [
                asset("git-atlas-0.1.0-1.500.fc45.x86_64.rpm", 5, Some(&sum)),
            ]},
            { "tag_name": "macos-v9.0.0", "draft": false, "prerelease": false, "assets": [
                asset("git-atlas-9.0.0-1.fc45.x86_64.rpm", 6, None),
            ]},
            { "tag_name": "linux-v0.3.0", "draft": true, "prerelease": false, "assets": [
                asset("git-atlas-0.3.0-1.fc45.x86_64.rpm", 7, None),
            ]},
        ])
    }

    #[test]
    fn the_edge_build_is_offered_only_when_asked_for_and_only_the_right_package() {
        let mine = running("0.1.0", Some(400));
        let with_edge = newest_update(&releases(), &fedora("45"), true, &mine).expect("an update");
        assert_eq!(with_edge.package.file, "git-atlas-0.1.0-1.900.fc45.x86_64.rpm");
        assert_eq!(with_edge.package.api_url, "https://api.example/repos/Anoerak/git-atlas/releases/assets/1");
        assert_eq!(with_edge.package.sha256, Some("ab".repeat(32)));
        assert!(with_edge.prerelease && with_edge.tag == "linux-edge" && with_edge.page == "https://example/edge");

        let stable_only =
            newest_update(&releases(), &fedora("45"), false, &mine).expect("the stable build is newer by its number");
        assert_eq!((stable_only.package.build, stable_only.prerelease), (Some(500), false));
        assert_eq!(
            newest_update(&releases(), &fedora("45"), false, &running("0.1.0", Some(500))),
            None,
            "nothing newer than 500 is stable"
        );

        let arm_arch =
            newest_update(&releases(), &arch("aarch64"), true, &mine).expect("the Arch package of this architecture");
        assert_eq!(arm_arch.package.file, "git-atlas-0.1.0-1.900-aarch64.pkg.tar.zst");
        assert_eq!(newest_update(&releases(), &arch("riscv64"), true, &mine), None, "no package for that architecture");
        assert_eq!(newest_update(&releases(), &fedora("44"), true, &mine), None, "the RPMs are built for Fedora 45");
        assert_eq!(
            newest_update(&releases(), &arch("x86_64"), true, &mine).and_then(|u| u.package.sha256),
            None,
            "no digest is none"
        );
    }

    #[test]
    fn a_newer_version_beats_a_higher_build_and_other_apps_and_drafts_are_not_looked_at() {
        let mut list = releases();
        list.as_array_mut().expect("a list").push(
            json!({ "tag_name": "linux-v0.2.0", "draft": false, "prerelease": false, "html_url": "u", "assets": [
                asset("git-atlas-0.2.0-1.fc45.x86_64.rpm", 8, None)
            ]}),
        );
        let found = newest_update(&list, &fedora("45"), true, &running("0.1.0", Some(400))).expect("an update");
        assert_eq!(found.package.version, "0.2.0", "the version decides before the build number");
        assert_eq!(
            newest_update(&list, &fedora("45"), true, &running("0.2.0", None)),
            None,
            "nothing newer than 0.2.0 here"
        );
    }

    #[test]
    fn odd_answers_give_nothing() {
        let mine = running("0.1.0", Some(1));
        assert_eq!(newest_update(&json!({ "message": "Not Found" }), &fedora("45"), true, &mine), None);
        assert_eq!(newest_update(&json!([]), &fedora("45"), true, &mine), None);
        let huge = json!([{ "tag_name": "linux-v9.0.0", "assets": [
            { "name": "git-atlas-9.0.0-1.fc45.x86_64.rpm", "url": "u", "size": MAX_PACKAGE_BYTES + 1 },
            { "name": "git-atlas-9.0.0-1.fc45.x86_64.rpm", "url": "u", "size": 0 },
            { "name": "git-atlas-9.0.0-1.fc45.x86_64.rpm", "size": 5 },
        ]}]);
        assert_eq!(
            newest_update(&huge, &fedora("45"), true, &mine),
            None,
            "too big, empty and without an address are refused"
        );
        let bad_digest = json!([{ "tag_name": "linux-v9.0.0", "assets": [
            { "name": "git-atlas-9.0.0-1.fc45.x86_64.rpm", "url": "u", "size": 5, "digest": "sha256:xyz" },
        ]}]);
        assert_eq!(newest_update(&bad_digest, &fedora("45"), true, &mine).and_then(|u| u.package.sha256), None);
    }

    #[test]
    fn the_install_command_fits_the_system_and_quotes_the_path() {
        let arch_here = arch("x86_64");
        let fedora_here = fedora("45");
        assert_eq!(
            install_command(&arch_here, "/home/a/.cache/git-atlas/updates/g-1.pkg.tar.zst", false),
            "sudo pacman -U /home/a/.cache/git-atlas/updates/g-1.pkg.tar.zst"
        );
        assert_eq!(install_command(&fedora_here, "/h/g.rpm", true), "rpm-ostree install /h/g.rpm");
        assert_eq!(install_command(&fedora_here, "/h/g.rpm", false), "sudo dnf install /h/g.rpm");
        assert_eq!(install_command(&arch_here, "/home/a b/g.pkg", true), "sudo pacman -U '/home/a b/g.pkg'");
        assert_eq!(install_command(&arch_here, "/h/it's;rm", false), "sudo pacman -U '/h/it'\\''s;rm'");
        assert_eq!(install_command(&arch_here, "", false), "sudo pacman -U ''");
    }

    #[test]
    fn an_address_is_https_clean_and_short() {
        let api = "https://api.github.com";
        assert!(checked_address(api, "https://release-assets.example/x?sig=a%2Fb").is_ok());
        assert!(checked_address(api, "http://release-assets.example/x").is_err());
        assert!(checked_address("http://127.0.0.1:9", "http://localhost:9/x").is_ok());
        assert!(checked_address(api, "https://a/x y").is_err());
        assert!(checked_address(api, "https://a/x\r\nHost: b").is_err());
        assert!(checked_address(api, "file:///etc/passwd").is_err());
        assert!(checked_address(api, "").is_err());
        assert!(checked_address(api, &format!("https://a/{}", "x".repeat(MAX_ADDRESS))).is_err());
    }

    #[test]
    fn the_kept_list_round_trips_and_a_damaged_one_is_nothing() {
        let list =
            Releases { body: json!([{"tag_name": "linux-edge"}]), etag: Some("\"v1\"".into()), not_modified: false };
        let back = Releases::from_text(&list.to_text()).expect("a list");
        assert_eq!((back.etag.as_deref(), &back.body), (Some("\"v1\""), &list.body));
        let plain = Releases { etag: None, ..list.clone() };
        assert_eq!(Releases::from_text(&plain.to_text()).and_then(|r| r.etag), None);
        for bad in ["", "no newline", "\"v1\"\nnot json", "\n{\"a\":1}"] {
            assert!(Releases::from_text(bad).is_none(), "{bad:?}");
        }
    }
}
