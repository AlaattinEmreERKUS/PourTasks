use sqlx::PgPool;

pub async fn connect_db(url: &str) -> Result<PgPool, sqlx::Error> {
    let pool = PgPool::connect(url).await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}
