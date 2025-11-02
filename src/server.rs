use crate::config::PresenceData;
use tokio::sync::mpsc;
use warp::Filter;
use tracing::{info, debug};

pub enum PluginEvent {
    Update(PresenceData),
}

pub async fn start_server(tx: mpsc::Sender<PluginEvent>) {
    let tx = warp::any().map(move || tx.clone());

    let update = warp::post()
        .and(warp::path("update"))
        .and(warp::body::json())
        .and(tx)
        .and_then(handle_update);
    
    warp::serve(update)
        .run(([127, 0, 0, 1], 6969))
        .await;
}

async fn handle_update(
    data: PresenceData,
    tx: mpsc::Sender<PluginEvent>,
) -> Result<impl warp::Reply, warp::Rejection> {
    debug!("Received update request: {:?}", data);
    tx.send(PluginEvent::Update(data))
        .await
        .map_err(|_| {
            info!("Failed to send plugin event");
            warp::reject()
        })?;

    info!("Plugin update processed successfully");
    Ok(warp::reply::json(&serde_json::json!({"status": "ok"})))
}
