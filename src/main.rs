mod config;
mod rpc;
mod server;
mod state;
mod window;

use config::Config;
use rpc::RpcManager;
use state::AppState;
use tokio::sync::mpsc;
use tokio::time::{Duration, interval};
use tracing::{info, error, debug};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::PresenceData;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "proteus=debug,warp=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting Proteus Discord RPC");

    let config = Config::load()?;
    info!("Loaded configuration with {} categories", config.categories.len());

    let mut rpc = RpcManager::new();
    for (name, category) in &config.categories {
        info!("Adding RPC client for category: {}", name);
        rpc.add_client(name.clone(), &category.app_id).await.map_err(|e| {
            error!("Failed to add RPC client for {}: {}", name, e);
            format!("Failed to add RPC client: {}", e)
        })?;
    }

    let mut state = AppState::new(config);

    let (window_tx, mut window_rx) = mpsc::channel(32);
    let (plugin_tx, mut plugin_rx) = mpsc::channel(32);

    // spawn window listener
    tokio::spawn(async move {
        info!("Starting window listener");
        if let Err(e) = window::start_listener(window_tx).await {
            error!("Window listener error: {}", e);
        }
    });

    // 15 second timer (discord rpc rate limit)
    let mut ticker = interval(Duration::from_secs(15));
    let mut pending_update: Option<(String, PresenceData)> = None;

    // http server for plugin updates
    info!("Starting HTTP server on 127.0.0.1:6969");
    let server_future = server::start_server(plugin_tx);

    // main loop
    info!("Entering main event loop");
    tokio::pin!(server_future);
    
    loop {
        tokio::select! {
            _ = &mut server_future => {
                error!("Server unexpectedly stopped");
                return Err("Server stopped unexpectedly".into());
            }
            
            Some(window::WindowEvent::Changed {class, ..}) = window_rx.recv() => {
                debug!("Window changed: {}", class);
                if let Some(change) = state.on_window_change(&class) {
                    match change {
                        state::StateChange::CategoryChanged {ref category, ..} => {
                            info!("Category changed to: {}", category);
                        }
                        state::StateChange::DataUpdated {ref category, ..} => {
                            debug!("Data updated for category: {}", category);
                        }
                    }
                    match change {
                        state::StateChange::CategoryChanged {category, data} |
                        state::StateChange::DataUpdated {category, data} => {
                        pending_update = Some((category, data));
                        }
                    }
                }
            }

            Some(server::PluginEvent::Update(data)) = plugin_rx.recv() => {
                debug!("Received plugin update: {:?}", data);
                if let Some(change) = state.on_plugin_update(data) {
                    match change {
                        state::StateChange::DataUpdated {category, data} => {
                            pending_update = Some((category, data));
                        }
                        _ => {}
                    }
                }
            }

            _ = ticker.tick() => {
                if let Some((category, data)) = pending_update.take() {
                    info!("Updating Discord activity for category: {}", category);
                    if let Err(e) = rpc.set_activity(&category, &data).await {
                        error!("RPC error: {}", e);
                    } else {
                        debug!("Successfully updated Discord activity");
                    }
                    state.mark_sent();
                }
            }
        }
    }
}
