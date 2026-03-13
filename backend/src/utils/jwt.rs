use anyhow::{anyhow, Result};
use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use crate::models::auth::{AccessClaims, MfaPendingClaims};
use crate::models::user::User;

const ACCESS_TOKEN_SECS: i64 = 60 * 60 * 24; // 24 hours
const MFA_PENDING_SECS: i64 = 60 * 5;         // 5 minutes

pub fn sign_access_token(user: &User, secret: &str) -> Result<String> {
    let now = Utc::now().timestamp() as usize;
    let claims = AccessClaims {
        sub: user.id.to_string(),
        email: user.email.clone(),
        name: user.name.clone(),
        stage: "authenticated".to_string(),
        exp: now + ACCESS_TOKEN_SECS as usize,
        iat: now,
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_bytes()))
        .map_err(|e| anyhow!("sign_access_token: {}", e))
}

pub fn sign_mfa_pending_token(user: &User, secret: &str) -> Result<String> {
    let now = Utc::now().timestamp() as usize;
    let claims = MfaPendingClaims {
        sub: user.id.to_string(),
        email: user.email.clone(),
        stage: "mfa_pending".to_string(),
        exp: now + MFA_PENDING_SECS as usize,
        iat: now,
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_bytes()))
        .map_err(|e| anyhow!("sign_mfa_pending_token: {}", e))
}

pub fn verify_access_token(token: &str, secret: &str) -> Result<AccessClaims> {
    let data = decode::<AccessClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|e| anyhow!("verify_access_token: {}", e))?;
    if data.claims.stage != "authenticated" {
        return Err(anyhow!("token stage is not 'authenticated'"));
    }
    Ok(data.claims)
}

pub fn verify_mfa_pending_token(token: &str, secret: &str) -> Result<MfaPendingClaims> {
    let data = decode::<MfaPendingClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|e| anyhow!("verify_mfa_pending_token: {}", e))?;
    if data.claims.stage != "mfa_pending" {
        return Err(anyhow!("token stage is not 'mfa_pending'"));
    }
    Ok(data.claims)
}

/// Extract Bearer token from "Authorization: Bearer <token>" header value.
pub fn extract_bearer(header_value: &str) -> Result<&str> {
    header_value
        .strip_prefix("Bearer ")
        .ok_or_else(|| anyhow!("Authorization header must start with 'Bearer '"))
}
