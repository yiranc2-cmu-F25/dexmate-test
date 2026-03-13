use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde_json::Value;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::models::admin::{
    AdminUserListQuery, AuditLogQuery, BulkModerationRequest, BulkUpdateSettingsRequest,
    CreateRuleRequest, ModerationQueueQuery, UpdateRuleRequest, UpdateSettingRequest,
    UpdateUserRoleRequest, UpdateUserStatusRequest,
};
use crate::services::admin_service;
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

async fn require_admin(headers: &HeaderMap, state: &AppState) -> Result<Uuid, ApiError> {
    let uid = require_auth_id(headers, &state.jwt_secret)?;
    if !admin_service::is_admin(uid, state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    Ok(uid)
}

fn map_err(e: &'static str) -> ApiError {
    match e {
        "not_found"        => ApiError::not_found("Resource not found"),
        "invalid_role"     => ApiError::bad_request("Role must be admin, moderator, or member"),
        "already_actioned" => ApiError::bad_request("Report has already been resolved or dismissed"),
        _                  => ApiError::internal(e),
    }
}

// ── Users ─────────────────────────────────────────────────────────────────────

pub async fn get_users(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AdminUserListQuery>,
) -> Result<Json<Value>, ApiError> {
    require_admin(&headers, &state).await?;
    let result = admin_service::list_users(query, &state).await;
    Ok(Json(serde_json::json!(result)))
}

pub async fn get_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    require_admin(&headers, &state).await?;
    let user = admin_service::get_user_detail(id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("User not found"))?;
    Ok(Json(serde_json::json!({ "data": user })))
}

pub async fn put_user_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateUserRoleRequest>,
) -> Result<Json<Value>, ApiError> {
    let actor = require_admin(&headers, &state).await?;
    let user = admin_service::update_user_role(id, body, actor, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": user })))
}

pub async fn put_user_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateUserStatusRequest>,
) -> Result<Json<Value>, ApiError> {
    let actor = require_admin(&headers, &state).await?;
    let user = admin_service::update_user_status(id, body, actor, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": user })))
}

// ── Audit log ─────────────────────────────────────────────────────────────────

pub async fn get_audit_log(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AuditLogQuery>,
) -> Result<Json<Value>, ApiError> {
    require_admin(&headers, &state).await?;
    let result = admin_service::list_audit_logs(query, &state).await;
    Ok(Json(serde_json::json!(result)))
}

// ── Moderation queue ──────────────────────────────────────────────────────────

pub async fn get_moderation_queue(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ModerationQueueQuery>,
) -> Result<Json<Value>, ApiError> {
    require_admin(&headers, &state).await?;
    let result = admin_service::list_moderation_queue(query, &state).await;
    Ok(Json(serde_json::json!(result)))
}

pub async fn put_resolve_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let actor = require_admin(&headers, &state).await?;
    let item = admin_service::resolve_report(id, actor, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": item })))
}

pub async fn put_dismiss_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let actor = require_admin(&headers, &state).await?;
    let item = admin_service::dismiss_report(id, actor, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": item })))
}

pub async fn post_bulk_moderate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<BulkModerationRequest>,
) -> Result<Json<Value>, ApiError> {
    let actor = require_admin(&headers, &state).await?;
    let count = admin_service::bulk_moderate(body, actor, &state).await;
    Ok(Json(serde_json::json!({ "data": { "actioned": count } })))
}

// ── Community rules ───────────────────────────────────────────────────────────

pub async fn get_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    require_admin(&headers, &state).await?;
    let rules = admin_service::list_rules(&state).await;
    Ok(Json(serde_json::json!({ "data": rules })))
}

pub async fn post_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateRuleRequest>,
) -> Result<Json<Value>, ApiError> {
    let actor = require_admin(&headers, &state).await?;
    let rule = admin_service::create_rule(body, actor, &state).await;
    Ok(Json(serde_json::json!({ "data": rule })))
}

pub async fn put_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateRuleRequest>,
) -> Result<Json<Value>, ApiError> {
    let actor = require_admin(&headers, &state).await?;
    let rule = admin_service::update_rule(id, body, actor, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Rule not found"))?;
    Ok(Json(serde_json::json!({ "data": rule })))
}

pub async fn delete_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let actor = require_admin(&headers, &state).await?;
    if !admin_service::delete_rule(id, actor, &state).await {
        return Err(ApiError::not_found("Rule not found"));
    }
    Ok(Json(serde_json::json!({ "data": { "deleted": true } })))
}

// ── System settings ───────────────────────────────────────────────────────────

pub async fn get_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    require_admin(&headers, &state).await?;
    let settings = admin_service::list_settings(&state).await;
    Ok(Json(serde_json::json!({ "data": settings })))
}

pub async fn put_setting(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(key): Path<String>,
    Json(body): Json<UpdateSettingRequest>,
) -> Result<Json<Value>, ApiError> {
    let actor = require_admin(&headers, &state).await?;
    let setting = admin_service::update_setting(&key, body, actor, &state).await;
    Ok(Json(serde_json::json!({ "data": setting })))
}

pub async fn put_settings_bulk(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<BulkUpdateSettingsRequest>,
) -> Result<Json<Value>, ApiError> {
    let actor = require_admin(&headers, &state).await?;
    let settings = admin_service::bulk_update_settings(body, actor, &state).await;
    Ok(Json(serde_json::json!({ "data": settings })))
}
