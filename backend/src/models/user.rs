use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    Admin,
    Moderator,
    Member,
}

impl Default for UserRole {
    fn default() -> Self {
        UserRole::Member
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub workos_id: String,
    pub email: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub role: UserRole,
    pub mfa_enabled: bool,
    /// Base32-encoded TOTP secret (active)
    pub mfa_secret: Option<String>,
    /// Base32-encoded TOTP secret pending confirmation during enrollment
    pub mfa_pending_secret: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl User {
    pub fn new(workos_id: String, email: String, name: String, avatar_url: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            workos_id,
            email,
            name,
            avatar_url,
            role: UserRole::Member,
            mfa_enabled: false,
            mfa_secret: None,
            mfa_pending_secret: None,
            created_at: Utc::now(),
        }
    }
}
