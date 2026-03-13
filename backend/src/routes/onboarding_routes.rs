use axum::{
    routing::{get, post, put},
    Router,
};
use crate::app_state::AppState;
use crate::controllers::onboarding_controller::*;

pub fn router() -> Router<AppState> {
    Router::new()
        // Public splash
        .route("/splash",                  get(get_splash))
        // Authenticated user routes
        .route("/progress",                get(get_progress))
        .route("/start",                   post(start_onboarding))
        .route("/skip",                    post(skip_onboarding))
        .route("/tasks/:task_id/complete", post(complete_task))
        .route("/tasks/:task_id/skip",     post(skip_task))
        // Admin phase management
        .route("/admin/phases",             get(list_phases).post(create_phase))
        .route("/admin/phases/:phase_id",   put(update_phase).delete(delete_phase))
        // Admin task management (nested under phase)
        .route("/admin/phases/:phase_id/tasks", get(list_tasks).post(create_task))
        .route("/admin/tasks/:task_id",         put(update_task).delete(delete_task))
}
