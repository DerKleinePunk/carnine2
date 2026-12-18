//! Installing a cached release (#148).
//!
//! The backend runs as `carnine` and may not run apt. It starts the template
//! unit `carnine-update@<version>.service` (a polkit rule allows exactly
//! that), which runs `carnine-backend update-install <version>` as root.
//!
//! The root side trusts nothing `carnine` can write: it copies list,
//! signature and packages out of the cache into its own staging folder,
//! checks the copies against the keys in [`KEYS_DIR`] (never a configured
//! folder: `config.d` is writable by `carnine`), and installs the copies.
//! Its progress and result go to [`STATE_DIR`]`/status.json`, which the
//! backend reads, also after apt restarted it.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use tracing::{error, info, warn};

use super::manager::{Problem, UpdateManager, UpdateState};
use super::signature::{verify_sums, TrustedKeys, VerifiedSums, SIGNATURE_FILE, SUMS_FILE};
use super::version::Version;
use crate::navigation::position::{PositionState, SourceKind};

/// The keys root checks with; the backend package installs them.
pub const KEYS_DIR: &str = "/usr/share/carnine/update-keys";
/// The root helper's own folder (StateDirectory of the unit): status file,
/// apt log and staging.
pub const STATE_DIR: &str = "/var/lib/carnine-update";
pub const STATUS_FILE: &str = "status.json";
const LOG_FILE: &str = "install.log";
const STAGING: &str = "staging";
/// Faster than this the car is moving; GPS jitters around 0 while parked.
const MOVING_MPS: f64 = 1.5;
/// Lines of apt's output kept for the UI when it fails.
const DETAIL_LINES: usize = 15;
/// How long a running install may go on when the power supply goes to
/// POWEROFF (ignition off). The supply cuts the power hard 15 s after it
/// entered POWEROFF (docs/23); the rest is for the shutdown itself. An
/// install takes about 10 s on carnine-pc.
pub const POWEROFF_GRACE: Duration = Duration::from_secs(11);
const POWEROFF_POLL: Duration = Duration::from_millis(250);

/// What the root helper reports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReportState {
    Installing,
    Installed,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallReport {
    pub version: String,
    pub state: ReportState,
    #[serde(default)]
    pub detail: String,
}

pub fn unit_name(version: Version) -> String {
    format!("carnine-update@{version}.service")
}

/// Is the car moving? Only a real receiver counts: the replay tour of the
/// trade fair mode drives, but the car stands.
pub fn moving(position: &PositionState) -> bool {
    position.source == SourceKind::Serial
        && position
            .fix
            .as_ref()
            .is_some_and(|fix| fix.valid && fix.speed_mps.is_some_and(|speed| speed > MOVING_MPS))
}

/// Reads the root helper's report; `None` when there is none or it cannot
/// be read.
pub fn read_report(state_dir: &Path) -> Option<InstallReport> {
    let text = std::fs::read_to_string(state_dir.join(STATUS_FILE)).ok()?;
    match serde_json::from_str(&text) {
        Ok(report) => Some(report),
        Err(error) => {
            warn!(error = %error, "update: install report not readable");
            None
        }
    }
}

/// Applies a report to the status the UI sees. Returns whether the install
/// has ended (installed or failed).
pub fn apply_report(manager: &UpdateManager, report: &InstallReport) -> bool {
    let ended = report.state != ReportState::Installing;
    manager.set_status(|status| match report.state {
        ReportState::Installing => {
            status.state = UpdateState::Installing;
            status.problem = Problem::None;
            status.detail.clear();
        }
        ReportState::Installed => {
            status.state = UpdateState::Installed;
            status.problem = Problem::None;
            status.detail = format!("installed {}", report.version);
        }
        ReportState::Failed => {
            status.state = UpdateState::Failed;
            status.problem = Problem::Install;
            status.detail = report.detail.clone();
        }
    });
    ended
}

