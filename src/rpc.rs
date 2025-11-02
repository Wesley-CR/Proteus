use crate::config::PresenceData;
use std::collections::HashMap;
use yet_another_discord_rpc::DiscordRpc as DiscordClient;
use tracing::{info, debug};

pub struct RpcManager {
    clients: HashMap<String, DiscordClient>,
    active_category: Option<String>,
}

impl RpcManager {
    pub fn new() -> Self {
        Self {
            clients: HashMap::new(),
            active_category: None,
        }
    }

    pub async fn add_client(
        &mut self,
        category: String,
        app_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        debug!("Creating Discord RPC client for category '{}' with app_id '{}'", category, app_id);
        let client = DiscordClient::new(app_id).await?;
        info!("Successfully added RPC client for category '{}'", category);
        self.clients.insert(category, client);

        Ok(())
    }

    pub async fn set_activity(
        &mut self,
        category: &str,
        data: &PresenceData,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let is_same_category = self.active_category.as_ref() == Some(&category.to_string());
        
        // if switching categories, stop the old one first
        if !is_same_category {
            if let Some(old_cat) = &self.active_category {
                if let Some(old_client) = self.clients.get_mut(old_cat) {
                    info!("Stopping activity for old category: {}", old_cat);
                    old_client.stop_activity().await?;
                }
            }
        }
        
        if let Some(client) = self.clients.get_mut(category) {
            let activity = serde_json::to_value(data).unwrap();
            
            if is_same_category {
                // update existing activity
                debug!("Updating activity for category '{}': {:?}", category, data);
                client.set_activity(activity).await?;
                info!("Activity updated for category: {}", category);
            } else {
                // start new activity
                debug!("Starting activity for category '{}': {:?}", category, data);
                client.start_activity(Some(activity)).await?;
                self.active_category = Some(category.to_string());
                info!("Activity started for category: {}", category);
            }
        }

        Ok(())
    }
}
