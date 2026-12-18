//! Checking and downloading (#148). One check or download runs at a time;
//! its progress and result are one [`UpdateStatus`] on a watch channel that
//! the UI streams.
//!
//! A download lands in `<cache>/<version>.partial/` and becomes
//! `<cache>/<version>/` only once the signature and every package checked
//! out, so a folder named like a version is always complete.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use futures_util::StreamExt;
use tokio::io::AsyncWriteExt;
use tokio::sync::watch;
use tracing::{info, warn};

use super::release::{Assessment, Release};
use super::signature::{verify_sums, TrustedKeys, VerifiedSums, SIGNATURE_FILE, SUMS_FILE};
use super::version::Version;
use crate::config::UpdateConfig;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// The release answer is small; a server that takes longer is as good as gone.
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
/// Between two chunks of a download: a stalled mobile link ends the download
/// instead of hanging it forever.
const READ_TIMEOUT: Duration = Duration::from_secs(60);
/// Progress goes out at most every this many bytes.
const PROGRESS_STEP: u64 = 256 * 1024;
const PARTIAL_SUFFIX: &str = ".partial";

/// Where the update stands, for the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateState {
    /// `[update] enabled` is off.
    Disabled,
    /// Nothing checked yet.
    Idle,
    Checking,
    UpToDate,
    /// A newer release can be downloaded.
    Available,
    /// Could not check or the newest release cannot be used; see the problem.
    Unavailable,
    Downloading,
    /// Downloaded and verified, ready to install.
    Ready,
    Installing,
    /// Installed; the backend restarts with it.
    Installed,
    Failed,
}

/// Why something did not work, for a text in the UI's language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    None,
    /// No connection to the server.
    NoNetwork,
    /// TLS refused the certificate's dates: the clock is wrong.
    Clock,
    /// The newest release is not signed (yet).
    NotSigned,
    /// Signature or checksum wrong: nothing of it is installed.
    BadSignature,
    /// The server answered, but not as expected.
    Server,
    /// No update keys on the device.
    NoKeys,
    /// Writing the download failed (full disk, permissions).
    Storage,
    /// Installing is not allowed right now (driving, route active).
    NotNow,
    /// Installing failed; the detail says why.
    Install,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateStatus {
    pub state: UpdateState,
    pub installed: Version,
    /// The newer release, once a check found one.
    pub available: Option<Version>,
    pub notes: String,
    pub size_bytes: u64,
    pub downloaded_bytes: u64,
    pub problem: Problem,
    /// Technical detail for the log and the expert page; English.
    pub detail: String,
    /// Complete releases in the cache, newest first.
    pub cached: Vec<Version>,
}

impl UpdateStatus {
    fn new(enabled: bool, installed: Version, cached: Vec<Version>) -> Self {
        Self {
            state: if enabled {
                UpdateState::Idle
            } else {
                UpdateState::Disabled
            },
            installed,
            available: None,
            notes: String::new(),
            size_bytes: 0,
            downloaded_bytes: 0,
            problem: Problem::None,
            detail: String::new(),
            cached,
        }
    }
}

/// An error with the problem the UI shows for it.
#[derive(Debug)]
pub struct UpdateError {
    pub problem: Problem,
    pub error: anyhow::Error,
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{:#}", self.error)
    }
}

fn failure(problem: Problem, error: impl Into<anyhow::Error>) -> UpdateError {
    UpdateError {
        problem,
        error: error.into(),
    }
}

#[derive(Debug)]
pub struct UpdateManager {
    config: UpdateConfig,
    client: reqwest::Client,
    status: watch::Sender<UpdateStatus>,
    /// The release the last check found newer, for the download.
    release: Mutex<Option<Release>>,
    /// One check or download at a time.
    busy: Arc<tokio::sync::Mutex<()>>,
}

