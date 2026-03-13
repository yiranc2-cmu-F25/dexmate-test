use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde_json::Value;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::models::software::{
    CreatePackageRequest, CreateReviewRequest, CreateVersionRequest, PackageListQuery,
    ReviewListQuery, UpdatePackageRequest, UpdateReviewRequest,
};
use crate::services::software_service;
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

fn optional_auth_id(headers: &HeaderMap, jwt_secret: &str) -> Option<Uuid> {
    let raw = headers.get("Authorization")?.to_str().ok()?;
    let token = extract_bearer(raw).ok()?;
    let claims = verify_access_token(token, jwt_secret).ok()?;
    Uuid::parse_str(&claims.sub).ok()
}

fn map_err(e: &'static str) -> ApiError {
    match e {
        "not_found"       => ApiError::not_found("Resource not found"),
        "forbidden"       => ApiError::forbidden("You do not have permission"),
        "already_reviewed"=> ApiError::bad_request("You have already reviewed this package"),
        "version_exists"  => ApiError::bad_request("This version already exists"),
        "invalid_rating"  => ApiError::bad_request("Rating must be between 1 and 5"),
        _                 => ApiError::internal(e),
    }
}

// ── Package handlers ──────────────────────────────────────────────────────────

pub async fn get_packages(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PackageListQuery>,
) -> Json<Value> {
    let _ = optional_auth_id(&headers, &state.jwt_secret);
    let result = software_service::list_packages(query, &state).await;
    Json(serde_json::json!(result))
}

pub async fn get_featured(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Json<Value> {
    let _ = optional_auth_id(&headers, &state.jwt_secret);
    let result = software_service::get_featured(&state).await;
    Json(serde_json::json!({ "data": result }))
}

pub async fn get_package_by_slug(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let _ = optional_auth_id(&headers, &state.jwt_secret);
    let pkg = software_service::get_package_by_slug(&slug, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Package not found"))?;
    Ok(Json(serde_json::json!({ "data": pkg })))
}

pub async fn get_package(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let _ = optional_auth_id(&headers, &state.jwt_secret);
    let pkg = software_service::get_package_by_id(id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Package not found"))?;
    Ok(Json(serde_json::json!({ "data": pkg })))
}

pub async fn post_package(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreatePackageRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !software_service::is_mod_or_admin(uid, &state).await {
        return Err(ApiError::forbidden("Moderator or admin access required"));
    }
    let pkg = software_service::create_package(body, uid, &state).await;
    Ok(Json(serde_json::json!({ "data": pkg })))
}

pub async fn put_package(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdatePackageRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !software_service::is_mod_or_admin(uid, &state).await {
        return Err(ApiError::forbidden("Moderator or admin access required"));
    }
    let pkg = software_service::update_package(id, body, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Package not found"))?;
    Ok(Json(serde_json::json!({ "data": pkg })))
}

pub async fn delete_package(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !software_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let deleted = software_service::delete_package(id, &state).await;
    if !deleted {
        return Err(ApiError::not_found("Package not found"));
    }
    Ok(Json(serde_json::json!({ "data": { "deleted": true } })))
}

pub async fn post_feature(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !software_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let ok = software_service::feature_package(id, &state).await;
    if !ok {
        return Err(ApiError::not_found("Package not found"));
    }
    Ok(Json(serde_json::json!({ "data": { "featured": true } })))
}

pub async fn delete_feature(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !software_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let ok = software_service::unfeature_package(id, &state).await;
    if !ok {
        return Err(ApiError::not_found("Package not found"));
    }
    Ok(Json(serde_json::json!({ "data": { "featured": false } })))
}

// ── Version handlers ──────────────────────────────────────────────────────────

pub async fn get_versions(
    State(state): State<AppState>,
    _headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Json<Value> {
    let versions = software_service::list_versions(id, &state).await;
    Json(serde_json::json!({ "data": versions }))
}

pub async fn get_version(
    State(state): State<AppState>,
    _headers: HeaderMap,
    Path((package_id, version)): Path<(Uuid, String)>,
) -> Result<Json<Value>, ApiError> {
    let ver = software_service::get_version_by_semver(package_id, &version, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Version not found"))?;
    Ok(Json(serde_json::json!({ "data": ver })))
}

pub async fn post_version(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<CreateVersionRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !software_service::is_mod_or_admin(uid, &state).await {
        return Err(ApiError::forbidden("Moderator or admin access required"));
    }
    let ver = software_service::create_version(id, body, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": ver })))
}

pub async fn post_download(
    State(state): State<AppState>,
    _headers: HeaderMap,
    Path((package_id, version, platform)): Path<(Uuid, String, String)>,
) -> Result<Json<Value>, ApiError> {
    let info = software_service::track_download(package_id, &version, &platform, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Version or platform not found"))?;
    Ok(Json(serde_json::json!({ "data": info })))
}

// ── Review handlers ───────────────────────────────────────────────────────────

pub async fn get_reviews(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<ReviewListQuery>,
) -> Json<Value> {
    let _ = optional_auth_id(&headers, &state.jwt_secret);
    let result = software_service::list_reviews(id, query, &state).await;
    Json(serde_json::json!(result))
}

pub async fn post_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<CreateReviewRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let review = software_service::create_review(id, body, uid, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": review })))
}

pub async fn put_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateReviewRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let review = software_service::update_review(id, body, uid, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": review })))
}

pub async fn delete_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let admin = software_service::is_admin(uid, &state).await;
    software_service::delete_review(id, uid, admin, &state)
        .await
        .map_err(map_err)?;
    Ok(Json(serde_json::json!({ "data": { "deleted": true } })))
}
