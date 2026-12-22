use std::io::{IsTerminal, Write};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::{header, redirect};
use self_update::backends::github::{Update, UpdateBuilder};
use self_update::update::UpdateStrategy;
use serde::{Deserialize, Serialize};

use crate::config::{save_config_to, Config};
use crate::output::Output;

const GITHUB_RELEASES_URL: &str = "https://github.com/RoundingWell/app-cli/releases/latest";
const CACHE_FILE: &str = "version_check.json";
const CACHE_TTL_SECS: u64 = 600; // 10 minutes
const REQUEST_TIMEOUT_SECS: u64 = 5;

/// Compile-time platform identifier matching our GitHub release asset names.
const SELF_UPDATE_TARGET: &str = if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
    "linux_amd64"
} else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
    "linux_arm64"
} else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
    "darwin_amd64"
} else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
    "darwin_arm64"
} else {
    "unknown"
};

#[derive(Debug, Serialize, Deserialize)]
struct VersionCache {
    checked_at: u64,
    latest_version: String,
}

/// Checks for a newer version and handles auto-update behaviour:
///
/// - `auto_update = Some(true)`:  update silently with a warning.
/// - `auto_update = Some(false)`: warn only (existing behaviour).
/// - `auto_update = None`:        prompt the user once; persist their answer.
///
/// All errors are silently ignored so that network or filesystem problems
/// never interrupt normal CLI usage.
pub async fn check_and_update(
    config_dir: &Path,
    config: &mut Config,
    cfg_path: &Path,
    out: &Output,
) {
    let Some(latest) = latest_version(config_dir, GITHUB_RELEASES_URL).await else {
        return;
    };

    let current = env!("CARGO_PKG_VERSION");
    if !is_newer(&latest, current) {
        return;
    }

    let notice = format!(
        "A new version of rw is available: {} (you have {})",
        latest, current
    );

    match config.auto_update {
        Some(true) => {
            out.warn(&format!("Updating rw to {}...", latest));
            apply_update(out, do_update).await;
        }
        Some(false) => {
            out.warn(&notice);
        }
        None => {
            out.warn(&notice);
            if !out.json && std::io::stdin().is_terminal() {
                let enable =
                    tokio::task::spawn_blocking(|| prompt_yes_no("Enable automatic updates?"))
                        .await
                        .unwrap_or(false);
                config.auto_update = Some(enable);
                let _ = save_config_to(config, cfg_path);
                if enable {
                    out.warn(&format!("Updating rw to {}...", latest));
                    apply_update(out, do_update).await;
                }
            }
        }
    }
}

async fn apply_update<F>(out: &Output, update_fn: F) -> Option<String>
where
    F: FnOnce() -> anyhow::Result<(String, bool)> + Send + 'static,
{
    match tokio::task::spawn_blocking(update_fn).await {
        Ok(Ok((version, _))) => Some(version),
        Ok(Err(e)) => {
            out.warn(&format!("Auto-update failed: {:#}", e));
            None
        }
        Err(_) => {
            out.warn("Auto-update task panicked");
            None
        }
    }
}

/// Downloads and installs the latest release binary from GitHub.
/// Returns `(version, was_updated)` on success.
pub fn do_update() -> anyhow::Result<(String, bool)> {
    let status = update_builder(env!("CARGO_PKG_VERSION"))
        .build()?
        .update()?;

    Ok((status.version().to_string(), status.is_updated()))
}

/// Configures the GitHub release updater for a binary at `current_version`.
///
/// Installs the newest release, the same one the version check announces.
/// The default strategy prefers a patch on the current 0.x minor line, which
/// can skip the newest release entirely.
fn update_builder(current_version: &str) -> UpdateBuilder {
    let mut builder = Update::configure();
    builder
        .repo_owner("RoundingWell")
        .repo_name("app-cli")
        .bin_name("rw")
        .target(SELF_UPDATE_TARGET)
        .bin_path_in_archive("rw")
        .current_version(current_version)
        .update_strategy(UpdateStrategy::Latest)
        .no_confirm(true)
        .show_output(false)
        .show_download_progress(false);
    builder
}

/// Returns the latest version string, either from cache or from GitHub.
/// Returns `None` on any error.
async fn latest_version(config_dir: &Path, url: &str) -> Option<String> {
    latest_version_with_fetch(config_dir, url, |url| async move {
        fetch_latest_version(&url).await
    })
    .await
}

