use chrono::Utc;
use serde_json::Value;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::models::notification::{
    BulkUpdatePreferencesRequest, Notification, NotificationDto, NotificationListQuery,
    NotificationPaginatedResponse, NotificationPreference, NotificationPreferenceDto,
    NotificationType, UnreadCountDto, UpdatePreferenceRequest,
};

// ── Converters ────────────────────────────────────────────────────────────────

fn to_dto(n: &Notification) -> NotificationDto {
    NotificationDto {
        id:         n.id.to_string(),
        kind:       n.kind.clone(),
        title:      n.title.clone(),
        body:       n.body.clone(),
        metadata:   n.metadata.clone(),
        is_read:    n.is_read,
        read_at:    n.read_at.map(|t| t.to_rfc3339()),
        created_at: n.created_at.to_rfc3339(),
    }
}

fn pref_to_dto(p: &NotificationPreference) -> NotificationPreferenceDto {
    NotificationPreferenceDto {
        id:             p.id.to_string(),
        kind:           p.kind.clone(),
        in_app_enabled: p.in_app_enabled,
        email_enabled:  p.email_enabled,
        sms_enabled:    p.sms_enabled,
        updated_at:     p.updated_at.to_rfc3339(),
    }
}

// ── Real-time push ────────────────────────────────────────────────────────────

/// Creates a notification, saves it to the store, and broadcasts it over WebSocket.
/// Other services call this when they want to notify a user in real time.
pub async fn push_notification(
    user_id: Uuid,
    kind: NotificationType,
    title: String,
    body: String,
    metadata: Value,
    state: &AppState,
) -> NotificationDto {
    let n = Notification {
        id:         Uuid::new_v4(),
        user_id,
        kind,
        title,
        body,
        metadata,
        is_read:    false,
        read_at:    None,
        created_at: Utc::now(),
    };
    let dto = to_dto(&n);

    // Persist
    state.notifications.notifications.write().await.push(n);

    // Broadcast to any open WebSocket connections for this user.
    // Errors mean no subscribers — that's fine.
    let payload = serde_json::json!({ "type": "notification", "data": dto }).to_string();
    let _ = state.notifications.broadcaster.send((user_id, payload));

    dto
}

// ── Ensure preferences exist for all types ────────────────────────────────────

/// Called lazily to ensure every NotificationType has a preference row for `user_id`.
async fn ensure_preferences(user_id: Uuid, state: &AppState) {
    let mut prefs = state.notifications.preferences.write().await;
    for kind in NotificationType::all() {
        let exists = prefs.iter().any(|p| p.user_id == user_id && p.kind == kind);
        if !exists {
            prefs.push(NotificationPreference {
                id:             Uuid::new_v4(),
                user_id,
                kind,
                in_app_enabled: true,
                email_enabled:  true,
                sms_enabled:    false,
                updated_at:     Utc::now(),
            });
        }
    }
}

// ── Notification CRUD ─────────────────────────────────────────────────────────

pub async fn list_notifications(
    user_id: Uuid,
    query: NotificationListQuery,
    state: &AppState,
) -> NotificationPaginatedResponse {
    let all: Vec<Notification> = {
        let g = state.notifications.notifications.read().await;
        g.iter().filter(|n| n.user_id == user_id).cloned().collect()
    };

    let unread = all.iter().filter(|n| !n.is_read).count();

    let mut filtered: Vec<&Notification> = all
        .iter()
        .filter(|n| {
            if query.unread_only == Some(true) && n.is_read {
                return false;
            }
            if let Some(ref kind) = query.kind {
                if &n.kind != kind {
                    return false;
                }
            }
            true
        })
        .collect();

    // newest first
    filtered.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    let total = filtered.len();
    let page     = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).max(1);
    let offset   = (page - 1) * per_page;

    let data: Vec<NotificationDto> = filtered
        .into_iter()
        .skip(offset)
        .take(per_page)
        .map(to_dto)
        .collect();

    NotificationPaginatedResponse { data, total, unread, page, per_page }
}

