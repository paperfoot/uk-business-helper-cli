/// Configuration loading with 3-tier precedence:
///   1. Compiled defaults
///   2. TOML config file (~/.config/ukbiz/config.toml)
///   3. Environment variables (UKBIZ_*)
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Companies House public-data API key (free, optional, raises rate limits).
    /// Set via env var UKBIZ_COMPANIES_HOUSE_API_KEY or in config.toml under [companies_house].
    #[serde(default)]
    pub companies_house: CompaniesHouseConfig,

    /// Update settings
    #[serde(default)]
    pub update: UpdateConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CompaniesHouseConfig {
    /// Public-data API key. Free at https://developer.company-information.service.gov.uk/
    /// Optional — public reads work without a key but with stricter rate limits.
    #[serde(default)]
    pub api_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateConfig {
    pub enabled: bool,
    #[serde(alias = "source")]
    pub install_source: String,
    pub owner: String,
    pub repo: String,
    pub crate_name: String,
    pub formula: String,
    pub tap: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            companies_house: CompaniesHouseConfig::default(),
            update: UpdateConfig::default(),
        }
    }
}

impl Default for UpdateConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            install_source: "auto".into(),
            owner: "199-biotechnologies".into(),
            repo: "uk-business-helper-cli".into(),
            crate_name: env!("CARGO_PKG_NAME").into(),
            formula: env!("CARGO_PKG_NAME").into(),
            tap: "199-biotechnologies/tap".into(),
        }
    }
}

pub fn config_path() -> PathBuf {
    directories::ProjectDirs::from("", "", env!("CARGO_PKG_NAME"))
        .map(|d| d.config_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
        .join("config.toml")
}

pub fn load() -> Result<AppConfig, AppError> {
    use figment::Figment;
    use figment::providers::{Env, Format as _, Serialized, Toml};

    let prefix = format!("{}_", env!("CARGO_PKG_NAME").to_uppercase());

    Figment::from(Serialized::defaults(AppConfig::default()))
        .merge(Toml::file(config_path()))
        .merge(Env::prefixed(&prefix).split("_"))
        .extract()
        .map_err(|e| AppError::Config(e.to_string()))
}
