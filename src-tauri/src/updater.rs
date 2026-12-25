//! Updates from the project's GitHub releases.
//!
//! This runs in Rust rather than in the web UI for two reasons: the repository is
//! fixed here, so nothing in the page can point the app at another download, and
//! this HTTP client always checks certificates (the one for streams doesn't have to).
//! Every download must match the SHA-256 digest GitHub publishes for the file.

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{ipc::Channel, AppHandle, Manager, State};
use tauri_plugin_http::reqwest;

const REPO: &str = "plum-blossom-cat/stream-player";
const MAX_SIZE: u64 = 400 * 1024 * 1024;

/// Debug builds can be pointed at a local server to test updating. Never set in releases.
fn test_api() -> Option<&'static str> {
    if cfg!(debug_assertions) {
        option_env!("STREAM_PLAYER_TEST_UPDATE_API")
    } else {
        None
    }
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    html_url: String,
    assets: Vec<Asset>,
}

#[derive(Deserialize, Clone)]
struct Asset {
    name: String,
    size: u64,
    #[serde(default)]
    digest: Option<String>,
    browser_download_url: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    current: String,
    version: String,
    newer: bool,
    notes: String,
    size: u64,
    page: String,
    /// False when this system can't update itself and the release page is the way.
    in_app: bool,
}

/// The file found by the last check, and the verified download waiting to be installed.
#[derive(Default)]
pub struct Updater {
    asset: Mutex<Option<Asset>>,
    ready: Mutex<Option<PathBuf>>,
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("stream-player-updater")
        .https_only(test_api().is_none())
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())
}

/// The release file for the system this build runs on.
fn pick_asset(assets: &[Asset]) -> Option<&Asset> {
    let ends = |suffix: &str| assets.iter().find(|a| a.name.ends_with(suffix));
    if cfg!(target_os = "android") {
        if cfg!(target_arch = "aarch64") {
            ends("-android-arm64.apk").or_else(|| ends("-android.apk"))
        } else {
            ends("-android.apk")
        }
    } else if cfg!(target_os = "windows") {
        assets.iter().find(|a| a.name == "stream-player.exe")
    } else {
        None
    }
}

fn sha256_of(asset: &Asset) -> Option<String> {
    let hex = asset.digest.as_deref()?.strip_prefix("sha256:")?;
    (hex.len() == 64).then(|| hex.to_ascii_lowercase())
}

#[tauri::command]
pub async fn check_update(app: AppHandle, updater: State<'_, Updater>) -> Result<UpdateInfo, String> {
    let api = test_api()
        .map(str::to_string)
        .unwrap_or_else(|| format!("https://api.github.com/repos/{REPO}/releases/latest"));
    let response = client()?
        .get(api)
        .header("accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|_| "Couldn't reach GitHub. Check your connection and try again.".to_string())?;
    let status = response.status();
    if status.as_u16() == 403 || status.as_u16() == 429 {
        return Err("GitHub is limiting requests from this network. Try again in an hour.".into());
    }
    if !status.is_success() {
        return Err(format!("GitHub answered HTTP {}. Try again later.", status.as_u16()));
    }
    let text = response.text().await.map_err(|e| e.to_string())?;
    let release: Release =
        serde_json::from_str(&text).map_err(|_| "GitHub sent an answer the app couldn't read.".to_string())?;

    let current = app.package_info().version.clone();
    let version = Version::parse(release.tag_name.trim_start_matches('v'))
        .map_err(|_| format!("The latest release has an unexpected version: {}.", release.tag_name))?;

    // Without a digest there is nothing to verify against, so send people to the page.
    let asset = pick_asset(&release.assets).filter(|a| sha256_of(a).is_some()).cloned();
    let info = UpdateInfo {
        newer: version > current,
        current: current.to_string(),
        version: version.to_string(),
        notes: release.body.unwrap_or_default(),
        size: asset.as_ref().map(|a| a.size).unwrap_or(0),
        page: release.html_url,
        in_app: asset.is_some(),
    };
    *updater.asset.lock().unwrap() = asset.filter(|_| info.newer);
    Ok(info)
}

/// Where the download goes: next to the exe on Windows, so putting it in place is a
/// rename; the app's cache on Android, which the installer can be given access to.
fn download_path(app: &AppHandle) -> Result<PathBuf, String> {
    if cfg!(target_os = "windows") {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        Ok(with_suffix(&exe, ".new"))
    } else {
        let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("updates");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        Ok(dir.join("update.apk"))
    }
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}

fn hash_file(path: &Path) -> Option<String> {
    let mut file = fs::File::open(path).ok()?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher).ok()?;
    Some(format!("{:x}", hasher.finalize()))
}

