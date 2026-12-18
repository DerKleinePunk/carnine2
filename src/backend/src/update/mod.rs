//! Updates from GitHub releases on demand (#148): check for a newer release,
//! download it, verify the minisign signature over `SHA256SUMS` and every
//! package, and install it through a root helper. Never automatic, never an
//! older release (going back only from the own cache).

pub mod install;
pub mod manager;
pub mod release;
pub mod signature;
pub mod version;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::anyhow;
use tokio::sync::watch;
use tracing::{info, warn};

use crate::config::UpdateConfig;
use crate::navigation::position::PositionState;
use crate::power_supply::PowerSupplyHub;
use manager::{Problem, UpdateError, UpdateManager, UpdateState, UpdateStatus};
use version::Version;

/// The check after start waits for the network (WLAN, phone hotspot).
const STARTUP_CHECK_DELAY: Duration = Duration::from_secs(60);
/// How often the backend reads the root helper's report while it runs.
const REPORT_POLL: Duration = Duration::from_secs(2);
/// An install that reports nothing for this long counts as failed.
const INSTALL_TIMEOUT: Duration = Duration::from_secs(30 * 60);

/// Check, download and install, as the gRPC calls use them.
#[derive(Debug)]
pub struct Updates {
    pub manager: Arc<UpdateManager>,
    power_supply: PowerSupplyHub,
    positions: Option<watch::Receiver<PositionState>>,
    state_dir: PathBuf,
}

impl Updates {
    /// Creates the manager, takes up the result of an install that
    /// restarted this backend, and schedules the check after start.
    pub fn start(
        config: UpdateConfig,
        power_supply: PowerSupplyHub,
        positions: Option<watch::Receiver<PositionState>>,
    ) -> anyhow::Result<Arc<Self>> {
        let enabled = config.enabled;
        let manager = UpdateManager::new(config, Version::current())?;
        let updates = Arc::new(Self {
            manager,
            power_supply,
            positions,
            state_dir: PathBuf::from(install::STATE_DIR),
        });
        let report =
            install::report_at_start(&updates.manager, install::read_report(&updates.state_dir));
        match report {
            Some(report) if report.state == install::ReportState::Installing => {
                info!(version = %report.version, "update: an install is still running");
                if let Ok(version) = report.version.parse() {
                    Arc::clone(&updates).watch_install(version, false);
                }
            }
            Some(report) => {
                info!(version = %report.version, state = ?report.state, "update: result of the last install")
            }
            None => {}
        }
        if enabled {
            let manager = Arc::clone(&updates.manager);
            tokio::spawn(async move {
                tokio::time::sleep(STARTUP_CHECK_DELAY).await;
                // Not over a result the UI has not seen yet.
                if matches!(manager.status().state, UpdateState::Idle) {
                    manager.check().await;
                }
            });
        }
        Ok(updates)
    }

    /// Installs `version` from the cache, or the downloaded newer release.
    pub fn install(
        self: &Arc<Self>,
        version: Option<Version>,
    ) -> Result<UpdateStatus, UpdateError> {
        let status = self.manager.status();
        let refuse = |problem: Problem, reason: String| UpdateError {
            problem,
            error: anyhow!(reason),
        };
        if !self.manager.config().enabled {
            return Err(refuse(
                Problem::NotNow,
                "updates are switched off".to_owned(),
            ));
        }
        if matches!(
            status.state,
            UpdateState::Checking | UpdateState::Downloading | UpdateState::Installing
        ) {
            return Err(refuse(Problem::NotNow, format!("busy: {:?}", status.state)));
        }
        if self
            .positions
            .as_ref()
            .is_some_and(|positions| install::moving(&positions.borrow()))
        {
            return Err(refuse(Problem::NotNow, "the car is moving".to_owned()));
        }
        let version = match version {
            Some(version) => version,
            None => match (status.state, status.available) {
                (UpdateState::Ready, Some(version)) => version,
                _ => {
                    return Err(refuse(
                        Problem::NotNow,
                        "no downloaded release to install".to_owned(),
                    ))
                }
            },
        };
        // Missing or changed in the cache is the client's precondition, not
        // an install failure; checked again by request_install and root.
        self.manager
            .cached_release(version)
            .map_err(|error| UpdateError {
                problem: Problem::BadSignature,
                error: error.context(format!("release {version} is not usable from the cache")),
            })?;
        // The packages restart the backend; with the supply's watchdog on
        // that could cut the Pi in the middle of dpkg. The new backend
        // switches it back on by itself; a failed install does below.
        let service_mode_before = self.power_supply.current().service_mode;
        self.power_supply.set_service_mode(true);
        if let Err(error) = install::request_install(&self.manager, version) {
            self.power_supply.set_service_mode(service_mode_before);
            return Err(UpdateError {
                problem: Problem::Install,
                error,
            });
        }
        install::apply_report(
            &self.manager,
            &install::InstallReport {
                version: version.to_string(),
                state: install::ReportState::Installing,
                detail: String::new(),
            },
        );
        Arc::clone(self).watch_install(version, !service_mode_before);
        Ok(self.manager.status())
    }

