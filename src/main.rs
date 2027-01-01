mod api;
mod domain;
mod engine;
mod og;
mod providers;
mod retrieval;
mod storage;

use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::retrieval::ProfileStore;
use crate::storage::SqliteStore;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "matchfinder=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let db_path = std::env::var("TWINDER_DB_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("data/twinder.db"));

    let db = match SqliteStore::open(&db_path) {
        Ok(sqlite) => {
            tracing::info!("SQLite persistence ready at {}", db_path.display());
            Some(sqlite)
        }
        Err(e) => {
            tracing::warn!("Falling back to in-memory store (SQLite open failed: {e})");
            None
        }
    };

    let store = ProfileStore::new(db);
    let app = api::build_router(store);

    let host: IpAddr = std::env::var("HOST")
        .ok()
        .and_then(|h| h.parse().ok())
        .unwrap_or_else(|| IpAddr::from([127, 0, 0, 1]));
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let addr = SocketAddr::from((host, port));

    tracing::info!("twinder Rust server listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");
    axum::serve(listener, app)
        .await
        .expect("server exited with error");
}
