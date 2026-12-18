//! Signature check of a release (#148): `SHA256SUMS` signed with minisign,
//! the trusted comment naming the release (`carnine2 X.Y.Z`), and every
//! package matching its line in the list.
//!
//! Two keys are trusted, the main key and the emergency key; a valid
//! signature from either is enough. The emergency key only signs a release
//! that brings a new main key when the old one is lost.

use std::collections::BTreeMap;
use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{bail, ensure, Context, Result};
use minisign_verify::{PublicKey, Signature};
use sha2::{Digest, Sha256};
use tracing::{debug, warn};

use super::version::Version;

/// Name of the checksum list in a release.
pub const SUMS_FILE: &str = "SHA256SUMS";
/// Name of its signature.
pub const SIGNATURE_FILE: &str = "SHA256SUMS.minisig";
/// The trusted comment starts with this, followed by the version.
const COMMENT_PREFIX: &str = "carnine2 ";

/// The public keys a release may be signed with.
#[derive(Debug, Clone, Default)]
pub struct TrustedKeys {
    keys: Vec<NamedKey>,
}

#[derive(Debug, Clone)]
struct NamedKey {
    /// File name, for the log: which key signed.
    name: String,
    key: PublicKey,
}

impl TrustedKeys {
    /// Every `*.pub` in `directory`. A file that is no minisign public key
    /// is logged and skipped; no key at all is an error, since nothing could
    /// ever be installed.
    pub fn load_dir(directory: &Path) -> Result<Self> {
        let mut paths: Vec<PathBuf> = std::fs::read_dir(directory)
            .with_context(|| format!("reading update keys from {}", directory.display()))?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension().is_some_and(|extension| extension == "pub"))
            .collect();
        paths.sort();
        let mut keys = Vec::new();
        for path in paths {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            match std::fs::read_to_string(&path)
                .map_err(anyhow::Error::from)
                .and_then(|text| PublicKey::decode(&text).map_err(anyhow::Error::from))
            {
                Ok(key) => keys.push(NamedKey { name, key }),
                Err(error) => warn!(
                    key_file = %path.display(),
                    error = %error,
                    "update: skipping a file that is no minisign public key"
                ),
            }
        }
        ensure!(!keys.is_empty(), "no update key in {}", directory.display());
        debug!(
            keys = ?keys.iter().map(|key| key.name.as_str()).collect::<Vec<_>>(),
            "update: trusted keys loaded"
        );
        Ok(Self { keys })
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }
}

/// A checksum list whose signature, version and format have been checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedSums {
    pub version: Version,
    /// Name of the key file that signed it.
    pub signed_by: String,
    /// File name → SHA-256, in name order.
    pub files: BTreeMap<String, Digest256>,
}

/// A SHA-256 digest.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Digest256(pub [u8; 32]);

impl fmt::Debug for Digest256 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(formatter, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl VerifiedSums {
    /// The Debian packages of the release, the only files installed.
    pub fn packages(&self) -> impl Iterator<Item = &str> {
        self.files
            .keys()
            .map(String::as_str)
            .filter(|name| name.ends_with(".deb"))
    }

    /// Checks one downloaded file against its line in the list.
    pub fn check_file(&self, name: &str, path: &Path) -> Result<()> {
        let expected = self
            .files
            .get(name)
            .with_context(|| format!("{name} is not in {SUMS_FILE}"))?;
        let actual = sha256_of_file(path)?;
        ensure!(
            actual == *expected,
            "{name}: checksum {actual:?} does not match {SUMS_FILE} ({expected:?})"
        );
        Ok(())
    }
}

/// Checks `sums` against `signature`: signed by a trusted key, trusted
/// comment exactly `carnine2 <expected>`, and a well-formed list.
pub fn verify_sums(
    keys: &TrustedKeys,
    sums: &[u8],
    signature: &str,
    expected: Version,
) -> Result<VerifiedSums> {
    let signature = Signature::decode(signature).context("the signature is not minisign")?;
    let signed_by = keys
        .keys
        .iter()
        .find(|named| named.key.verify(sums, &signature, false).is_ok())
        .map(|named| named.name.clone())
        .with_context(|| {
            format!(
                "{SUMS_FILE} is not signed by any of the {} update keys",
                keys.len()
            )
        })?;
    let comment = signature.trusted_comment();
    let signed_version = comment
        .strip_prefix(COMMENT_PREFIX)
        .with_context(|| format!("signed comment {comment:?} does not name a carnine2 release"))?
        .parse::<Version>()
        .with_context(|| format!("signed comment {comment:?} does not name a version"))?;
    ensure!(
        signed_version == expected,
        "the signature is for {signed_version}, the release is {expected}"
    );
    let text = std::str::from_utf8(sums).context("SHA256SUMS is not text")?;
    let files = parse_sums(text)?;
    Ok(VerifiedSums {
        version: signed_version,
        signed_by,
        files,
    })
}

/// Reads `sha256sum` output: `<64 hex>  <name>` (or ` *<name>`). Names must
/// be plain file names; a path could write outside the download directory.
fn parse_sums(text: &str) -> Result<BTreeMap<String, Digest256>> {
    let mut files = BTreeMap::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let line_number = index + 1;
        let (hex, rest) = line
            .split_at_checked(64)
            .with_context(|| format!("{SUMS_FILE} line {line_number} is too short"))?;
        let name = rest
            .strip_prefix("  ")
            .or_else(|| rest.strip_prefix(" *"))
            .with_context(|| format!("{SUMS_FILE} line {line_number} is not `<sum>  <name>`"))?;
        let digest = parse_hex(hex)
            .with_context(|| format!("{SUMS_FILE} line {line_number}: bad checksum"))?;
        ensure!(
            is_plain_file_name(name),
            "{SUMS_FILE} line {line_number}: {name:?} is not a plain file name"
        );
        if files.insert(name.to_owned(), digest).is_some() {
            bail!("{SUMS_FILE} names {name} twice");
        }
    }
    ensure!(!files.is_empty(), "{SUMS_FILE} is empty");
    Ok(files)
}

