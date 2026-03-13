pub mod admin_routes;
pub mod auth_routes;
pub mod dashboard_routes;
pub mod forum_routes;
pub mod group_routes;
pub mod notification_routes;
pub mod onboarding_routes;
pub mod robot_routes;
pub mod search_routes;
pub mod wiki_routes;
pub mod software_routes;

use axum::Router;
use crate::app_state::AppState;

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .nest("/api/admin",         admin_routes::router())
        .nest("/api/auth",          auth_routes::router())
        .nest("/api/dashboard",     dashboard_routes::router())
        .nest("/api/forum",         forum_routes::router())
        .nest("/api/groups",        group_routes::router())
        .nest("/api/notifications", notification_routes::router())
        .nest("/api/onboarding",    onboarding_routes::router())
        .nest("/api/robot",         robot_routes::router())
        .nest("/api/search",        search_routes::router())
        .nest("/api/wiki",          wiki_routes::router())
        .nest("/api/software",      software_routes::router())
        .with_state(state)
}