/// At start: the result of an install that restarted this backend. A
/// report for another version than the running one is old news, unless it
/// says the install still runs.
pub fn report_at_start(
    manager: &UpdateManager,
    report: Option<InstallReport>,
) -> Option<InstallReport> {
    let report = report?;
    let installed = manager.status().installed.to_string();
    if report.state == ReportState::Installing || report.version == installed {
        apply_report(manager, &report);
        Some(report)
    } else {
        None
    }
}

/// Whether an install runs now: the report says so and its unit is active.
/// A report left as "installing" by a power cut does not count.
pub fn install_running(state_dir: &Path, unit_active: &dyn Fn(&str) -> bool) -> Option<Version> {
    let report = read_report(state_dir)?;
    if report.state != ReportState::Installing {
        return None;
    }
    let version: Version = report.version.parse().ok()?;
    unit_active(&unit_name(version)).then_some(version)
}

/// Before a power-off on POWEROFF: lets a running install finish, at most
/// `grace`, so the shutdown does not stop apt in the middle of dpkg. Returns
/// whether nothing runs any more.
pub fn wait_for_install_before_poweroff(
    state_dir: &Path,
    unit_active: &dyn Fn(&str) -> bool,
    grace: Duration,
    poll: Duration,
) -> bool {
    let Some(version) = install_running(state_dir, unit_active) else {
        return true;
    };
    warn!(%version, grace_s = grace.as_secs(), "update: ignition off while installing, letting the install finish first");
    let started = Instant::now();
    while started.elapsed() < grace {
        std::thread::sleep(poll);
        if install_running(state_dir, unit_active).is_none() {
            info!(%version, waited_ms = started.elapsed().as_millis() as u64, "update: install finished, shutting down");
            return true;
        }
    }
    error!(%version, "update: install still running when the time ran out, shutting down anyway");
    false
}

/// Whether a unit state from `systemctl is-active` means the unit runs. A
/// oneshot unit such as the install helper is "activating" for as long as
/// its command runs, never "active" (found in the ignition test on
/// carnine-pc, 2026-12-01).
pub fn is_running_state(state: &str) -> bool {
    matches!(
        state.trim(),
        "active" | "activating" | "reloading" | "deactivating"
    )
}

/// The real check for [`wait_for_install_before_poweroff`].
pub fn unit_is_active(unit: &str) -> bool {
    Command::new("systemctl")
        .args(["is-active", unit])
        .output()
        .is_ok_and(|output| is_running_state(&String::from_utf8_lossy(&output.stdout)))
}

/// How long the backend keeps asking for the power-off. apt holds a
/// shutdown inhibitor while it runs ("APT is installing or removing
/// packages"), and logind refuses the backend's power-off meanwhile; the
/// supply cuts the power 15 s after POWEROFF anyway.
const POWEROFF_RETRY_FOR: Duration = Duration::from_secs(13);
const POWEROFF_RETRY_EVERY: Duration = Duration::from_millis(500);

/// Calls `power_off` until it succeeds or `retry_for` has passed.
pub fn power_off_with_retry(
    power_off: &dyn Fn() -> Result<()>,
    retry_for: Duration,
    retry_every: Duration,
) -> Result<()> {
    let started = Instant::now();
    let mut attempts = 0u32;
    loop {
        attempts += 1;
        match power_off() {
            Ok(()) => {
                if attempts > 1 {
                    info!(attempts, "power-off accepted after a retry");
                }
                return Ok(());
            }
            Err(error) if started.elapsed() + retry_every < retry_for => {
                warn!(attempts, error = %format!("{error:#}"), "power-off refused, trying again");
                std::thread::sleep(retry_every);
            }
            Err(error) => return Err(error.context(format!("power-off refused {attempts} times"))),
        }
    }
}

