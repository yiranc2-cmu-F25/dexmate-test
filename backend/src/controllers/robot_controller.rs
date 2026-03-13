use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde_json::Value;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::models::robot::{
    CreateApiKeyRequest, GrantPermissionRequest, RegisterRobotRequest,
    RobotListQuery, UpdateRobotRequest,
};
use crate::services::robot_service;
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

fn map_err(e: &'static str) -> ApiError {
    match e {
        "not_found"      => ApiError::not_found("Resource not found"),
        "forbidden"      => ApiError::forbidden("You do not have permission"),
        "serial_exists"  => ApiError::bad_request("A robot with this serial number already exists"),
        "already_granted"=> ApiError::bad_request("Permission already granted"),
        "invalid_date"   => ApiError::bad_request("Invalid date format, use RFC3339"),
        _                => ApiError::internal(e),
    }
}

// ── Robot CRUD ────────────────────────────────────────────────────────────────

pub async fn get_robots(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<RobotListQuery>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::is_mod_or_admin(uid, &state).await {
        return Err(ApiError::forbidden("Moderator or admin access required"));
    }
    let result = robot_service::list_robots(query, &state).await;
    Ok(Json(serde_json::json!(result)))
}

pub async fn get_robot(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::can_access_robot(uid, id, &state).await {
        return Err(ApiError::forbidden("You do not have access to this robot"));
    }
    let robot = robot_service::get_robot(id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Robot not found"))?;
    Ok(Json(serde_json::json!({ "data": robot })))
}

pub async fn post_robot(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<RegisterRobotRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let robot = robot_service::register_robot(body, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": robot })))
}

pub async fn put_robot(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateRobotRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::is_mod_or_admin(uid, &state).await {
        return Err(ApiError::forbidden("Moderator or admin access required"));
    }
    let robot = robot_service::update_robot(id, body, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Robot not found"))?;
    Ok(Json(serde_json::json!({ "data": robot })))
}

pub async fn delete_robot(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let deleted = robot_service::delete_robot(id, &state).await;
    if !deleted {
        return Err(ApiError::not_found("Robot not found"));
    }
    Ok(Json(serde_json::json!({ "data": { "deleted": true } })))
}

// ── Connection ────────────────────────────────────────────────────────────────

pub async fn post_connect(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::can_access_robot(uid, id, &state).await {
        return Err(ApiError::forbidden("You do not have access to this robot"));
    }
    let robot = robot_service::connect_robot(id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Robot not found"))?;
    Ok(Json(serde_json::json!({ "data": robot })))
}

pub async fn post_disconnect(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::can_access_robot(uid, id, &state).await {
        return Err(ApiError::forbidden("You do not have access to this robot"));
    }
    let robot = robot_service::disconnect_robot(id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Robot not found"))?;
    Ok(Json(serde_json::json!({ "data": robot })))
}

pub async fn get_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::can_access_robot(uid, id, &state).await {
        return Err(ApiError::forbidden("You do not have access to this robot"));
    }
    let status = robot_service::get_status(id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Robot not found"))?;
    Ok(Json(serde_json::json!({ "data": { "status": status } })))
}

// ── API Keys ──────────────────────────────────────────────────────────────────

pub async fn get_keys(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::is_mod_or_admin(uid, &state).await {
        return Err(ApiError::forbidden("Moderator or admin access required"));
    }
    let keys = robot_service::list_keys(id, &state).await;
    Ok(Json(serde_json::json!({ "data": keys })))
}

pub async fn post_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<CreateApiKeyRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let key = robot_service::create_key(id, body, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": key })))
}

pub async fn put_rotate_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(key_id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let key = robot_service::rotate_key(key_id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("API key not found"))?;
    Ok(Json(serde_json::json!({ "data": key })))
}

pub async fn delete_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(key_id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let revoked = robot_service::revoke_key(key_id, &state).await;
    if !revoked {
        return Err(ApiError::not_found("API key not found"));
    }
    Ok(Json(serde_json::json!({ "data": { "revoked": true } })))
}

// ── Permissions ───────────────────────────────────────────────────────────────

pub async fn get_permissions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::is_mod_or_admin(uid, &state).await {
        return Err(ApiError::forbidden("Moderator or admin access required"));
    }
    let perms = robot_service::list_permissions(id, &state).await;
    Ok(Json(serde_json::json!({ "data": perms })))
}

pub async fn post_permission(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<GrantPermissionRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let perm = robot_service::grant_permission(id, body, uid, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": perm })))
}

pub async fn delete_permission(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(perm_id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let removed = robot_service::revoke_permission(perm_id, &state).await;
    if !removed {
        return Err(ApiError::not_found("Permission not found"));
    }
    Ok(Json(serde_json::json!({ "data": { "revoked": true } })))
}

// ── Certificate ───────────────────────────────────────────────────────────────

pub async fn get_certificate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::can_access_robot(uid, id, &state).await {
        return Err(ApiError::forbidden("You do not have access to this robot"));
    }
    let cert = robot_service::get_certificate(id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Certificate not found"))?;
    Ok(Json(serde_json::json!({ "data": cert })))
}

pub async fn post_renew_certificate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !robot_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let cert = robot_service::renew_certificate(id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Robot or certificate not found"))?;
    Ok(Json(serde_json::json!({ "data": cert })))
}
