use axum::{routing::{delete, get, post, put}, Router};

use crate::app_state::AppState;
use crate::controllers::admin_controller as ac;

pub fn router() -> Router<AppState> {
    Router::new()
        // ── Users ────────────────────────────────────────────────────────────
        .route("/users",                     get(ac::get_users))
        .route("/users/:id",                 get(ac::get_user))
        .route("/users/:id/role",            put(ac::put_user_role))
        .route("/users/:id/status",          put(ac::put_user_status))

        // ── Audit log ─────────────────────────────────────────────────────────
        .route("/audit-log",                 get(ac::get_audit_log))

        // ── Moderation — static routes before /:id ───────────────────────────
        .route("/moderation/queue",          get(ac::get_moderation_queue))
        .route("/moderation/bulk",           post(ac::post_bulk_moderate))
        .route("/moderation/:id/resolve",    put(ac::put_resolve_report))
        .route("/moderation/:id/dismiss",    put(ac::put_dismiss_report))

        // ── Community rules ───────────────────────────────────────────────────
        .route("/rules",                     get(ac::get_rules).post(ac::post_rule))
        .route("/rules/:id",                 put(ac::put_rule).delete(ac::delete_rule))

        // ── System settings ───────────────────────────────────────────────────
        .route("/settings",                  get(ac::get_settings).put(ac::put_settings_bulk))
        .route("/settings/:key",             put(ac::put_setting))
}
