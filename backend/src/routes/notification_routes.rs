use axum::{routing::{delete, get, put}, Router};

use crate::app_state::AppState;
use crate::controllers::notification_controller as nc;

pub fn router() -> Router<AppState> {
    Router::new()
        // ── WebSocket (static, must be before /:id) ──────────────────────────
        .route("/ws",                 get(nc::ws_handler))

        // ── Static routes ────────────────────────────────────────────────────
        .route("/unread-count",       get(nc::get_unread_count))
        .route("/read-all",           put(nc::put_mark_all_read))
        .route("/preferences",        get(nc::get_preferences).put(nc::put_preferences_bulk))
        .route("/preferences/:kind",  put(nc::put_preference))

        // ── Notifications list & bulk delete ─────────────────────────────────
        .route("/",                   get(nc::get_notifications).delete(nc::delete_all_notifications))

        // ── Single notification ───────────────────────────────────────────────
        .route("/:id/read",           put(nc::put_mark_read))
        .route("/:id",                delete(nc::delete_notification))
}