pub fn is_plain_file_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._+-~".contains(&byte))
}

fn parse_hex(hex: &str) -> Result<Digest256> {
    ensure!(hex.len() == 64, "not 64 hex digits");
    let mut digest = [0u8; 32];
    for (index, byte) in digest.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).context("not hex")?;
    }
    Ok(Digest256(digest))
}

pub fn sha256_of_file(path: &Path) -> Result<Digest256> {
    let mut file =
        std::fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .with_context(|| format!("reading {}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(Digest256(hasher.finalize().into()))
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::{Path, PathBuf};

    use super::{is_plain_file_name, parse_sums, verify_sums, TrustedKeys};
    use crate::update::version::Version;

    pub(crate) fn testdata() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/update/testdata")
    }

    pub(crate) fn release_dir() -> PathBuf {
        testdata().join("release-0.25.0")
    }

    /// Main and emergency test key, as an image would have them.
    pub(crate) fn test_keys() -> TrustedKeys {
        let directory = tempfile_dir("keys");
        for name in ["main-test.pub", "emergency-test.pub"] {
            std::fs::copy(testdata().join(name), directory.join(name)).unwrap();
        }
        TrustedKeys::load_dir(&directory).unwrap()
    }

    pub(crate) fn tempfile_dir(label: &str) -> PathBuf {
        let directory = std::env::temp_dir().join(format!(
            "carnine-update-test-{label}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();
        directory
    }

    fn sums() -> Vec<u8> {
        std::fs::read(release_dir().join("SHA256SUMS")).unwrap()
    }

    fn signature(name: &str) -> String {
        std::fs::read_to_string(release_dir().join(name)).unwrap()
    }

    fn v0250() -> Version {
        "0.25.0".parse().unwrap()
    }

    #[test]
    fn a_release_signed_with_the_main_key_is_accepted() {
        let verified = verify_sums(
            &test_keys(),
            &sums(),
            &signature("SHA256SUMS.minisig"),
            v0250(),
        )
        .unwrap();
        assert_eq!(verified.version, v0250());
        assert_eq!(verified.signed_by, "main-test.pub");
        assert_eq!(
            verified.packages().collect::<Vec<_>>(),
            ["carnine-backend.deb", "carnine-frontend.deb"]
        );
        for name in ["carnine-backend.deb", "carnine-frontend.deb"] {
            verified
                .check_file(name, &release_dir().join(name))
                .unwrap();
        }
    }

    #[test]
    fn the_emergency_key_alone_is_enough() {
        let verified = verify_sums(
            &test_keys(),
            &sums(),
            &signature("SHA256SUMS.emergency.minisig"),
            v0250(),
        )
        .unwrap();
        assert_eq!(verified.signed_by, "emergency-test.pub");
    }

    #[test]
    fn a_key_that_is_not_installed_is_refused() {
        let error = verify_sums(
            &test_keys(),
            &sums(),
            &signature("SHA256SUMS.foreign.minisig"),
            v0250(),
        )
        .unwrap_err();
        assert!(error.to_string().contains("not signed by any"), "{error:#}");
    }

    #[test]
    fn a_changed_list_fails_the_signature() {
        let mut changed = sums();
        changed[0] = if changed[0] == b'0' { b'1' } else { b'0' };
        assert!(verify_sums(
            &test_keys(),
            &changed,
            &signature("SHA256SUMS.minisig"),
            v0250()
        )
        .is_err());
    }

    #[test]
    fn the_signed_version_must_be_the_release() {
        // Signed for 0.24.0 but offered as 0.25.0: an old, validly signed
        // list must not pass as a newer release.
        let error = verify_sums(
            &test_keys(),
            &sums(),
            &signature("SHA256SUMS.wrong-version.minisig"),
            v0250(),
        )
        .unwrap_err();
        assert!(error.to_string().contains("for 0.24.0"), "{error:#}");
        assert!(verify_sums(
            &test_keys(),
            &sums(),
            &signature("SHA256SUMS.wrong-version.minisig"),
            "0.24.0".parse().unwrap(),
        )
        .is_ok());
        assert!(verify_sums(
            &test_keys(),
            &sums(),
            &signature("SHA256SUMS.loose-comment.minisig"),
            v0250(),
        )
        .is_err());
    }

    #[test]
    fn a_file_that_does_not_match_its_sum_is_refused() {
        let verified = verify_sums(
            &test_keys(),
            &sums(),
            &signature("SHA256SUMS.minisig"),
            v0250(),
        )
        .unwrap();
        let directory = tempfile_dir("tampered");
        let path = directory.join("carnine-backend.deb");
        std::fs::write(&path, b"something else").unwrap();
        assert!(verified.check_file("carnine-backend.deb", &path).is_err());
        assert!(verified
            .check_file(
                "carnine-voice.deb",
                &release_dir().join("carnine-backend.deb")
            )
            .is_err());
    }

    #[test]
    fn a_key_directory_without_keys_is_an_error_and_junk_is_skipped() {
        let directory = tempfile_dir("nokeys");
        assert!(TrustedKeys::load_dir(&directory).is_err());
        std::fs::write(directory.join("junk.pub"), "not a key").unwrap();
        assert!(TrustedKeys::load_dir(&directory).is_err());
        std::fs::copy(testdata().join("main-test.pub"), directory.join("main.pub")).unwrap();
        std::fs::write(directory.join("readme.txt"), "ignored").unwrap();
        assert_eq!(TrustedKeys::load_dir(&directory).unwrap().len(), 1);
        assert!(TrustedKeys::load_dir(&directory.join("missing")).is_err());
    }

    #[test]
    fn the_packaged_keys_are_the_two_release_keys() {
        // debian/update-keys goes into the backend package; a broken file
        // there would leave a device that can never be updated.
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("debian/update-keys");
        let keys = TrustedKeys::load_dir(&directory).unwrap();
        assert_eq!(keys.len(), 2);
        for (file, id) in [
            ("carnine-main.pub", "90BC623BFA2899BB"),
            ("carnine-emergency.pub", "5724A787B9B67B0D"),
        ] {
            let text = std::fs::read_to_string(directory.join(file)).unwrap();
            assert!(
                text.starts_with(&format!("untrusted comment: minisign public key {id}")),
                "{file}"
            );
        }
    }

    #[test]
    fn the_list_takes_only_plain_names() {
        let sum = "a".repeat(64);
        assert!(parse_sums(&format!("{sum}  carnine-backend.deb\n{sum} *b.deb\n\n")).is_ok());
        for bad in [
            format!("{sum}  ../etc/passwd"),
            format!("{sum}  /etc/passwd"),
            format!("{sum}  sub/dir.deb"),
            format!("{sum}  .hidden"),
            format!("{sum} one-space.deb"),
            format!("{}  short.deb", "a".repeat(63)),
            format!("{}  nothex.deb", "g".repeat(64)),
            format!("{sum}  twice.deb\n{sum}  twice.deb"),
            String::new(),
        ] {
            assert!(parse_sums(&bad).is_err(), "{bad:?} was accepted");
        }
        assert!(is_plain_file_name("carnine-backend_0.25.0+git1~a.deb"));
        assert!(!is_plain_file_name("a b.deb"));
    }
}
