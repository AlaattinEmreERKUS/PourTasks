mod config;
mod db;
use crate::config::Config;

#[tokio::main]
async fn main() {
    let config = Config::from_env();

    db::connect_db(&config.database_url)
        .await
        .expect("Veritabanı bağlantısı gerçekleştirilemedi.");
}
