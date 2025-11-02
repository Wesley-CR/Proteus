use crate::config::{Config, PresenceData};
use std::time::Instant;
use tracing::{debug, warn, info};

pub struct AppState {
    config: Config,
    current_category: String,
    plugin_data: Option<PresenceData>,
    plugin_category: Option<String>, // Track which category the plugin data came from
    last_sent: Instant,
}

impl AppState {
    pub fn new(config: Config) -> Self {
        let default_cat = config.default_category.clone();
        Self {
            config,
            current_category: default_cat,
            plugin_data: None,
            plugin_category: None,
            last_sent: Instant::now(),
        }
    }

    pub fn on_window_change(&mut self, window_class: &str) -> Option<StateChange> {
        let new_category = self.lookup_category(window_class);

        // check if plugin data is sticky
        if let Some(plugin) = &self.plugin_data {
            if plugin.sticky {
                info!("Plugin data is sticky, ignoring window change to '{}'", window_class);
                // update current_category for tracking but don't change presence
                self.current_category = new_category;
                return None;
            }
        }

        if new_category != self.current_category {
            self.current_category = new_category.clone();
            self.plugin_data = None;
            self.plugin_category = None;

            return Some(StateChange::CategoryChanged {
                category: new_category,
                data: self.compute_presence(),
            });
        }

        None
    }

    pub fn on_plugin_update(&mut self, data: PresenceData) -> Option<StateChange> {
        // if data is empty (all fields None and not sticky), clear plugin data
        if data.details.is_none() 
            && data.state.is_none() 
            && data.large_image_key.is_none() 
            && data.large_image_text.is_none() 
            && data.small_image_key.is_none() 
            && data.small_image_text.is_none() 
            && !data.sticky 
        {
            info!("Clearing plugin data");
            self.plugin_data = None;
            self.plugin_category = None;
            
            return Some(StateChange::DataUpdated {
                category: self.current_category.clone(),
                data: self.compute_presence(),
            });
        }

        if data.sticky {
            info!("Received sticky plugin data");
        }
        
        self.plugin_data = Some(data);
        self.plugin_category = Some(self.current_category.clone());

        Some(StateChange::DataUpdated {
            category: self.current_category.clone(),
            data: self.compute_presence(),
        })
    }

    fn compute_presence(&self) -> PresenceData {
        // if we have sticky plugin data, use the category it came from
        let category_name = if let Some(plugin) = &self.plugin_data {
            if plugin.sticky {
                self.plugin_category.as_ref().unwrap_or(&self.current_category)
            } else {
                &self.current_category
            }
        } else {
            &self.current_category
        };
        
        let category = match self.config.categories.get(category_name) {
            Some(cat) => cat,
            None => {
                warn!("Category '{}' not found in config, using default", category_name);
                // return empty presence data if category not found
                return PresenceData::default();
            }
        };
        let mut presence = category.defaults.clone();
        debug!("Computing presence for category: {}", category_name);

        // overlay plugin_data if present
        if let Some(plugin) = &self.plugin_data {
            if plugin.details.is_some() {
                presence.details = plugin.details.clone();
            }

            if plugin.state.is_some() {
                presence.state = plugin.state.clone();
            }

            if plugin.large_image_key.is_some() {
                presence.large_image_key = plugin.large_image_key.clone();
            }

            if plugin.large_image_text.is_some() {
                presence.large_image_text = plugin.large_image_text.clone();
            }

            if plugin.small_image_key.is_some() {
                presence.small_image_key = plugin.small_image_key.clone();
            }

            if plugin.small_image_text.is_some() {
                presence.small_image_text = plugin.small_image_text.clone();
            }
        }

        presence
    }

    fn lookup_category(&self, window_class: &str) -> String {
        for (name, category) in &self.config.categories {
            if category.windows.contains(&window_class.to_string()) {
                return name.clone();
            }
        }
        self.config.default_category.clone()
    }

    pub fn should_send_update(&self) -> bool {
        self.last_sent.elapsed().as_secs() >= 15
    }

    pub fn mark_sent(&mut self) {
        self.last_sent = Instant::now();
    }
}

pub enum StateChange {
    CategoryChanged {
        category: String,
        data: PresenceData,
    },
    DataUpdated {
        category: String,
        data: PresenceData,
    },
}