pub async fn get_unread_count(user_id: Uuid, state: &AppState) -> UnreadCountDto {
    let g = state.notifications.notifications.read().await;
    let count = g.iter().filter(|n| n.user_id == user_id && !n.is_read).count();
    UnreadCountDto { count }
}

pub async fn mark_read(
    notification_id: Uuid,
    user_id: Uuid,
    state: &AppState,
) -> Result<NotificationDto, &'static str> {
    let mut g = state.notifications.notifications.write().await;
    let n = g.iter_mut()
        .find(|n| n.id == notification_id && n.user_id == user_id)
        .ok_or("not_found")?;
    if !n.is_read {
        n.is_read = true;
        n.read_at = Some(Utc::now());
    }
    Ok(to_dto(n))
}

pub async fn mark_all_read(user_id: Uuid, state: &AppState) -> usize {
    let now = Utc::now();
    let mut g = state.notifications.notifications.write().await;
    let mut count = 0;
    for n in g.iter_mut().filter(|n| n.user_id == user_id && !n.is_read) {
        n.is_read = true;
        n.read_at = Some(now);
        count += 1;
    }
    count
}

pub async fn delete_notification(
    notification_id: Uuid,
    user_id: Uuid,
    state: &AppState,
) -> bool {
    let mut g = state.notifications.notifications.write().await;
    let before = g.len();
    g.retain(|n| !(n.id == notification_id && n.user_id == user_id));
    g.len() < before
}

pub async fn delete_all_notifications(user_id: Uuid, state: &AppState) -> usize {
    let mut g = state.notifications.notifications.write().await;
    let before = g.len();
    g.retain(|n| n.user_id != user_id);
    before - g.len()
}

// ── Preferences ───────────────────────────────────────────────────────────────

pub async fn list_preferences(
    user_id: Uuid,
    state: &AppState,
) -> Vec<NotificationPreferenceDto> {
    ensure_preferences(user_id, state).await;
    let g = state.notifications.preferences.read().await;
    let mut prefs: Vec<NotificationPreferenceDto> = g
        .iter()
        .filter(|p| p.user_id == user_id)
        .map(pref_to_dto)
        .collect();
    prefs.sort_by_key(|p| p.kind.as_str());
    prefs
}

pub async fn update_preference(
    user_id: Uuid,
    kind: NotificationType,
    req: UpdatePreferenceRequest,
    state: &AppState,
) -> NotificationPreferenceDto {
    ensure_preferences(user_id, state).await;
    let mut g = state.notifications.preferences.write().await;
    let pref = g.iter_mut()
        .find(|p| p.user_id == user_id && p.kind == kind)
        .expect("ensure_preferences guarantees this exists");

    if let Some(v) = req.in_app_enabled { pref.in_app_enabled = v; }
    if let Some(v) = req.email_enabled  { pref.email_enabled  = v; }
    if let Some(v) = req.sms_enabled    { pref.sms_enabled    = v; }
    pref.updated_at = Utc::now();

    pref_to_dto(pref)
}

pub async fn bulk_update_preferences(
    user_id: Uuid,
    req: BulkUpdatePreferencesRequest,
    state: &AppState,
) -> Vec<NotificationPreferenceDto> {
    ensure_preferences(user_id, state).await;
    let now = Utc::now();
    {
        let mut g = state.notifications.preferences.write().await;
        for item in &req.preferences {
            if let Some(pref) = g.iter_mut().find(|p| p.user_id == user_id && p.kind == item.kind) {
                if let Some(v) = item.in_app_enabled { pref.in_app_enabled = v; }
                if let Some(v) = item.email_enabled  { pref.email_enabled  = v; }
                if let Some(v) = item.sms_enabled    { pref.sms_enabled    = v; }
                pref.updated_at = now;
            }
        }
    }
    list_preferences(user_id, state).await
}
