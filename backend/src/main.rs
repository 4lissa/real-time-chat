use dotenvy::dotenv;
use std::sync::Arc;
use crate::ws::WsState;

mod config;
mod dto;
mod errors;
mod handlers;
mod middleware;
mod models;
mod repositories;
mod routes;
mod services;
mod ws;
mod permissions;

pub struct AppState { // l'état global de mon application, chargé une seule fois au démarrage et partagé entre les handlers (en gros sans app state c'est comme si chaque serveur d'un restaurant devait aller chercher les clés de la cuisine et contacter le fournisseur pour accéder aux ingrédients pour chaque commande, alors qu'avec c'est le gérant qui prépare un sac à dos à l'ouverture du restaurant avec les clés de la cusine (= pool) et le code du coffre-fort (= jwt_secret) puis en donne une phtotocopie (= Arc) à tous les serveurs (= handlers) donc ils n'ont pas besoin de contacter le fournisseur à chaque fois)
    pub pool: sqlx:: PgPool, // la connexion à la DB
    pub jwt_secret: String, // la clé secrète pour signer les JWT qui permettra de créer les access tokens
    pub ws: Arc<WsState>, 
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    let config = config::app::AppConfig::from_env();
    let pool = config::db::create_pool(&config.database_url).await;

    println!("Database connected!");

    let state = Arc::new(AppState {
        pool,
        jwt_secret: config.jwt_secret,
        ws: Arc::new(WsState::new()),
    });

    let app  = routes::create_router(state);
    let addr = format!("0.0.0.0:{}", config.port);

    println!("Server running on port {}", config.port);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind port");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}