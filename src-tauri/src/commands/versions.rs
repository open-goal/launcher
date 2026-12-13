use tracing::instrument;

use crate::{
  config::LauncherConfig,
  util::{
    file::{create_dir, delete_dir},
    network::download_file,
    tar::extract_and_delete_archive,
  },
};

use super::CommandError;

#[instrument(skip(config))]
#[tauri::command]
pub async fn list_downloaded_versions(
  config: tauri::State<'_, tokio::sync::Mutex<LauncherConfig>>,
  version_folder: String,
) -> Result<Vec<String>, CommandError> {
  let config = config.lock().await;
  Ok(config.list_downloaded_versions(&version_folder)?)
}

#[instrument(skip(config))]
#[tauri::command]
pub async fn download_version(
  config: tauri::State<'_, tokio::sync::Mutex<LauncherConfig>>,
  version: String,
  version_folder: String,
  url: String,
) -> Result<(), CommandError> {
  let versions_dir = config
    .lock()
    .await
    .install_dir()?
    .join("versions")
    .join(&version_folder);
  let dest_dir = versions_dir.join(&version);

  create_dir(&versions_dir)?;
  let staging = tempfile::tempdir_in(&versions_dir)?;

  #[cfg(windows)]
  let download_path = staging.path().join(format!("{version}.zip"));

  #[cfg(unix)]
  let download_path = staging.path().join(format!("{version}.tar.gz"));

  let extracted_path = staging.path().join("extracted");

  download_file(&url, &download_path).await?;
  extract_and_delete_archive(&download_path, &extracted_path, true)?;
  delete_dir(&dest_dir)?;
  std::fs::rename(&extracted_path, &dest_dir)?;
  Ok(())
}

#[instrument(skip(config))]
#[tauri::command]
pub async fn remove_version(
  config: tauri::State<'_, tokio::sync::Mutex<LauncherConfig>>,
  version: String,
) -> Result<(), CommandError> {
  let mut config_lock = config.lock().await;
  Ok(config_lock.remove_version(&version)?)
}

#[instrument(skip(config))]
#[tauri::command]
pub async fn ensure_active_version_still_exists(
  config: tauri::State<'_, tokio::sync::Mutex<LauncherConfig>>,
) -> Result<bool, CommandError> {
  let mut config_lock = config.lock().await;
  Ok(config_lock.ensure_active_version_still_exists()?)
}
