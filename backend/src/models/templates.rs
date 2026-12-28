use serde::{Deserialize, Serialize};

#[derive(Serialize, Debug, sqlx::FromRow)]
pub struct Templates {
    pub id: i64,
    pub name: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct CreateTemplate {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTemplate {
    pub name: Option<String>,
}
