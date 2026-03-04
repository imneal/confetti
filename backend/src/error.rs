use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    // #[error("Parse error: {0}")]
    // ParseError(String),

    // #[error("Serialize error: {0}")]
    // SerializeError(String),
    
    #[error("Invalid format: {0}")]
    InvalidFormat(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            // AppError::ParseError(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            // AppError::SerializeError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg.clone()),
            AppError::InvalidFormat(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
        };

        let body = Json(json!({
            "success": false,
            "error": message,
        }));

        (status, body).into_response()
    }
}
