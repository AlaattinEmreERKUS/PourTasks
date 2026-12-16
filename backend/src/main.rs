use std::println;

use dotenvy::var;
use sqlx::{Connection, postgres};

fn main() {
    let database_url = var("DATABASE_URL").unwrap();
    println!("{}", database_url);
    let conn = postgres::PgConnection::connect(&database_url);
}

fn connect_db(database_url: String) {}
