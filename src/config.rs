use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use tracing::{info, warn, error};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub categories: HashMap<String, Category>,
    pub default_category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub name: String,
    pub app_id: String,
    pub windows: Vec<String>,
    #[serde(default)]
    pub defaults: PresenceData,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct PresenceData {
    pub details: Option<String>,
    pub state: Option<String>,
    pub large_image_key: Option<String>,
    pub large_image_text: Option<String>,
    pub small_image_key: Option<String>,
    pub small_image_text: Option<String>,
    #[serde(default, skip_serializing)]
    pub sticky: bool,
}

impl Config {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let path = Self::config_path()?;

        if !path.exists() {
            info!("Config file not found, creating default config at {:?}", path);
            // create default config
            let default = Self::default_config();
            default.save()?;
            return Ok(default);
        }

        info!("Loading config from {:?}", path);
        let contents = fs::read_to_string(path)?;
        let mut config: Config = toml::from_str(&contents)?;
        
        // validate that default_category exists in categories
        if !config.categories.contains_key(&config.default_category) {
            warn!("default_category '{}' not found in categories", config.default_category);
            
            // try to use the first category as default
            if let Some(first_category) = config.categories.keys().next() {
                warn!("Using '{}' as default category instead", first_category);
                config.default_category = first_category.clone();
            } else {
                error!("No categories defined in config");
                return Err("No categories defined in config".into());
            }
        }
        
        Ok(config)
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let path = Self::config_path()?;

        // create parent dir if it doesnt exist
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let toml = toml::to_string_pretty(self)?;
        fs::write(path, toml)?;
        Ok(())
    }

    fn config_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
        let home = std::env::var("HOME")?;
        Ok(PathBuf::from(home).join(".config/proteus/config.toml"))
    }

    fn default_config() -> Self {
        let mut categories = HashMap::new();
        
        // add a default "Chilling" category
        categories.insert(
            "Chilling".to_string(),
            Category {
                name: "Chilling".to_string(),
                app_id: "1234567890".to_string(), // user needs to replace with actual Discord app ID
                windows: vec![],
                defaults: PresenceData {
                    details: Some("Relaxing".to_string()),
                    state: None,
                    large_image_key: None,
                    large_image_text: None,
                    small_image_key: None,
                    small_image_text: None,
                    sticky: false,
                },
            },
        );
        
        Self {
            categories,
            default_category: "Chilling".to_string(),
        }
    }
}