/// What the backend runs on POWEROFF instead of a plain power-off.
pub fn power_off_after_install() -> Result<()> {
    let started = Instant::now();
    wait_for_install_before_poweroff(
        Path::new(STATE_DIR),
        &unit_is_active,
        POWEROFF_GRACE,
        POWEROFF_POLL,
    );
    power_off_with_retry(
        &crate::power_supply::power_off,
        POWEROFF_RETRY_FOR.saturating_sub(started.elapsed()),
        POWEROFF_RETRY_EVERY,
    )
}

/// Backend side: hands `version` to the root helper. Checks first what it
/// can, so a plain mistake shows at once and not after the unit ran.
pub fn request_install(manager: &UpdateManager, version: Version) -> Result<()> {
    manager
        .cached_release(version)
        .with_context(|| format!("release {version} is not complete in the cache"))?;
    let unit = unit_name(version);
    info!(%version, %unit, "update: starting the install helper");
    let status = Command::new("systemctl")
        .args(["start", "--no-block", &unit])
        .status()
        .context("running systemctl start")?;
    ensure!(
        status.success(),
        "systemctl start {unit} exited with {status}"
    );
    Ok(())
}

/// Where the root helper reads and writes, so the tests can run it in a
/// temporary folder.
#[derive(Debug, Clone)]
pub struct HelperPaths {
    pub cache_dir: PathBuf,
    pub keys_dir: PathBuf,
    pub state_dir: PathBuf,
}

/// The commands the root helper runs; the tests replace them.
pub trait Runner {
    /// Runs the command; returns whether it succeeded and its output.
    fn run(&self, program: &str, args: &[String]) -> Result<(bool, String)>;
}

#[derive(Debug)]
pub struct SystemRunner;

impl Runner for SystemRunner {
    fn run(&self, program: &str, args: &[String]) -> Result<(bool, String)> {
        let output = Command::new(program)
            .args(args)
            .env("DEBIAN_FRONTEND", "noninteractive")
            .output()
            .with_context(|| format!("running {program}"))?;
        let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&output.stderr));
        Ok((output.status.success(), text))
    }
}

/// `carnine-backend update-verify <version>`: the image build's check of the
/// release it put into the cache (#148), against the image's own keys. The
/// same check as before an install: signature for the main or the emergency
/// key, trusted comment naming this version, every package matching its
/// line. Returns the verified list, for the build log.
pub fn verify_seeded(
    version_argument: &str,
    keys_dir: &Path,
    cache_dir: &Path,
) -> Result<VerifiedSums> {
    let version: Version = version_argument
        .parse()
        .with_context(|| format!("{version_argument:?} is not a version"))?;
    let keys = TrustedKeys::load_dir(keys_dir)?;
    let (_, verified) = super::manager::verify_cached(&keys, cache_dir, version)?;
    ensure!(
        verified.packages().next().is_some(),
        "{SUMS_FILE} lists no package"
    );
    Ok(verified)
}

/// Root side, `carnine-backend update-install <version>`. Writes the
/// report in every case; the error is for the unit's log.
pub fn run_helper(version_argument: &str, paths: &HelperPaths, runner: &dyn Runner) -> Result<()> {
    let version: Version = version_argument
        .parse()
        .with_context(|| format!("{version_argument:?} is not a version"))?;
    std::fs::create_dir_all(&paths.state_dir)
        .with_context(|| format!("creating {}", paths.state_dir.display()))?;
    write_report(paths, version, ReportState::Installing, String::new())?;
    info!(%version, "update helper: install requested");
    match install(version, paths, runner) {
        Ok(detail) => {
            info!(%version, "update helper: installed");
            write_report(paths, version, ReportState::Installed, detail)?;
            Ok(())
        }
        Err(failure) => {
            error!(%version, error = %format!("{failure:#}"), "update helper: install failed");
            write_report(paths, version, ReportState::Failed, format!("{failure:#}"))?;
            Err(failure)
        }
    }
}

