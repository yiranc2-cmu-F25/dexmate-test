use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

pub struct ApiError {
    pub status: StatusCode,
    pub message: String,
}

impl ApiError {
    pub fn internal(msg: impl ToString) -> Self {
        Self { status: StatusCode::INTERNAL_SERVER_ERROR, message: msg.to_string() }
    }
    pub fn unauthorized(msg: impl ToString) -> Self {
        Self { status: StatusCode::UNAUTHORIZED, message: msg.to_string() }
    }
    pub fn bad_request(msg: impl ToString) -> Self {
        Self { status: StatusCode::BAD_REQUEST, message: msg.to_string() }
    }
    pub fn not_found(msg: impl ToString) -> Self {
        Self { status: StatusCode::NOT_FOUND, message: msg.to_string() }
    }
    pub fn forbidden(msg: impl ToString) -> Self {
        Self { status: StatusCode::FORBIDDEN, message: msg.to_string() }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}
