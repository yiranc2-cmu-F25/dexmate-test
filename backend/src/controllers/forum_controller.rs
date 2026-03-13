use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::models::forum::{
    AddReactionRequest, CategoryDto, CreateCategoryRequest, CreateReplyRequest, CreateReportRequest,
    CreateTagRequest, CreateTopicRequest, PaginatedResponse, PaginationQuery, ReactionTarget,
    ReorderCategoriesRequest, ReplyDto, ReportListQuery, TagSearchQuery, TopicListQuery,
    TopicSummaryDto, UpdateCategoryRequest, UpdateReplyRequest, UpdateTopicRequest,
};
use crate::services::forum_service;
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

fn map_service_err(e: &'static str) -> ApiError {
    match e {
        "not_found" | "topic_not_found" => ApiError::not_found("Resource not found"),
        "forbidden" => ApiError::forbidden("You do not have permission"),
        "locked"    => ApiError::bad_request("Topic is locked"),
        _           => ApiError::internal(e),
    }
}

// ── Category handlers ─────────────────────────────────────────────────────────

pub async fn get_categories(State(state): State<AppState>) -> Json<serde_json::Value> {
    let cats = forum_service::list_categories(&state).await;
    Json(serde_json::json!({ "data": cats }))
}

pub async fn post_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateCategoryRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !forum_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let cat = forum_service::create_category(body.name, body.color, body.icon, &state).await;
    Ok(Json(serde_json::json!({ "data": cat })))
}

pub async fn put_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateCategoryRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !forum_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let cat: CategoryDto = forum_service::update_category(id, body.name, body.color, body.icon, body.display_order, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Category not found"))?;
    Ok(Json(serde_json::json!({ "data": cat })))
}

pub async fn delete_category(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !forum_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    if !forum_service::delete_category(id, &state).await {
        return Err(ApiError::not_found("Category not found"));
    }
    Ok(Json(serde_json::json!({ "message": "Category deleted" })))
}

pub async fn post_reorder_categories(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ReorderCategoriesRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !forum_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let cats = forum_service::reorder_categories(body.category_ids, &state).await;
    Ok(Json(serde_json::json!({ "data": cats })))
}

// ── Topic handlers ────────────────────────────────────────────────────────────

pub async fn get_topics(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<TopicListQuery>,
) -> Json<PaginatedResponse<TopicSummaryDto>> {
    let viewer_id = optional_auth_id(&headers, &state.jwt_secret);
    Json(forum_service::list_topics(query, viewer_id, &state).await)
}

pub async fn post_topic(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateTopicRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let topic = forum_service::create_topic(
        body.category_id, body.title, body.content, body.tag_ids, uid, &state,
    ).await;
    Ok(Json(serde_json::json!({ "data": topic })))
}

pub async fn get_topic(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let viewer_id = optional_auth_id(&headers, &state.jwt_secret);
    let topic = forum_service::get_topic(id, viewer_id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("Topic not found"))?;
    Ok(Json(serde_json::json!({ "data": topic })))
}

pub async fn put_topic(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateTopicRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let topic = forum_service::update_topic(id, body.title, body.content, body.category_id, body.tag_ids, uid, &state)
        .await
        .map_err(map_service_err)?;
    Ok(Json(serde_json::json!({ "data": topic })))
}

pub async fn delete_topic(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    forum_service::delete_topic(id, uid, &state).await.map_err(map_service_err)?;
    Ok(Json(serde_json::json!({ "message": "Topic deleted" })))
}

macro_rules! admin_topic_action {
    ($fn_name:ident, $service_fn:ident) => {
        pub async fn $fn_name(
            State(state): State<AppState>,
            headers: HeaderMap,
            Path(id): Path<Uuid>,
        ) -> Result<Json<serde_json::Value>, ApiError> {
            let uid = require_auth_id(&headers, &state.jwt_secret)?;
            if !forum_service::is_mod_or_admin(uid, &state).await {
                return Err(ApiError::forbidden("Moderator access required"));
            }
            if !forum_service::$service_fn(id, &state).await {
                return Err(ApiError::not_found("Topic not found"));
            }
            Ok(Json(serde_json::json!({ "message": "OK" })))
        }
    };
}

admin_topic_action!(post_pin_topic,    pin_topic);
admin_topic_action!(delete_pin_topic,  unpin_topic);
admin_topic_action!(post_lock_topic,   lock_topic);
admin_topic_action!(delete_lock_topic, unlock_topic);
admin_topic_action!(post_hide_topic,   hide_topic);
admin_topic_action!(delete_hide_topic, unhide_topic);

// ── Reply handlers ────────────────────────────────────────────────────────────

pub async fn get_replies(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(topic_id): Path<Uuid>,
    Query(q): Query<PaginationQuery>,
) -> Json<PaginatedResponse<ReplyDto>> {
    let viewer_id = optional_auth_id(&headers, &state.jwt_secret);
    let page = q.page.unwrap_or(1);
    let per_page = q.per_page.unwrap_or(20);
    Json(forum_service::list_replies(topic_id, page, per_page, viewer_id, &state).await)
}

pub async fn post_reply(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(topic_id): Path<Uuid>,
    Json(body): Json<CreateReplyRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let reply = forum_service::create_reply(topic_id, body.content, body.parent_id, uid, &state)
        .await
        .map_err(map_service_err)?;
    Ok(Json(serde_json::json!({ "data": reply })))
}

