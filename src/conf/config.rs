use config::{Config as ConfigLoader, ConfigError, Environment, File};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::sync::OnceLock;

// use crate::api::OpenRouter as OpenRouterConfig;
use crate::conf::soul::DEFAULT_SYSTEM_PROMPT;

// Using OnceLock for a thread-safe global singleton, similar to your 'cfg' var
static CONFIG: OnceLock<Config> = OnceLock::new();

#[derive(Deserialize, Serialize, Clone)]
pub struct Config {
    pub core: CoreConfig,
    pub openrouter: OpenRouterConfig,
    pub registry: RegistryConfig,
    pub log: LogConfig,
    pub integrations: IntegrationsConfig,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct OpenRouterConfig {
    pub api_key: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CoreConfig {
    pub host: String,
    pub tx_port: u16,
    pub rx_port: u16,
}


#[derive(Deserialize, Serialize, Clone)]
pub struct RegistryConfig {
    pub path: String,
    pub api_url: String,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct LogConfig {
    pub level: String,
}

type IntegrationsConfig = HashMap<String, HashMap<String, String>>;

const DEFAULT_CONFIG: &str = r#"
core:
  host: "0.0.0.0"
  tx_port: 11311
  rx_port: 11312
openrouter:
  api_key: ""
registry:
  path: "~/.config/amaros"
  api_url: "https://amaros.vercel.app"
log:
  level: "info"
integrations: {}
"#;




impl Config {
    pub fn load() -> Result<Self, ConfigError> {
        let home_dir = std::env::home_dir().expect("Could not find home directory");
        let config_dir = home_dir.join(".config").join("amaros");

        // Ensure directory exists
        if !config_dir.exists() {
            fs::create_dir_all(&config_dir).expect("Failed to create config directory");
        }

        // Ensure default config file exists
        let config_file_path = config_dir.join("config.yaml");
        if !config_file_path.exists() {
            fs::write(&config_file_path, DEFAULT_CONFIG).expect("Failed to write default config");
        }

        // Ensure soul.md config file exists
        let soul_file_path = config_dir.join("SOUL.md");
        if !soul_file_path.exists() {
            fs::write(&config_file_path, DEFAULT_SYSTEM_PROMPT).expect("Failed to write soul file");
        }

        // Build Configuration
        let s = ConfigLoader::builder()
            // Set defaults
            .set_default("core.host", "0.0.0.0")?
            .set_default("core.tx_port", 11311)?
            .set_default("core.rx_port", 11312)?
            .set_default("log.level", "info")?
            // Read from ~/.config/amaros/config.yaml
            .add_source(File::from(config_file_path).required(false))
            // Read from ./config.yaml (Local overrides)
            .add_source(File::with_name("config").required(false))
            // Environment overrides: AMAROS__CORE__TX_PORT
            .add_source(Environment::with_prefix("AMAROS").separator("__"))
						// This allows AMAROS__INTEGRATIONS__SLACK__TOKEN=123 to map to integrations.slack.token
            .build()?;

        let mut cfg: Config = s.try_deserialize()?;

        // 4. Expand Path
        cfg.registry.path = expand_path(&cfg.registry.path);

        Ok(cfg)
    }

    pub fn get() -> &'static Config {
        CONFIG.get_or_init(|| {
            Self::load().expect("Failed to load config")
        })
    }
}

fn expand_path(p: &str) -> String {
    if p.starts_with('~') {
        if let Some(home_dir) = std::env::home_dir() {
            return p.replacen('~', &home_dir.to_string_lossy(), 1);
        }
    }
    p.to_string()
}