impl UpdateManager {
    pub fn new(config: UpdateConfig, installed: Version) -> Result<Arc<Self>> {
        let client = reqwest::Client::builder()
            .user_agent(concat!("carnine-backend/", env!("CARNINE_VERSION")))
            .connect_timeout(CONNECT_TIMEOUT)
            .read_timeout(READ_TIMEOUT)
            .build()
            .context("creating the HTTPS client")?;
        let cached = cached_versions(&config.cache_dir);
        let (status, _) = watch::channel(UpdateStatus::new(config.enabled, installed, cached));
        Ok(Arc::new(Self {
            config,
            client,
            status,
            release: Mutex::new(None),
            busy: Arc::new(tokio::sync::Mutex::new(())),
        }))
    }

    pub fn config(&self) -> &UpdateConfig {
        &self.config
    }

    pub fn status(&self) -> UpdateStatus {
        self.status.borrow().clone()
    }

    pub fn subscribe(&self) -> watch::Receiver<UpdateStatus> {
        self.status.subscribe()
    }

    pub(crate) fn set_status(&self, change: impl FnOnce(&mut UpdateStatus)) {
        self.status.send_modify(change);
    }

    /// Asks the source for the newest release. Without a network this ends
    /// quietly as `Unavailable`/`NoNetwork`, not as an error in the log.
    pub async fn check(&self) -> UpdateStatus {
        if !self.config.enabled {
            return self.status();
        }
        let Ok(_busy) = self.busy.try_lock() else {
            info!("update: check requested while busy, keeping the running one");
            return self.status();
        };
        info!(source = %self.config.source, "update: check requested");
        self.set_status(|status| {
            status.state = UpdateState::Checking;
            status.problem = Problem::None;
            status.detail.clear();
        });
        let installed = self.status.borrow().installed;
        match self.fetch_latest().await {
            Ok(None) => {
                info!("update: the source has no release yet");
                self.finish_check(UpdateState::UpToDate, None, Problem::None, String::new());
            }
            Ok(Some(release)) => match release.assess(installed) {
                Assessment::UpToDate { latest } => {
                    info!(%installed, %latest, "update: up to date");
                    self.finish_check(UpdateState::UpToDate, None, Problem::None, String::new());
                }
                Assessment::Unusable { version, reason } => {
                    info!(%installed, %version, %reason, "update: newer release not usable");
                    *self.release.lock().unwrap() = None;
                    self.set_status(|status| status.available = Some(version));
                    self.finish_check(UpdateState::Unavailable, None, Problem::NotSigned, reason);
                }
                Assessment::Available(release) => {
                    info!(%installed, version = %release.version, "update: newer release available");
                    let found = release.clone();
                    *self.release.lock().unwrap() = Some(release);
                    self.finish_check(
                        UpdateState::Available,
                        Some(found),
                        Problem::None,
                        String::new(),
                    );
                }
            },
            Err(failed) => {
                // Expected in a car without network: info, not error.
                info!(problem = ?failed.problem, error = %failed, "update: check not possible");
                self.finish_check(
                    UpdateState::Unavailable,
                    None,
                    failed.problem,
                    failed.to_string(),
                );
            }
        }
        self.status()
    }

    fn finish_check(
        &self,
        state: UpdateState,
        release: Option<Release>,
        problem: Problem,
        detail: String,
    ) {
        self.set_status(|status| {
            status.state = state;
            status.problem = problem;
            status.detail = detail;
            status.downloaded_bytes = 0;
            match &release {
                Some(release) => {
                    status.available = Some(release.version);
                    status.notes = release.notes.clone();
                    status.size_bytes = release.package_size();
                }
                None if state == UpdateState::UpToDate => {
                    status.available = None;
                    status.notes.clear();
                    status.size_bytes = 0;
                }
                None => {}
            }
        });
    }

