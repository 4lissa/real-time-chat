use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    BadRequest(String), // 400 : requête mal construite (par ex il manque un champ quand on a rempli ses infos pour signup)
    Unauthorized(String), // 401 : non authentifié
    Forbidden(String), // 403 : authentifié mais pas autorisé à accéder
    NotFound(String), // 404 : ressource introuvable
    Conflict(String), // 409 : conflit (par ex si l'email est déjà utilisé pour signup)
    ValidationError(String), // 422 : données invalides (par ex si pas le bon format d'email ou le mot de passe est trop court)
    InternalError(String), // 500 : erreur serveur
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::BadRequest(msg)      => (StatusCode::BAD_REQUEST, msg),
            AppError::Unauthorized(msg)    => (StatusCode::UNAUTHORIZED, msg),
            AppError::Forbidden(msg)       => (StatusCode::FORBIDDEN, msg),
            AppError::NotFound(msg)        => (StatusCode::NOT_FOUND, msg),
            AppError::Conflict(msg)        => (StatusCode::CONFLICT, msg),
            AppError::ValidationError(msg) => (StatusCode::UNPROCESSABLE_ENTITY, msg),
            AppError::InternalError(msg)   => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };

        let body = Json(json!({
            "error": message
        }));

        (status, body).into_response()
    }
}