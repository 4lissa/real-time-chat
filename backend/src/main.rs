use axum::Router;
use dotenvy::dotenv;

mod config;
mod dto;
mod handlers;
mod middleware;
mod models;
mod repositories;
mod services;
mod ws;
mod errors;

#[tokio::main]
async fn main() {

    dotenv().ok();

    let config = config::app::AppConfig::from_env();

    let pool = config::db::create_pool(&config.database_url).await;

    println!("Database connected!");

    let app = Router::new();

    let addr = format!("0.0.0.0:{}", config.port);
    println!("Server running on port {}", config.port);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind port");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}