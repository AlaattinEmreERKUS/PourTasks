mod config;
mod db;
mod models;
use crate::config::Config;
use axum::{Router, extract::State, routing::get};
use sqlx::PgPool;

#[derive(Clone)]
struct AppState {
    pool: PgPool,
}

async fn health(State(_state): State<AppState>) -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    let config = Config::from_env();

    let pool = db::connect_db(&config.database_url)
        .await
        .expect("Veritabanı bağlantısı gerçekleştirilemedi.");

    let state = AppState { pool };

    let app = Router::new()
        .route("/health", get(health))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("3000 portuna bağlanılamadı.");

    axum::serve(listener, app).await.expect("Sunucu durdu.");
}
