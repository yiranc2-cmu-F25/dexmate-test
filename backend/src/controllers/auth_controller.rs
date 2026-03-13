use axum::{
    extract::{Query, State},
    http::HeaderMap,
    response::{IntoResponse, Redirect},
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::models::auth::{
    AuthResponse, MfaEnrollConfirmRequest, MfaEnrollResponse,
    MfaUnenrollRequest, MfaVerifyRequest, UserDto,
};
use crate::services::{auth_service, mfa_service};
use crate::utils::error::ApiError;
use crate::utils::jwt::{
    extract_bearer, sign_access_token, sign_mfa_pending_token, verify_access_token,
    verify_mfa_pending_token,
};

// ── Helpers ───────────────────────────────────────────────────────────────────

fn user_to_dto(user: &crate::models::user::User) -> UserDto {
    UserDto {
        id: user.id.to_string(),
        email: user.email.clone(),
        name: user.name.clone(),
        avatar_url: user.avatar_url.clone(),
        mfa_enabled: user.mfa_enabled,
        created_at: user.created_at.to_rfc3339(),
    }
}

fn bearer_from_headers(headers: &HeaderMap) -> Result<&str, ApiError> {
    let raw = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| ApiError::unauthorized("Missing Authorization header"))?;
    extract_bearer(raw).map_err(|e| ApiError::unauthorized(e.to_string()))
}

// ── Handlers ──────────────────────────────────────────────────────────────────

/// GET /api/auth/workos/authorize
/// Returns the WorkOS authorization URL as JSON so the frontend can redirect.
pub async fn authorize(State(state): State<AppState>) -> impl IntoResponse {
    let url = auth_service::build_authorization_url(&state);
    Json(serde_json::json!({ "url": url }))
}

#[derive(Deserialize)]
pub struct CallbackQuery {
    pub code: Option<String>,
    pub error: Option<String>,
    pub error_description: Option<String>,
}

/// GET /api/auth/workos/callback
/// Handles the OAuth callback from WorkOS.
pub async fn callback(
    State(state): State<AppState>,
    Query(params): Query<CallbackQuery>,
) -> impl IntoResponse {
    if let Some(err) = params.error {
        let desc = params.error_description.unwrap_or_default();
        let redirect = format!(
            "{}/auth/error?error={}",
            state.frontend_url,
            urlencoding::encode(&format!("{}: {}", err, desc))
        );
        return Redirect::temporary(&redirect);
    }

    let code = match params.code {
        Some(c) => c,
        None => {
            let redirect = format!("{}/auth/error?error=missing_code", state.frontend_url);
            return Redirect::temporary(&redirect);
        }
    };

    // Exchange code → WorkOS user profile.
    let workos_resp = match auth_service::exchange_code(&code, &state).await {
        Ok(r) => r,
        Err(e) => {
            tracing::error!("WorkOS exchange error: {}", e);
            let redirect = format!("{}/auth/error?error=workos_exchange_failed", state.frontend_url);
            return Redirect::temporary(&redirect);
        }
    };

    let user = auth_service::upsert_user(workos_resp.user, &state).await;

    if user.mfa_enabled {
        // Issue short-lived mfa_pending token; frontend must call /mfa/verify.
        let token = match sign_mfa_pending_token(&user, &state.jwt_secret) {
            Ok(t) => t,
            Err(e) => {
                tracing::error!("sign_mfa_pending_token error: {}", e);
                let redirect = format!("{}/auth/error?error=token_signing_failed", state.frontend_url);
                return Redirect::temporary(&redirect);
            }
        };
        let redirect = format!(
            "{}/?mfa_token={}",
            state.frontend_url,
            urlencoding::encode(&token)
        );
        Redirect::temporary(&redirect)
    } else {
        // No MFA enrolled — issue full access token directly.
        let token = match sign_access_token(&user, &state.jwt_secret) {
            Ok(t) => t,
            Err(e) => {
                tracing::error!("sign_access_token error: {}", e);
                let redirect = format!("{}/auth/error?error=token_signing_failed", state.frontend_url);
                return Redirect::temporary(&redirect);
            }
        };
        let redirect = format!(
            "{}/?access_token={}",
            state.frontend_url,
            urlencoding::encode(&token)
        );
        Redirect::temporary(&redirect)
    }
}

/// GET /api/auth/me
pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserDto>, ApiError> {
    let token = bearer_from_headers(&headers)?;
    let claims = verify_access_token(token, &state.jwt_secret)
        .map_err(|e| ApiError::unauthorized(e.to_string()))?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| ApiError::unauthorized("Invalid user ID in token"))?;

    let user = auth_service::get_user_by_id(user_id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("User not found"))?;

    Ok(Json(user_to_dto(&user)))
}