    async fn fetch_latest(&self) -> Result<Option<Release>, UpdateError> {
        let response = self
            .client
            .get(&self.config.source)
            .header("Accept", "application/vnd.github+json")
            .timeout(CHECK_TIMEOUT)
            .send()
            .await
            .map_err(classify)?;
        // GitHub answers 404 while a repository has no release at all.
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !response.status().is_success() {
            return Err(failure(
                Problem::Server,
                anyhow!("{} answered {}", self.config.source, response.status()),
            ));
        }
        let body = response.bytes().await.map_err(classify)?;
        Release::from_github_json(&body)
            .map(Some)
            .map_err(|error| failure(Problem::Server, error))
    }

    /// Starts downloading the release the last check found. Returns at once;
    /// progress and the result come over the status.
    pub fn start_download(self: &Arc<Self>) -> Result<(), UpdateError> {
        let release = self.release.lock().unwrap().clone().ok_or_else(|| {
            failure(
                Problem::NotNow,
                anyhow!("no newer release to download, check first"),
            )
        })?;
        let busy = self
            .busy
            .clone()
            .try_lock_owned()
            .map_err(|_| failure(Problem::NotNow, anyhow!("a check or download is running")))?;
        let manager = Arc::clone(self);
        tokio::spawn(async move {
            let _busy = busy;
            manager.download(release).await;
        });
        Ok(())
    }

    async fn download(&self, release: Release) {
        let version = release.version;
        info!(%version, cache = %self.config.cache_dir.display(), "update: download requested");
        self.set_status(|status| {
            status.state = UpdateState::Downloading;
            status.problem = Problem::None;
            status.detail.clear();
            status.downloaded_bytes = 0;
        });
        match self.download_release(&release).await {
            Ok(()) => {
                let cached = self.prune();
                info!(%version, "update: download complete and verified");
                self.set_status(|status| {
                    status.state = UpdateState::Ready;
                    status.cached = cached;
                });
            }
            Err(failed) => {
                warn!(%version, problem = ?failed.problem, error = %failed, "update: download failed");
                let _ = std::fs::remove_dir_all(partial_dir(&self.config.cache_dir, version));
                self.set_status(|status| {
                    status.state = UpdateState::Failed;
                    status.problem = failed.problem;
                    status.detail = failed.to_string();
                });
            }
        }
    }

    async fn download_release(&self, release: &Release) -> Result<(), UpdateError> {
        let keys = TrustedKeys::load_dir(&self.config.keys_dir)
            .map_err(|error| failure(Problem::NoKeys, error))?;
        let partial = partial_dir(&self.config.cache_dir, release.version);
        let _ = std::fs::remove_dir_all(&partial);
        std::fs::create_dir_all(&partial)
            .with_context(|| format!("creating {}", partial.display()))
            .map_err(|error| failure(Problem::Storage, error))?;

        // List and signature first: nothing big is fetched for a release
        // that is not signed by a trusted key.
        let mut small = Vec::new();
        for name in [SUMS_FILE, SIGNATURE_FILE] {
            let asset = release
                .asset(name)
                .ok_or_else(|| failure(Problem::NotSigned, anyhow!("release has no {name}")))?;
            let bytes = self.fetch_small(&asset.url).await?;
            std::fs::write(partial.join(name), &bytes)
                .with_context(|| format!("writing {name}"))
                .map_err(|error| failure(Problem::Storage, error))?;
            small.push(bytes);
        }
        let signature = String::from_utf8(small.pop().unwrap_or_default())
            .map_err(|error| failure(Problem::BadSignature, error))?;
        let verified = verify_sums(&keys, &small[0], &signature, release.version)
            .map_err(|error| failure(Problem::BadSignature, error))?;
        info!(version = %release.version, signed_by = %verified.signed_by, "update: signature verified");

        let packages: Vec<(String, String, u64)> = verified
            .packages()
            .map(|name| {
                release
                    .asset(name)
                    .map(|asset| (name.to_owned(), asset.url.clone(), asset.size))
                    .ok_or_else(|| {
                        failure(
                            Problem::Server,
                            anyhow!("{name} is in {SUMS_FILE} but not in the release"),
                        )
                    })
            })
            .collect::<Result<_, _>>()?;
        if packages.is_empty() {
            return Err(failure(
                Problem::BadSignature,
                anyhow!("{SUMS_FILE} lists no package"),
            ));
        }
        let total: u64 = packages.iter().map(|(_, _, size)| size).sum();
        self.set_status(|status| status.size_bytes = total);

        let mut done = 0u64;
        for (name, url, _) in &packages {
            let path = partial.join(name);
            done = self.fetch_to_file(url, &path, done).await?;
            verified
                .check_file(name, &path)
                .map_err(|error| failure(Problem::BadSignature, error))?;
        }

        let complete = self.config.cache_dir.join(release.version.to_string());
        let _ = std::fs::remove_dir_all(&complete);
        std::fs::rename(&partial, &complete)
            .with_context(|| format!("moving the download to {}", complete.display()))
            .map_err(|error| failure(Problem::Storage, error))?;
        Ok(())
    }

