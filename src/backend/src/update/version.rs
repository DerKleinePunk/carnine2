//! Release versions as the tags name them (`v0.25.0`) and the backend reports
//! them (`CARNINE_VERSION`, `0.25.0`). Only plain `major.minor.patch`: a
//! release with anything after the patch number is not an update for a car.

use std::fmt;
use std::str::FromStr;

use anyhow::{bail, Context, Result};

/// `major.minor.patch`, ordered numerically (0.10.0 is newer than 0.9.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    /// The version this backend was built as.
    pub fn current() -> Self {
        env!("CARNINE_VERSION")
            .parse()
            .expect("CARNINE_VERSION must be major.minor.patch")
    }

    /// Reads a release tag: `v0.25.0`, also without the `v`.
    pub fn from_tag(tag: &str) -> Result<Self> {
        tag.strip_prefix('v')
            .unwrap_or(tag)
            .parse()
            .with_context(|| format!("release tag {tag:?} is not vX.Y.Z"))
    }
}

impl FromStr for Version {
    type Err = anyhow::Error;

    fn from_str(text: &str) -> Result<Self> {
        let parts: Vec<&str> = text.split('.').collect();
        if parts.len() != 3 {
            bail!("{text:?} is not major.minor.patch");
        }
        let number = |part: &str| -> Result<u32> {
            // u32::from_str takes a leading '+', a version must not.
            if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
                bail!("{text:?} is not major.minor.patch");
            }
            part.parse()
                .with_context(|| format!("{text:?}: number too large"))
        };
        Ok(Self {
            major: number(parts[0])?,
            minor: number(parts[1])?,
            patch: number(parts[2])?,
        })
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[cfg(test)]
mod tests {
    use super::Version;

    fn version(text: &str) -> Version {
        text.parse().unwrap()
    }

    #[test]
    fn versions_compare_by_number_not_by_text() {
        assert!(version("0.10.0") > version("0.9.5"));
        assert!(version("1.0.0") > version("0.99.99"));
        assert!(version("0.25.1") > version("0.25.0"));
        assert_eq!(version("0.25.0"), version("0.25.0"));
    }

    #[test]
    fn a_tag_may_carry_a_v() {
        assert_eq!(Version::from_tag("v0.25.0").unwrap(), version("0.25.0"));
        assert_eq!(Version::from_tag("0.25.0").unwrap(), version("0.25.0"));
        assert_eq!(version("0.25.0").to_string(), "0.25.0");
    }

    #[test]
    fn anything_but_three_plain_numbers_is_refused() {
        for text in [
            "",
            "0.25",
            "0.25.0.1",
            "0.25.0-rc1",
            "v0.25.0",
            "0.+1.0",
            "0..0",
            "a.b.c",
            "0.25.0 ",
        ] {
            assert!(text.parse::<Version>().is_err(), "{text:?} was accepted");
        }
        assert!(Version::from_tag("vv0.25.0").is_err());
        assert!(Version::from_tag("local_map-v0.12.0").is_err());
    }

    #[test]
    fn the_own_version_parses() {
        let _ = Version::current();
    }
}
