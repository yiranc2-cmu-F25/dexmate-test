use axum::{
    routing::{delete, get, post, put},
    Router,
};
use crate::app_state::AppState;
use crate::controllers::forum_controller as fc;

pub fn router() -> Router<AppState> {
    Router::new()
        // ── Categories ──────────────────────────────────────────────────────
        .route("/categories",          get(fc::get_categories).post(fc::post_category))
        .route("/categories/reorder",  post(fc::post_reorder_categories))
        .route("/categories/:id",      put(fc::put_category).delete(fc::delete_category))

        // ── Topics ──────────────────────────────────────────────────────────
        .route("/topics",              get(fc::get_topics).post(fc::post_topic))
        .route("/topics/:id",          get(fc::get_topic).put(fc::put_topic).delete(fc::delete_topic))
        .route("/topics/:id/pin",      post(fc::post_pin_topic).delete(fc::delete_pin_topic))
        .route("/topics/:id/lock",     post(fc::post_lock_topic).delete(fc::delete_lock_topic))
        .route("/topics/:id/hide",     post(fc::post_hide_topic).delete(fc::delete_hide_topic))
        .route("/topics/:id/reactions",         post(fc::post_topic_reaction))
        .route("/topics/:id/reactions/:emoji",  delete(fc::delete_topic_reaction))

        // ── Replies ─────────────────────────────────────────────────────────
        .route("/topics/:id/replies",  get(fc::get_replies).post(fc::post_reply))
        .route("/replies/:id",         put(fc::put_reply).delete(fc::delete_reply))
        .route("/replies/:id/solution",post(fc::post_mark_solution).delete(fc::delete_mark_solution))
        .route("/replies/:id/hide",    post(fc::post_hide_reply).delete(fc::delete_hide_reply))
        .route("/replies/:id/reactions",        post(fc::post_reply_reaction))
        .route("/replies/:id/reactions/:emoji", delete(fc::delete_reply_reaction))

        // ── Bookmarks ───────────────────────────────────────────────────────
        .route("/bookmarks",           get(fc::get_bookmarks))
        .route("/bookmarks/:topic_id", post(fc::post_bookmark).delete(fc::delete_bookmark))

        // ── Tags ────────────────────────────────────────────────────────────
        .route("/tags",                get(fc::get_tags).post(fc::post_tag))
        .route("/tags/:id",            delete(fc::delete_tag))

        // ── Reports ─────────────────────────────────────────────────────────
        .route("/reports",             get(fc::get_reports).post(fc::post_report))
        .route("/reports/:id/resolve", post(fc::post_resolve_report))
        .route("/reports/:id/dismiss", post(fc::post_dismiss_report))
}
