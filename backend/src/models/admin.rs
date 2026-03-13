use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

// ── Enums ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UserStatus {
    Active,
    Suspended,
    Banned,
}

impl Default for UserStatus {
    fn default() -> Self { UserStatus::Active }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    // Users
    UserRoleUpdated,
    UserStatusUpdated,
    // Forum
    TopicPinned, TopicUnpinned,
    TopicLocked, TopicUnlocked,
    TopicHidden, TopicUnhidden,
    TopicDeleted,
    ReplyHidden, ReplyDeleted,
    // Moderation
    ReportResolved, ReportDismissed,
    // Software
    PackageCreated, PackageDeleted, PackageFeatured, PackageUnfeatured,
    // Robot
    RobotRegistered, RobotDeleted,
    // Groups
    GroupDeleted,
    // Rules & Settings
    RuleCreated, RuleUpdated, RuleDeleted,
    SettingUpdated,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ResourceType {
    User, Topic, Reply, Report, Package, Robot, Group, Rule, Setting,
}

// ── Domain structs ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub id:            Uuid,
    pub action:        AuditAction,
    pub resource_type: ResourceType,
    pub resource_id:   Option<String>,
    pub actor_id:      Uuid,
    pub metadata:      Value,
    pub created_at:    DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunityRule {
    pub id:          Uuid,
    pub title:       String,
    pub description: String,
    pub order:       i32,
    pub created_by:  Uuid,
    pub created_at:  DateTime<Utc>,
    pub updated_at:  DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSetting {
    pub key:         String,
    pub value:       Value,
    pub description: String,
    pub updated_by:  Option<Uuid>,
    pub updated_at:  DateTime<Utc>,
}

// ── DTOs ──────────────────────────────────────────────────────────────────────

/// User metrics computed from forum/other stores
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserMetrics {
    pub topic_count:   usize,
    pub reply_count:   usize,
    pub report_count:  usize, // times reported
    pub warning_count: usize, // times warned (resolved reports against them)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminUserDto {
    pub id:          String,
    pub email:       String,
    pub name:        String,
    pub avatar_url:  Option<String>,
    pub role:        String,
    pub status:      UserStatus,
    pub mfa_enabled: bool,
    pub metrics:     UserMetrics,
    pub created_at:  String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogDto {
    pub id:            String,
    pub action:        AuditAction,
    pub resource_type: ResourceType,
    pub resource_id:   Option<String>,
    pub actor_id:      String,
    pub actor_name:    String,
    pub metadata:      Value,
    pub created_at:    String,
}

/// Enriched report for the moderation queue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModerationItemDto {
    pub id:              String,
    pub target_type:     String,
    pub target_id:       String,
    pub target_preview:  String, // first 200 chars of content
    pub reporter_id:     String,
    pub reporter_name:   String,
    pub reason:          String,
    pub description:     Option<String>,
    pub status:          String,
    pub resolved_by:     Option<String>,
    pub resolved_at:     Option<String>,
    pub created_at:      String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunityRuleDto {
    pub id:          String,
    pub title:       String,
    pub description: String,
    pub order:       i32,
    pub created_by:  String,
    pub created_at:  String,
    pub updated_at:  String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSettingDto {
    pub key:         String,
    pub value:       Value,
    pub description: String,
    pub updated_by:  Option<String>,
    pub updated_at:  String,
}

// ── Request bodies ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateUserRoleRequest {
    pub role: String, // "admin" | "moderator" | "member"
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateUserStatusRequest {
    pub status: UserStatus,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BulkModerationRequest {
    pub ids:    Vec<Uuid>,
    pub action: String, // "resolve" | "dismiss"
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateRuleRequest {
    pub title:       String,
    pub description: String,
    pub order:       Option<i32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateRuleRequest {
    pub title:       Option<String>,
    pub description: Option<String>,
    pub order:       Option<i32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateSettingRequest {
    pub value:       Value,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BulkUpdateSettingsRequest {
    pub settings: Vec<BulkSettingItem>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BulkSettingItem {
    pub key:   String,
    pub value: Value,
}

// ── Query params ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct AdminUserListQuery {
    pub search:   Option<String>,
    pub role:     Option<String>,
    pub status:   Option<String>,
    pub page:     Option<usize>,
    pub per_page: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuditLogQuery {
    pub action:        Option<AuditAction>,
    pub resource_type: Option<ResourceType>,
    pub actor_id:      Option<Uuid>,
    pub page:          Option<usize>,
    pub per_page:      Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModerationQueueQuery {
    pub status:   Option<String>, // "pending" | "resolved" | "dismissed"
    pub page:     Option<usize>,
    pub per_page: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminPaginatedResponse<T> {
    pub data:     Vec<T>,
    pub total:    usize,
    pub page:     usize,
    pub per_page: usize,
}