    async fn fetch_small(&self, url: &str) -> Result<Vec<u8>, UpdateError> {
        let response = self
            .client
            .get(url)
            .timeout(CHECK_TIMEOUT)
            .send()
            .await
            .map_err(classify)?;
        let response = response
            .error_for_status()
            .map_err(|error| failure(Problem::Server, error))?;
        Ok(response.bytes().await.map_err(classify)?.to_vec())
    }

    /// Streams `url` into `path` (through `<path>.part`); returns the bytes
    /// downloaded so far in this release.
    async fn fetch_to_file(
        &self,
        url: &str,
        path: &Path,
        mut done: u64,
    ) -> Result<u64, UpdateError> {
        let response = self.client.get(url).send().await.map_err(classify)?;
        let response = response
            .error_for_status()
            .map_err(|error| failure(Problem::Server, error))?;
        let part = path.with_extension("part");
        let mut file = tokio::fs::File::create(&part)
            .await
            .with_context(|| format!("creating {}", part.display()))
            .map_err(|error| failure(Problem::Storage, error))?;
        let mut body = response.bytes_stream();
        let mut reported = done;
        while let Some(chunk) = body.next().await {
            let chunk = chunk.map_err(classify)?;
            file.write_all(&chunk)
                .await
                .with_context(|| format!("writing {}", part.display()))
                .map_err(|error| failure(Problem::Storage, error))?;
            done += chunk.len() as u64;
            if done - reported >= PROGRESS_STEP {
                reported = done;
                self.set_status(|status| status.downloaded_bytes = done);
            }
        }
        file.sync_all()
            .await
            .map_err(|error| failure(Problem::Storage, error))?;
        drop(file);
        tokio::fs::rename(&part, path)
            .await
            .map_err(|error| failure(Problem::Storage, error))?;
        self.set_status(|status| status.downloaded_bytes = done);
        Ok(done)
    }

    /// Keeps the installed release and the newest others up to
    /// `keep_versions`, removes the rest and any unfinished download.
    /// Returns what is left, newest first.
    pub fn prune(&self) -> Vec<Version> {
        let cache = &self.config.cache_dir;
        let installed = self.status.borrow().installed;
        if let Ok(entries) = std::fs::read_dir(cache) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.ends_with(PARTIAL_SUFFIX) {
                    let _ = std::fs::remove_dir_all(entry.path());
                }
            }
        }
        let mut kept = Vec::new();
        let mut others = 0usize;
        let keep_others = self.config.keep_versions.saturating_sub(1);
        for version in cached_versions(cache) {
            if version == installed || others < keep_others {
                if version != installed {
                    others += 1;
                }
                kept.push(version);
            } else {
                info!(%version, "update: removing an old release from the cache");
                let _ = std::fs::remove_dir_all(cache.join(version.to_string()));
            }
        }
        kept
    }

    /// The verified list of a cached release, for installing it.
    pub fn cached_release(&self, version: Version) -> Result<(PathBuf, VerifiedSums)> {
        let keys = TrustedKeys::load_dir(&self.config.keys_dir)?;
        verify_cached(&keys, &self.config.cache_dir, version)
    }
}

