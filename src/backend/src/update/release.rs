//! The newest release as GitHub describes it
//! (`GET /repos/<owner>/<repo>/releases/latest`), and what it means for this
//! device: newer, the same, or not usable.

use anyhow::{Context, Result};
use serde::Deserialize;

use super::signature::{is_plain_file_name, SIGNATURE_FILE, SUMS_FILE};
use super::version::Version;

/// The fields of GitHub's release object the update needs.
#[derive(Debug, Clone, Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Clone, Deserialize)]
struct GithubAsset {
    name: String,
    size: u64,
    browser_download_url: String,
}

/// A release with its files, read from GitHub's JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub tag: String,
    /// The release text, shown as the change notes.
    pub notes: String,
    pub assets: Vec<Asset>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub size: u64,
    pub url: String,
}

/// What the newest release means for this device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Assessment {
    /// Newer than the installed version, with list and signature attached.
    Available(Release),
    /// Not newer than what is installed.
    UpToDate { latest: Version },
    /// Newer, but cannot be installed (yet), e.g. not signed.
    Unusable { version: Version, reason: String },
}

impl Release {
    /// Reads GitHub's answer. Drafts and pre-releases never count: the
    /// `latest` endpoint leaves them out anyway, but a different `source`
    /// might not.
    pub fn from_github_json(json: &[u8]) -> Result<Self> {
        let release: GithubRelease =
            serde_json::from_slice(json).context("the release answer is not GitHub's JSON")?;
        anyhow::ensure!(
            !release.draft && !release.prerelease,
            "release {} is a draft or pre-release",
            release.tag_name
        );
        let version = Version::from_tag(&release.tag_name)?;
        Ok(Self {
            version,
            tag: release.tag_name,
            notes: release.body.unwrap_or_default().trim().to_owned(),
            assets: release
                .assets
                .into_iter()
                .filter(|asset| is_plain_file_name(&asset.name))
                .map(|asset| Asset {
                    name: asset.name,
                    size: asset.size,
                    url: asset.browser_download_url,
                })
                .collect(),
        })
    }

    pub fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|asset| asset.name == name)
    }

    /// Download size of the packages, for the UI. The list decides which
    /// packages are installed; before it is checked, every `.deb` counts.
    pub fn package_size(&self) -> u64 {
        self.assets
            .iter()
            .filter(|asset| asset.name.ends_with(".deb"))
            .map(|asset| asset.size)
            .sum()
    }

    /// Compares with the installed version. Never offers an older release
    /// (going back is only possible from the own cache).
    pub fn assess(self, installed: Version) -> Assessment {
        if self.version <= installed {
            return Assessment::UpToDate {
                latest: self.version,
            };
        }
        for required in [SUMS_FILE, SIGNATURE_FILE] {
            if self.asset(required).is_none() {
                return Assessment::Unusable {
                    version: self.version,
                    reason: format!("release has no {required} (not signed yet)"),
                };
            }
        }
        if !self.assets.iter().any(|asset| asset.name.ends_with(".deb")) {
            return Assessment::Unusable {
                version: self.version,
                reason: "release has no packages".to_owned(),
            };
        }
        Assessment::Available(self)
    }
}

#[cfg(test)]
mod tests {
    use super::{Assessment, Release};
    use crate::update::version::Version;

    fn json(tag: &str, assets: &[&str]) -> Vec<u8> {
        let assets: Vec<serde_json::Value> = assets
            .iter()
            .map(|name| {
                serde_json::json!({
                    "name": name,
                    "size": 1000,
                    "browser_download_url": format!("https://example.invalid/{name}"),
                    "content_type": "application/octet-stream",
                })
            })
            .collect();
        serde_json::to_vec(&serde_json::json!({
            "tag_name": tag,
            "name": format!("CarNine {tag}"),
            "body": "  Neu: Updates auf Knopfdruck.\n",
            "draft": false,
            "prerelease": false,
            "assets": assets,
        }))
        .unwrap()
    }

    const FULL: &[&str] = &[
        "SHA256SUMS",
        "SHA256SUMS.minisig",
        "carnine-backend.deb",
        "carnine-frontend.deb",
    ];

    fn installed(text: &str) -> Version {
        text.parse().unwrap()
    }

    #[test]
    fn a_newer_signed_release_is_available() {
        let release = Release::from_github_json(&json("v0.25.0", FULL)).unwrap();
        assert_eq!(release.notes, "Neu: Updates auf Knopfdruck.");
        assert_eq!(release.package_size(), 2000);
        match release.assess(installed("0.24.0")) {
            Assessment::Available(release) => {
                assert_eq!(release.version, installed("0.25.0"));
                assert_eq!(
                    release.asset("carnine-backend.deb").unwrap().url,
                    "https://example.invalid/carnine-backend.deb"
                );
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_same_or_an_older_release_is_no_update() {
        let release = Release::from_github_json(&json("v0.25.0", FULL)).unwrap();
        assert_eq!(
            release.clone().assess(installed("0.25.0")),
            Assessment::UpToDate {
                latest: installed("0.25.0")
            }
        );
        assert!(matches!(
            release.assess(installed("0.26.1")),
            Assessment::UpToDate { .. }
        ));
    }

    #[test]
    fn a_release_without_signature_or_packages_is_unusable() {
        let unsigned =
            Release::from_github_json(&json("v0.25.0", &["SHA256SUMS", "carnine-backend.deb"]))
                .unwrap();
        match unsigned.assess(installed("0.24.0")) {
            Assessment::Unusable { reason, .. } => assert!(reason.contains("not signed")),
            other => panic!("{other:?}"),
        }
        let empty =
            Release::from_github_json(&json("v0.25.0", &["SHA256SUMS", "SHA256SUMS.minisig"]))
                .unwrap();
        assert!(matches!(
            empty.assess(installed("0.24.0")),
            Assessment::Unusable { .. }
        ));
    }

    #[test]
    fn odd_answers_are_errors_not_updates() {
        assert!(Release::from_github_json(b"{\"message\": \"Not Found\"}").is_err());
        assert!(Release::from_github_json(b"<html>").is_err());
        assert!(Release::from_github_json(&json("local_map-v0.12.0", FULL)).is_err());
        let mut draft: serde_json::Value = serde_json::from_slice(&json("v0.25.0", FULL)).unwrap();
        draft["draft"] = true.into();
        assert!(Release::from_github_json(&serde_json::to_vec(&draft).unwrap()).is_err());
    }

    #[test]
    fn assets_with_path_names_are_dropped() {
        let release =
            Release::from_github_json(&json("v0.25.0", &["../evil.deb", "ok.deb"])).unwrap();
        assert_eq!(
            release
                .assets
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>(),
            ["ok.deb"]
        );
    }
}