async fn latest_version_with_fetch<F, Fut>(config_dir: &Path, url: &str, fetch: F) -> Option<String>
where
    F: FnOnce(String) -> Fut,
    Fut: std::future::Future<Output = Option<String>>,
{
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();

    let cache_path = config_dir.join(CACHE_FILE);

    // Use cached result if fresh enough.
    if let Some(cache) = load_cache(&cache_path) {
        if now.saturating_sub(cache.checked_at) < CACHE_TTL_SECS {
            return Some(cache.latest_version);
        }
    }

    // Fetch from GitHub.
    let version = fetch(url.to_string()).await?;
    let cache = VersionCache {
        checked_at: now,
        latest_version: version.clone(),
    };
    save_cache(&cache_path, &cache);
    Some(version)
}

fn load_cache(path: &Path) -> Option<VersionCache> {
    let contents = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&contents).ok()
}

fn save_cache(path: &Path, cache: &VersionCache) {
    if let Ok(contents) = serde_json::to_string(cache) {
        let _ = write_atomic::write_file(path, contents.as_bytes());
    }
}

/// Issues a HEAD request to `url` without following redirects and extracts the
/// version tag from the `Location` header (e.g. `.../releases/tag/0.3.1`
/// → `"0.3.1"`).
async fn fetch_latest_version(url: &str) -> Option<String> {
    if !url.starts_with("https://") {
        return None;
    }

    fetch_latest_version_from_url(url).await
}

async fn fetch_latest_version_from_url(url: &str) -> Option<String> {
    let client = reqwest::Client::builder()
        .redirect(redirect::Policy::none())
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .build()
        .ok()?;

    let resp = client.head(url).send().await.ok()?;
    let location = resp.headers().get(header::LOCATION)?.to_str().ok()?;
    // Location is like: /RoundingWell/app-cli/releases/tag/0.3.1
    location
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .map(|s| s.to_string())
}

fn prompt_yes_no(question: &str) -> bool {
    eprint!("{} [y/N] ", question);
    let _ = std::io::stderr().flush();
    let mut input = String::new();
    let _ = std::io::stdin().read_line(&mut input);
    matches!(input.trim().to_lowercase().as_str(), "y" | "yes")
}

/// Returns true if `candidate` is strictly newer than `current` by semver
/// major.minor.patch comparison.  Falls back to string inequality so that
/// unexpected tag formats still produce a warning rather than silently passing.
fn is_newer(candidate: &str, current: &str) -> bool {
    match (parse_version(candidate), parse_version(current)) {
        (Some(c), Some(cur)) => c > cur,
        _ => candidate != current,
    }
}

