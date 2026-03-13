use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

// ── Domain structs ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionStatus {
    Online,
    Offline,
    Error,
}

impl Default for ConnectionStatus {
    fn default() -> Self {
        ConnectionStatus::Offline
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PermissionSubjectType {
    User,
    Group,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Robot {
    pub id:               Uuid,
    pub serial_number:    String,
    pub name:             String,
    pub model:            String,
    pub firmware_version: String,
    pub ip_address:       Option<String>,
    pub status:           ConnectionStatus,
    pub config:           Value,
    pub created_at:       DateTime<Utc>,
    pub updated_at:       DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobotApiKey {
    pub id:          Uuid,
    pub robot_id:    Uuid,
    pub name:        String,
    /// Full key stored in mock only — production would store a hash
    pub key:         String,
    /// First 8 chars of key — safe to display
    pub key_prefix:  String,
    pub expires_at:  Option<DateTime<Utc>>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub is_active:   bool,
    pub created_at:  DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobotPermission {
    pub id:           Uuid,
    pub robot_id:     Uuid,
    pub subject_type: PermissionSubjectType,
    pub subject_id:   Uuid,
    pub granted_by:   Uuid,
    pub created_at:   DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobotCertificate {
    pub id:          Uuid,
    pub robot_id:    Uuid,
    pub issued_at:   DateTime<Utc>,
    pub expires_at:  DateTime<Utc>,
    pub renewed_at:  Option<DateTime<Utc>>,
    pub is_valid:    bool,
}

// ── DTOs ──────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobotSummaryDto {
    pub id:               String,
    pub serial_number:    String,
    pub name:             String,
    pub model:            String,
    pub firmware_version: String,
    pub ip_address:       Option<String>,
    pub status:           ConnectionStatus,
    pub created_at:       String,
    pub updated_at:       String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobotDetailDto {
    pub id:               String,
    pub serial_number:    String,
    pub name:             String,
    pub model:            String,
    pub firmware_version: String,
    pub ip_address:       Option<String>,
    pub status:           ConnectionStatus,
    pub config:           Value,
    pub certificate:      Option<CertificateDto>,
    pub created_at:       String,
    pub updated_at:       String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyDto {
    pub id:          String,
    pub robot_id:    String,
    pub name:        String,
    pub key_prefix:  String,
    pub expires_at:  Option<String>,
    pub last_used_at: Option<String>,
    pub is_active:   bool,
    pub created_at:  String,
}

/// Returned only on key creation / rotation — includes full key
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyCreatedDto {
    pub id:         String,
    pub robot_id:   String,
    pub name:       String,
    pub key:        String,
    pub key_prefix: String,
    pub expires_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobotPermissionDto {
    pub id:           String,
    pub robot_id:     String,
    pub subject_type: PermissionSubjectType,
    pub subject_id:   String,
    pub granted_by:   String,
    pub created_at:   String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CertificateDto {
    pub id:         String,
    pub robot_id:   String,
    pub issued_at:  String,
    pub expires_at: String,
    pub renewed_at: Option<String>,
    pub is_valid:   bool,
    pub days_until_expiry: i64,
}

// ── Request bodies ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct RegisterRobotRequest {
    pub serial_number:    String,
    pub name:             String,
    pub model:            String,
    pub firmware_version: String,
    pub ip_address:       Option<String>,
    pub config:           Option<Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateRobotRequest {
    pub name:             Option<String>,
    pub model:            Option<String>,
    pub firmware_version: Option<String>,
    pub ip_address:       Option<String>,
    pub config:           Option<Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateApiKeyRequest {
    pub name:       String,
    pub expires_at: Option<String>, // RFC3339
}

#[derive(Debug, Clone, Deserialize)]
pub struct GrantPermissionRequest {
    pub subject_type: PermissionSubjectType,
    pub subject_id:   Uuid,
}

// ── Query params ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct RobotListQuery {
    pub status:   Option<String>,
    pub model:    Option<String>,
    pub search:   Option<String>,
    pub page:     Option<usize>,
    pub per_page: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobotPaginatedResponse<T> {
    pub data:     Vec<T>,
    pub total:    usize,
    pub page:     usize,
    pub per_page: usize,
}
