use anyhow::{anyhow, Result};
use totp_rs::{Algorithm, Secret, TOTP};
use crate::models::auth::MfaEnrollResponse;

const ISSUER: &str = "DexHub";

/// Generate a new TOTP secret for `email`. Returns the base32 secret (to
/// store as `mfa_pending_secret`) and the enrollment response payload.
pub fn generate_enrollment(email: &str) -> Result<(String, MfaEnrollResponse)> {
    let secret = Secret::generate_secret();
    let secret_bytes = secret
        .to_bytes()
        .map_err(|e| anyhow!("Secret::to_bytes: {}", e))?;

    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        secret_bytes,
        Some(ISSUER.to_string()),
        email.to_string(),
    )
    .map_err(|e| anyhow!("TOTP::new: {:?}", e))?;

    let secret_base32 = totp.get_secret_base32();
    let qr_url = totp.get_url();

    Ok((
        secret_base32.clone(),
        MfaEnrollResponse {
            secret: secret_base32,
            qr_url,
        },
    ))
}

/// Verify a TOTP `code` against a stored base32 `secret`.
pub fn verify_code(secret_base32: &str, code: &str) -> Result<bool> {
    let secret = Secret::Encoded(secret_base32.to_string());
    let secret_bytes = secret
        .to_bytes()
        .map_err(|e| anyhow!("Secret::to_bytes: {}", e))?;

    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        secret_bytes,
        None,
        String::new(),
    )
    .map_err(|e| anyhow!("TOTP::new: {:?}", e))?;

    totp.check_current(code)
        .map_err(|e| anyhow!("TOTP time error: {}", e))
}
