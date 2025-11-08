//! Loads configuration from ~/.config/studyblocker/config.toml

use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub db_path: PathBuf,
    pub block_method: String,
}

impl Config {
    pub fn load() -> Self {
        let path = dirs::config_dir()
            .unwrap()
            .join("studyblocker/config.toml");

        if let Ok(contents) = fs::read_to_string(&path) {
            toml::from_str(&contents).unwrap_or_else(|_| Self::default())
        } else {
            Self::default()
        }
    }

    fn default() -> Self {
        Self {
            db_path: dirs::data_dir().unwrap().join("studyblocker/db.sqlite"),
            block_method: "hosts".into(),
        }
    }
}

