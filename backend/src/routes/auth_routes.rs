use axum::{
    routing::{delete, get, post},
    Router,
};
use crate::app_state::AppState;
use crate::controllers::auth_controller;

pub fn router() -> Router<AppState> {
    Router::new()
        // WorkOS OAuth
        .route("/workos/authorize", get(auth_controller::authorize))
        .route("/workos/callback", get(auth_controller::callback))
        // Current user
        .route("/me", get(auth_controller::me))
        // MFA
        .route("/mfa/enroll", post(auth_controller::mfa_enroll))
        .route("/mfa/enroll/confirm", post(auth_controller::mfa_enroll_confirm))
        .route("/mfa/verify", post(auth_controller::mfa_verify))
        .route("/mfa/unenroll", delete(auth_controller::mfa_unenroll))
}
