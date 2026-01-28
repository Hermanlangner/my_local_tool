use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    /// Directories that have been scanned for repositories
    #[serde(default)]
    pub scanned_directories: Vec<PathBuf>,

    /// Manually added repository paths
    #[serde(default)]
    pub manual_repositories: Vec<PathBuf>,

    /// Window size [width, height]
    #[serde(default = "default_window_size")]
    pub window_size: [u32; 2],

    /// Last selected repository path
    #[serde(default)]
    pub last_selected_repo: Option<PathBuf>,
}

fn default_window_size() -> [u32; 2] {
    [1200, 800]
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            scanned_directories: Vec::new(),
            manual_repositories: Vec::new(),
            window_size: default_window_size(),
            last_selected_repo: None,
        }
    }
}

impl AppSettings {
    /// Get the config file path
    /// macOS: ~/Library/Application Support/my_local_tool/config.toml
    /// Linux: ~/.config/my_local_tool/config.toml
    pub fn config_path() -> Result<PathBuf> {
        let proj_dirs = ProjectDirs::from("com", "my_local_tool", "my_local_tool")
            .context("Failed to determine project directories")?;

        let config_dir = proj_dirs.config_dir();
        fs::create_dir_all(config_dir)
            .with_context(|| format!("Failed to create config directory: {:?}", config_dir))?;

        Ok(config_dir.join("config.toml"))
    }

    /// Load settings from config file
    /// If the file doesn't exist, returns default settings
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;

        if !config_path.exists() {
            log::info!("Config file not found, using defaults");
            return Ok(Self::default());
        }

        let contents = fs::read_to_string(&config_path)
            .with_context(|| format!("Failed to read config file: {:?}", config_path))?;

        let settings: AppSettings = toml::from_str(&contents)
            .with_context(|| format!("Failed to parse config file: {:?}", config_path))?;

        log::info!("Loaded settings from {:?}", config_path);
        Ok(settings)
    }

    /// Save settings to config file
    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;

        let toml_string = toml::to_string_pretty(self)
            .context("Failed to serialize settings to TOML")?;

        fs::write(&config_path, toml_string)
            .with_context(|| format!("Failed to write config file: {:?}", config_path))?;

        log::info!("Saved settings to {:?}", config_path);
        Ok(())
    }

    /// Add a manually added repository
    pub fn add_manual_repository<P: AsRef<Path>>(&mut self, path: P) {
        let path = path.as_ref().to_path_buf();
        if !self.manual_repositories.contains(&path) {
            self.manual_repositories.push(path);
        }
    }

    /// Remove a manually added repository
    pub fn remove_manual_repository<P: AsRef<Path>>(&mut self, path: P) {
        let path = path.as_ref();
        self.manual_repositories.retain(|p| p != path);
    }

    /// Add a scanned directory
    pub fn add_scanned_directory<P: AsRef<Path>>(&mut self, path: P) {
        let path = path.as_ref().to_path_buf();
        if !self.scanned_directories.contains(&path) {
            self.scanned_directories.push(path);
        }
    }

    /// Get all repository paths (manual + scanned)
    pub fn all_repository_paths(&self) -> Vec<PathBuf> {
        let mut paths = self.manual_repositories.clone();
        paths.extend(self.scanned_directories.clone());
        paths.sort();
        paths.dedup();
        paths
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_default_settings() {
        let settings = AppSettings::default();
        assert_eq!(settings.window_size, [1200, 800]);
        assert!(settings.scanned_directories.is_empty());
        assert!(settings.manual_repositories.is_empty());
        assert!(settings.last_selected_repo.is_none());
    }

    #[test]
    fn test_add_manual_repository() {
        let mut settings = AppSettings::default();
        settings.add_manual_repository("/path/to/repo");
        assert_eq!(settings.manual_repositories.len(), 1);

        // Adding duplicate should not increase count
        settings.add_manual_repository("/path/to/repo");
        assert_eq!(settings.manual_repositories.len(), 1);
    }

    #[test]
    fn test_remove_manual_repository() {
        let mut settings = AppSettings::default();
        settings.add_manual_repository("/path/to/repo");
        assert_eq!(settings.manual_repositories.len(), 1);

        settings.remove_manual_repository("/path/to/repo");
        assert_eq!(settings.manual_repositories.len(), 0);
    }

    #[test]
    fn test_serialization() {
        let settings = AppSettings {
            scanned_directories: vec![PathBuf::from("/home/user/projects")],
            manual_repositories: vec![PathBuf::from("/home/user/repo")],
            window_size: [1024, 768],
            last_selected_repo: Some(PathBuf::from("/home/user/repo")),
        };

        let toml = toml::to_string(&settings).unwrap();
        let deserialized: AppSettings = toml::from_str(&toml).unwrap();

        assert_eq!(settings.window_size, deserialized.window_size);
        assert_eq!(
            settings.scanned_directories,
            deserialized.scanned_directories
        );
        assert_eq!(
            settings.manual_repositories,
            deserialized.manual_repositories
        );
        assert_eq!(settings.last_selected_repo, deserialized.last_selected_repo);
    }
}