fn parse_version(v: &str) -> Option<(u32, u32, u32)> {
    let mut parts = v.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    // ── is_newer ────────────────────────────────────────────────────────────

    #[test]
    fn test_is_newer_patch() {
        assert!(is_newer("0.3.1", "0.3.0"));
        assert!(!is_newer("0.3.0", "0.3.0"));
        assert!(!is_newer("0.3.0", "0.3.1"));
    }

    #[test]
    fn test_is_newer_minor() {
        assert!(is_newer("0.4.0", "0.3.9"));
        assert!(!is_newer("0.3.9", "0.4.0"));
    }

    #[test]
    fn test_is_newer_major() {
        assert!(is_newer("1.0.0", "0.9.9"));
        assert!(!is_newer("0.9.9", "1.0.0"));
    }

    #[test]
    fn test_is_newer_unparseable_falls_back_to_inequality() {
        assert!(is_newer("nightly-abc", "0.3.0"));
        assert!(!is_newer("0.3.0", "0.3.0"));
    }

    // ── parse_version ────────────────────────────────────────────────────────

    #[test]
    fn test_parse_version() {
        assert_eq!(parse_version("1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_version("0.3.0"), Some((0, 3, 0)));
        assert_eq!(parse_version("bad"), None);
        assert_eq!(parse_version("1.2"), None);
        assert_eq!(parse_version("1.2.3.4"), None);
    }

    // ── cache helpers ────────────────────────────────────────────────────────

    #[test]
    fn test_cache_round_trip() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join(CACHE_FILE);
        let cache = VersionCache {
            checked_at: 12345,
            latest_version: "0.4.0".to_string(),
        };
        save_cache(&path, &cache);
        let loaded = load_cache(&path).unwrap();
        assert_eq!(loaded.checked_at, 12345);
        assert_eq!(loaded.latest_version, "0.4.0");
    }

    #[test]
    fn test_load_cache_missing_file_returns_none() {
        let dir = TempDir::new().unwrap();
        assert!(load_cache(&dir.path().join("nonexistent.json")).is_none());
    }

    // ── update_builder ───────────────────────────────────────────────────────

    /// A release archive containing an `rw` binary with the given contents.
    fn release_archive(contents: &[u8]) -> Vec<u8> {
        let gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        let mut archive = tar::Builder::new(gz);
        let mut header = tar::Header::new_gnu();
        header.set_size(contents.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        archive.append_data(&mut header, "rw", contents).unwrap();
        archive.into_inner().unwrap().finish().unwrap()
    }

    /// A GitHub API release object whose asset downloads from `server_url`.
    fn release_json(server_url: &str, version: &str) -> serde_json::Value {
        serde_json::json!({
            "tag_name": version,
            "created_at": "2026-12-01T00:00:00Z",
            "assets": [{
                "name": format!("rw_{version}_{SELF_UPDATE_TARGET}.tar.gz"),
                "url": format!("{server_url}/assets/{version}"),
            }],
        })
    }

    #[test]
    fn test_update_installs_newest_release_across_minor_versions() {
        // A patch release on the current minor line must not shadow a newer
        // minor release: a binary that misreports its version as 0.16.0 would
        // otherwise reinstall 0.16.1 forever and never reach 0.17.0.
        let mut server = mockito::Server::new();
        let url = server.url();
        let _releases = server
            .mock("GET", "/repos/RoundingWell/app-cli/releases")
            .match_query(mockito::Matcher::Any)
            .with_header("content-type", "application/json")
            .with_body(
                serde_json::json!([release_json(&url, "0.17.0"), release_json(&url, "0.16.1"),])
                    .to_string(),
            )
            .create();
        let download = server
            .mock("GET", "/assets/0.17.0")
            .with_body(release_archive(b"rw 0.17.0"))
            .create();

        let dir = TempDir::new().unwrap();
        let bin = dir.path().join("rw");
        std::fs::write(&bin, b"rw 0.16.0").unwrap();

        let status = update_builder("0.16.0")
            .api_base_url(&url)
            .bin_install_path(&bin)
            .build()
            .unwrap()
            .update()
            .unwrap();

        download.assert();
        assert_eq!(status.version(), "0.17.0");
        assert_eq!(std::fs::read(&bin).unwrap(), b"rw 0.17.0");
    }

    // ── fetch_latest_version ─────────────────────────────────────────────────

    #[tokio::test]
    async fn test_fetch_latest_version_reads_location_header() {
        let mut server = mockito::Server::new_async().await;
        let _mock = server
            .mock("HEAD", "/RoundingWell/app-cli/releases/latest")
            .with_status(302)
            .with_header("Location", "/RoundingWell/app-cli/releases/tag/0.5.0")
            .create_async()
            .await;

        let url = format!("{}/RoundingWell/app-cli/releases/latest", server.url());
        let version = fetch_latest_version_from_url(&url).await.unwrap();
        assert_eq!(version, "0.5.0");
    }

    #[tokio::test]
    async fn test_fetch_latest_version_trailing_slash_in_location() {
        let mut server = mockito::Server::new_async().await;
        let _mock = server
            .mock("HEAD", "/RoundingWell/app-cli/releases/latest")
            .with_status(302)
            .with_header("Location", "/RoundingWell/app-cli/releases/tag/0.5.0/")
            .create_async()
            .await;

        let url = format!("{}/RoundingWell/app-cli/releases/latest", server.url());
        let version = fetch_latest_version_from_url(&url).await.unwrap();
        assert_eq!(version, "0.5.0");
    }

    #[tokio::test]
    async fn test_fetch_latest_version_rejects_http_url() {
        let url = format!("{}://example.com", "http");
        assert!(fetch_latest_version(&url).await.is_none());
    }

    #[tokio::test]
    async fn test_fetch_latest_version_no_location_returns_none() {
        let mut server = mockito::Server::new_async().await;
        let _mock = server
            .mock("HEAD", "/RoundingWell/app-cli/releases/latest")
            .with_status(200)
            .create_async()
            .await;

        let url = format!("{}/RoundingWell/app-cli/releases/latest", server.url());
        assert!(fetch_latest_version_from_url(&url).await.is_none());
    }

    // ── latest_version (cache integration) ──────────────────────────────────

    #[tokio::test]
    async fn test_latest_version_uses_fresh_cache() {
        let dir = TempDir::new().unwrap();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let cache = VersionCache {
            checked_at: now,
            latest_version: "9.9.9".to_string(),
        };
        save_cache(&dir.path().join(CACHE_FILE), &cache);

        // No server needed — fresh cache should be used directly.
        let version = latest_version(dir.path(), "https://unused").await.unwrap();
        assert_eq!(version, "9.9.9");
    }

    #[tokio::test]
    async fn test_latest_version_refreshes_stale_cache() {
        let dir = TempDir::new().unwrap();
        // Write a cache that is older than the TTL.
        let stale_cache = VersionCache {
            checked_at: 0,
            latest_version: "0.1.0".to_string(),
        };
        save_cache(&dir.path().join(CACHE_FILE), &stale_cache);

        let mut server = mockito::Server::new_async().await;
        let _mock = server
            .mock("HEAD", "/RoundingWell/app-cli/releases/latest")
            .with_status(302)
            .with_header("Location", "/RoundingWell/app-cli/releases/tag/1.0.0")
            .create_async()
            .await;

        let url = format!("{}/RoundingWell/app-cli/releases/latest", server.url());
        let version = latest_version_with_fetch(dir.path(), &url, |url| async move {
            fetch_latest_version_from_url(&url).await
        })
        .await
        .unwrap();
        assert_eq!(version, "1.0.0");
    }

    // ── check_and_update ────────────────────────────────────────────────────

    #[tokio::test]
    async fn test_check_and_update_warns_when_newer_and_auto_update_false() {
        let dir = TempDir::new().unwrap();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let cache = VersionCache {
            checked_at: now,
            latest_version: "99.0.0".to_string(),
        };
        save_cache(&dir.path().join(CACHE_FILE), &cache);

        let cfg_path = dir.path().join("config.json");
        let mut config = Config {
            auto_update: Some(false),
            ..Default::default()
        };

        let out = Output { json: false };
        // Must not panic; warning goes to stderr which we can't easily capture here.
        check_and_update(dir.path(), &mut config, &cfg_path, &out).await;
    }

    #[tokio::test]
    async fn test_apply_update_returns_version_on_success() {
        let out = Output { json: false };
        let result = apply_update(&out, || Ok(("1.5.0".to_string(), true))).await;
        assert_eq!(result, Some("1.5.0".to_string()));
    }

    #[tokio::test]
    async fn test_apply_update_returns_none_on_failure() {
        let out = Output { json: false };
        let result = apply_update(&out, || anyhow::bail!("simulated failure")).await;
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_check_and_update_does_not_set_config_version() {
        // check_and_update must NOT write config.version; main.rs does that at
        // startup after migrations so that future migration checks are not skipped.
        // Use auto_update = Some(false) to exercise the version-check code path
        // without invoking do_update (which makes live network requests).
        let dir = TempDir::new().unwrap();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let cache = VersionCache {
            checked_at: now,
            latest_version: "99.0.0".to_string(),
        };
        save_cache(&dir.path().join(CACHE_FILE), &cache);

        let cfg_path = dir.path().join("config.json");
        let mut config = Config {
            auto_update: Some(false),
            ..Default::default()
        };

        let out = Output { json: false };
        check_and_update(dir.path(), &mut config, &cfg_path, &out).await;

        assert!(
            config.version.is_none(),
            "check_and_update should not mutate config.version"
        );
    }

    #[tokio::test]
    async fn test_check_and_update_no_action_when_up_to_date() {
        let dir = TempDir::new().unwrap();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let cache = VersionCache {
            checked_at: now,
            latest_version: "0.0.1".to_string(), // older than current
        };
        save_cache(&dir.path().join(CACHE_FILE), &cache);

        let cfg_path = dir.path().join("config.json");
        let mut config = Config::default();

        let out = Output { json: false };
        check_and_update(dir.path(), &mut config, &cfg_path, &out).await;
        // auto_update should remain None — no prompt was triggered.
        assert!(config.auto_update.is_none());
    }
}
