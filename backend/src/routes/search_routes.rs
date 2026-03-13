use axum::{routing::get, Router};

use crate::app_state::AppState;
use crate::controllers::search_controller as sc;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/",      get(sc::get_search))
        .route("/users", get(sc::get_search_users))
}
