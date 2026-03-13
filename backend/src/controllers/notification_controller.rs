use axum::{
    extract::{Path, Query, State, WebSocketUpgrade},
    extract::ws::{Message, WebSocket},
    http::HeaderMap,
    response::IntoResponse,
    Json,
};
use futures_util::stream::StreamExt;
use futures_util::sink::SinkExt;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::models::notification::{
    BulkUpdatePreferencesRequest, NotificationListQuery, NotificationType,
    UpdatePreferenceRequest,
};
use crate::services::notification_service;
use crate::utils::error::ApiError;
use crate::utils::jwt::{extract_bearer, verify_access_token};

// ── Auth helper ───────────────────────────────────────────────────────────────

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

// ── Notifications ─────────────────────────────────────────────────────────────

pub async fn get_notifications(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<NotificationListQuery>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let result = notification_service::list_notifications(uid, query, &state).await;
    Ok(Json(serde_json::json!(result)))
}

pub async fn get_unread_count(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let count = notification_service::get_unread_count(uid, &state).await;
    Ok(Json(serde_json::json!({ "data": count })))
}

pub async fn put_mark_read(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let n = notification_service::mark_read(id, uid, &state)
        .await
        .map_err(|_| ApiError::not_found("Notification not found"))?;
    Ok(Json(serde_json::json!({ "data": n })))
}

pub async fn put_mark_all_read(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let marked = notification_service::mark_all_read(uid, &state).await;
    Ok(Json(serde_json::json!({ "data": { "marked": marked } })))
}

pub async fn delete_notification(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let deleted = notification_service::delete_notification(id, uid, &state).await;
    if !deleted {
        return Err(ApiError::not_found("Notification not found"));
    }
    Ok(Json(serde_json::json!({ "data": { "deleted": true } })))
}

pub async fn delete_all_notifications(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let deleted = notification_service::delete_all_notifications(uid, &state).await;
    Ok(Json(serde_json::json!({ "data": { "deleted": deleted } })))
}

// ── WebSocket ─────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct WsParams {
    pub token: String,
}

/// `GET /api/notifications/ws?token=<jwt>`
///
/// Upgrades to a WebSocket connection. The client must supply a valid JWT as
/// the `token` query parameter (Authorization headers cannot be sent on WS
/// upgrade requests from browsers).
///
/// Once connected the server pushes JSON frames:
/// ```json
/// { "type": "connected", "user_id": "..." }
/// { "type": "notification", "data": { ...NotificationDto } }
/// ```
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Query(params): Query<WsParams>,
) -> impl IntoResponse {
    // Validate token before upgrading — return 401 if invalid.
    let user_id = match verify_access_token(&params.token, &state.jwt_secret) {
        Ok(claims) => match Uuid::parse_str(&claims.sub) {
            Ok(id) => id,
            Err(_) => return ApiError::unauthorized("Invalid user ID in token").into_response(),
        },
        Err(_) => return ApiError::unauthorized("Invalid or expired token").into_response(),
    };

    ws.on_upgrade(move |socket| handle_socket(socket, user_id, state))
}

async fn handle_socket(socket: WebSocket, user_id: Uuid, state: AppState) {
    use axum::extract::ws::WebSocket;
    use futures_util::stream::SplitSink;
    let (mut ws_tx, mut ws_rx): (SplitSink<WebSocket, Message>, _) = socket.split();

    // Subscribe to the broadcast channel before doing anything else so we
    // don't miss messages that arrive during the handshake.
    let mut broadcast_rx = state.notifications.broadcaster.subscribe();

    // Send a "connected" confirmation frame.
    let connected_msg = serde_json::json!({
        "type": "connected",
        "user_id": user_id.to_string()
    })
    .to_string();
    if ws_tx.send(Message::Text(connected_msg)).await.is_err() {
        return;
    }

    loop {
        tokio::select! {
            // ── Incoming broadcast ───────────────────────────────────────────
            result = broadcast_rx.recv() => {
                match result {
                    Ok((uid, payload)) if uid == user_id => {
                        if ws_tx.send(Message::Text(payload)).await.is_err() {
                            break;
                        }
                    }
                    Ok(_) => {}  // not for this user, ignore
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                        // Warn client they may have missed messages
                        let _ = ws_tx.send(Message::Text(
                            r#"{"type":"warning","message":"Some notifications may have been missed due to slow connection"}"#.to_string()
                        )).await;
                    }
                    Err(_) => break, // channel closed
                }
            }

            // ── Incoming from client ─────────────────────────────────────────
            msg = ws_rx.next() => {
                match msg {
                    Some(Ok(Message::Ping(data))) => {
                        // axum handles Ping/Pong automatically, but we keep this
                        // branch in case the auto-reply is disabled.
                        let _ = ws_tx.send(Message::Pong(data)).await;
                    }
                    Some(Ok(Message::Text(text))) => {
                        // Client can send {"type":"ping"} as a heartbeat
                        if text.contains("\"ping\"") {
                            let _ = ws_tx.send(Message::Text(
                                r#"{"type":"pong"}"#.to_string()
                            )).await;
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    _ => {}
                }
            }
        }
    }
    // Connection closed — nothing to clean up because we used a broadcast
    // channel (no per-connection state to remove).
}

// ── Preferences ───────────────────────────────────────────────────────────────

pub async fn get_preferences(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let prefs = notification_service::list_preferences(uid, &state).await;
    Ok(Json(serde_json::json!({ "data": prefs })))
}

pub async fn put_preference(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(kind): Path<NotificationType>,
    Json(body): Json<UpdatePreferenceRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let pref = notification_service::update_preference(uid, kind, body, &state).await;
    Ok(Json(serde_json::json!({ "data": pref })))
}

pub async fn put_preferences_bulk(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<BulkUpdatePreferencesRequest>,
) -> Result<Json<Value>, ApiError> {
    let uid = require_auth_id(&headers, &state.jwt_secret)?;
    let prefs = notification_service::bulk_update_preferences(uid, body, &state).await;
    Ok(Json(serde_json::json!({ "data": prefs })))
}
