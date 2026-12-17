use dotenvy::var;

pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            database_url: required("DATABASE_URL"),
            jwt_secret: required("JWT_SECRET"),
        }
    }
}

fn required(name: &str) -> String {
    var(name).unwrap_or_else(|_| panic!("{} is required", name))
}
