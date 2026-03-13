use axum::{
    extract::{Query, State},
    http::HeaderMap,
    Json,
};
use serde_json::Value;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::models::dashboard::FeedQuery;
use crate::services::{admin_service, dashboard_service};
use crate::utils::error::ApiError;
use crate::utils::jwt::{extract_bearer, verify_access_token};

// ── Auth helpers ──────────────────────────────────────────────────────────────

fn require_auth_id(headers: &HeaderMap, jwt_secret: &str) -> Result<Uuid, ApiError> {
    let raw = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| ApiError::unauthorized("Missing Authorization header"))?;
    let token = extract_bearer(raw).map_err(|e| ApiError::unauthorized(e.to_string()))?;
    let claims = verify_access_token(token, jwt_secret)
        .map_err(|e| ApiError::unauthorized(e.to_string()))?;
    Uuid::parse_str(&claims.sub).map_err(|_| ApiError::unauthorized("Invalid user ID in token"))
}

// ── Handlers ──────────────────────────────────────────────────────────────────

/// `GET /api/dashboard/summary` — public, no auth required
pub async fn get_summary(State(state): State<AppState>) -> Json<Value> {
    let summary = dashboard_service::get_public_summary(&state).await;
    Json(serde_json::json!({ "data": summary }))
}

/// `GET /api/dashboard/me` — authenticated user's personal stats
pub async fn get_me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let stats = dashboard_service::get_personal_stats(uid, &state).await;
    Ok(Json(serde_json::json!({ "data": stats })))
}

/// `GET /api/dashboard/feed?limit=20` — authenticated, curated activity feed
pub async fn get_feed(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FeedQuery>,
) -> Result<Json<Value>, ApiError> {
    require_auth_id(&headers, &state.jwt_secret)?;
    let feed = dashboard_service::get_activity_feed(query, &state).await;
    Ok(Json(serde_json::json!({ "data": feed })))
}

/// `GET /api/dashboard/system` — admin only, platform-wide stats
pub async fn get_system(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !admin_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let stats = dashboard_service::get_system_stats(&state).await;
    Ok(Json(serde_json::json!({ "data": stats })))
}
