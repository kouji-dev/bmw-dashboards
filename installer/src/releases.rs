//! Versions of the dashboards on GitHub, kept on this computer for the car, where there is often no internet.

use crate::car::{Outcome, problem};
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::Duration;

const LIST: &str = "https://api.github.com/repos/kouji-dev/bmw-dashboards/releases?per_page=30";
/// The program for the car in a release: bmw-dashboards-0.1.0-armv7
const ENDING: &str = "-armv7";
const MOST: u64 = 64 * 1024 * 1024;

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    size: u64,
    /// "sha256:…", worked out by GitHub
    digest: Option<String>,
}

#[derive(Deserialize)]
struct Published {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    published_at: Option<String>,
    body: Option<String>,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Release {
    pub version: Version,
    pub test: bool,
    pub date: String,
    pub notes: String,
    /// on this computer already
    pub here: bool,
    #[serde(skip)]
    url: String,
    #[serde(skip)]
    digest: String,
}

pub fn file(folder: &Path, version: &Version) -> PathBuf {
    folder.join(format!("bmw-dashboards-{version}{ENDING}"))
}

/// Newest first. A release without a program for the car, or without GitHub's checksum, is left out.
fn sort(published: Vec<Published>) -> Vec<Release> {
    let mut list: Vec<Release> = published
        .into_iter()
        .filter(|p| !p.draft)
        .filter_map(|p| {
            let version = Version::parse(p.tag_name.trim_start_matches('v')).ok()?;
            let asset = p.assets.into_iter().find(|a| a.name.ends_with(ENDING) && a.size <= MOST)?;
            let digest = asset.digest?.strip_prefix("sha256:")?.to_lowercase();
            Some(Release { version, test: p.prerelease, date: p.published_at.unwrap_or_default().chars().take(10).collect(), notes: p.body.unwrap_or_default(), here: false, url: asset.browser_download_url, digest })
        })
        .collect();
    list.sort_by(|a, b| b.version.cmp(&a.version));
    list
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(90))).user_agent("bmw-dashboards-installer").build().into()
}

/// The versions online, or why there are none, and always those on this computer.
pub fn list(folder: &Path) -> (Vec<Release>, Option<&'static str>) {
    let answer = agent().get(LIST).call().and_then(|mut r| r.body_mut().read_json::<Vec<Published>>());
    let (mut releases, why) = match answer {
        Ok(published) => (sort(published), None),
        Err(ureq::Error::StatusCode(404)) => (Vec::new(), Some("none-yet")),
        Err(ureq::Error::StatusCode(403 | 429)) => (Vec::new(), Some("too-often")),
        Err(_) => (Vec::new(), Some("offline")),
    };
    for r in &mut releases {
        r.here = file(folder, &r.version).exists();
    }
    for name in std::fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()) {
        let version = name.strip_prefix("bmw-dashboards-").and_then(|n| Version::parse(n.strip_suffix(ENDING)?).ok());
        if let Some(version) = version.filter(|v| !releases.iter().any(|r| r.version == *v)) {
            releases.push(Release { test: !version.pre.is_empty(), version, date: String::new(), notes: String::new(), here: true, url: String::new(), digest: String::new() });
        }
    }
    releases.sort_by(|a, b| b.version.cmp(&a.version));
    let why = if releases.is_empty() && why.is_none() { Some("none-yet") } else { why };
    (releases, why)
}

fn verify(data: &[u8], digest: &str) -> Outcome<()> {
    let got: String = Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect();
    if got == digest { Ok(()) } else { Err(problem("damaged", format!("expected {digest}, got {got}"))) }
}

/// Puts a release on this computer; only a file with the right checksum ever gets its final name.
pub fn download(folder: &Path, release: &Release) -> Outcome<()> {
    let body = agent().get(&release.url).call().map_err(|e| problem("offline", e))?.body_mut().with_config().limit(MOST).read_to_vec();
    let data = body.map_err(|e| problem("offline", e))?;
    verify(&data, &release.digest)?;
    let (target, part) = (file(folder, &release.version), folder.join("download.part"));
    std::fs::create_dir_all(folder).and_then(|_| std::fs::write(&part, data)).and_then(|_| std::fs::rename(&part, target)).map_err(|e| problem("disk", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_what_can_be_installed() {
        let asset = |name: &str, digest: &str| format!(r#"{{"name":"{name}","browser_download_url":"https://x/{name}","size":3000000,"digest":{digest}}}"#);
        let (car, sum) = (asset("bmw-dashboards-0.2.0-armv7", "\"sha256:AB\""), asset("bmw-dashboards-0.1.0-armv7", "null"));
        let json = format!(
            r#"[{{"tag_name":"v0.2.0","published_at":"2027-01-02T10:00:00Z","body":"Faster","assets":[{},{car}]}},
                {{"tag_name":"v0.10.0-beta.1","prerelease":true,"assets":[{car}]}},
                {{"tag_name":"v0.1.0","assets":[{sum}]}},
                {{"tag_name":"v0.3.0","draft":true,"assets":[{car}]}},
                {{"tag_name":"v0.4.0","assets":[]}},
                {{"tag_name":"nightly","assets":[{car}]}}]"#,
            asset("Installer.exe", "\"sha256:00\"")
        );
        let list = sort(serde_json::from_str(&json).unwrap());
        let names: Vec<_> = list.iter().map(|r| r.version.to_string()).collect();
        assert_eq!(names, ["0.10.0-beta.1", "0.2.0"]);
        assert!(list[0].test && !list[1].test);
        assert_eq!((list[1].date.as_str(), list[1].digest.as_str(), list[1].url.as_str()), ("2027-01-02", "ab", "https://x/bmw-dashboards-0.2.0-armv7"));
    }

    #[test]
    fn a_damaged_download_is_refused() {
        assert!(verify(b"abc", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad").is_ok());
        assert_eq!(verify(b"abd", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad").unwrap_err().code, "damaged");
    }
}
