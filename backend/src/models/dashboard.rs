use serde::{Deserialize, Serialize};
use serde_json::Value;

// ── Public summary ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForumSummary {
    pub topic_count:    usize,
    pub reply_count:    usize,
    pub category_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiSummary {
    pub page_count:      usize,
    pub published_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoftwareSummary {
    pub package_count:   usize,
    pub total_downloads: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsersSummary {
    pub total_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicSummaryDto {
    pub forum:    ForumSummary,
    pub wiki:     WikiSummary,
    pub software: SoftwareSummary,
    pub users:    UsersSummary,
}

// ── Personal stats ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonalStatsDto {
    pub topics_created:      usize,
    pub replies_posted:      usize,
    pub bookmarks:           usize,
    pub reactions_given:     usize,
    pub notifications_unread: usize,
    pub groups_count:        usize,
    pub robots_accessible:   usize,
    pub reviews_written:     usize,
}

// ── Activity feed ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedEventType {
    ForumTopicCreated,
    ForumReply,
    WikiPublished,
    SoftwareReleased,
    GroupMemberJoined,
    RobotConnected,
    RobotDisconnected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedActor {
    pub id:         String,
    pub name:       String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityFeedItem {
    pub id:         String,
    #[serde(rename = "type")]
    pub event_type: FeedEventType,
    pub title:      String,
    pub body:       String,
    pub actor:      Option<FeedActor>,
    pub url:        String,
    pub metadata:   Value,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityFeedDto {
    pub items: Vec<ActivityFeedItem>,
    pub total: usize,
}

// ── System stats (admin) ──────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSystemStats {
    pub total:      usize,
    pub active:     usize,
    pub suspended:  usize,
    pub banned:     usize,
    pub admins:     usize,
    pub moderators: usize,
    pub members:    usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForumSystemStats {
    pub topics:          usize,
    pub replies:         usize,
    pub categories:      usize,
    pub reports_pending: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiSystemStats {
    pub total:     usize,
    pub published: usize,
    pub draft:     usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoftwareSystemStats {
    pub packages:        usize,
    pub versions:        usize,
    pub total_downloads: u64,
    pub reviews:         usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobotSystemStats {
    pub total:                usize,
    pub online:               usize,
    pub offline:              usize,
    pub error:                usize,
    pub certs_expiring_soon:  usize, // within 60 days
    pub certs_expired:        usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupSystemStats {
    pub total:   usize,
    pub members: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemStatsDto {
    pub users:    UserSystemStats,
    pub forum:    ForumSystemStats,
    pub wiki:     WikiSystemStats,
    pub software: SoftwareSystemStats,
    pub robots:   RobotSystemStats,
    pub groups:   GroupSystemStats,
}

// ── Query params ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct FeedQuery {
    pub limit: Option<usize>,
}