pub async fn put_reply(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateReplyRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let reply = forum_service::update_reply(id, body.content, uid, &state)
        .await
        .map_err(map_service_err)?;
    Ok(Json(serde_json::json!({ "data": reply })))
}

pub async fn delete_reply(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    forum_service::delete_reply(id, uid, &state).await.map_err(map_service_err)?;
    Ok(Json(serde_json::json!({ "message": "Reply deleted" })))
}

pub async fn post_mark_solution(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    forum_service::mark_solution(id, uid, &state).await.map_err(map_service_err)?;
    Ok(Json(serde_json::json!({ "message": "Marked as solution" })))
}

pub async fn delete_mark_solution(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    forum_service::unmark_solution(id, uid, &state).await.map_err(map_service_err)?;
    Ok(Json(serde_json::json!({ "message": "Solution unmarked" })))
}

macro_rules! mod_reply_action {
    ($fn_name:ident, $service_fn:ident) => {
        pub async fn $fn_name(
            State(state): State<AppState>,
            headers: HeaderMap,
            Path(id): Path<Uuid>,
        ) -> Result<Json<serde_json::Value>, ApiError> {
            let uid = require_auth_id(&headers, &state.jwt_secret)?;
            if !forum_service::is_mod_or_admin(uid, &state).await {
                return Err(ApiError::forbidden("Moderator access required"));
            }
            if !forum_service::$service_fn(id, &state).await {
                return Err(ApiError::not_found("Reply not found"));
            }
            Ok(Json(serde_json::json!({ "message": "OK" })))
        }
    };
}

mod_reply_action!(post_hide_reply,   hide_reply);
mod_reply_action!(delete_hide_reply, unhide_reply);

// ── Reaction handlers ─────────────────────────────────────────────────────────

pub async fn post_topic_reaction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<AddReactionRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    forum_service::add_reaction(ReactionTarget::Topic, id, body.emoji, uid, &state).await;
    Ok(Json(serde_json::json!({ "message": "Reaction added" })))
}

pub async fn delete_topic_reaction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, emoji)): Path<(Uuid, String)>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    forum_service::remove_reaction(ReactionTarget::Topic, id, &emoji, uid, &state).await;
    Ok(Json(serde_json::json!({ "message": "Reaction removed" })))
}

pub async fn post_reply_reaction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<AddReactionRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    forum_service::add_reaction(ReactionTarget::Reply, id, body.emoji, uid, &state).await;
    Ok(Json(serde_json::json!({ "message": "Reaction added" })))
}

pub async fn delete_reply_reaction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, emoji)): Path<(Uuid, String)>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    forum_service::remove_reaction(ReactionTarget::Reply, id, &emoji, uid, &state).await;
    Ok(Json(serde_json::json!({ "message": "Reaction removed" })))
}

// ── Bookmark handlers ─────────────────────────────────────────────────────────

pub async fn get_bookmarks(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let bms = forum_service::list_bookmarks(uid, &state).await;
    Ok(Json(serde_json::json!({ "data": bms })))
}

pub async fn post_bookmark(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(topic_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    forum_service::add_bookmark(uid, topic_id, &state).await.map_err(map_service_err)?;
    Ok(Json(serde_json::json!({ "message": "Bookmarked" })))
}

pub async fn delete_bookmark(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(topic_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    forum_service::remove_bookmark(uid, topic_id, &state).await;
    Ok(Json(serde_json::json!({ "message": "Bookmark removed" })))
}

// ── Tag handlers ──────────────────────────────────────────────────────────────

pub async fn get_tags(
    State(state): State<AppState>,
    Query(q): Query<TagSearchQuery>,
) -> Json<serde_json::Value> {
    let tags = forum_service::list_tags(q.q.as_deref(), &state).await;
    Json(serde_json::json!({ "data": tags }))
}

pub async fn post_tag(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateTagRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !forum_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    let tag = forum_service::create_tag(body.name, &state).await;
    Ok(Json(serde_json::json!({ "data": tag })))
}

pub async fn delete_tag(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !forum_service::is_admin(uid, &state).await {
        return Err(ApiError::forbidden("Admin access required"));
    }
    if !forum_service::delete_tag(id, &state).await {
        return Err(ApiError::not_found("Tag not found"));
    }
    Ok(Json(serde_json::json!({ "message": "Tag deleted" })))
}

// ── Report handlers ───────────────────────────────────────────────────────────

pub async fn post_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateReportRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let report = forum_service::create_report(uid, body.target_type, body.target_id, body.reason, body.description, &state).await;
    Ok(Json(serde_json::json!({ "data": report })))
}

pub async fn get_reports(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<ReportListQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !forum_service::is_mod_or_admin(uid, &state).await {
        return Err(ApiError::forbidden("Moderator access required"));
    }
    let reports = forum_service::list_reports(q, &state).await;
    Ok(Json(serde_json::json!({ "data": reports })))
}

pub async fn post_resolve_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !forum_service::is_mod_or_admin(uid, &state).await {
        return Err(ApiError::forbidden("Moderator access required"));
    }
    if !forum_service::resolve_report(id, uid, &state).await {
        return Err(ApiError::not_found("Report not found"));
    }
    Ok(Json(serde_json::json!({ "message": "Report resolved" })))
}

pub async fn post_dismiss_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    if !forum_service::is_mod_or_admin(uid, &state).await {
        return Err(ApiError::forbidden("Moderator access required"));
    }
    if !forum_service::dismiss_report(id, uid, &state).await {
        return Err(ApiError::not_found("Report not found"));
    }
    Ok(Json(serde_json::json!({ "message": "Report dismissed" })))
}
