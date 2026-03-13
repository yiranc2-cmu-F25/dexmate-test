use axum::{routing::{get, post, put}, Router};

use crate::app_state::AppState;
use crate::controllers::software_controller as sc;

pub fn router() -> Router<AppState> {
    Router::new()
        // static routes first
        .route("/packages/featured",                                  get(sc::get_featured))
        .route("/packages/slug/:slug",                                get(sc::get_package_by_slug))
        // package CRUD
        .route("/packages",                                           get(sc::get_packages).post(sc::post_package))
        .route("/packages/:id",                                       get(sc::get_package).put(sc::put_package).delete(sc::delete_package))
        .route("/packages/:id/feature",                               post(sc::post_feature).delete(sc::delete_feature))
        // versions
        .route("/packages/:id/versions",                              get(sc::get_versions).post(sc::post_version))
        .route("/packages/:id/versions/:version",                     get(sc::get_version))
        .route("/packages/:id/versions/:version/download/:platform",  post(sc::post_download))
        // reviews
        .route("/packages/:id/reviews",                               get(sc::get_reviews).post(sc::post_review))
        .route("/reviews/:id",                                        put(sc::put_review).delete(sc::delete_review))
}
