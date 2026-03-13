use axum::{routing::{get, post, put, delete}, Router};

use crate::app_state::AppState;
use crate::controllers::robot_controller as rc;

pub fn router() -> Router<AppState> {
    Router::new()
        // ── Robot CRUD ──────────────────────────────────────────────────────
        .route("/robots",     get(rc::get_robots).post(rc::post_robot))
        .route("/robots/:id", get(rc::get_robot).put(rc::put_robot).delete(rc::delete_robot))

        // ── Connection ──────────────────────────────────────────────────────
        .route("/robots/:id/connect",    post(rc::post_connect))
        .route("/robots/:id/disconnect", post(rc::post_disconnect))
        .route("/robots/:id/status",     get(rc::get_status))

        // ── API Keys ────────────────────────────────────────────────────────
        .route("/robots/:id/keys",        get(rc::get_keys).post(rc::post_key))
        .route("/keys/:key_id/rotate",    put(rc::put_rotate_key))
        .route("/keys/:key_id",           delete(rc::delete_key))

        // ── Permissions ─────────────────────────────────────────────────────
        .route("/robots/:id/permissions",        get(rc::get_permissions).post(rc::post_permission))
        .route("/permissions/:perm_id",          delete(rc::delete_permission))

        // ── Certificate ─────────────────────────────────────────────────────
        .route("/robots/:id/certificate",       get(rc::get_certificate))
        .route("/robots/:id/certificate/renew", post(rc::post_renew_certificate))
}
