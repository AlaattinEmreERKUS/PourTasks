use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Organizations {
    pub id: i64,
    pub name: String,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Deserialize)]
pub struct CreateOrganization {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateOrganization {
    pub name: String,
}
