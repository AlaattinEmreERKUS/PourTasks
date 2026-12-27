use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ProjectUser {
    pub id: i64,
    pub user_id: i64,
    pub project_id: i64,
    pub user_role_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProjectUser {
    pub user_id: i64,
    pub project_id: i64,
    pub user_role_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProjectUser {
    pub user_role_id: Option<i64>,
}