/// Checks a cached release completely: signature, version, every package.
pub fn verify_cached(
    keys: &TrustedKeys,
    cache: &Path,
    version: Version,
) -> Result<(PathBuf, VerifiedSums)> {
    let directory = cache.join(version.to_string());
    let sums = std::fs::read(directory.join(SUMS_FILE))
        .with_context(|| format!("release {version} is not in the cache"))?;
    let signature = std::fs::read_to_string(directory.join(SIGNATURE_FILE))
        .with_context(|| format!("release {version} has no signature in the cache"))?;
    let verified = verify_sums(keys, &sums, &signature, version)?;
    for name in verified.packages() {
        verified.check_file(name, &directory.join(name))?;
    }
    Ok((directory, verified))
}

fn partial_dir(cache: &Path, version: Version) -> PathBuf {
    cache.join(format!("{version}{PARTIAL_SUFFIX}"))
}

/// Versions with a complete folder in the cache, newest first. Complete
/// means the download finished; the signature is checked again on install.
pub fn cached_versions(cache: &Path) -> Vec<Version> {
    let mut versions: Vec<Version> = std::fs::read_dir(cache)
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| entry.path().join(SIGNATURE_FILE).is_file())
                .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
                .collect()
        })
        .unwrap_or_default();
    versions.sort_unstable_by(|a, b| b.cmp(a));
    versions
}

