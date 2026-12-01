// Main config management for the app, doing it in rust because
// serde provides a much nicer interface for dealing with the file than doing
// it all ourselves in typescript
//
// Read the config, if it's not there, we'll generate a default
//
// Using something like config-rs or figment might be nice to provide a dev override
// but this is also as simple as just editing the file so for now, not needed
//
// serde does not support defaultLiterals yet - https://github.com/serde-rs/serde/issues/368

use crate::util::emit_config_saved;
use crate::util::file::create_dir;
use crate::{commands::CommandError, util::file::delete_dir};
use anyhow::{Context, Result};
use semver::Version;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use strum_macros::{Display, EnumIter};
use ts_rs::TS;

use crate::util::file::touch_file;

#[derive(
  Debug, Eq, PartialEq, Hash, Clone, Copy, Serialize, Deserialize, Display, EnumIter, TS,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum SupportedGame {
  Jak1,
  Jak2,
  Jak3,
  JakX,
}

impl SupportedGame {
  pub fn required_diskspace(&self) -> u64 {
    match self {
      SupportedGame::Jak1 => 4 * 1024 * 1024 * 1024,  // 4 GB
      SupportedGame::Jak2 => 11 * 1024 * 1024 * 1024, // 11 GB
      SupportedGame::Jak3 => 11 * 1024 * 1024 * 1024, // 11 GB
      SupportedGame::JakX => 11 * 1024 * 1024 * 1024, // TODO
    }
  }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InstalledMod {
  pub version: String,
  #[serde(default)]
  pub texture_packs: Vec<String>,
  #[serde(default)]
  pub seconds_played: u64,
}

type InstalledMods = HashMap<String, HashMap<String, InstalledMod>>;

#[derive(Debug, Serialize, Deserialize, Clone, Default, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct GameConfig {
  pub is_installed: bool,
  pub version: Option<String>,
  pub texture_packs: Vec<String>,
  pub seconds_played: u64,
  #[serde(
    rename = "mods",
    default,
    deserialize_with = "deserialize_installed_mods"
  )]
  pub installed_mods: InstalledMods,
}

/// This is a temporary migration step to future proof the config, allowing for more metadata to be stored about installed mods.
///
/// Anyone who doesn't update their launcher in a year will have to reinstall their game and or mods
///
/// TODO: Remove 1 year after merging, (~July 2027.)
fn deserialize_installed_mods<'de, D>(deserializer: D) -> Result<InstalledMods, D::Error>
where
  D: Deserializer<'de>,
{
  let mut sources =
    HashMap::<String, HashMap<String, serde_json::Value>>::deserialize(deserializer)?;

  for mods in sources.values_mut() {
    for value in mods.values_mut() {
      if let Some(version) = value.as_str() {
        *value = serde_json::json!({ "version": version });
      }
    }
  }

  serde_json::from_value(serde_json::to_value(sources).unwrap()).map_err(serde::de::Error::custom)
}

impl GameConfig {
  pub fn active_texture_packs(&self) -> Vec<String> {
    self.texture_packs.clone()
  }

  pub fn set_texture_packs(&mut self, texture_packs: Vec<String>) {
    self.texture_packs = texture_packs;
  }

  pub fn has_installed_mod(&self, source: &str, mod_name: &str) -> bool {
    self
      .installed_mods
      .get(source)
      .is_some_and(|mods| mods.contains_key(mod_name))
  }

  pub fn clear_installation(&mut self) {
    self.is_installed = false;
    self.version = None;
    self.texture_packs.clear();
    self.installed_mods.clear();
  }

  pub fn set_installed(&mut self, installed: bool) -> &mut Self {
    self.is_installed = installed;
    self
  }

  pub fn set_version(&mut self, version: Option<String>) -> &mut Self {
    self.version = version;
    self
  }

  pub fn update_seconds_played(&mut self, seconds: u64) -> &mut Self {
    self.seconds_played = self.seconds_played.saturating_add(seconds);
    self
  }
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct Requirements {
  pub bypass_requirements: bool,
  pub avx: bool,
  #[serde(rename = "openGL")]
  pub opengl: bool,
}

impl Requirements {
  pub fn set_bypass_requirements(&mut self, bypass: bool) {
    self.bypass_requirements = bypass;
  }

  pub fn set_avx(&mut self, met: bool) {
    self.avx = met;
  }