fn install(version: Version, paths: &HelperPaths, runner: &dyn Runner) -> Result<String> {
    let keys = TrustedKeys::load_dir(&paths.keys_dir)?;
    let source = paths.cache_dir.join(version.to_string());
    let staging = paths.state_dir.join(STAGING);
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).with_context(|| format!("creating {}", staging.display()))?;
    restrict_to_owner(&staging)?;

    let result = (|| {
        // Copies first, checks on the copies: the cache belongs to carnine,
        // and a file swapped between check and apt would be installed.
        for name in [SUMS_FILE, SIGNATURE_FILE] {
            copy_regular_file(&source.join(name), &staging.join(name))?;
        }
        let verified = verify_staged_list(&keys, &staging, version)?;
        let packages: Vec<String> = verified.packages().map(str::to_owned).collect();
        ensure!(!packages.is_empty(), "{SUMS_FILE} lists no package");
        for name in &packages {
            copy_regular_file(&source.join(name), &staging.join(name))?;
        }
        for name in &packages {
            verified.check_file(name, &staging.join(name))?;
        }

        let mut args: Vec<String> = [
            "install",
            "-y",
            "--allow-downgrades",
            "-o",
            "Dpkg::Options::=--force-confold",
        ]
        .iter()
        .map(|argument| (*argument).to_owned())
        .collect();
        args.extend(
            packages
                .iter()
                .map(|name| staging.join(name).display().to_string()),
        );
        info!(%version, packages = ?packages, "update helper: running apt-get");
        let (success, output) = runner.run("apt-get", &args)?;
        let _ = std::fs::write(paths.state_dir.join(LOG_FILE), &output);
        if !success {
            bail!("apt-get failed: {}", last_lines(&output, DETAIL_LINES));
        }
        // The frontend package does not restart its own service.
        if packages
            .iter()
            .any(|name| name.starts_with("carnine-frontend"))
        {
            let restart = ["restart", "carnine-frontend.service"].map(str::to_owned);
            match runner.run("systemctl", &restart) {
                Ok((true, _)) => {}
                Ok((false, output)) => {
                    return Ok(format!(
                        "installed, but the frontend did not restart: {}",
                        last_lines(&output, 3)
                    ))
                }
                Err(error) => {
                    return Ok(format!(
                        "installed, but the frontend did not restart: {error:#}"
                    ))
                }
            }
        }
        Ok(String::new())
    })();
    let _ = std::fs::remove_dir_all(&staging);
    result
}

/// The list and signature in the staging folder, checked.
fn verify_staged_list(
    keys: &TrustedKeys,
    staging: &Path,
    version: Version,
) -> Result<VerifiedSums> {
    let sums = std::fs::read(staging.join(SUMS_FILE))?;
    let signature = std::fs::read_to_string(staging.join(SIGNATURE_FILE))?;
    verify_sums(keys, &sums, &signature, version)
}

/// Copies a plain file; a link or anything else is refused, so a link in
/// the cache cannot make root read a file it points to.
fn copy_regular_file(from: &Path, to: &Path) -> Result<()> {
    let metadata = std::fs::symlink_metadata(from)
        .with_context(|| format!("{} is missing", from.display()))?;
    ensure!(
        metadata.file_type().is_file(),
        "{} is not a plain file",
        from.display()
    );
    std::fs::copy(from, to)
        .with_context(|| format!("copying {} to {}", from.display(), to.display()))?;
    Ok(())
}

fn restrict_to_owner(directory: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(directory, std::fs::Permissions::from_mode(0o700))
        .with_context(|| format!("restricting {}", directory.display()))
}

fn write_report(
    paths: &HelperPaths,
    version: Version,
    state: ReportState,
    detail: String,
) -> Result<()> {
    let report = InstallReport {
        version: version.to_string(),
        state,
        detail,
    };
    // Write then rename: the backend never reads half a file.
    let path = paths.state_dir.join(STATUS_FILE);
    let temporary = paths.state_dir.join(format!("{STATUS_FILE}.new"));
    let mut file = std::fs::File::create(&temporary)
        .with_context(|| format!("writing {}", temporary.display()))?;
    file.write_all(serde_json::to_string(&report)?.as_bytes())?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&temporary, &path).with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

