use serde::{Deserialize, Serialize};
use time::PrimitiveDateTime;

#[derive(Serialize, Debug, sqlx::FromRow)]
pub struct UserRole {
    pub id: i64,
    pub name: Option<String>,
    pub detail: Option<String>,
    pub created_at: Option<PrimitiveDateTime>,
    pub creator_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateUserRole {
    pub name: String,
    pub detail: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUserRole {
    pub name: Option<String>,
    pub detail: Option<String>,
}