/// Download and verify the update found by `check_update`. Reports bytes received.
#[tauri::command]
pub async fn download_update(
    app: AppHandle,
    updater: State<'_, Updater>,
    on_progress: Channel<u64>,
) -> Result<(), String> {
    let asset = updater.asset.lock().unwrap().clone().ok_or("Check for updates first.")?;
    let expected = sha256_of(&asset).ok_or("This release has no checksum to verify.")?;
    let trusted = format!("https://github.com/{REPO}/releases/download/");
    if test_api().is_none() && !asset.browser_download_url.starts_with(&trusted) {
        return Err("The download isn't from this project's releases, so it was refused.".into());
    }
    if asset.size > MAX_SIZE {
        return Err("The update is unexpectedly large, so it was refused.".into());
    }

    let path = download_path(&app)?;
    // Android may close the app when installs are first allowed; reuse the finished file.
    if hash_file(&path).as_deref() != Some(expected.as_str()) {
        if let Err(error) = fetch_to(&asset, &expected, &path, &on_progress).await {
            let _ = fs::remove_file(&path);
            return Err(error);
        }
    }
    *updater.ready.lock().unwrap() = Some(path);
    Ok(())
}

async fn fetch_to(asset: &Asset, expected: &str, path: &Path, on_progress: &Channel<u64>) -> Result<(), String> {
    let interrupted = |_| "The download was interrupted. Try again.".to_string();
    let mut response = client()?.get(&asset.browser_download_url).send().await.map_err(interrupted)?;
    if !response.status().is_success() {
        return Err(format!("GitHub answered HTTP {} for the download.", response.status().as_u16()));
    }
    let mut file = fs::File::create(path).map_err(|e| {
        if cfg!(target_os = "windows") {
            "Can't write to the folder Stream Player is in. Move the app to a folder you own, such as Documents, and try again.".to_string()
        } else {
            format!("Couldn't save the update: {e}")
        }
    })?;
    let mut hasher = Sha256::new();
    let mut received = 0u64;
    let mut reported = 0u64;
    while let Some(chunk) = response.chunk().await.map_err(interrupted)? {
        received += chunk.len() as u64;
        if received > asset.size {
            return Err("The download doesn't match the release, so it was deleted.".into());
        }
        hasher.update(&chunk);
        file.write_all(&chunk).map_err(|e| format!("Couldn't save the update: {e}"))?;
        if received - reported > 256 * 1024 {
            reported = received;
            let _ = on_progress.send(received);
        }
    }
    file.sync_all().map_err(|e| format!("Couldn't save the update: {e}"))?;
    if format!("{:x}", hasher.finalize()) != expected {
        return Err("The download doesn't match the release, so it was deleted. Try again.".into());
    }
    let _ = on_progress.send(received);
    Ok(())
}

/// Windows: put the new exe in place of the running one and start it.
/// (A running exe can't be overwritten, but it can be renamed.)
#[tauri::command]
pub fn apply_update(app: AppHandle, updater: State<'_, Updater>) -> Result<(), String> {
    let new = updater.ready.lock().unwrap().clone().ok_or("Download the update first.")?;
    if !cfg!(target_os = "windows") {
        return Err("This system installs updates itself.".into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    swap(&exe, &new)?;
    std::process::Command::new(&exe)
        .spawn()
        .map_err(|e| format!("The update is installed, but it didn't start: {e}. Open Stream Player again."))?;
    app.exit(0);
    Ok(())
}

fn swap(exe: &Path, new: &Path) -> Result<(), String> {
    let old = with_suffix(exe, ".old");
    let _ = fs::remove_file(&old);
    fs::rename(exe, &old).map_err(|e| format!("Couldn't replace the app: {e}"))?;
    if let Err(e) = fs::rename(new, exe) {
        let _ = fs::rename(&old, exe);
        return Err(format!("Couldn't replace the app: {e}"));
    }
    Ok(())
}

/// Remove the previous version left behind by an update. It may still be closing.
pub fn clean_up() {
    if !cfg!(target_os = "windows") {
        return;
    }
    std::thread::spawn(|| {
        let Ok(exe) = std::env::current_exe() else { return };
        let old = with_suffix(&exe, ".old");
        for _ in 0..20 {
            if !old.exists() || fs::remove_file(&old).is_ok() {
                return;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(name: &str, digest: Option<&str>) -> Asset {
        Asset { name: name.into(), size: 1, digest: digest.map(Into::into), browser_download_url: String::new() }
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert!(Version::parse("2.0.10").unwrap() > Version::parse("2.0.9").unwrap());
        assert!(Version::parse("2.1.0-beta.1").unwrap() < Version::parse("2.1.0").unwrap());
    }

    #[test]
    fn digest_must_be_sha256() {
        let good = format!("sha256:{}", "AB".repeat(32));
        assert_eq!(sha256_of(&asset("a", Some(&good))), Some("ab".repeat(32)));
        assert_eq!(sha256_of(&asset("a", Some("sha1:ab"))), None);
        assert_eq!(sha256_of(&asset("a", None)), None);
    }

    #[test]
    fn swap_replaces_and_keeps_old() {
        let dir = std::env::temp_dir().join(format!("sp-swap-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let (exe, new) = (dir.join("app.exe"), dir.join("app.exe.new"));
        fs::write(&exe, "1").unwrap();
        // A missing download must leave the app as it was.
        assert!(swap(&exe, &new).is_err());
        assert_eq!(fs::read_to_string(&exe).unwrap(), "1");
        fs::write(&new, "2").unwrap();
        swap(&exe, &new).unwrap();
        assert_eq!(fs::read_to_string(&exe).unwrap(), "2");
        assert_eq!(fs::read_to_string(dir.join("app.exe.old")).unwrap(), "1");
        fs::remove_dir_all(&dir).unwrap();
    }
}
