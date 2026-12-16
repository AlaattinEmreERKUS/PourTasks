use serde::{Deserialize, Serialize};

#[derive(Serialize, Debug, sqlx::FromRow)]
pub struct Template {
    pub id: i32,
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