/// POST /api/auth/mfa/enroll
/// Requires access JWT. Generates a new TOTP secret and stores it pending
/// confirmation.
pub async fn mfa_enroll(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<MfaEnrollResponse>, ApiError> {
    let token = bearer_from_headers(&headers)?;
    let claims = verify_access_token(token, &state.jwt_secret)
        .map_err(|e| ApiError::unauthorized(e.to_string()))?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| ApiError::unauthorized("Invalid user ID in token"))?;

    let (secret_base32, enroll_resp) = mfa_service::generate_enrollment(&claims.email)
        .map_err(|e| ApiError::internal(e.to_string()))?;

    // Store the pending secret; the user must confirm before MFA is active.
    {
        let mut users = state.users.write().await;
        if let Some(user) = users.get_mut(&user_id) {
            user.mfa_pending_secret = Some(secret_base32);
        } else {
            return Err(ApiError::not_found("User not found"));
        }
    }

    Ok(Json(enroll_resp))
}

/// POST /api/auth/mfa/enroll/confirm
/// Requires access JWT + TOTP code. Activates MFA on the account.
pub async fn mfa_enroll_confirm(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<MfaEnrollConfirmRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let token = bearer_from_headers(&headers)?;
    let claims = verify_access_token(token, &state.jwt_secret)
        .map_err(|e| ApiError::unauthorized(e.to_string()))?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| ApiError::unauthorized("Invalid user ID in token"))?;

    let pending_secret = {
        let users = state.users.read().await;
        users
            .get(&user_id)
            .and_then(|u| u.mfa_pending_secret.clone())
            .ok_or_else(|| ApiError::bad_request("No pending MFA enrollment found; call /mfa/enroll first"))?
    };

    let valid = mfa_service::verify_code(&pending_secret, &body.code)
        .map_err(|e| ApiError::internal(e.to_string()))?;
    if !valid {
        return Err(ApiError::bad_request("Invalid TOTP code"));
    }

    // Activate MFA.
    {
        let mut users = state.users.write().await;
        if let Some(user) = users.get_mut(&user_id) {
            user.mfa_secret = Some(pending_secret);
            user.mfa_pending_secret = None;
            user.mfa_enabled = true;
        }
    }

    Ok(Json(serde_json::json!({ "message": "MFA enabled successfully" })))
}

/// POST /api/auth/mfa/verify
/// Requires mfa_pending JWT + TOTP code. Issues a full access JWT on success.
pub async fn mfa_verify(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<MfaVerifyRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    let token = bearer_from_headers(&headers)?;
    let claims = verify_mfa_pending_token(token, &state.jwt_secret)
        .map_err(|e| ApiError::unauthorized(e.to_string()))?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| ApiError::unauthorized("Invalid user ID in token"))?;

    let user = auth_service::get_user_by_id(user_id, &state)
        .await
        .ok_or_else(|| ApiError::not_found("User not found"))?;

    let mfa_secret = user
        .mfa_secret
        .as_deref()
        .ok_or_else(|| ApiError::bad_request("MFA is not configured for this account"))?;

    let valid = mfa_service::verify_code(mfa_secret, &body.code)
        .map_err(|e| ApiError::internal(e.to_string()))?;
    if !valid {
        return Err(ApiError::bad_request("Invalid TOTP code"));
    }

    let access_token = sign_access_token(&user, &state.jwt_secret)
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(AuthResponse {
        token: access_token,
        stage: "authenticated".to_string(),
        user: user_to_dto(&user),
    }))
}

/// DELETE /api/auth/mfa/unenroll
/// Requires access JWT + TOTP confirmation. Disables MFA on the account.
pub async fn mfa_unenroll(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<MfaUnenrollRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let token = bearer_from_headers(&headers)?;
    let claims = verify_access_token(token, &state.jwt_secret)
        .map_err(|e| ApiError::unauthorized(e.to_string()))?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| ApiError::unauthorized("Invalid user ID in token"))?;

    let mfa_secret = {
        let users = state.users.read().await;
        users
            .get(&user_id)
            .and_then(|u| u.mfa_secret.clone())
            .ok_or_else(|| ApiError::bad_request("MFA is not enabled on this account"))?
    };

    let valid = mfa_service::verify_code(&mfa_secret, &body.code)
        .map_err(|e| ApiError::internal(e.to_string()))?;
    if !valid {
        return Err(ApiError::bad_request("Invalid TOTP code"));
    }

    {
        let mut users = state.users.write().await;
        if let Some(user) = users.get_mut(&user_id) {
            user.mfa_enabled = false;
            user.mfa_secret = None;
            user.mfa_pending_secret = None;
        }
    }

    Ok(Json(serde_json::json!({ "message": "MFA disabled successfully" })))
}
