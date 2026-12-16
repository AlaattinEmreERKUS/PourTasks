use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Project {
    pub id: i32,
    pub name: Option<String>,
    pub template_id: Option<i32>,
    pub organization_id: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProject {
    pub name: String,
    pub template_id: Option<i32>,
    pub organization_id: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProject {
    pub name: Option<String>,
    pub template_id: Option<i32>,
}