fn last_lines(text: &str, count: usize) -> String {
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    lines[lines.len().saturating_sub(count)..].join("\n")
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};

    use anyhow::Result;

    use super::{
        moving, read_report, report_at_start, run_helper, verify_seeded, HelperPaths,
        InstallReport, ReportState, Runner, STATUS_FILE,
    };
    use crate::config::UpdateConfig;
    use crate::navigation::position::{Fix, PositionState, SourceKind};
    use crate::update::manager::{Problem, UpdateManager, UpdateState};
    use crate::update::signature::tests::{release_dir, tempfile_dir, testdata};

    #[derive(Debug, Default)]
    struct FakeRunner {
        apt_fails: bool,
        calls: RefCell<Vec<(String, Vec<String>)>>,
    }

    impl Runner for FakeRunner {
        fn run(&self, program: &str, args: &[String]) -> Result<(bool, String)> {
            self.calls
                .borrow_mut()
                .push((program.to_owned(), args.to_vec()));
            if program == "apt-get" && self.apt_fails {
                return Ok((
                    false,
                    "Reading package lists...\nE: broken dependency\n".to_owned(),
                ));
            }
            Ok((true, "ok\n".to_owned()))
        }
    }

    impl FakeRunner {
        fn programs(&self) -> Vec<String> {
            self.calls
                .borrow()
                .iter()
                .map(|(program, _)| program.clone())
                .collect()
        }
    }

    /// Cache with the fixture release 0.25.0, the test keys, an empty state.
    fn helper_paths(label: &str) -> HelperPaths {
        let cache_dir = tempfile_dir(&format!("{label}-cache"));
        let release = cache_dir.join("0.25.0");
        std::fs::create_dir_all(&release).unwrap();
        for name in [
            "SHA256SUMS",
            "SHA256SUMS.minisig",
            "carnine-backend.deb",
            "carnine-frontend.deb",
        ] {
            std::fs::copy(release_dir().join(name), release.join(name)).unwrap();
        }
        let keys_dir = tempfile_dir(&format!("{label}-keys"));
        for name in ["main-test.pub", "emergency-test.pub"] {
            std::fs::copy(testdata().join(name), keys_dir.join(name)).unwrap();
        }
        HelperPaths {
            cache_dir,
            keys_dir,
            state_dir: tempfile_dir(&format!("{label}-state")),
        }
    }

    fn report(paths: &HelperPaths) -> InstallReport {
        read_report(&paths.state_dir).expect("no report")
    }

    #[test]
    fn the_helper_installs_checked_copies_and_restarts_the_frontend() {
        let paths = helper_paths("install");
        let runner = FakeRunner::default();
        run_helper("0.25.0", &paths, &runner).unwrap();

        let calls = runner.calls.borrow();
        let (program, args) = &calls[0];
        assert_eq!(program, "apt-get");
        assert!(args.contains(&"Dpkg::Options::=--force-confold".to_owned()));
        let staging = paths.state_dir.join("staging");
        let packages: Vec<&String> = args.iter().filter(|a| a.ends_with(".deb")).collect();
        assert_eq!(packages.len(), 2);
        // apt gets root's copies, never the files in carnine's cache.
        for package in packages {
            assert!(Path::new(package).starts_with(&staging), "{package}");
        }
        assert_eq!(calls[1].0, "systemctl");
        assert_eq!(calls[1].1, ["restart", "carnine-frontend.service"]);
        assert_eq!(report(&paths).state, ReportState::Installed);
        assert_eq!(report(&paths).version, "0.25.0");
        assert!(!staging.exists());
        assert!(paths.state_dir.join("install.log").is_file());
    }

    #[test]
    fn a_package_changed_in_the_cache_is_never_installed() {
        let paths = helper_paths("changed");
        std::fs::write(paths.cache_dir.join("0.25.0/carnine-backend.deb"), b"evil").unwrap();
        let runner = FakeRunner::default();
        assert!(run_helper("0.25.0", &paths, &runner).is_err());
        assert!(runner.programs().is_empty());
        let report = report(&paths);
        assert_eq!(report.state, ReportState::Failed);
        assert!(
            report.detail.contains("carnine-backend.deb"),
            "{}",
            report.detail
        );
    }

    #[test]
    fn a_link_in_the_cache_is_refused() {
        let paths = helper_paths("link");
        let package = paths.cache_dir.join("0.25.0/carnine-frontend.deb");
        std::fs::remove_file(&package).unwrap();
        std::os::unix::fs::symlink(release_dir().join("carnine-frontend.deb"), &package).unwrap();
        let runner = FakeRunner::default();
        assert!(run_helper("0.25.0", &paths, &runner).is_err());
        assert!(runner.programs().is_empty());
        assert!(report(&paths).detail.contains("not a plain file"));
    }

    #[test]
    fn a_failing_apt_is_reported_with_its_last_lines() {
        let paths = helper_paths("aptfail");
        let runner = FakeRunner {
            apt_fails: true,
            ..Default::default()
        };
        assert!(run_helper("0.25.0", &paths, &runner).is_err());
        assert_eq!(runner.programs(), ["apt-get"]);
        let report = report(&paths);
        assert_eq!(report.state, ReportState::Failed);
        assert!(
            report.detail.contains("broken dependency"),
            "{}",
            report.detail
        );
        assert!(!paths.state_dir.join("staging").exists());
    }

    #[test]
    fn without_keys_or_with_a_wrong_version_nothing_is_installed() {
        let paths = helper_paths("nokeys");
        let empty = tempfile_dir("nokeys-empty");
        let runner = FakeRunner::default();
        let without_keys = HelperPaths {
            keys_dir: empty,
            ..paths.clone()
        };
        assert!(run_helper("0.25.0", &without_keys, &runner).is_err());
        // The list is signed for 0.25.0; placed as 0.26.0 it is refused.
        std::fs::rename(
            paths.cache_dir.join("0.25.0"),
            paths.cache_dir.join("0.26.0"),
        )
        .unwrap();
        assert!(run_helper("0.26.0", &paths, &runner).is_err());
        assert!(run_helper("../0.25.0", &paths, &runner).is_err());
        assert!(runner.programs().is_empty());
    }

    fn manager(installed: &str) -> std::sync::Arc<UpdateManager> {
        let config = UpdateConfig {
            enabled: true,
            cache_dir: tempfile_dir("report-cache"),
            ..UpdateConfig::default()
        };
        UpdateManager::new(config, installed.parse().unwrap()).unwrap()
    }

    fn report_of(version: &str, state: ReportState) -> Option<InstallReport> {
        Some(InstallReport {
            version: version.to_owned(),
            state,
            detail: "E: broken".to_owned(),
        })
    }

    #[test]
    fn after_a_restart_the_backend_shows_the_install_result() {
        let restarted = manager("0.25.0");
        assert!(report_at_start(&restarted, report_of("0.25.0", ReportState::Installed)).is_some());
        assert_eq!(restarted.status().state, UpdateState::Installed);

        let failed = manager("0.24.0");
        assert!(report_at_start(&failed, report_of("0.24.0", ReportState::Failed)).is_some());
        assert_eq!(failed.status().state, UpdateState::Failed);
        assert_eq!(failed.status().problem, Problem::Install);

        // Old news: a report about another version than the running one.
        let later = manager("0.26.0");
        assert!(report_at_start(&later, report_of("0.25.0", ReportState::Installed)).is_none());
        assert_eq!(later.status().state, UpdateState::Idle);

        let running = manager("0.24.0");
        assert!(report_at_start(&running, report_of("0.25.0", ReportState::Installing)).is_some());
        assert_eq!(running.status().state, UpdateState::Installing);
    }

    #[test]
    fn a_broken_report_file_is_no_report() {
        let state: PathBuf = tempfile_dir("broken-report");
        assert!(read_report(&state).is_none());
        std::fs::write(state.join(STATUS_FILE), "{").unwrap();
        assert!(read_report(&state).is_none());
    }

    fn write_state(state_dir: &Path, version: &str, state: &str) {
        std::fs::write(
            state_dir.join(STATUS_FILE),
            format!("{{\"version\":\"{version}\",\"state\":\"{state}\",\"detail\":\"\"}}"),
        )
        .unwrap();
    }

    #[test]
    fn a_oneshot_that_runs_counts_as_running() {
        for state in ["active", "activating\n", "reloading", "deactivating"] {
            assert!(super::is_running_state(state), "{state:?}");
        }
        for state in ["inactive", "failed", "unknown", ""] {
            assert!(!super::is_running_state(state), "{state:?}");
        }
    }

    #[test]
    fn a_refused_power_off_is_asked_again_until_the_time_is_up() {
        use std::cell::Cell;
        use std::time::Duration;
        // Refused twice while apt holds its inhibitor, then accepted.
        let calls = Cell::new(0);
        let inhibited = || {
            calls.set(calls.get() + 1);
            if calls.get() <= 2 {
                anyhow::bail!("Access denied")
            }
            Ok(())
        };
        super::power_off_with_retry(&inhibited, Duration::from_secs(5), Duration::from_millis(1))
            .unwrap();
        assert_eq!(calls.get(), 3);
        // Refused for good: gives up after the time, with the last error.
        let calls = Cell::new(0);
        let never = || {
            calls.set(calls.get() + 1);
            anyhow::bail!("Access denied")
        };
        let error = super::power_off_with_retry(
            &never,
            Duration::from_millis(30),
            Duration::from_millis(5),
        )
        .unwrap_err();
        assert!(format!("{error:#}").contains("Access denied"));
        assert!(calls.get() >= 2, "{}", calls.get());
    }

    #[test]
    fn ignition_off_waits_for_a_running_install() {
        use std::cell::Cell;
        use std::time::Duration;
        let state = tempfile_dir("poweroff-wait");
        write_state(&state, "0.25.0", "installing");
        // The unit is active for three more looks, then apt is done.
        let looks = Cell::new(0);
        let active = |unit: &str| {
            assert_eq!(unit, "carnine-update@0.25.0.service");
            looks.set(looks.get() + 1);
            looks.get() <= 3
        };
        assert!(super::wait_for_install_before_poweroff(
            &state,
            &active,
            Duration::from_secs(5),
            Duration::from_millis(1),
        ));
        assert_eq!(looks.get(), 4);
    }

    #[test]
    fn ignition_off_does_not_wait_forever_or_for_stale_reports() {
        use std::time::{Duration, Instant};
        let state = tempfile_dir("poweroff-stale");
        let always = |_: &str| true;
        let never = |_: &str| false;
        // Nothing reported, or a finished install: power off at once.
        assert!(super::wait_for_install_before_poweroff(
            &state,
            &always,
            Duration::from_secs(5),
            Duration::from_millis(1)
        ));
        write_state(&state, "0.25.0", "installed");
        assert!(super::install_running(&state, &always).is_none());
        // "installing" left by a power cut, unit not active: no wait.
        write_state(&state, "0.25.0", "installing");
        let started = Instant::now();
        assert!(super::wait_for_install_before_poweroff(
            &state,
            &never,
            Duration::from_secs(5),
            Duration::from_millis(1)
        ));
        assert!(started.elapsed() < Duration::from_secs(1));
        // An install that never ends: the grace runs out, then power off.
        let started = Instant::now();
        assert!(!super::wait_for_install_before_poweroff(
            &state,
            &always,
            Duration::from_millis(50),
            Duration::from_millis(5)
        ));
        assert!(started.elapsed() >= Duration::from_millis(50));
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    fn position(source: SourceKind, valid: bool, speed: Option<f64>) -> PositionState {
        PositionState {
            source,
            fix: Some(Fix {
                valid,
                latitude: 50.1,
                longitude: 8.6,
                heading_degrees: None,
                speed_mps: speed,
                accuracy_meters: None,
                timestamp_utc_ms: None,
            }),
            replay_lap: 0,
        }
    }

    #[test]
    fn only_a_real_receiver_can_say_the_car_moves() {
        assert!(moving(&position(SourceKind::Serial, true, Some(5.0))));
        assert!(!moving(&position(SourceKind::Serial, true, Some(0.8))));
        assert!(!moving(&position(SourceKind::Serial, false, Some(5.0))));
        assert!(!moving(&position(SourceKind::Serial, true, None)));
        // The trade fair tour drives, the car stands.
        assert!(!moving(&position(SourceKind::Replay, true, Some(20.0))));
        assert!(!moving(&PositionState {
            source: SourceKind::Serial,
            fix: None,
            replay_lap: 0
        }));
    }

    // The image build's check of the release it put into the cache.
    #[test]
    fn a_seeded_release_verifies() {
        let paths = helper_paths("seed-ok");
        let verified = verify_seeded("0.25.0", &paths.keys_dir, &paths.cache_dir).unwrap();
        assert_eq!(verified.version.to_string(), "0.25.0");
        assert_eq!(verified.signed_by, "main-test.pub");
        assert_eq!(
            verified.packages().collect::<Vec<_>>(),
            ["carnine-backend.deb", "carnine-frontend.deb"]
        );
    }

    #[test]
    fn a_seeded_release_with_a_changed_package_is_refused() {
        let paths = helper_paths("seed-changed");
        std::fs::write(paths.cache_dir.join("0.25.0/carnine-frontend.deb"), "other").unwrap();
        let error = verify_seeded("0.25.0", &paths.keys_dir, &paths.cache_dir).unwrap_err();
        assert!(
            format!("{error:#}").contains("carnine-frontend.deb"),
            "{error:#}"
        );
    }

    #[test]
    fn a_seeded_release_with_a_missing_package_is_refused() {
        let paths = helper_paths("seed-missing");
        std::fs::remove_file(paths.cache_dir.join("0.25.0/carnine-backend.deb")).unwrap();
        assert!(verify_seeded("0.25.0", &paths.keys_dir, &paths.cache_dir).is_err());
    }

    #[test]
    fn a_seeded_release_under_another_version_is_refused() {
        let paths = helper_paths("seed-version");
        std::fs::rename(
            paths.cache_dir.join("0.25.0"),
            paths.cache_dir.join("0.26.0"),
        )
        .unwrap();
        let error = verify_seeded("0.26.0", &paths.keys_dir, &paths.cache_dir).unwrap_err();
        assert!(format!("{error:#}").contains("0.25.0"), "{error:#}");
    }

    #[test]
    fn a_seeded_release_signed_by_a_foreign_key_is_refused() {
        let paths = helper_paths("seed-foreign");
        std::fs::copy(
            release_dir().join("SHA256SUMS.foreign.minisig"),
            paths.cache_dir.join("0.25.0/SHA256SUMS.minisig"),
        )
        .unwrap();
        assert!(verify_seeded("0.25.0", &paths.keys_dir, &paths.cache_dir).is_err());
    }

    #[test]
    fn verify_seeded_wants_a_plain_version_and_a_cached_release() {
        let paths = helper_paths("seed-args");
        assert!(verify_seeded("0.25", &paths.keys_dir, &paths.cache_dir).is_err());
        assert!(verify_seeded("0.27.0", &paths.keys_dir, &paths.cache_dir).is_err());
    }
}
