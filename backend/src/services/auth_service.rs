use anyhow::{anyhow, Result};
use serde::Deserialize;
use uuid::Uuid;
use crate::app_state::AppState;
use crate::models::user::User;

// ── WorkOS API types ──────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct WorkosUserProfile {
    pub id: String,
    pub email: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub profile_picture_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct WorkosAuthenticateResponse {
    pub user: WorkosUserProfile,
}

// ── Public service functions ──────────────────────────────────────────────────

/// Build the WorkOS authorization URL. The browser is redirected here to begin
/// the OAuth flow.
pub fn build_authorization_url(state: &AppState) -> String {
    let params = [
        ("client_id", state.workos_client_id.as_str()),
        ("redirect_uri", state.workos_redirect_uri.as_str()),
        ("response_type", "code"),
        ("provider", "authkit"),
    ];
    let query: String = params
        .iter()
        .map(|(k, v)| format!("{}={}", k, urlencoding::encode(v)))
        .collect::<Vec<_>>()
        .join("&");
    format!("https://api.workos.com/user_management/authorize?{}", query)
}

/// Exchange the authorization `code` returned by WorkOS for a user profile.
pub async fn exchange_code(code: &str, state: &AppState) -> Result<WorkosAuthenticateResponse> {
    let client = reqwest::Client::new();
    let body = serde_json::json!({
        "client_id":     state.workos_client_id,
        "client_secret": state.workos_client_secret,
        "code":          code,
        "grant_type":    "authorization_code",
    });

    let response = client
        .post("https://api.workos.com/user_management/authenticate")
        .json(&body)
        .send()
        .await
        .map_err(|e| anyhow!("WorkOS request failed: {}", e))?;

    if !response.status().is_success() {
        let text = response.text().await.unwrap_or_default();
        return Err(anyhow!("WorkOS authentication error: {}", text));
    }

    response
        .json::<WorkosAuthenticateResponse>()
        .await
        .map_err(|e| anyhow!("Failed to parse WorkOS response: {}", e))
}

/// Insert a new user or update an existing one (matched by `workos_id`).
/// Returns the in-memory User record.
pub async fn upsert_user(profile: WorkosUserProfile, state: &AppState) -> User {
    let mut users = state.users.write().await;

    // Try to find an existing record by WorkOS ID.
    if let Some(existing) = users.values_mut().find(|u| u.workos_id == profile.id) {
        existing.email = profile.email;
        let full_name = build_display_name(profile.first_name.as_deref(), profile.last_name.as_deref());
        if !full_name.is_empty() {
            existing.name = full_name;
        }
        existing.avatar_url = profile.profile_picture_url;
        return existing.clone();
    }

    // First-ever login → create account.
    let name = build_display_name(profile.first_name.as_deref(), profile.last_name.as_deref());
    let name = if name.is_empty() { profile.email.clone() } else { name };
    let user = User::new(profile.id, profile.email, name, profile.profile_picture_url);
    users.insert(user.id, user.clone());
    user
}

/// Get a user by UUID from the in-memory store.
pub async fn get_user_by_id(id: Uuid, state: &AppState) -> Option<User> {
    state.users.read().await.get(&id).cloned()
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn build_display_name(first: Option<&str>, last: Option<&str>) -> String {
    match (first, last) {
        (Some(f), Some(l)) => format!("{} {}", f, l),
        (Some(f), None) => f.to_string(),
        (None, Some(l)) => l.to_string(),
        (None, None) => String::new(),
    }
}
