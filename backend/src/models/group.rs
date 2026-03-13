use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

// ── Domain structs ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GroupRole {
    Admin,
    Member,
}

impl Default for GroupRole {
    fn default() -> Self {
        GroupRole::Member
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InvitationStatus {
    Pending,
    Accepted,
    Declined,
    Expired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Group {
    pub id:          Uuid,
    pub name:        String,
    pub slug:        String,
    pub description: Option<String>,
    pub metadata:    Value,
    pub created_by:  Uuid,
    pub created_at:  DateTime<Utc>,
    pub updated_at:  DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupMember {
    pub id:        Uuid,
    pub group_id:  Uuid,
    pub user_id:   Uuid,
    pub role:      GroupRole,
    pub joined_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupInvitation {
    pub id:              Uuid,
    pub group_id:        Uuid,
    /// Unique token for accept/decline URLs
    pub token:           String,
    /// Set when inviting an existing user by ID
    pub invitee_user_id: Option<Uuid>,
    /// Set when inviting by email (may not be a registered user yet)
    pub invitee_email:   Option<String>,
    pub invited_by:      Uuid,
    pub role:            GroupRole,
    pub expires_at:      DateTime<Utc>,
    pub accepted_at:     Option<DateTime<Utc>>,
    pub declined_at:     Option<DateTime<Utc>>,
    pub created_at:      DateTime<Utc>,
}

impl GroupInvitation {
    pub fn status(&self) -> InvitationStatus {
        if self.accepted_at.is_some() {
            return InvitationStatus::Accepted;
        }
        if self.declined_at.is_some() {
            return InvitationStatus::Declined;
        }
        if self.expires_at < Utc::now() {
            return InvitationStatus::Expired;
        }
        InvitationStatus::Pending
    }
}

// ── DTOs ──────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupMemberDto {
    pub id:        String,
    pub group_id:  String,
    pub user_id:   String,
    pub name:      String,
    pub email:     String,
    pub avatar_url: Option<String>,
    pub role:      GroupRole,
    pub joined_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupSummaryDto {
    pub id:           String,
    pub name:         String,
    pub slug:         String,
    pub description:  Option<String>,
    pub member_count: usize,
    pub created_at:   String,
    pub updated_at:   String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupDetailDto {
    pub id:           String,
    pub name:         String,
    pub slug:         String,
    pub description:  Option<String>,
    pub metadata:     Value,
    pub member_count: usize,
    pub members:      Vec<GroupMemberDto>,
    pub created_at:   String,
    pub updated_at:   String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupInvitationDto {
    pub id:              String,
    pub group_id:        String,
    pub group_name:      String,
    pub token:           String,
    pub invitee_user_id: Option<String>,
    pub invitee_email:   Option<String>,
    pub invited_by:      String,
    pub role:            GroupRole,
    pub status:          InvitationStatus,
    pub expires_at:      String,
    pub accepted_at:     Option<String>,
    pub declined_at:     Option<String>,
    pub created_at:      String,
}

// ── Request bodies ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct CreateGroupRequest {
    pub name:        String,
    pub description: Option<String>,
    pub metadata:    Option<Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateGroupRequest {
    pub name:        Option<String>,
    pub description: Option<String>,
    pub metadata:    Option<Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InviteByUserRequest {
    pub user_id:    Uuid,
    pub role:       Option<GroupRole>,
    pub expires_at: Option<String>, // RFC3339
}

#[derive(Debug, Clone, Deserialize)]
pub struct InviteByEmailRequest {
    pub email:      String,
    pub role:       Option<GroupRole>,
    pub expires_at: Option<String>, // RFC3339
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateMemberRoleRequest {
    pub role: GroupRole,
}

// ── Query params ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct GroupListQuery {
    pub search:   Option<String>,
    pub page:     Option<usize>,
    pub per_page: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupPaginatedResponse<T> {
    pub data:     Vec<T>,
    pub total:    usize,
    pub page:     usize,
    pub per_page: usize,
}
