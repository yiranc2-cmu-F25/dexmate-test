use axum::{routing::get, Router};

use crate::app_state::AppState;
use crate::controllers::dashboard_controller as dc;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/summary", get(dc::get_summary))
        .route("/me",      get(dc::get_me))
        .route("/feed",    get(dc::get_feed))
        .route("/system",  get(dc::get_system))
}
