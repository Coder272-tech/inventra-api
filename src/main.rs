use axum::{
    routing::{get, post},
    Router,
    extract::Extension,
};
use dotenvy::dotenv;
use sqlx::PgPool;
use std::{env, net::SocketAddr};
use tower_cookies::CookieManagerLayer;

mod routes;
mod models;

use routes::auth::{login, me};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. Load environment variables
    dotenv().ok();

    // 2. Connect to PostgreSQL
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");
    let pool = PgPool::connect(&database_url).await?;

    println!("Connected to PostgreSQL successfully!");

    // 3. Build Axum router
    let app = Router::new()
        .route("/api/login", post(login))
        .route("/api/me", get(me))
        .layer(Extension(pool))
        .layer(CookieManagerLayer::new());

    // 4. Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("Inventra API listening on http://{}", addr);

    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await?;

    Ok(())
}
