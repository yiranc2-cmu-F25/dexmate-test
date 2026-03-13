use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::models::wiki::{
    CreatePageRequest, PageListQuery, ReorderChildrenRequest, UpdatePageRequest, WikiSearchQuery,
};
use crate::services::wiki_service;
use crate::utils::error::ApiError;
use crate::utils::jwt::{extract_bearer, verify_access_token};

// ── Auth helpers ──────────────────────────────────────────────────────────────

fn require_auth_id(headers: &HeaderMap, jwt_secret: &str) -> Result<Uuid, ApiError> {
    let raw = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| ApiError::unauthorized("Missing Authorization header"))?;
    let token = extract_bearer(raw).map_err(|e| ApiError::unauthorized(e.to_string()))?;
    let claims = verify_access_token(token, jwt_secret).map_err(|e| ApiError::unauthorized(e.to_string()))?;
    Uuid::parse_str(&claims.sub).map_err(|_| ApiError::unauthorized("Invalid user ID in token"))
}

fn optional_auth_id(headers: &HeaderMap, jwt_secret: &str) -> Option<Uuid> {
    let raw = headers.get("Authorization")?.to_str().ok()?;
    let token = extract_bearer(raw).ok()?;
    let claims = verify_access_token(token, jwt_secret).ok()?;
    Uuid::parse_str(&claims.sub).ok()
}

fn map_err(e: &'static str) -> ApiError {
    match e {
        "not_found"      => ApiError::not_found("Page not found"),
        "slug_conflict"  => ApiError::bad_request("A page with this slug already exists"),
        "forbidden"      => ApiError::forbidden("You do not have permission"),
        _                => ApiError::internal(e),
    }
}

// ── Page handlers ─────────────────────────────────────────────────────────────

/// GET /api/wiki/pages
pub async fn get_pages(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<PageListQuery>,
) -> Json<serde_json::Value> {
    let viewer_id = optional_auth_id(&headers, &state.jwt_secret);
    let page = q.page.unwrap_or(1);
    let per_page = q.per_page.unwrap_or(20);
    let result = wiki_service::list_pages(
        q.parent_id,
        q.status.as_deref(),
        page,
        per_page,
        viewer_id,
        &state,
    ).await;
    Json(serde_json::json!(result))
}

/// GET /api/wiki/pages/tree
pub async fn get_tree(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Json<serde_json::Value> {
    let viewer_id = optional_auth_id(&headers, &state.jwt_secret);
    let tree = wiki_service::get_tree(viewer_id, &state).await;
    Json(serde_json::json!({ "data": tree }))
}

/// GET /api/wiki/pages/search
pub async fn search_pages(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<WikiSearchQuery>,
) -> Json<serde_json::Value> {
    let viewer_id = optional_auth_id(&headers, &state.jwt_secret);
    let query_str = q.q.unwrap_or_default();
    if query_str.trim().is_empty() {
        return Json(serde_json::json!({ "data": [], "total": 0, "page": 1, "per_page": 20 }));
    }
    let result = wiki_service::search_pages(
        &query_str,
        q.page.unwrap_or(1),
        q.per_page.unwrap_or(20),
        viewer_id,
        &state,
    ).await;
    Json(serde_json::json!(result))
}

/// GET /api/wiki/pages/slug/:slug
pub async fn get_page_by_slug(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let viewer_id = optional_auth_id(&headers, &state.jwt_secret);
    let page = wiki_service::get_page_by_slug(&slug, viewer_id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Page not found"))?;
    Ok(Json(serde_json::json!({ "data": page })))
}

/// GET /api/wiki/pages/:id
pub async fn get_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let viewer_id = optional_auth_id(&headers, &state.jwt_secret);
    let page = wiki_service::get_page_by_id(id, viewer_id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Page not found"))?;
    Ok(Json(serde_json::json!({ "data": page })))
}

/// POST /api/wiki/pages
pub async fn post_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreatePageRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !wiki_service::is_dexmate_user(uid, &state).await {
        return Err(ApiError::forbidden("Only @dexmate.ai users can create wiki pages"));
    }
    let page = wiki_service::create_page(
        body.parent_id,
        body.title,
        body.slug,
        body.content,
        body.change_summary,
        uid,
        &state,
    ).await.map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": page })))
}

/// PUT /api/wiki/pages/:id
pub async fn put_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdatePageRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !wiki_service::is_dexmate_user(uid, &state).await {
        return Err(ApiError::forbidden("Only @dexmate.ai users can edit wiki pages"));
    }
    let page = wiki_service::update_page(
        id,
        body.title,
        body.content,
        body.parent_id,
        body.change_summary,
        uid,
        &state,
    ).await.map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": page })))
}

/// DELETE /api/wiki/pages/:id
pub async fn delete_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !wiki_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Only admins can delete wiki pages"));
    }
    if !wiki_service::delete_page(id, &state).await {
        return Err(ApiError::not_found("Page not found"));
    }
    Ok(Json(serde_json::json!({ "message": "Page deleted" })))
}

/// POST /api/wiki/pages/:id/publish
pub async fn post_publish(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !wiki_service::is_dexmate_user(uid, &state).await {
        return Err(ApiError::forbidden("Only @dexmate.ai users can publish wiki pages"));
    }
    let page = wiki_service::publish_page(id, &state).await.map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": page })))
}

/// POST /api/wiki/pages/:id/unpublish
pub async fn post_unpublish(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !wiki_service::is_dexmate_user(uid, &state).await {
        return Err(ApiError::forbidden("Only @dexmate.ai users can unpublish wiki pages"));
    }
    let page = wiki_service::unpublish_page(id, &state).await.map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": page })))
}

/// GET /api/wiki/pages/:id/children
pub async fn get_children(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Json<serde_json::Value> {
    let viewer_id = optional_auth_id(&headers, &state.jwt_secret);
    let children = wiki_service::get_children(id, viewer_id, &state).await;
    Json(serde_json::json!({ "data": children }))
}

/// POST /api/wiki/pages/:id/reorder
pub async fn post_reorder(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<ReorderChildrenRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !wiki_service::is_dexmate_user(uid, &state).await {
        return Err(ApiError::forbidden("Only @dexmate.ai users can reorder wiki pages"));
    }
    let children = wiki_service::reorder_children(id, body.page_ids, &state).await;
    Ok(Json(serde_json::json!({ "data": children })))
}

// ── Version handlers ──────────────────────────────────────────────────────────

/// GET /api/wiki/pages/:id/versions
pub async fn get_versions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !wiki_service::is_dexmate_user(uid, &state).await {
        return Err(ApiError::forbidden("Only @dexmate.ai users can view version history"));
    }
    let versions = wiki_service::list_versions(id, &state).await;
    Ok(Json(serde_json::json!({ "data": versions })))
}

/// GET /api/wiki/pages/:id/versions/:version_num
pub async fn get_version(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, version_num)): Path<(Uuid, u32)>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !wiki_service::is_dexmate_user(uid, &state).await {
        return Err(ApiError::forbidden("Only @dexmate.ai users can view version history"));
    }
    let version = wiki_service::get_version(id, version_num, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Version not found"))?;
    Ok(Json(serde_json::json!({ "data": version })))
}