    /// Follows the root helper's report until the install ends; then
    /// releases the supply's service mode if the install set it.
    fn watch_install(self: Arc<Self>, version: Version, release_service_mode: bool) {
        tokio::spawn(async move {
            let started = tokio::time::Instant::now();
            loop {
                tokio::time::sleep(REPORT_POLL).await;
                let report = install::read_report(&self.state_dir)
                    .filter(|report| report.version == version.to_string());
                if let Some(report) = report {
                    if install::apply_report(&self.manager, &report) {
                        info!(%version, state = ?report.state, "update: install ended");
                        break;
                    }
                }
                if started.elapsed() > INSTALL_TIMEOUT {
                    warn!(%version, "update: the install helper reported nothing in time");
                    self.manager.set_status(|status| {
                        status.state = UpdateState::Failed;
                        status.problem = Problem::Install;
                        status.detail = "the install helper did not finish".to_owned();
                    });
                    break;
                }
            }
            if release_service_mode {
                self.power_supply.set_service_mode(false);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use tokio::sync::watch;

    use super::Updates;
    use crate::config::UpdateConfig;
    use crate::navigation::position::{Fix, PositionState, SourceKind};
    use crate::power_supply::PowerSupplyHub;
    use crate::update::manager::Problem;
    use crate::update::signature::tests::{release_dir, tempfile_dir, testdata};

    fn config(enabled: bool) -> UpdateConfig {
        UpdateConfig {
            enabled,
            source: "http://127.0.0.1:9/latest".to_owned(),
            cache_dir: tempfile_dir("updates-cache"),
            keys_dir: tempfile_dir("updates-keys"),
            keep_versions: 2,
        }
    }

    fn driving(speed: f64) -> watch::Receiver<PositionState> {
        let (sender, receiver) = watch::channel(PositionState {
            source: SourceKind::Serial,
            fix: Some(Fix {
                valid: true,
                latitude: 50.1,
                longitude: 8.6,
                heading_degrees: None,
                speed_mps: Some(speed),
                accuracy_meters: None,
                timestamp_utc_ms: None,
            }),
            replay_lap: 0,
        });
        std::mem::forget(sender);
        receiver
    }

    #[tokio::test]
    async fn install_is_refused_while_driving_and_without_a_download() {
        let power = PowerSupplyHub::new(true);
        let updates = Updates::start(config(true), power.clone(), Some(driving(13.0))).unwrap();
        let refused = updates
            .install(Some("0.25.0".parse().unwrap()))
            .unwrap_err();
        assert_eq!(refused.problem, Problem::NotNow);
        assert!(refused.to_string().contains("moving"));
        assert!(!power.current().service_mode);

        let parked = Updates::start(config(true), power.clone(), Some(driving(0.2))).unwrap();
        assert_eq!(parked.install(None).unwrap_err().problem, Problem::NotNow);
    }

    #[tokio::test]
    async fn a_release_not_in_the_cache_is_refused_before_anything_happens() {
        let power = PowerSupplyHub::new(true);
        let updates = Updates::start(config(true), power.clone(), None).unwrap();
        let failed = updates
            .install(Some("0.25.0".parse().unwrap()))
            .unwrap_err();
        assert_eq!(failed.problem, Problem::BadSignature);
        assert!(failed.to_string().contains("not usable from the cache"));
        assert!(!power.current().service_mode);
    }

    /// A verified release 0.25.0 in the cache, with the test keys.
    fn cached_config() -> UpdateConfig {
        let config = config(true);
        let release = config.cache_dir.join("0.25.0");
        std::fs::create_dir_all(&release).unwrap();
        for name in [
            "SHA256SUMS",
            "SHA256SUMS.minisig",
            "carnine-backend.deb",
            "carnine-frontend.deb",
        ] {
            std::fs::copy(release_dir().join(name), release.join(name)).unwrap();
        }
        for name in ["main-test.pub", "emergency-test.pub"] {
            std::fs::copy(testdata().join(name), config.keys_dir.join(name)).unwrap();
        }
        config
    }

    #[tokio::test]
    async fn a_helper_that_does_not_start_gives_the_service_mode_back() {
        // No test machine has carnine-update@.service, so systemctl fails
        // after the service mode was switched on.
        let power = PowerSupplyHub::new(true);
        let updates = Updates::start(cached_config(), power.clone(), None).unwrap();
        let failed = updates
            .install(Some("0.25.0".parse().unwrap()))
            .unwrap_err();
        assert_eq!(failed.problem, Problem::Install);
        assert!(!power.current().service_mode);

        // Set by the UI before (maintenance mode): stays set.
        power.set_service_mode(true);
        assert!(updates.install(Some("0.25.0".parse().unwrap())).is_err());
        assert!(power.current().service_mode);
    }

    #[test]
    fn the_backend_unit_provides_the_default_cache() {
        // The backend runs as carnine and cannot create folders in
        // /var/cache; systemd's CacheDirectory= must hold the default.
        let unit = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("debian/carnine-backend.service"),
        )
        .unwrap();
        let cache = unit
            .lines()
            .find_map(|line| line.strip_prefix("CacheDirectory="))
            .expect("carnine-backend.service has no CacheDirectory=");
        assert!(
            UpdateConfig::default()
                .cache_dir
                .starts_with(std::path::Path::new("/var/cache").join(cache.trim())),
            "default cache {:?} is not below /var/cache/{cache}",
            UpdateConfig::default().cache_dir
        );
    }

    #[tokio::test]
    async fn switched_off_nothing_is_installed() {
        let power = PowerSupplyHub::new(true);
        let updates = Updates::start(config(false), power, None).unwrap();
        let refused = updates
            .install(Some("0.25.0".parse().unwrap()))
            .unwrap_err();
        assert!(refused.to_string().contains("switched off"));
    }
}
