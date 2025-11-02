use hyprland::event_listener::AsyncEventListener as EventListener;
use tokio::sync::mpsc;
use tracing::{info, debug};

pub enum WindowEvent {
    Changed { class: String, title: String },
}

pub async fn start_listener(tx: mpsc::Sender<WindowEvent>) -> hyprland::Result<()> {
    info!("Initializing Hyprland event listener");
    let mut listener = EventListener::new();

    listener.add_active_window_changed_handler(move |window| {
        let tx = tx.clone();
        Box::pin(async move {
            if let Some(w) = window {
                debug!("Active window changed: {} - {}", w.class, w.title);
                let _ = tx
                    .send(WindowEvent::Changed {
                        class: w.class,
                        title: w.title,
                    })
                    .await;
            }
        })
    });

    info!("Starting Hyprland event listener");
    listener.start_listener_async().await
}