  pub fn set_opengl(&mut self, met: bool) {
    self.opengl = met;
  }
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct DecompilerSettings {
  pub rip_levels_enabled: bool,
  pub rip_collision_enabled: bool,
  pub rip_textures_enabled: bool,
  pub rip_streamed_audio_enabled: bool,
  pub rip_music_enabled: bool,
}

impl DecompilerSettings {
  pub fn set_rip_levels_enabled(&mut self, enabled: bool) {
    self.rip_levels_enabled = enabled;
  }

  pub fn set_rip_collision_enabled(&mut self, enabled: bool) {
    self.rip_collision_enabled = enabled;
  }

  pub fn set_rip_textures_enabled(&mut self, enabled: bool) {
    self.rip_textures_enabled = enabled;
  }

  pub fn set_rip_streamed_audio_enabled(&mut self, enabled: bool) {
    self.rip_streamed_audio_enabled = enabled;
  }

  pub fn set_rip_music_enabled(&mut self, enabled: bool) {
    self.rip_music_enabled = enabled;
  }
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct LauncherConfig {
  #[serde(skip)]
  #[ts(skip)]
  settings_path: PathBuf,
  #[serde(default = "default_version")]
  pub version: String,
  pub requirements: Requirements,
  #[serde(default = "default_games")]
  pub games: HashMap<SupportedGame, GameConfig>,
  pub installation_dir: Option<PathBuf>,
  pub active_version: Option<String>,
  pub locale: String,
  pub mod_sources: Vec<String>,
  pub decompiler_settings: DecompilerSettings,
  pub check_for_latest_mod_version: bool,
  pub proceed_after_successful_operation: bool,
  pub auto_update_games: bool,
  pub delete_previous_versions: bool,
  pub ui: UISettings,
}

pub struct CommonConfigData {
  pub install_path: PathBuf,
  pub active_version: String,
  #[allow(dead_code)]
  pub tooling_version: Version,
}

impl CommonConfigData {
  pub fn get_exec_location(&self, executable_name: &str) -> ExecutableLocation {
    let exec_dir = self.install_path.join("active").join("bin");

    let mut exec_path: PathBuf = exec_dir.join(executable_name);
    if cfg!(windows) {
      exec_path.set_extension("exe");
    }

    ExecutableLocation {
      executable_dir: exec_dir,
      executable_path: exec_path,
    }
  }
}

pub struct ExecutableLocation {
  pub executable_dir: PathBuf,
  pub executable_path: PathBuf,
}

fn default_version() -> String {
  "3.0".to_owned()
}

fn default_games() -> HashMap<SupportedGame, GameConfig> {
  HashMap::from([
    (SupportedGame::Jak1, GameConfig::default()),
    (SupportedGame::Jak2, GameConfig::default()),
    (SupportedGame::Jak3, GameConfig::default()),
    (SupportedGame::JakX, GameConfig::default()),
  ])
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct UISettings {
  pub hide_beta_alerts: bool,
  pub hide_gamename: bool,
  pub hide_playtime: bool,
}

impl LauncherConfig {
  fn default_with_path(_settings_path: PathBuf) -> Self {
    Self {
      settings_path: _settings_path,
      version: default_version(),
      requirements: Requirements::default(),
      games: default_games(),
      installation_dir: None,
      active_version: None,
      locale: "en-US".to_owned(),
      mod_sources: Vec::new(),
      decompiler_settings: DecompilerSettings::default(),
      check_for_latest_mod_version: true,
      proceed_after_successful_operation: true,
      auto_update_games: false,
      delete_previous_versions: false,
      ui: UISettings::default(),
    }
  }

  fn backup(settings_path: &Path) {
    tracing::warn!("Creating a backup copy of existing settings.");
    let dest = settings_path.with_file_name("settings.backup.json");
    let _ = fs::copy(settings_path.to_path_buf(), dest);
  }

  pub fn get_supported_game_config_mut(&mut self, game_name: SupportedGame) -> &mut GameConfig {
    self.games.entry(game_name).or_default()
  }

  pub fn load_config(config_dir: std::path::PathBuf) -> LauncherConfig {
    let settings_path = config_dir.join("settings.json");
    tracing::info!("Loading configuration at path: {}", settings_path.display());

    let file = std::fs::File::open(&settings_path);
    let mut config: LauncherConfig = match file {
      Ok(file) => serde_json::from_reader(file)
        .inspect_err(|err| {
          tracing::warn!("Failed to parse settings.json: {err}");
        })
        .unwrap_or_else(|_| {
          LauncherConfig::backup(&settings_path);
          LauncherConfig::default_with_path(settings_path.clone())
        }),
      Err(_) => LauncherConfig::default_with_path(settings_path.clone()),
    };

    config.settings_path = settings_path;
    config
  }

  pub fn save_config(&self) -> Result<()> {
    let settings_path = &self.settings_path;

    // Ensure the directory exists
    create_dir(settings_path.parent().unwrap())?;
    let file = fs::File::create(settings_path)?;
    serde_json::to_writer_pretty(file, &self)?;
    emit_config_saved()?;
    Ok(())
  }

  pub fn reset_to_defaults(&mut self) -> Result<()> {
    let original_installation_dir = self.installation_dir.clone();
    *self = Self::default_with_path(self.settings_path.clone());
    self.installation_dir = original_installation_dir;
    Self::save_config(self)?;
    Ok(())
  }

  pub fn set_install_directory(&mut self, path: PathBuf) -> Result<()> {
    // Check our permissions on the folder by touching a file (and deleting it)
    let test_file = path.join(".perm-test.tmp");
    touch_file(&test_file).context("Provided installation folder could not be written to.")?;
    let _ = fs::remove_file(&test_file);

    // If the directory changes (it's not a no-op), we need to:
    // - wipe any installed games (make them reinstall)
    // - wipe the active version/version types
    if self.installation_dir.as_ref() != Some(&path) {
      self.active_version = None;
      self
        .games
        .values_mut()
        .for_each(GameConfig::clear_installation);
    }

    self.installation_dir = Some(path);
    self.save_config()?;
    Ok(())
  }

  pub fn set_game_installed(&mut self, game_name: SupportedGame, installed: bool) -> Result<()> {
    let version = installed.then(|| self.active_version.clone()).flatten();
    self
      .get_supported_game_config_mut(game_name)
      .set_installed(installed)
      .set_version(version);
    self.save_config()?;
    Ok(())
  }

  pub fn update_seconds_played(&mut self, game_name: SupportedGame, seconds: u64) -> Result<()> {
    self
      .get_supported_game_config_mut(game_name)
      .update_seconds_played(seconds);
    self.save_config()?;
    Ok(())
  }

  pub fn set_active_version(&mut self, version: Option<String>) -> Result<()> {
    self.active_version = version;
    self.save_config()?;
    Ok(())
  }

  pub fn set_locale(&mut self, locale: String) -> Result<()> {
    self.locale = locale;
    self.save_config()?;
    Ok(())
  }

  pub fn update_mod_sources(&mut self, source: String, add: bool) -> Result<()> {
    if add {
      if !self.mod_sources.contains(&source) {
        self.mod_sources.push(source);
      }
    } else {
      self.mod_sources.retain(|s| s != &source);
    }

    self.save_config()?;
    Ok(())
  }

  pub fn set_auto_update_games(&mut self, auto_update: bool) -> Result<()> {
    self.auto_update_games = auto_update;
    self.save_config()?;
    Ok(())
  }

  pub fn set_check_for_latest_mod_version(&mut self, check: bool) -> Result<()> {
    self.check_for_latest_mod_version = check;
    self.save_config()?;
    Ok(())
  }

  pub fn set_delete_previous_versions(&mut self, delete: bool) -> Result<()> {
    self.delete_previous_versions = delete;
    self.save_config()?;
    Ok(())
  }

  pub fn set_hide_beta_alerts(&mut self, hide: bool) -> Result<()> {
    self.ui.hide_beta_alerts = hide;
    self.save_config()?;
    Ok(())
  }

  pub fn set_hide_gamename(&mut self, hide: bool) -> Result<()> {
    self.ui.hide_gamename = hide;
    self.save_config()?;
    Ok(())
  }

  pub fn set_hide_playtime(&mut self, hide: bool) -> Result<()> {
    self.ui.hide_playtime = hide;
    self.save_config()?;
    Ok(())
  }

  pub fn add_mod(
    &mut self,
    game_name: SupportedGame,
    source: String,
    version: String,
    mod_name: String,
  ) -> Result<()> {
    self
      .get_supported_game_config_mut(game_name)
      .installed_mods
      .entry(source)
      .or_default()
      .insert(
        mod_name,
        InstalledMod {
          version,
          ..Default::default()
        },
      );
    self.save_config()?;
    Ok(())
  }

  pub fn uninstall_mod(
    &mut self,
    game_name: SupportedGame,
    source: String,
    mod_name: String,
  ) -> Result<()> {
    self
      .get_supported_game_config_mut(game_name)
      .installed_mods
      .get_mut(&source)
      .map(|mods| mods.remove(&mod_name));
    self.save_config()?;
    Ok(())
  }

  pub fn cleanup_game_enabled_texture_packs(
    &mut self,
    game_name: SupportedGame,
    cleanup_list: Vec<String>,
  ) -> Result<()> {
    if !cleanup_list.is_empty() {
      return Ok(());
    }
    self
      .get_supported_game_config_mut(game_name)
      .texture_packs
      .retain(|pack| !cleanup_list.contains(pack));
    self.save_config()?;
    Ok(())
  }

  pub fn install_dir(&self) -> Result<PathBuf> {
    self
      .installation_dir
      .as_ref()
      .cloned()
      .ok_or_else(|| anyhow::anyhow!("No installation directory set"))
  }

  pub fn active_version(&self) -> Result<String> {
    self
      .active_version
      .as_ref()
      .cloned()
      .ok_or_else(|| anyhow::anyhow!("No active version set"))
  }

  pub fn common_prelude(&self) -> Result<CommonConfigData, CommandError> {
    let install_path = self.installation_dir.as_ref().ok_or_else(|| {
      CommandError::BinaryExecution(
        "No installation directory set, can't perform operation".to_owned(),
      )
    })?;

    let active_version = self.active_version.as_ref().ok_or_else(|| {
      CommandError::BinaryExecution("No active version set, can't perform operation".to_owned())
    })?;

    let version_str = active_version.trim_prefix('v');

    let tooling_version = Version::parse(version_str).unwrap_or_else(|_| Version::new(0, 1, 35));

    Ok(CommonConfigData {
      install_path: install_path.clone(),
      active_version: active_version.clone(),
      tooling_version,
    })
  }

  pub fn ensure_active_version_still_exists(&mut self) -> Result<bool> {
    let Some(active_version) = &self.active_version else {
      return Ok(false);
    };

    let version_dir = self
      .install_dir()?
      .join("versions")
      .join("official")
      .join(active_version);

    if version_dir.try_exists()? {
      return Ok(true);
    }

    self.set_active_version(None)?;
    Ok(false)
  }

  pub fn ensure_active_binaries_exist(&self) -> Result<()> {
    let install_dir = self.install_dir()?;
    let dst_dir = install_dir.join("active").join("bin");

    let binaries = ["gk", "extractor", "goalc"].map(|binary| {
      if cfg!(windows) {
        format!("{binary}.exe")
      } else {
        binary.to_string()
      }
    });

    for binary in &binaries {
      if !dst_dir.join(binary).try_exists()? {
        return self.copy_active_binaries();
      }
    }

    Ok(())
  }

  pub fn remove_version(&mut self, version: &str) -> Result<()> {
    let version_dir = self
      .install_dir()?
      .join("versions")
      .join("official")
      .join(version);

    delete_dir(&version_dir)?;

    if self.active_version.as_deref() == Some(version) {
      self.set_active_version(None)?;
      delete_dir(&self.install_dir()?.join("active").join("bin"))?;
    }

    Ok(())
  }

  pub fn list_downloaded_versions(&self, folder: &str) -> Result<Vec<String>> {
    let dir = self.install_dir()?.join("versions").join(folder);

    Ok(
      std::fs::read_dir(&dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect(),
    )
  }

  pub fn is_mod_installed(&self, game: SupportedGame, source: &str, mod_name: &str) -> bool {
    self
      .games
      .get(&game)
      .is_some_and(|config| config.has_installed_mod(source, mod_name))
  }

  pub fn copy_active_binaries(&self) -> anyhow::Result<()> {
    let install_dir = self.install_dir()?;
    let version = self.active_version()?;

    let src_dir = install_dir.join("versions").join("official").join(version);
    let dst_dir = install_dir.join("active").join("bin");
    create_dir(&dst_dir)?;

    for binary in ["gk", "extractor", "goalc"] {
      let binary = if cfg!(windows) {
        format!("{binary}.exe")
      } else {
        binary.to_string()
      };

      std::fs::copy(src_dir.join(&binary), dst_dir.join(&binary))?;
    }

    Ok(())
  }
}
