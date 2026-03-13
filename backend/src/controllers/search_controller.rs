use axum::{
    extract::{Query, State},
    Json,
};
use serde_json::Value;

use crate::app_state::AppState;
use crate::models::search::{GlobalSearchQuery, UserSearchQuery};
use crate::services::search_service;
use crate::utils::error::ApiError;

pub async fn get_search(
    State(state): State<AppState>,
    Query(query): Query<GlobalSearchQuery>,
) -> Result<Json<Value>, ApiError> {
    if query.q.trim().is_empty() {
        return Err(ApiError::bad_request("Query parameter `q` is required"));
    }
    let result = search_service::global_search(query, &state).await;
    Ok(Json(serde_json::json!({ "data": result })))
}

pub async fn get_search_users(
    State(state): State<AppState>,
    Query(query): Query<UserSearchQuery>,
) -> Result<Json<Value>, ApiError> {
    if query.q.trim().is_empty() {
        return Err(ApiError::bad_request("Query parameter `q` is required"));
    }
    let results = search_service::search_users(query, &state).await;
    Ok(Json(serde_json::json!({ "data": results })))
}
