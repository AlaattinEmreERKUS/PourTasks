use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ProjectUser {
    pub id: i32,
    pub user_id: i32,
    pub project_id: i32,
    pub user_role_id: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProjectUser {
    pub user_id: i32,
    pub project_id: i32,
    pub user_role_id: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProjectUser {
    pub user_role_id: Option<i32>,
}
