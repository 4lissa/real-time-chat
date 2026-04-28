use axum::{middleware, routing::{get, post, put, delete}, Router};
use axum::http::Method;
use std::sync::Arc;
use tower_http::cors::{CorsLayer, Any};
use crate::AppState;
use crate::handlers::auth::{signup, login, logout, refresh, me};
use crate::handlers::server::{create_server, list_servers, get_server, update_server, delete_server, create_invitation, join_server, leave_server, list_members, update_member, transfer_ownership, kick_member, ban_member, list_bans, unban_member};
use crate::handlers::channel::{create_channel, list_channels, get_channel, update_channel, delete_channel};
use crate::handlers::message::{send_message, list_messages, update_message, delete_message};
use crate::middleware::auth::require_auth;
use crate::ws::ws_handler;

async fn health() -> &'static str {
    "OK"
}

pub fn create_router(state: Arc<AppState>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin("http://localhost:3000".parse::<axum::http::HeaderValue>().unwrap())
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers(Any);

    let public_routes = Router::new()
        .route("/health", get(health))
        .route("/auth/signup", post(signup))
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/auth/refresh", post(refresh))
        .route("/ws", get(ws_handler));

    let protected_routes = Router::new()
        .route("/me", get(me))
        .route("/servers", get(list_servers).post(create_server))
        .route("/servers/:server_id", get(get_server).put(update_server).delete(delete_server))
        .route("/servers/:server_id/invitations", post(create_invitation))
        .route("/servers/join", post(join_server))
        .route("/servers/:server_id/leave", delete(leave_server))
        .route("/servers/:server_id/members", get(list_members))
        .route("/servers/:server_id/members/:user_id", put(update_member).delete(kick_member))
        .route("/servers/:server_id/members/:user_id/ban", post(ban_member).delete(unban_member))        
        .route("/servers/:server_id/bans", get(list_bans))
        .route("/servers/:server_id/transfer/:user_id", post(transfer_ownership))
        .route("/servers/:server_id/channels", post(create_channel).get(list_channels))
        .route("/channels/:channel_id", get(get_channel).put(update_channel).delete(delete_channel))
        .route("/channels/:channel_id/messages", post(send_message).get(list_messages))
        .route("/messages/:message_id", put(update_message).delete(delete_message))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            require_auth,
        ));

    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .layer(cors)
        .with_state(state)
}