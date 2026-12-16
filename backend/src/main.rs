use axum::{Router, extract::State, routing::get};
use dotenvy::var;
use sqlx::{Connection, PgPool, postgres};

#[derive(Clone)]
struct AppState {
    pool: PgPool,
}

async fn health(State(_state): State<AppState>) -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let database_url = var("DATABASE_URL").expect(".env dosyasında DATABASE_URL tanımlı değil.");

    let pool = PgPool::connect(&database_url)
        .await
        .expect("PgPool oluşturulamadı.");

    let state = AppState { pool };

    let app = Router::new()
        .route("/health", get(health))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
