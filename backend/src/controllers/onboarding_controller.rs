use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::models::onboarding::{CreatePhaseRequest, CreateTaskRequest, UpdatePhaseRequest, UpdateTaskRequest};
use crate::services::onboarding_service;
use crate::utils::error::ApiError;
use crate::utils::jwt::{extract_bearer, verify_access_token};

// ── Auth helpers ───────────────────────────────────────────────────────────────

fn require_auth(headers: &HeaderMap, jwt_secret: &str) -> Result<Uuid, ApiError> {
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
    use crate::services::admin_service;
    let uid = require_auth(headers, &state.jwt_secret)?;
    if !admin_service::is_admin(uid, state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    Ok(uid)
}

// ── Splash ─────────────────────────────────────────────────────────────────────

pub async fn get_splash() -> impl IntoResponse {
    Json(onboarding_service::get_splash())
}

// ── Progress ───────────────────────────────────────────────────────────────────

pub async fn get_progress(
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    let uid = require_auth(&headers, &state.jwt_secret)?;
    let dto = onboarding_service::get_progress(uid, &state).await;
    Ok(Json(dto))
}

// ── Start / Skip ────────────────────────────────────────────────────────────────

pub async fn start_onboarding(
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    let uid = require_auth(&headers, &state.jwt_secret)?;
    onboarding_service::start_onboarding(uid, &state).await;
    Ok(Json(serde_json::json!({"ok": true})))
}

pub async fn skip_onboarding(
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    let uid = require_auth(&headers, &state.jwt_secret)?;
    onboarding_service::skip_onboarding(uid, &state).await;
    Ok(Json(serde_json::json!({"ok": true})))
}

// ── Task actions ────────────────────────────────────────────────────────────────

pub async fn complete_task(
    headers: HeaderMap,
    Path(task_id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    let uid = require_auth(&headers, &state.jwt_secret)?;
    if onboarding_service::complete_task(uid, task_id, &state).await {
        Ok((StatusCode::OK, Json(serde_json::json!({"ok": true}))).into_response())
    } else {
        Err(ApiError::not_found("Task not found"))
    }
}

pub async fn skip_task(
    headers: HeaderMap,
    Path(task_id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    let uid = require_auth(&headers, &state.jwt_secret)?;
    if onboarding_service::skip_task(uid, task_id, &state).await {
        Ok((StatusCode::OK, Json(serde_json::json!({"ok": true}))).into_response())
    } else {
        Err(ApiError::not_found("Task not found"))
    }
}

// ── Admin: phases ────────────────────────────────────────────────────────────────

pub async fn list_phases(
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&headers, &state).await?;
    Ok(Json(onboarding_service::list_phases(&state).await))
}

pub async fn create_phase(
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(req): Json<CreatePhaseRequest>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&headers, &state).await?;
    let phase = onboarding_service::create_phase(req, &state).await;
    Ok((StatusCode::CREATED, Json(phase)))
}

pub async fn update_phase(
    headers: HeaderMap,
    Path(phase_id): Path<Uuid>,
    State(state): State<AppState>,
    Json(req): Json<UpdatePhaseRequest>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&headers, &state).await?;
    onboarding_service::update_phase(phase_id, req, &state).await
        .map(|p| Json(p).into_response())
        .ok_or_else(|| ApiError::not_found("Phase not found"))
}

pub async fn delete_phase(
    headers: HeaderMap,
    Path(phase_id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&headers, &state).await?;
    if onboarding_service::delete_phase(phase_id, &state).await {
        Ok(StatusCode::NO_CONTENT.into_response())
    } else {
        Err(ApiError::not_found("Phase not found"))
    }
}

// ── Admin: tasks ─────────────────────────────────────────────────────────────────

pub async fn list_tasks(
    headers: HeaderMap,
    Path(phase_id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&headers, &state).await?;
    onboarding_service::list_tasks(phase_id, &state).await
        .map(|tasks| Json(tasks).into_response())
        .ok_or_else(|| ApiError::not_found("Phase not found"))
}

pub async fn create_task(
    headers: HeaderMap,
    Path(phase_id): Path<Uuid>,
    State(state): State<AppState>,
    Json(req): Json<CreateTaskRequest>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&headers, &state).await?;
    onboarding_service::create_task(phase_id, req, &state).await
        .map(|t| (StatusCode::CREATED, Json(t)).into_response())
        .ok_or_else(|| ApiError::not_found("Phase not found"))
}

pub async fn update_task(
    headers: HeaderMap,
    Path(task_id): Path<Uuid>,
    State(state): State<AppState>,
    Json(req): Json<UpdateTaskRequest>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&headers, &state).await?;
    onboarding_service::update_task(task_id, req, &state).await
        .map(|t| Json(t).into_response())
        .ok_or_else(|| ApiError::not_found("Task not found"))
}

pub async fn delete_task(
    headers: HeaderMap,
    Path(task_id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&headers, &state).await?;
    if onboarding_service::delete_task(task_id, &state).await {
        Ok(StatusCode::NO_CONTENT.into_response())
    } else {
        Err(ApiError::not_found("Task not found"))
    }
}
