use serde::{Deserialize, Serialize};

// ── JWT Claims ────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize)]
pub struct AccessClaims {
    /// user UUID
    pub sub: String,
    pub email: String,
    pub name: String,
    /// always "authenticated"
    pub stage: String,
    pub exp: usize,
    pub iat: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MfaPendingClaims {
    /// user UUID
    pub sub: String,
    pub email: String,
    /// always "mfa_pending"
    pub stage: String,
    pub exp: usize,
    pub iat: usize,
}

// ── Request bodies ────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct MfaVerifyRequest {
    pub code: String,
}

#[derive(Debug, Deserialize)]
pub struct MfaEnrollConfirmRequest {
    pub code: String,
}

#[derive(Debug, Deserialize)]
pub struct MfaUnenrollRequest {
    pub code: String,
}

// ── Response bodies ───────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub stage: String,
    pub user: UserDto,
}

#[derive(Debug, Serialize)]
pub struct MfaPendingResponse {
    pub token: String,
    pub stage: String,
}

#[derive(Debug, Serialize)]
pub struct MfaEnrollResponse {
    /// Base32 secret for manual entry
    pub secret: String,
    /// otpauth:// URL to render as QR code
    pub qr_url: String,
}

#[derive(Debug, Serialize)]
pub struct UserDto {
    pub id: String,
    pub email: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub mfa_enabled: bool,
    pub created_at: String,
}