/// Sorts a transport error into what the UI can say about it.
fn classify(error: reqwest::Error) -> UpdateError {
    let text = format!("{:?}", anyhow::Error::from(error));
    // rustls reports certificate dates as NotValidYet / Expired; with a
    // car's clock wrong that is the clock, not the server.
    let problem = if text.contains("NotValidYet") || text.contains("Expired") {
        Problem::Clock
    } else {
        Problem::NoNetwork
    };
    UpdateError {
        problem,
        error: anyhow!(text),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::time::Duration;

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::{cached_versions, verify_cached, Problem, UpdateManager, UpdateState};
    use crate::config::UpdateConfig;
    use crate::update::signature::tests::{release_dir, tempfile_dir, test_keys, testdata};
    use crate::update::version::Version;

    #[derive(Debug, Clone)]
    enum Route {
        Body(Vec<u8>),
        /// Like GitHub's asset URLs, which redirect to the storage host.
        Redirect(String),
        /// Promises more bytes than it sends, then hangs up.
        Truncated(Vec<u8>),
        Status(u16),
    }

    #[derive(Debug)]
    struct TestServer {
        base: String,
        hits: Arc<std::sync::Mutex<HashMap<String, usize>>>,
    }

    impl TestServer {
        /// `build` gets the server's base URL, so routes can name absolute
        /// URLs like GitHub's asset links.
        async fn start(build: impl FnOnce(&str) -> HashMap<String, Route>) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let base = format!("http://{}", listener.local_addr().unwrap());
            let routes = Arc::new(build(&base));
            let hits = Arc::new(std::sync::Mutex::new(HashMap::new()));
            let counter = Arc::clone(&hits);
            tokio::spawn(async move {
                loop {
                    let Ok((mut socket, _)) = listener.accept().await else {
                        return;
                    };
                    let routes = Arc::clone(&routes);
                    let counter = Arc::clone(&counter);
                    tokio::spawn(async move {
                        let mut request = Vec::new();
                        let mut buffer = [0u8; 1024];
                        while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                            match socket.read(&mut buffer).await {
                                Ok(0) | Err(_) => return,
                                Ok(read) => request.extend_from_slice(&buffer[..read]),
                            }
                        }
                        let text = String::from_utf8_lossy(&request);
                        let path = text.split_whitespace().nth(1).unwrap_or("/").to_owned();
                        *counter.lock().unwrap().entry(path.clone()).or_default() += 1;
                        let response = match routes.get(&path) {
                            Some(Route::Body(body)) => {
                                let mut head = format!(
                                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                    body.len()
                                )
                                .into_bytes();
                                head.extend_from_slice(body);
                                head
                            }
                            Some(Route::Redirect(to)) => format!(
                                "HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                            )
                            .into_bytes(),
                            Some(Route::Truncated(body)) => {
                                let mut head = format!(
                                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                    body.len() * 10
                                )
                                .into_bytes();
                                head.extend_from_slice(body);
                                head
                            }
                            Some(Route::Status(code)) => format!(
                                "HTTP/1.1 {code} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                            )
                            .into_bytes(),
                            None => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                                .to_vec(),
                        };
                        let _ = socket.write_all(&response).await;
                        let _ = socket.shutdown().await;
                    });
                }
            });
            Self { base, hits }
        }

        fn hits(&self, path: &str) -> usize {
            self.hits.lock().unwrap().get(path).copied().unwrap_or(0)
        }
    }

    const FILES: &[&str] = &[
        "SHA256SUMS",
        "SHA256SUMS.minisig",
        "carnine-backend.deb",
        "carnine-frontend.deb",
        "carnine-backend.cdx.json",
    ];

    /// The fixture release 0.25.0 as GitHub would serve it: the JSON at
    /// /latest, each asset at /download/<name> redirecting to /files/<name>.
    /// `signature` picks which fixture signature is served.
    fn release_routes(base_hint: &str, signature: &str) -> HashMap<String, Route> {
        let mut routes = HashMap::new();
        let mut assets = Vec::new();
        for name in FILES {
            let source = if *name == "SHA256SUMS.minisig" {
                signature
            } else {
                name
            };
            let body = std::fs::read(release_dir().join(source)).unwrap();
            assets.push(serde_json::json!({
                "name": name,
                "size": body.len(),
                "browser_download_url": format!("{base_hint}/download/{name}"),
            }));
            routes.insert(
                format!("/download/{name}"),
                Route::Redirect(format!("{base_hint}/files/{name}")),
            );
            routes.insert(format!("/files/{name}"), Route::Body(body));
        }
        let json = serde_json::json!({
            "tag_name": "v0.25.0",
            "body": "Testrelease",
            "draft": false,
            "prerelease": false,
            "assets": assets,
        });
        routes.insert(
            "/latest".to_owned(),
            Route::Body(serde_json::to_vec(&json).unwrap()),
        );
        routes
    }

    fn config(label: &str, source: String) -> UpdateConfig {
        let keys = tempfile_dir(&format!("{label}-keys"));
        for name in ["main-test.pub", "emergency-test.pub"] {
            std::fs::copy(testdata().join(name), keys.join(name)).unwrap();
        }
        UpdateConfig {
            enabled: true,
            source,
            keys_dir: keys,
            cache_dir: tempfile_dir(&format!("{label}-cache")),
            keep_versions: 2,
        }
    }

    fn v(text: &str) -> Version {
        text.parse().unwrap()
    }

    async fn wait_for_end(manager: &UpdateManager) -> super::UpdateStatus {
        let mut status = manager.subscribe();
        tokio::time::timeout(Duration::from_secs(20), async {
            loop {
                let current = status.borrow_and_update().clone();
                if matches!(current.state, UpdateState::Ready | UpdateState::Failed) {
                    return current;
                }
                status.changed().await.unwrap();
            }
        })
        .await
        .expect("download did not end")
    }

    #[tokio::test]
    async fn a_newer_release_is_found_downloaded_and_verified() {
        let server = TestServer::start(|base| release_routes(base, "SHA256SUMS.minisig")).await;
        let config = config("happy", format!("{}/latest", server.base));
        let cache = config.cache_dir.clone();
        let manager = UpdateManager::new(config, v("0.24.0")).unwrap();
        assert_eq!(manager.status().state, UpdateState::Idle);

        let status = manager.check().await;
        assert_eq!(status.state, UpdateState::Available, "{status:?}");
        assert_eq!(status.available, Some(v("0.25.0")));
        assert_eq!(status.notes, "Testrelease");

        manager.start_download().unwrap();
        let status = wait_for_end(&manager).await;
        assert_eq!(status.state, UpdateState::Ready, "{status:?}");
        assert_eq!(status.cached, vec![v("0.25.0")]);
        assert_eq!(status.downloaded_bytes, status.size_bytes);
        assert!(status.size_bytes > 0);

        // Only the listed packages; the SBOM is listed but no package.
        let folder = cache.join("0.25.0");
        for name in [
            "SHA256SUMS",
            "SHA256SUMS.minisig",
            "carnine-backend.deb",
            "carnine-frontend.deb",
        ] {
            assert!(folder.join(name).is_file(), "{name} missing");
        }
        assert!(!folder.join("carnine-backend.cdx.json").exists());
        assert!(!cache.join("0.25.0.partial").exists());
        assert_eq!(server.hits("/files/carnine-backend.cdx.json"), 0);

        let (_, verified) = manager.cached_release(v("0.25.0")).unwrap();
        assert_eq!(verified.packages().count(), 2);
        // A package changed in the cache afterwards fails the install check.
        std::fs::write(folder.join("carnine-frontend.deb"), b"changed").unwrap();
        assert!(verify_cached(&test_keys(), &cache, v("0.25.0")).is_err());
    }

    #[tokio::test]
    async fn the_same_release_or_none_at_all_is_up_to_date() {
        let server = TestServer::start(|base| release_routes(base, "SHA256SUMS.minisig")).await;
        let manager = UpdateManager::new(
            config("same", format!("{}/latest", server.base)),
            v("0.25.0"),
        )
        .unwrap();
        let status = manager.check().await;
        assert_eq!(status.state, UpdateState::UpToDate);
        assert_eq!(status.available, None);
        assert!(manager.start_download().is_err());

        // GitHub's 404 for a repository without releases.
        let manager = UpdateManager::new(
            config("none", format!("{}/nothing", server.base)),
            v("0.24.0"),
        )
        .unwrap();
        assert_eq!(manager.check().await.state, UpdateState::UpToDate);
    }

    #[tokio::test]
    async fn without_network_the_check_ends_quietly() {
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = closed.local_addr().unwrap().port();
        drop(closed);
        let manager = UpdateManager::new(
            config("offline", format!("http://127.0.0.1:{port}/latest")),
            v("0.24.0"),
        )
        .unwrap();
        let status = manager.check().await;
        assert_eq!(status.state, UpdateState::Unavailable);
        assert_eq!(status.problem, Problem::NoNetwork);
    }

    #[tokio::test]
    async fn a_server_error_is_reported_as_such() {
        let server =
            TestServer::start(|_| HashMap::from([("/latest".to_owned(), Route::Status(503))]))
                .await;
        let manager = UpdateManager::new(
            config("503", format!("{}/latest", server.base)),
            v("0.24.0"),
        )
        .unwrap();
        let status = manager.check().await;
        assert_eq!(status.state, UpdateState::Unavailable);
        assert_eq!(status.problem, Problem::Server);
    }

    #[tokio::test]
    async fn a_foreign_signature_stops_before_any_package_is_fetched() {
        let server =
            TestServer::start(|base| release_routes(base, "SHA256SUMS.foreign.minisig")).await;
        let config = config("foreign", format!("{}/latest", server.base));
        let cache = config.cache_dir.clone();
        let manager = UpdateManager::new(config, v("0.24.0")).unwrap();
        assert_eq!(manager.check().await.state, UpdateState::Available);
        manager.start_download().unwrap();
        let status = wait_for_end(&manager).await;
        assert_eq!(status.state, UpdateState::Failed);
        assert_eq!(status.problem, Problem::BadSignature);
        assert_eq!(server.hits("/files/carnine-backend.deb"), 0);
        assert!(cached_versions(&cache).is_empty());
        assert!(!cache.join("0.25.0.partial").exists());
    }

    #[tokio::test]
    async fn a_changed_package_is_not_kept() {
        let server = TestServer::start(|base| {
            let mut routes = release_routes(base, "SHA256SUMS.minisig");
            routes.insert(
                "/files/carnine-frontend.deb".to_owned(),
                Route::Body(b"fake frontend package 0.25.1\n".to_vec()),
            );
            routes
        })
        .await;
        let config = config("tampered", format!("{}/latest", server.base));
        let cache = config.cache_dir.clone();
        let manager = UpdateManager::new(config, v("0.24.0")).unwrap();
        manager.check().await;
        manager.start_download().unwrap();
        let status = wait_for_end(&manager).await;
        assert_eq!(status.state, UpdateState::Failed);
        assert_eq!(status.problem, Problem::BadSignature);
        assert!(
            status.detail.contains("carnine-frontend.deb"),
            "{}",
            status.detail
        );
        assert!(cached_versions(&cache).is_empty());
        assert!(!cache.join("0.25.0.partial").exists());
    }

    #[tokio::test]
    async fn a_broken_off_download_leaves_nothing_behind() {
        let server = TestServer::start(|base| {
            let mut routes = release_routes(base, "SHA256SUMS.minisig");
            routes.insert(
                "/files/carnine-backend.deb".to_owned(),
                Route::Truncated(b"fake backend".to_vec()),
            );
            routes
        })
        .await;
        let config = config("truncated", format!("{}/latest", server.base));
        let cache = config.cache_dir.clone();
        let manager = UpdateManager::new(config, v("0.24.0")).unwrap();
        manager.check().await;
        manager.start_download().unwrap();
        let status = wait_for_end(&manager).await;
        assert_eq!(status.state, UpdateState::Failed);
        assert_eq!(status.problem, Problem::NoNetwork);
        assert!(cached_versions(&cache).is_empty());
        assert!(!cache.join("0.25.0.partial").exists());
    }

    #[tokio::test]
    async fn switched_off_nothing_is_asked() {
        let server = TestServer::start(|base| release_routes(base, "SHA256SUMS.minisig")).await;
        let mut config = config("off", format!("{}/latest", server.base));
        config.enabled = false;
        let manager = UpdateManager::new(config, v("0.24.0")).unwrap();
        assert_eq!(manager.check().await.state, UpdateState::Disabled);
        assert_eq!(server.hits("/latest"), 0);
    }

    #[tokio::test]
    async fn the_cache_keeps_the_installed_and_the_newest_releases() {
        let config = config("prune", "http://127.0.0.1:9/latest".to_owned());
        let cache = config.cache_dir.clone();
        for version in ["0.23.0", "0.24.0", "0.25.0", "0.26.0"] {
            let folder = cache.join(version);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("SHA256SUMS.minisig"), "x").unwrap();
        }
        std::fs::create_dir_all(cache.join("0.27.0.partial")).unwrap();
        std::fs::create_dir_all(cache.join("not-a-version")).unwrap();
        let manager = UpdateManager::new(config, v("0.24.0")).unwrap();
        assert_eq!(
            manager.status().cached,
            vec![v("0.26.0"), v("0.25.0"), v("0.24.0"), v("0.23.0")]
        );
        assert_eq!(manager.prune(), vec![v("0.26.0"), v("0.24.0")]);
        assert_eq!(cached_versions(&cache), vec![v("0.26.0"), v("0.24.0")]);
        assert!(!cache.join("0.27.0.partial").exists());
        assert!(cache.join("not-a-version").exists());
    }
}
