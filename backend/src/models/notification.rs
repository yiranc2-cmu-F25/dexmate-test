use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

// ── Notification type ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum NotificationType {
    // Forum
    ForumReply,
    ForumReaction,
    ForumMention,
    ForumSolution,
    // Wiki
    WikiUpdate,
    // Software
    SoftwareUpdate,
    // Groups
    GroupInvitation,
    GroupRoleChange,
    GroupMemberJoined,
    // Robots
    RobotStatusChange,
    RobotCertExpiry,
    // System
    SystemAnnouncement,
}

impl NotificationType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ForumReply        => "forum_reply",
            Self::ForumReaction     => "forum_reaction",
            Self::ForumMention      => "forum_mention",
            Self::ForumSolution     => "forum_solution",
            Self::WikiUpdate        => "wiki_update",
            Self::SoftwareUpdate    => "software_update",
            Self::GroupInvitation   => "group_invitation",
            Self::GroupRoleChange   => "group_role_change",
            Self::GroupMemberJoined => "group_member_joined",
            Self::RobotStatusChange => "robot_status_change",
            Self::RobotCertExpiry   => "robot_cert_expiry",
            Self::SystemAnnouncement=> "system_announcement",
        }
    }

    /// All variants, used to seed default preferences
    pub fn all() -> Vec<Self> {
        vec![
            Self::ForumReply, Self::ForumReaction, Self::ForumMention, Self::ForumSolution,
            Self::WikiUpdate, Self::SoftwareUpdate,
            Self::GroupInvitation, Self::GroupRoleChange, Self::GroupMemberJoined,
            Self::RobotStatusChange, Self::RobotCertExpiry,
            Self::SystemAnnouncement,
        ]
    }
}

// ── Domain structs ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub id:        Uuid,
    pub user_id:   Uuid,
    pub kind:      NotificationType,
    pub title:     String,
    pub body:      String,
    pub metadata:  Value,
    pub is_read:   bool,
    pub read_at:   Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// Per-user, per-type channel preference
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationPreference {
    pub id:               Uuid,
    pub user_id:          Uuid,
    pub kind:             NotificationType,
    pub in_app_enabled:   bool,
    pub email_enabled:    bool,
    pub sms_enabled:      bool,
    pub updated_at:       DateTime<Utc>,
}

// ── DTOs ──────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationDto {
    pub id:         String,
    pub kind:       NotificationType,
    pub title:      String,
    pub body:       String,
    pub metadata:   Value,
    pub is_read:    bool,
    pub read_at:    Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationPreferenceDto {
    pub id:             String,
    pub kind:           NotificationType,
    pub in_app_enabled: bool,
    pub email_enabled:  bool,
    pub sms_enabled:    bool,
    pub updated_at:     String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnreadCountDto {
    pub count: usize,
}

// ── Request bodies ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct UpdatePreferenceRequest {
    pub in_app_enabled: Option<bool>,
    pub email_enabled:  Option<bool>,
    pub sms_enabled:    Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BulkPreferenceItem {
    pub kind:           NotificationType,
    pub in_app_enabled: Option<bool>,
    pub email_enabled:  Option<bool>,
    pub sms_enabled:    Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BulkUpdatePreferencesRequest {
    pub preferences: Vec<BulkPreferenceItem>,
}

// ── Query params ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct NotificationListQuery {
    pub unread_only: Option<bool>,
    pub kind:        Option<NotificationType>,
    pub page:        Option<usize>,
    pub per_page:    Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationPaginatedResponse {
    pub data:     Vec<NotificationDto>,
    pub total:    usize,
    pub unread:   usize,
    pub page:     usize,
    pub per_page: usize,
}
