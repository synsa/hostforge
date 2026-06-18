use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::hosts::parser::HostEntry;
use crate::AppError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProfileIcon {
    File,
    Globe,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostProfile {
    pub id: Uuid,
    pub name: String,
    pub enabled: bool,
    pub entries: Vec<StoredEntry>,
    pub icon: ProfileIcon,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredEntry {
    pub raw_line: String,
}

impl From<&HostEntry> for StoredEntry {
    fn from(e: &HostEntry) -> Self {
        StoredEntry {
            raw_line: e.raw_line.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostGroup {
    pub id: Uuid,
    pub name: String,
    pub expanded: bool,
    pub profiles: Vec<HostProfile>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub groups: Vec<HostGroup>,
    pub root_profiles: Vec<HostProfile>,
    pub trashcan: Vec<HostProfile>,
}

impl Config {
    pub fn seed() -> Self {
        Config {
            groups: vec![],
            root_profiles: vec![],
            trashcan: vec![],
        }
    }
}

pub fn config_path() -> Result<PathBuf, AppError> {
    let base = dirs::config_dir()
        .ok_or_else(|| AppError::Config("Cannot determine config directory".to_string()))?;
    Ok(base.join("hostforge").join("config.json"))
}

pub fn load_config() -> Result<Config, AppError> {
    let path = config_path()?;
    if !path.exists() {
        return Ok(Config::seed());
    }
    let data = std::fs::read_to_string(&path)
        .map_err(|e| AppError::Config(format!("Failed to read config: {e}")))?;
    serde_json::from_str(&data)
        .map_err(|e| AppError::Config(format!("Failed to parse config: {e}")))
}

pub fn save_config(config: &Config) -> Result<(), AppError> {
    let path = config_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| AppError::Config(format!("Failed to create config dir: {e}")))?;
    }
    let data = serde_json::to_string_pretty(config)
        .map_err(|e| AppError::Config(format!("Failed to serialize config: {e}")))?;
    std::fs::write(&path, data)
        .map_err(|e| AppError::Config(format!("Failed to write config: {e}")))?;
    Ok(())
}
