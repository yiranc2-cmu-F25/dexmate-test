use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde_json::Value;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::models::group::{
    CreateGroupRequest, GroupListQuery, InviteByEmailRequest, InviteByUserRequest,
    UpdateGroupRequest, UpdateMemberRoleRequest,
};
use crate::services::group_service;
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
        "not_found"       => ApiError::not_found("Resource not found"),
        "user_not_found"  => ApiError::not_found("User not found"),
        "forbidden"       => ApiError::forbidden("You do not have permission"),
        "name_taken"      => ApiError::bad_request("A group with this name already exists"),
        "already_member"  => ApiError::bad_request("User is already a member of this group"),
        "already_invited" => ApiError::bad_request("User already has a pending invitation"),
        "already_accepted"=> ApiError::bad_request("Invitation has already been accepted"),
        "already_declined"=> ApiError::bad_request("Invitation has already been declined"),
        "expired"         => ApiError::bad_request("Invitation has expired"),
        "invalid_date"    => ApiError::bad_request("Invalid date format, use RFC3339"),
        _                 => ApiError::internal(e),
    }
}

// ── Groups ────────────────────────────────────────────────────────────────────

pub async fn get_groups(
    State(state): State<AppState>,
    Query(query): Query<GroupListQuery>,
) -> Json<Value> {
    let result = group_service::list_groups(query, &state).await;
    Json(serde_json::json!(result))
}

pub async fn get_group(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let group = group_service::get_group(id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Group not found"))?;
    Ok(Json(serde_json::json!({ "data": group })))
}

pub async fn post_group(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateGroupRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let group = group_service::create_group(body, uid, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": group })))
}

pub async fn put_group(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateGroupRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !group_service::is_group_admin(uid, id, &state).await {
        return Err(ApiError::forbidden("Group admin access required"));
    }
    let group = group_service::update_group(id, body, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Group not found"))?;
    Ok(Json(serde_json::json!({ "data": group })))
}

pub async fn delete_group(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !group_service::is_group_admin(uid, id, &state).await {
        return Err(ApiError::forbidden("Group admin access required"));
    }
    let deleted = group_service::delete_group(id, &state).await;
    if !deleted {
        return Err(ApiError::not_found("Group not found"));
    }
    Ok(Json(serde_json::json!({ "data": { "deleted": true } })))
}

// ── Members ───────────────────────────────────────────────────────────────────

pub async fn get_members(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    // verify group exists
    group_service::get_group(id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Group not found"))?;
    let members = group_service::list_members(id, &state).await;
    Ok(Json(serde_json::json!({ "data": members })))
}

pub async fn put_member_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((group_id, user_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdateMemberRoleRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !group_service::is_group_admin(uid, group_id, &state).await {
        return Err(ApiError::forbidden("Group admin access required"));
    }
    let member = group_service::update_member_role(group_id, user_id, body, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": member })))
}

pub async fn delete_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((group_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    // group admin can remove anyone; members can remove themselves
    let is_self = uid == user_id;
    if !is_self && !group_service::is_group_admin(uid, group_id, &state).await {
        return Err(ApiError::forbidden("Group admin access required"));
    }
    group_service::remove_member(group_id, user_id, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": { "removed": true } })))
}

// ── Invitations ───────────────────────────────────────────────────────────────

pub async fn get_invitations(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !group_service::is_group_admin(uid, id, &state).await {
        return Err(ApiError::forbidden("Group admin access required"));
    }
    let invitations = group_service::list_invitations(id, &state).await;
    Ok(Json(serde_json::json!({ "data": invitations })))
}

pub async fn post_invite_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<InviteByUserRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !group_service::is_group_admin(uid, id, &state).await {
        return Err(ApiError::forbidden("Group admin access required"));
    }
    let inv = group_service::invite_by_user(id, body, uid, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": inv })))
}

pub async fn post_invite_email(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<InviteByEmailRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !group_service::is_group_admin(uid, id, &state).await {
        return Err(ApiError::forbidden("Group admin access required"));
    }
    let inv = group_service::invite_by_email(id, body, uid, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": inv })))
}

pub async fn get_invitation_by_token(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let inv = group_service::get_invitation_by_token(&token, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Invitation not found"))?;
    Ok(Json(serde_json::json!({ "data": inv })))
}

pub async fn post_accept_invitation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let group = group_service::accept_invitation(&token, uid, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": group })))
}

pub async fn post_decline_invitation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let inv = group_service::decline_invitation(&token, uid, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": inv })))
}

pub async fn delete_invitation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;

    // look up the invitation to check group admin rights
    let inv = group_service::get_invitation_by_token(&token, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Invitation not found"))?;
    let group_id = Uuid::parse_str(&inv.group_id)
        .map_err(|_| ApiError::internal("bad group id"))?;

    if !group_service::is_group_admin(uid, group_id, &state).await {
        return Err(ApiError::forbidden("Group admin access required"));
    }

    group_service::cancel_invitation(&token, &state).await;
    Ok(Json(serde_json::json!({ "data": { "cancelled": true } })))
}
