use axum::{
    routing::{delete, get, post, put},
    Router,
};
use crate::app_state::AppState;
use crate::controllers::wiki_controller as wc;

pub fn router() -> Router<AppState> {
    Router::new()
        // ── Static routes first (must come before /:id) ──────────────────────
        .route("/pages/tree",              get(wc::get_tree))
        .route("/pages/search",            get(wc::search_pages))
        .route("/pages/slug/:slug",        get(wc::get_page_by_slug))

        // ── Page CRUD ────────────────────────────────────────────────────────
        .route("/pages",                   get(wc::get_pages).post(wc::post_page))
        .route("/pages/:id",               get(wc::get_page).put(wc::put_page).delete(wc::delete_page))
        .route("/pages/:id/publish",       post(wc::post_publish))
        .route("/pages/:id/unpublish",     post(wc::post_unpublish))
        .route("/pages/:id/children",      get(wc::get_children))
        .route("/pages/:id/reorder",       post(wc::post_reorder))

        // ── Version history ──────────────────────────────────────────────────
        .route("/pages/:id/versions",              get(wc::get_versions))
        .route("/pages/:id/versions/:version_num", get(wc::get_version))
}
