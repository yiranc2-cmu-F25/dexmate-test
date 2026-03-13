use axum::{routing::{delete, get, post, put}, Router};

use crate::app_state::AppState;
use crate::controllers::group_controller as gc;

pub fn router() -> Router<AppState> {
    Router::new()
        // ── Group CRUD ──────────────────────────────────────────────────────
        .route("/groups",     get(gc::get_groups).post(gc::post_group))
        .route("/groups/:id", get(gc::get_group).put(gc::put_group).delete(gc::delete_group))

        // ── Members ─────────────────────────────────────────────────────────
        .route("/groups/:id/members",                  get(gc::get_members))
        .route("/groups/:id/members/:user_id",         put(gc::put_member_role).delete(gc::delete_member))

        // ── Invitations (group-scoped) ───────────────────────────────────────
        .route("/groups/:id/invitations",              get(gc::get_invitations))
        .route("/groups/:id/invite/user",              post(gc::post_invite_user))
        .route("/groups/:id/invite/email",             post(gc::post_invite_email))

        // ── Invitations (token-scoped) ───────────────────────────────────────
        // Static prefix "invitations" before any dynamic group routes to avoid conflicts
        .route("/invitations/:token",                  get(gc::get_invitation_by_token).delete(gc::delete_invitation))
        .route("/invitations/:token/accept",           post(gc::post_accept_invitation))
        .route("/invitations/:token/decline",          post(gc::post_decline_invitation))
}
