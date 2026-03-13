use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::models::user::{User, UserRole};
use crate::models::forum::{
    Bookmark, Category, Reaction, ReactionTarget, Reply, Report, ReportStatus, ReportTarget, Tag,
    Topic,
};
use crate::models::wiki::{WikiPage, WikiPageStatus, WikiVersion};
use crate::models::software::{PackageVersion, PlatformFile, Review, SoftwarePackage};
use crate::models::robot::{
    ConnectionStatus, PermissionSubjectType, Robot, RobotApiKey, RobotCertificate, RobotPermission,
};
use crate::models::admin::{AuditLog, CommunityRule, SystemSetting, UserStatus};
use crate::models::group::{Group, GroupMember, GroupInvitation, GroupRole};
use crate::models::notification::{Notification, NotificationPreference, NotificationType};
use crate::models::onboarding::{OnboardingPhase, OnboardingTask, UserOnboardingState, UserTaskProgress};

// ── Forum store ───────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct ForumStore {
    pub categories: Arc<RwLock<HashMap<Uuid, Category>>>,
    pub tags:       Arc<RwLock<HashMap<Uuid, Tag>>>,
    pub topics:     Arc<RwLock<HashMap<Uuid, Topic>>>,
    pub replies:    Arc<RwLock<HashMap<Uuid, Reply>>>,
    pub reactions:  Arc<RwLock<Vec<Reaction>>>,
    pub bookmarks:  Arc<RwLock<Vec<Bookmark>>>,
    pub reports:    Arc<RwLock<HashMap<Uuid, Report>>>,
}

// ── Wiki store ────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct WikiStore {
    pub pages:    Arc<RwLock<HashMap<Uuid, WikiPage>>>,
    pub versions: Arc<RwLock<Vec<WikiVersion>>>,
}

// ── Software store ────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct SoftwareStore {
    pub packages: Arc<RwLock<HashMap<Uuid, SoftwarePackage>>>,
    pub versions: Arc<RwLock<HashMap<Uuid, PackageVersion>>>,
    pub reviews:  Arc<RwLock<HashMap<Uuid, Review>>>,
}

// ── Admin store ───────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct AdminStore {
    pub user_statuses: Arc<RwLock<HashMap<Uuid, UserStatus>>>,
    pub audit_logs:    Arc<RwLock<Vec<AuditLog>>>,
    pub rules:         Arc<RwLock<HashMap<Uuid, CommunityRule>>>,
    pub settings:      Arc<RwLock<HashMap<String, SystemSetting>>>,
}

// ── Notification store ────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct NotificationStore {
    pub notifications: Arc<RwLock<Vec<Notification>>>,
    pub preferences:   Arc<RwLock<Vec<NotificationPreference>>>,
    /// Real-time broadcast channel: (user_id, json_payload)
    /// All WebSocket connections subscribe and filter by their own user_id.
    pub broadcaster:   tokio::sync::broadcast::Sender<(Uuid, String)>,
}

// ── Group store ───────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct GroupStore {
    pub groups:      Arc<RwLock<HashMap<Uuid, Group>>>,
    pub members:     Arc<RwLock<Vec<GroupMember>>>,
    pub invitations: Arc<RwLock<Vec<GroupInvitation>>>,
}

// ── Onboarding store ──────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct OnboardingStore {
    pub phases:   Arc<RwLock<HashMap<Uuid, OnboardingPhase>>>,
    pub tasks:    Arc<RwLock<HashMap<Uuid, OnboardingTask>>>,
    pub progress: Arc<RwLock<Vec<UserTaskProgress>>>,
    pub states:   Arc<RwLock<HashMap<Uuid, UserOnboardingState>>>,
}

// ── Robot store ───────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct RobotStore {
    pub robots:       Arc<RwLock<HashMap<Uuid, Robot>>>,
    pub api_keys:     Arc<RwLock<Vec<RobotApiKey>>>,
    pub permissions:  Arc<RwLock<Vec<RobotPermission>>>,
    pub certificates: Arc<RwLock<Vec<RobotCertificate>>>,
}

// ── App state ─────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct AppState {
    pub users:         Arc<RwLock<HashMap<Uuid, User>>>,
    pub admin:         AdminStore,
    pub forum:         ForumStore,
    pub groups:        GroupStore,
    pub notifications: NotificationStore,
    pub wiki:          WikiStore,
    pub software:      SoftwareStore,
    pub robots:        RobotStore,
    pub onboarding:    OnboardingStore,
    pub workos_client_id: String,
    pub workos_client_secret: String,
    pub workos_redirect_uri: String,
    pub frontend_url: String,
    pub jwt_secret: String,
}

// ── Fixed UUIDs for mock data ─────────────────────────────────────────────────

fn uid(s: &str) -> Uuid {
    Uuid::parse_str(s).unwrap()
}

fn ts(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
}

// Users
pub const ALICE_ID:   &str = "a1000000-0000-0000-0000-000000000001"; // admin
pub const BOB_ID:     &str = "b2000000-0000-0000-0000-000000000002"; // moderator
pub const CHARLIE_ID: &str = "c3000000-0000-0000-0000-000000000003"; // member
pub const DIANA_ID:   &str = "d4000000-0000-0000-0000-000000000004"; // member

// Categories
pub const CAT_GENERAL_ID:   &str = "11000000-0000-0000-0000-000000000001";
pub const CAT_ANNOUNCE_ID:  &str = "11000000-0000-0000-0000-000000000002";
pub const CAT_SUPPORT_ID:   &str = "11000000-0000-0000-0000-000000000003";

// Tags
pub const TAG_BUG_ID:      &str = "22000000-0000-0000-0000-000000000001";
pub const TAG_FEATURE_ID:  &str = "22000000-0000-0000-0000-000000000002";
pub const TAG_QUESTION_ID: &str = "22000000-0000-0000-0000-000000000003";
pub const TAG_NEWS_ID:     &str = "22000000-0000-0000-0000-000000000004";
pub const TAG_TUTORIAL_ID: &str = "22000000-0000-0000-0000-000000000005";

// Topics
pub const TOPIC_1_ID: &str = "33000000-0000-0000-0000-000000000001";
pub const TOPIC_2_ID: &str = "33000000-0000-0000-0000-000000000002";
pub const TOPIC_3_ID: &str = "33000000-0000-0000-0000-000000000003";
pub const TOPIC_4_ID: &str = "33000000-0000-0000-0000-000000000004";
pub const TOPIC_5_ID: &str = "33000000-0000-0000-0000-000000000005";
pub const TOPIC_6_ID: &str = "33000000-0000-0000-0000-000000000006";

// Replies
pub const REPLY_1_ID: &str = "44000000-0000-0000-0000-000000000001";
pub const REPLY_2_ID: &str = "44000000-0000-0000-0000-000000000002";
pub const REPLY_3_ID: &str = "44000000-0000-0000-0000-000000000003";
pub const REPLY_4_ID: &str = "44000000-0000-0000-0000-000000000004";
pub const REPLY_5_ID: &str = "44000000-0000-0000-0000-000000000005";
pub const REPLY_6_ID: &str = "44000000-0000-0000-0000-000000000006";
pub const REPLY_7_ID: &str = "44000000-0000-0000-0000-000000000007";
pub const REPLY_8_ID: &str = "44000000-0000-0000-0000-000000000008";

// Robots
pub const ROBOT_1_ID: &str = "77000000-0000-0000-0000-000000000001";
pub const ROBOT_2_ID: &str = "77000000-0000-0000-0000-000000000002";
pub const ROBOT_3_ID: &str = "77000000-0000-0000-0000-000000000003";
pub const ROBOT_4_ID: &str = "77000000-0000-0000-0000-000000000004";

impl AppState {
    pub fn new() -> Self {
        let users         = seed_users();
        let admin         = seed_admin();
        let forum         = seed_forum();
        let groups        = seed_groups();
        let notifications = seed_notifications();
        let wiki          = seed_wiki();
        let software      = seed_software();
        let robots        = seed_robots();
        let onboarding    = seed_onboarding();

        Self {
            users: Arc::new(RwLock::new(users)),
            admin,
            forum,
            groups,
            notifications,
            wiki,
            software,
            robots,
            onboarding,
            workos_client_id: std::env::var("WORKOS_CLIENT_ID").unwrap_or_default(),
            workos_client_secret: std::env::var("WORKOS_CLIENT_SECRET").unwrap_or_default(),
            workos_redirect_uri: std::env::var("WORKOS_REDIRECT_URI")
                .unwrap_or_else(|_| "http://localhost:8080/api/auth/workos/callback".to_string()),
            frontend_url: std::env::var("FRONTEND_URL")
                .unwrap_or_else(|_| "http://localhost:5173".to_string()),
            jwt_secret: std::env::var("JWT_SECRET")
                .unwrap_or_else(|_| "dev_jwt_secret_change_in_production".to_string()),
        }
    }
}

// ── Seeding ───────────────────────────────────────────────────────────────────

fn seed_users() -> HashMap<Uuid, User> {
    let mut map = HashMap::new();

    let mut alice = User::new(
        "workos_alice".to_string(),
        "alice@dexmate.ai".to_string(),
        "Alice Chen".to_string(),
        Some("https://api.dicebear.com/7.x/avataaars/svg?seed=alice".to_string()),
    );
    alice.id = uid(ALICE_ID);
    alice.role = UserRole::Admin;
    alice.created_at = ts("2024-01-01T00:00:00Z");

    let mut bob = User::new(
        "workos_bob".to_string(),
        "bob@dexmate.ai".to_string(),
        "Bob Martinez".to_string(),
        Some("https://api.dicebear.com/7.x/avataaars/svg?seed=bob".to_string()),
    );
    bob.id = uid(BOB_ID);
    bob.role = UserRole::Moderator;
    bob.created_at = ts("2024-01-15T00:00:00Z");

    let mut charlie = User::new(
        "workos_charlie".to_string(),
        "charlie@example.com".to_string(),
        "Charlie Kim".to_string(),
        Some("https://api.dicebear.com/7.x/avataaars/svg?seed=charlie".to_string()),
    );
    charlie.id = uid(CHARLIE_ID);
    charlie.created_at = ts("2024-02-01T00:00:00Z");

    let mut diana = User::new(
        "workos_diana".to_string(),
        "diana@example.com".to_string(),
        "Diana Patel".to_string(),
        Some("https://api.dicebear.com/7.x/avataaars/svg?seed=diana".to_string()),
    );
    diana.id = uid(DIANA_ID);
    diana.created_at = ts("2024-02-15T00:00:00Z");

    map.insert(alice.id, alice);
    map.insert(bob.id, bob);
    map.insert(charlie.id, charlie);
    map.insert(diana.id, diana);
    map
}

fn seed_forum() -> ForumStore {
    let categories = seed_categories();
    let tags = seed_tags();
    let topics = seed_topics();
    let replies = seed_replies();
    let reactions = seed_reactions();
    let bookmarks = seed_bookmarks();
    let reports = seed_reports();

    ForumStore {
        categories: Arc::new(RwLock::new(categories)),
        tags:       Arc::new(RwLock::new(tags)),
        topics:     Arc::new(RwLock::new(topics)),
        replies:    Arc::new(RwLock::new(replies)),
        reactions:  Arc::new(RwLock::new(reactions)),
        bookmarks:  Arc::new(RwLock::new(bookmarks)),
        reports:    Arc::new(RwLock::new(reports)),
    }
}

fn seed_categories() -> HashMap<Uuid, Category> {
    let mut map = HashMap::new();

    let cats = vec![
        Category {
            id: uid(CAT_GENERAL_ID),
            name: "General Discussion".to_string(),
            slug: "general-discussion".to_string(),
            color: "#3B82F6".to_string(),
            icon: "💬".to_string(),
            display_order: 1,
            created_at: ts("2024-01-01T00:00:00Z"),
            updated_at: ts("2024-01-01T00:00:00Z"),
        },
        Category {
            id: uid(CAT_ANNOUNCE_ID),
            name: "Announcements".to_string(),
            slug: "announcements".to_string(),
            color: "#EF4444".to_string(),
            icon: "📢".to_string(),
            display_order: 2,
            created_at: ts("2024-01-01T00:00:00Z"),
            updated_at: ts("2024-01-01T00:00:00Z"),
        },
        Category {
            id: uid(CAT_SUPPORT_ID),
            name: "Technical Support".to_string(),
            slug: "technical-support".to_string(),
            color: "#10B981".to_string(),
            icon: "🔧".to_string(),
            display_order: 3,
            created_at: ts("2024-01-01T00:00:00Z"),
            updated_at: ts("2024-01-01T00:00:00Z"),
        },
    ];
    for c in cats { map.insert(c.id, c); }
    map
}

fn seed_tags() -> HashMap<Uuid, Tag> {
    let mut map = HashMap::new();
    let tags = vec![
        Tag { id: uid(TAG_BUG_ID),      name: "bug".to_string(),      slug: "bug".to_string(),      created_at: ts("2024-01-01T00:00:00Z") },
        Tag { id: uid(TAG_FEATURE_ID),  name: "feature".to_string(),  slug: "feature".to_string(),  created_at: ts("2024-01-01T00:00:00Z") },
        Tag { id: uid(TAG_QUESTION_ID), name: "question".to_string(), slug: "question".to_string(), created_at: ts("2024-01-01T00:00:00Z") },
        Tag { id: uid(TAG_NEWS_ID),     name: "news".to_string(),     slug: "news".to_string(),     created_at: ts("2024-01-01T00:00:00Z") },
        Tag { id: uid(TAG_TUTORIAL_ID), name: "tutorial".to_string(), slug: "tutorial".to_string(), created_at: ts("2024-01-01T00:00:00Z") },
    ];
    for t in tags { map.insert(t.id, t); }
    map
}

fn seed_topics() -> HashMap<Uuid, Topic> {
    let mut map = HashMap::new();
    let topics = vec![
        Topic {
            id: uid(TOPIC_1_ID),
            category_id: uid(CAT_GENERAL_ID),
            author_id: uid(ALICE_ID),
            title: "Welcome to DexHub Community!".to_string(),
            content: "<p>Welcome everyone! This is the official community forum for DexHub. Feel free to introduce yourself, ask questions, and share your experiences with our robotic platform.</p><p>Please review our community guidelines before posting.</p>".to_string(),
            is_pinned: true,
            is_locked: false,
            is_hidden: false,
            view_count: 1523,
            tag_ids: vec![uid(TAG_NEWS_ID)],
            created_at: ts("2024-01-10T08:00:00Z"),
            updated_at: ts("2024-01-10T08:00:00Z"),
        },
        Topic {
            id: uid(TOPIC_2_ID),
            category_id: uid(CAT_ANNOUNCE_ID),
            author_id: uid(ALICE_ID),
            title: "DexHub v2.0 Release Notes".to_string(),
            content: "<p>We are excited to announce the release of DexHub v2.0!</p><ul><li>New robot management dashboard</li><li>Improved API performance</li><li>Multi-platform package support</li><li>Enhanced security features</li></ul><p>Please update your firmware to take advantage of the new features.</p>".to_string(),
            is_pinned: false,
            is_locked: true,
            is_hidden: false,
            view_count: 892,
            tag_ids: vec![uid(TAG_NEWS_ID), uid(TAG_FEATURE_ID)],
            created_at: ts("2024-02-01T10:00:00Z"),
            updated_at: ts("2024-02-01T10:00:00Z"),
        },
        Topic {
            id: uid(TOPIC_3_ID),
            category_id: uid(CAT_SUPPORT_ID),
            author_id: uid(CHARLIE_ID),
            title: "How to configure robot API keys for production?".to_string(),
            content: "<p>Hi all, I'm trying to set up API keys for my robot fleet in production. I've read the docs but I'm not sure about the best practices for key rotation and expiration settings.</p><p>Specifically:</p><ol><li>What expiration period is recommended?</li><li>How do I automate key rotation?</li><li>Can I assign different permissions to different keys?</li></ol>".to_string(),
            is_pinned: false,
            is_locked: false,
            is_hidden: false,
            view_count: 345,
            tag_ids: vec![uid(TAG_QUESTION_ID)],
            created_at: ts("2024-02-10T14:30:00Z"),
            updated_at: ts("2024-02-10T14:30:00Z"),
        },
        Topic {
            id: uid(TOPIC_4_ID),
            category_id: uid(CAT_GENERAL_ID),
            author_id: uid(DIANA_ID),
            title: "Share your robot automation scripts!".to_string(),
            content: "<p>I thought it would be great to have a thread where we can share useful automation scripts for our robots. I'll start with a Python script for automated certificate renewal:</p><pre><code>import dexhub\nclient = dexhub.Client(api_key='your_key')\nfor robot in client.robots.list():\n    if robot.cert_expires_in_days < 30:\n        client.robots.renew_certificate(robot.id)\n</code></pre>".to_string(),
            is_pinned: false,
            is_locked: false,
            is_hidden: false,
            view_count: 178,
            tag_ids: vec![uid(TAG_TUTORIAL_ID), uid(TAG_FEATURE_ID)],
            created_at: ts("2024-02-15T09:00:00Z"),
            updated_at: ts("2024-02-15T09:00:00Z"),
        },
        Topic {
            id: uid(TOPIC_5_ID),
            category_id: uid(CAT_GENERAL_ID),
            author_id: uid(BOB_ID),
            title: "[Hidden] Spam post removed".to_string(),
            content: "<p>This post was hidden by moderation.</p>".to_string(),
            is_pinned: false,
            is_locked: false,
            is_hidden: true,
            view_count: 12,
            tag_ids: vec![],
            created_at: ts("2024-02-20T16:00:00Z"),
            updated_at: ts("2024-02-20T16:00:00Z"),
        },
        Topic {
            id: uid(TOPIC_6_ID),
            category_id: uid(CAT_SUPPORT_ID),
            author_id: uid(CHARLIE_ID),
            title: "Robot shows offline status intermittently".to_string(),
            content: "<p>My robot (model DX-500) keeps showing as offline even when it's physically connected and responsive. The status flips between online and error every few minutes.</p><p>Firmware version: 2.1.4<br/>Network: Local LAN<br/>IP: Static</p><p>Any ideas?</p>".to_string(),
            is_pinned: false,
            is_locked: false,
            is_hidden: false,
            view_count: 234,
            tag_ids: vec![uid(TAG_BUG_ID), uid(TAG_QUESTION_ID)],
            created_at: ts("2024-02-25T11:00:00Z"),
            updated_at: ts("2024-02-25T11:00:00Z"),
        },
    ];
    for t in topics { map.insert(t.id, t); }
    map
}

fn seed_replies() -> HashMap<Uuid, Reply> {
    let mut map = HashMap::new();
    let replies = vec![
        // Topic 1 replies
        Reply {
            id: uid(REPLY_1_ID),
            topic_id: uid(TOPIC_1_ID),
            author_id: uid(CHARLIE_ID),
            parent_id: None,
            content: "<p>Thanks for setting this up! Really excited to be part of the DexHub community. Looking forward to sharing ideas and getting support.</p>".to_string(),
            is_hidden: false,
            is_solution: false,
            created_at: ts("2024-01-10T09:30:00Z"),
            updated_at: ts("2024-01-10T09:30:00Z"),
        },
        Reply {
            id: uid(REPLY_2_ID),
            topic_id: uid(TOPIC_1_ID),
            author_id: uid(DIANA_ID),
            parent_id: Some(uid(REPLY_1_ID)),
            content: "<p>Same here! The robot management features look incredible. Can't wait to see what the community builds.</p>".to_string(),
            is_hidden: false,
            is_solution: false,
            created_at: ts("2024-01-10T10:00:00Z"),
            updated_at: ts("2024-01-10T10:00:00Z"),
        },
        // Topic 3 replies (support question with accepted solution)
        Reply {
            id: uid(REPLY_3_ID),
            topic_id: uid(TOPIC_3_ID),
            author_id: uid(BOB_ID),
            parent_id: None,
            content: "<p>Great question! Here are the best practices for API key management in production:</p><ol><li><strong>Expiration:</strong> We recommend 90-day expiration for production keys with automated rotation.</li><li><strong>Rotation:</strong> Use our rotation endpoint <code>POST /api/robots/{id}/api-keys/{keyId}/rotate</code> — it atomically generates a new key and invalidates the old one.</li><li><strong>Permissions:</strong> Currently API keys inherit robot-level permissions. Per-key permissions are on our roadmap!</li></ol>".to_string(),
            is_hidden: false,
            is_solution: true,
            created_at: ts("2024-02-10T16:00:00Z"),
            updated_at: ts("2024-02-10T16:00:00Z"),
        },
        Reply {
            id: uid(REPLY_4_ID),
            topic_id: uid(TOPIC_3_ID),
            author_id: uid(DIANA_ID),
            parent_id: None,
            content: "<p>I'd also recommend setting up a monitoring alert for keys expiring within 14 days. We use a cron job that calls <code>GET /api/robots/{id}/api-keys</code> and checks the <code>expires_at</code> field.</p>".to_string(),
            is_hidden: false,
            is_solution: false,
            created_at: ts("2024-02-10T17:30:00Z"),
            updated_at: ts("2024-02-10T17:30:00Z"),
        },
        // Topic 4 replies
        Reply {
            id: uid(REPLY_5_ID),
            topic_id: uid(TOPIC_4_ID),
            author_id: uid(ALICE_ID),
            parent_id: None,
            content: "<p>Love this thread! Here's a Bash one-liner to check certificate status for all robots:</p><pre><code>curl -s -H 'Authorization: Bearer $TOKEN' https://api.dexhub.io/api/robots | jq '.[] | {name, cert_expires_at}'</code></pre>".to_string(),
            is_hidden: false,
            is_solution: false,
            created_at: ts("2024-02-15T10:00:00Z"),
            updated_at: ts("2024-02-15T10:00:00Z"),
        },
        // Topic 6 replies (intermittent offline)
        Reply {
            id: uid(REPLY_6_ID),
            topic_id: uid(TOPIC_6_ID),
            author_id: uid(BOB_ID),
            parent_id: None,
            content: "<p>This sounds like a known issue with firmware 2.1.4 and DHCP lease renewals on some network configurations. Try upgrading to 2.1.5 which has a fix for the connection state machine. You can download it from the Software Hub.</p>".to_string(),
            is_hidden: false,
            is_solution: false,
            created_at: ts("2024-02-25T13:00:00Z"),
            updated_at: ts("2024-02-25T13:00:00Z"),
        },
        Reply {
            id: uid(REPLY_7_ID),
            topic_id: uid(TOPIC_6_ID),
            author_id: uid(CHARLIE_ID),
            parent_id: Some(uid(REPLY_6_ID)),
            content: "<p>Updated to 2.1.5 and the issue is gone! Thanks Bob. Marking this as solved.</p>".to_string(),
            is_hidden: false,
            is_solution: true,
            created_at: ts("2024-02-26T09:00:00Z"),
            updated_at: ts("2024-02-26T09:00:00Z"),
        },
        Reply {
            id: uid(REPLY_8_ID),
            topic_id: uid(TOPIC_6_ID),
            author_id: uid(DIANA_ID),
            parent_id: None,
            content: "<p>Had the same problem! Upvoting this — firmware 2.1.5 fixed it for me too.</p>".to_string(),
            is_hidden: false,
            is_solution: false,
            created_at: ts("2024-02-26T10:30:00Z"),
            updated_at: ts("2024-02-26T10:30:00Z"),
        },
    ];
    for r in replies { map.insert(r.id, r); }
    map
}

fn seed_reactions() -> Vec<Reaction> {
    vec![
        Reaction { id: Uuid::new_v4(), user_id: uid(CHARLIE_ID), target_type: ReactionTarget::Topic, target_id: uid(TOPIC_1_ID), emoji: "👍".to_string(), created_at: ts("2024-01-11T00:00:00Z") },
        Reaction { id: Uuid::new_v4(), user_id: uid(DIANA_ID),   target_type: ReactionTarget::Topic, target_id: uid(TOPIC_1_ID), emoji: "👍".to_string(), created_at: ts("2024-01-11T01:00:00Z") },
        Reaction { id: Uuid::new_v4(), user_id: uid(BOB_ID),     target_type: ReactionTarget::Topic, target_id: uid(TOPIC_1_ID), emoji: "🎉".to_string(), created_at: ts("2024-01-11T02:00:00Z") },
        Reaction { id: Uuid::new_v4(), user_id: uid(ALICE_ID),   target_type: ReactionTarget::Topic, target_id: uid(TOPIC_2_ID), emoji: "📌".to_string(), created_at: ts("2024-02-02T00:00:00Z") },
        Reaction { id: Uuid::new_v4(), user_id: uid(CHARLIE_ID), target_type: ReactionTarget::Topic, target_id: uid(TOPIC_2_ID), emoji: "🎉".to_string(), created_at: ts("2024-02-02T01:00:00Z") },
        Reaction { id: Uuid::new_v4(), user_id: uid(ALICE_ID),   target_type: ReactionTarget::Reply, target_id: uid(REPLY_3_ID), emoji: "👍".to_string(), created_at: ts("2024-02-11T00:00:00Z") },
        Reaction { id: Uuid::new_v4(), user_id: uid(CHARLIE_ID), target_type: ReactionTarget::Reply, target_id: uid(REPLY_3_ID), emoji: "👍".to_string(), created_at: ts("2024-02-11T01:00:00Z") },
        Reaction { id: Uuid::new_v4(), user_id: uid(DIANA_ID),   target_type: ReactionTarget::Reply, target_id: uid(REPLY_3_ID), emoji: "❤️".to_string(), created_at: ts("2024-02-11T02:00:00Z") },
    ]
}

fn seed_bookmarks() -> Vec<Bookmark> {
    vec![
        Bookmark { id: Uuid::new_v4(), user_id: uid(CHARLIE_ID), topic_id: uid(TOPIC_1_ID), created_at: ts("2024-01-12T00:00:00Z") },
        Bookmark { id: Uuid::new_v4(), user_id: uid(CHARLIE_ID), topic_id: uid(TOPIC_3_ID), created_at: ts("2024-02-11T00:00:00Z") },
        Bookmark { id: Uuid::new_v4(), user_id: uid(DIANA_ID),   topic_id: uid(TOPIC_4_ID), created_at: ts("2024-02-16T00:00:00Z") },
    ]
}

fn seed_reports() -> HashMap<Uuid, Report> {
    let mut map = HashMap::new();
    let r = Report {
        id: Uuid::new_v4(),
        reporter_id: uid(ALICE_ID),
        target_type: ReportTarget::Topic,
        target_id: uid(TOPIC_5_ID),
        reason: "spam".to_string(),
        description: Some("Repeated spam content, not relevant to robotic platform".to_string()),
        status: ReportStatus::Resolved,
        resolved_by: Some(uid(BOB_ID)),
        resolved_at: Some(ts("2024-02-20T17:00:00Z")),
        created_at: ts("2024-02-20T16:30:00Z"),
    };
    map.insert(r.id, r);
    map
}

// ── Wiki seed data ────────────────────────────────────────────────────────────

pub const WIKI_P1_ID: &str = "55000000-0000-0000-0000-000000000001";
pub const WIKI_P2_ID: &str = "55000000-0000-0000-0000-000000000002";
pub const WIKI_P3_ID: &str = "55000000-0000-0000-0000-000000000003";
pub const WIKI_P4_ID: &str = "55000000-0000-0000-0000-000000000004";
pub const WIKI_P5_ID: &str = "55000000-0000-0000-0000-000000000005";
pub const WIKI_P6_ID: &str = "55000000-0000-0000-0000-000000000006";
pub const WIKI_P7_ID: &str = "55000000-0000-0000-0000-000000000007";
pub const WIKI_P8_ID: &str = "55000000-0000-0000-0000-000000000008";

fn seed_wiki() -> WikiStore {
    let pages = seed_wiki_pages();
    let versions = seed_wiki_versions();
    WikiStore {
        pages:    Arc::new(RwLock::new(pages)),
        versions: Arc::new(RwLock::new(versions)),
    }
}

fn seed_wiki_pages() -> HashMap<Uuid, WikiPage> {
    let mut map = HashMap::new();
    let pages = vec![
        WikiPage {
            id: uid(WIKI_P1_ID),
            parent_id: None,
            title: "Getting Started".to_string(),
            slug: "getting-started".to_string(),
            content: "<h1>Getting Started with DexHub</h1><p>Welcome to DexHub, the comprehensive platform for managing your robotic fleet. This section will guide you through everything you need to know to get up and running.</p><h2>Overview</h2><p>DexHub provides a unified interface for:</p><ul><li>Managing robots and their configurations</li><li>Distributing software packages to your fleet</li><li>Collaborating with your team through the forum and wiki</li><li>Monitoring device health and connectivity</li></ul><p>Start with the <a href='/wiki/installation-guide'>Installation Guide</a> to set up your environment.</p>".to_string(),
            status: WikiPageStatus::Published,
            author_id: uid(ALICE_ID),
            display_order: 1,
            created_at: ts("2024-01-05T09:00:00Z"),
            updated_at: ts("2024-01-20T14:00:00Z"),
            published_at: Some(ts("2024-01-05T10:00:00Z")),
        },
        WikiPage {
            id: uid(WIKI_P2_ID),
            parent_id: Some(uid(WIKI_P1_ID)),
            title: "Installation Guide".to_string(),
            slug: "installation-guide".to_string(),
            content: "<h1>Installation Guide</h1><h2>Prerequisites</h2><ul><li>Node.js 18+</li><li>Rust 1.75+</li><li>A DexHub account with <code>@dexmate.ai</code> email (for wiki editing)</li></ul><h2>Backend Setup</h2><pre><code>git clone https://github.com/dexmate/dexhub\ncd dexhub/backend\ncp .env.example .env\n# Edit .env with your credentials\ncargo run</code></pre><h2>Frontend Setup</h2><pre><code>cd ../frontend\nnpm install\nnpm run dev</code></pre><p>The backend will start on <code>http://localhost:8080</code> and the frontend on <code>http://localhost:5173</code>.</p>".to_string(),
            status: WikiPageStatus::Published,
            author_id: uid(ALICE_ID),
            display_order: 1,
            created_at: ts("2024-01-05T11:00:00Z"),
            updated_at: ts("2024-01-05T11:00:00Z"),
            published_at: Some(ts("2024-01-05T11:30:00Z")),
        },
        WikiPage {
            id: uid(WIKI_P3_ID),
            parent_id: Some(uid(WIKI_P1_ID)),
            title: "Quick Start Guide".to_string(),
            slug: "quick-start-guide".to_string(),
            content: "<h1>Quick Start Guide</h1><p>Get up and running in 5 minutes.</p><h2>Step 1: Register your first robot</h2><p>Navigate to <strong>Robot Management → Add Robot</strong> and enter your robot's serial number.</p><h2>Step 2: Generate an API key</h2><p>In the robot detail page, click <strong>API Keys → Generate Key</strong>. Copy the key — it will only be shown once.</p><h2>Step 3: Connect your robot</h2><pre><code>export DEXHUB_API_KEY=your_key_here\ncurl -X POST https://localhost:8080/api/robots/{id}/connect \\\n  -H 'Authorization: Bearer $DEXHUB_API_KEY'</code></pre><h2>Step 4: Install a package</h2><p>Browse the Software Hub and click <strong>Install</strong> on any package to push it to your robot.</p>".to_string(),
            status: WikiPageStatus::Published,
            author_id: uid(BOB_ID),
            display_order: 2,
            created_at: ts("2024-01-08T10:00:00Z"),
            updated_at: ts("2024-01-08T10:00:00Z"),
            published_at: Some(ts("2024-01-08T10:30:00Z")),
        },
        WikiPage {
            id: uid(WIKI_P4_ID),
            parent_id: None,
            title: "Robot Management".to_string(),
            slug: "robot-management".to_string(),
            content: "<h1>Robot Management</h1><p>The Robot Management module is the core of DexHub, allowing you to register, configure, and control your robotic fleet at scale.</p><h2>Key Concepts</h2><dl><dt>Serial Number</dt><dd>The unique hardware identifier for each robot. Cannot be changed after registration.</dd><dt>API Keys</dt><dd>Authentication credentials for programmatic robot access. Supports multiple keys per robot with expiration and rotation.</dd><dt>Certificate</dt><dd>TLS certificate for secure communication. Must be renewed annually.</dd><dt>Permissions</dt><dd>Granular access control — assign access to individual users or groups.</dd></dl>".to_string(),
            status: WikiPageStatus::Published,
            author_id: uid(ALICE_ID),
            display_order: 2,
            created_at: ts("2024-01-10T09:00:00Z"),
            updated_at: ts("2024-02-01T15:00:00Z"),
            published_at: Some(ts("2024-01-10T09:30:00Z")),
        },
        WikiPage {
            id: uid(WIKI_P5_ID),
            parent_id: Some(uid(WIKI_P4_ID)),
            title: "API Key Management".to_string(),
            slug: "api-key-management".to_string(),
            content: "<h1>API Key Management</h1><p>API keys provide secure programmatic access to individual robots. Each robot can have multiple active keys.</p><h2>Creating a Key</h2><p><code>POST /api/robots/{id}/api-keys</code></p><pre><code>{\n  \"name\": \"Production CI/CD\",\n  \"expires_at\": \"2025-01-01T00:00:00Z\"\n}</code></pre><h2>Key Rotation</h2><p>Rotate a key without downtime using the rotate endpoint. The old key is invalidated immediately:</p><p><code>POST /api/robots/{id}/api-keys/{keyId}/rotate</code></p><h2>Best Practices</h2><ul><li>Set a 90-day expiration for production keys</li><li>Use descriptive names to track key purpose</li><li>Revoke unused keys immediately</li><li>Automate rotation with a CI/CD pipeline</li></ul>".to_string(),
            status: WikiPageStatus::Published,
            author_id: uid(BOB_ID),
            display_order: 1,
            created_at: ts("2024-01-12T11:00:00Z"),
            updated_at: ts("2024-01-25T09:00:00Z"),
            published_at: Some(ts("2024-01-12T11:30:00Z")),
        },
        WikiPage {
            id: uid(WIKI_P6_ID),
            parent_id: Some(uid(WIKI_P4_ID)),
            title: "Certificate Renewal".to_string(),
            slug: "certificate-renewal".to_string(),
            content: "<h1>Certificate Renewal</h1><p>Each robot uses a TLS certificate for secure communication. Certificates expire annually and must be renewed to maintain connectivity.</p><h2>Checking Expiration</h2><p>View certificate status on the robot detail page, or via API:</p><p><code>GET /api/robots/{id}</code> — check the <code>cert_expires_at</code> field.</p><h2>Renewal Process</h2><ol><li>Navigate to the robot detail page</li><li>Click <strong>Certificate → Renew</strong></li><li>Download the new certificate bundle</li><li>Deploy to the robot using the firmware update mechanism</li></ol><h2>Automated Renewal</h2><p>Use the DexHub CLI to automate renewal across your fleet:</p><pre><code>dexhub certs renew --expiring-within 30d --fleet production</code></pre><blockquote><p>⚠️ Robots with expired certificates will show as <code>error</code> status and cannot receive commands until renewed.</p></blockquote>".to_string(),
            status: WikiPageStatus::Published,
            author_id: uid(ALICE_ID),
            display_order: 2,
            created_at: ts("2024-01-15T14:00:00Z"),
            updated_at: ts("2024-01-15T14:00:00Z"),
            published_at: Some(ts("2024-01-15T14:30:00Z")),
        },
        WikiPage {
            id: uid(WIKI_P7_ID),
            parent_id: None,
            title: "Development Guide".to_string(),
            slug: "development-guide".to_string(),
            content: "<h1>Development Guide</h1><p>This section covers contributing to DexHub and extending the platform.</p><p><em>This page is a work in progress.</em></p>".to_string(),
            status: WikiPageStatus::Draft,
            author_id: uid(ALICE_ID),
            display_order: 3,
            created_at: ts("2024-03-01T10:00:00Z"),
            updated_at: ts("2024-03-01T10:00:00Z"),
            published_at: None,
        },
        WikiPage {
            id: uid(WIKI_P8_ID),
            parent_id: Some(uid(WIKI_P7_ID)),
            title: "Contributing Guidelines".to_string(),
            slug: "contributing-guidelines".to_string(),
            content: "<h1>Contributing Guidelines</h1><p>We welcome contributions from the DexHub team. Please follow these guidelines when submitting changes.</p><p><em>Draft — more content coming soon.</em></p>".to_string(),
            status: WikiPageStatus::Draft,
            author_id: uid(BOB_ID),
            display_order: 1,
            created_at: ts("2024-03-02T09:00:00Z"),
            updated_at: ts("2024-03-02T09:00:00Z"),
            published_at: None,
        },
    ];
    for p in pages { map.insert(p.id, p); }
    map
}

fn seed_wiki_versions() -> Vec<WikiVersion> {
    vec![
        // Getting Started — v1
        WikiVersion {
            id: Uuid::new_v4(),
            page_id: uid(WIKI_P1_ID),
            version_num: 1,
            title: "Getting Started".to_string(),
            content: "<h1>Getting Started with DexHub</h1><p>Initial draft.</p>".to_string(),
            editor_id: uid(ALICE_ID),
            change_summary: "Initial draft".to_string(),
            created_at: ts("2024-01-05T09:00:00Z"),
        },
        // Getting Started — v2
        WikiVersion {
            id: Uuid::new_v4(),
            page_id: uid(WIKI_P1_ID),
            version_num: 2,
            title: "Getting Started".to_string(),
            content: "<h1>Getting Started with DexHub</h1><p>Welcome to DexHub...</p>".to_string(),
            editor_id: uid(ALICE_ID),
            change_summary: "Added platform overview and links to child pages".to_string(),
            created_at: ts("2024-01-20T14:00:00Z"),
        },
        // Installation Guide — v1
        WikiVersion {
            id: Uuid::new_v4(),
            page_id: uid(WIKI_P2_ID),
            version_num: 1,
            title: "Installation Guide".to_string(),
            content: "<h1>Installation Guide</h1><p>Initial draft.</p>".to_string(),
            editor_id: uid(ALICE_ID),
            change_summary: "Initial draft".to_string(),
            created_at: ts("2024-01-05T11:00:00Z"),
        },
        // Quick Start — v1
        WikiVersion {
            id: Uuid::new_v4(),
            page_id: uid(WIKI_P3_ID),
            version_num: 1,
            title: "Quick Start Guide".to_string(),
            content: "<h1>Quick Start Guide</h1><p>Initial draft.</p>".to_string(),
            editor_id: uid(BOB_ID),
            change_summary: "Initial draft".to_string(),
            created_at: ts("2024-01-08T10:00:00Z"),
        },
        // Robot Management — v1
        WikiVersion {
            id: Uuid::new_v4(),
            page_id: uid(WIKI_P4_ID),
            version_num: 1,
            title: "Robot Management".to_string(),
            content: "<h1>Robot Management</h1><p>Initial draft.</p>".to_string(),
            editor_id: uid(ALICE_ID),
            change_summary: "Initial draft".to_string(),
            created_at: ts("2024-01-10T09:00:00Z"),
        },
        // Robot Management — v2
        WikiVersion {
            id: Uuid::new_v4(),
            page_id: uid(WIKI_P4_ID),
            version_num: 2,
            title: "Robot Management".to_string(),
            content: "<h1>Robot Management</h1><p>Updated with key concepts and diagrams.</p>".to_string(),
            editor_id: uid(BOB_ID),
            change_summary: "Added key concepts section and terminology definitions".to_string(),
            created_at: ts("2024-02-01T15:00:00Z"),
        },
        // API Key Management — v1
        WikiVersion {
            id: Uuid::new_v4(),
            page_id: uid(WIKI_P5_ID),
            version_num: 1,
            title: "API Key Management".to_string(),
            content: "<h1>API Key Management</h1><p>Initial draft.</p>".to_string(),
            editor_id: uid(BOB_ID),
            change_summary: "Initial draft".to_string(),
            created_at: ts("2024-01-12T11:00:00Z"),
        },
        // API Key Management — v2
        WikiVersion {
            id: Uuid::new_v4(),
            page_id: uid(WIKI_P5_ID),
            version_num: 2,
            title: "API Key Management".to_string(),
            content: "<h1>API Key Management</h1><p>Added rotation examples and best practices.</p>".to_string(),
            editor_id: uid(BOB_ID),
            change_summary: "Added key rotation examples and security best practices".to_string(),
            created_at: ts("2024-01-25T09:00:00Z"),
        },
        // Certificate Renewal — v1
        WikiVersion {
            id: Uuid::new_v4(),
            page_id: uid(WIKI_P6_ID),
            version_num: 1,
            title: "Certificate Renewal".to_string(),
            content: "<h1>Certificate Renewal</h1><p>Initial draft.</p>".to_string(),
            editor_id: uid(ALICE_ID),
            change_summary: "Initial draft".to_string(),
            created_at: ts("2024-01-15T14:00:00Z"),
        },
        // Development Guide — v1
        WikiVersion {
            id: Uuid::new_v4(),
            page_id: uid(WIKI_P7_ID),
            version_num: 1,
            title: "Development Guide".to_string(),
            content: "<h1>Development Guide</h1><p>Initial draft.</p>".to_string(),
            editor_id: uid(ALICE_ID),
            change_summary: "Initial draft".to_string(),
            created_at: ts("2024-03-01T10:00:00Z"),
        },
        // Contributing Guidelines — v1
        WikiVersion {
            id: Uuid::new_v4(),
            page_id: uid(WIKI_P8_ID),
            version_num: 1,
            title: "Contributing Guidelines".to_string(),
            content: "<h1>Contributing Guidelines</h1><p>Initial draft.</p>".to_string(),
            editor_id: uid(BOB_ID),
            change_summary: "Initial draft".to_string(),
            created_at: ts("2024-03-02T09:00:00Z"),
        },
    ]
}

// ── Software seed data ────────────────────────────────────────────────────────

pub const PKG1_ID: &str = "66000000-0000-0000-0000-000000000001"; // DexHub CLI
pub const PKG2_ID: &str = "66000000-0000-0000-0000-000000000002"; // Robot Firmware Updater
pub const PKG3_ID: &str = "66000000-0000-0000-0000-000000000003"; // Fleet Monitor
pub const PKG4_ID: &str = "66000000-0000-0000-0000-000000000004"; // Certificate Manager
pub const PKG5_ID: &str = "66000000-0000-0000-0000-000000000005"; // Python SDK
pub const PKG6_ID: &str = "66000000-0000-0000-0000-000000000006"; // VS Code Extension

fn seed_software() -> SoftwareStore {
    let packages  = seed_packages();
    let versions  = seed_versions();
    let reviews   = seed_reviews();
    SoftwareStore {
        packages: Arc::new(RwLock::new(packages)),
        versions: Arc::new(RwLock::new(versions)),
        reviews:  Arc::new(RwLock::new(reviews)),
    }
}

fn pf(platform: &str, url: &str, size: u64, hash: &str) -> PlatformFile {
    PlatformFile {
        platform: platform.to_string(),
        download_url: url.to_string(),
        file_size: size,
        sha256: hash.to_string(),
    }
}

fn seed_packages() -> HashMap<Uuid, SoftwarePackage> {
    let mut map = HashMap::new();
    let pkgs = vec![
        SoftwarePackage {
            id: uid(PKG1_ID),
            name: "DexHub CLI".to_string(),
            slug: "dexhub-cli".to_string(),
            description: "Official command-line interface for managing DexHub robots, packages, and configurations.".to_string(),
            long_description: "<h2>DexHub CLI</h2><p>The DexHub CLI is the official command-line tool for interacting with the DexHub platform. It provides a comprehensive set of commands for managing your robot fleet, pushing packages, rotating API keys, and monitoring device health — all from your terminal.</p><h3>Features</h3><ul><li>Full robot lifecycle management</li><li>Automated certificate renewal</li><li>Bulk fleet operations</li><li>Pipeline-friendly JSON output</li><li>Shell completion for bash, zsh, and fish</li></ul><h3>Quick Start</h3><pre><code>dexhub login\ndexhub robots list\ndexhub robots connect &lt;serial&gt;</code></pre>".to_string(),
            category: "cli".to_string(),
            tags: vec!["cli".to_string(), "official".to_string(), "automation".to_string()],
            icon: "⌨️".to_string(),
            repository_url: Some("https://github.com/dexmate/dexhub-cli".to_string()),
            author_id: uid(ALICE_ID),
            is_featured: true,
            download_count: 847_293,
            created_at: ts("2024-01-15T10:00:00Z"),
            updated_at: ts("2024-03-01T12:00:00Z"),
        },
        SoftwarePackage {
            id: uid(PKG2_ID),
            name: "Robot Firmware Updater".to_string(),
            slug: "robot-firmware-updater".to_string(),
            description: "Safely update robot firmware across your entire fleet with rollback support and integrity verification.".to_string(),
            long_description: "<h2>Robot Firmware Updater</h2><p>The Robot Firmware Updater provides a safe, reliable way to push firmware updates to your robot fleet. It features atomic updates with automatic rollback on failure, ensuring your fleet never gets stuck in a bad state.</p><h3>Features</h3><ul><li>Atomic updates with rollback on failure</li><li>SHA-256 integrity verification before flashing</li><li>Parallel updates across multiple robots</li><li>Dry-run mode to preview changes</li><li>Detailed audit log of all update operations</li></ul>".to_string(),
            category: "firmware".to_string(),
            tags: vec!["firmware".to_string(), "ota".to_string(), "fleet".to_string()],
            icon: "🔄".to_string(),
            repository_url: Some("https://github.com/dexmate/firmware-updater".to_string()),
            author_id: uid(ALICE_ID),
            is_featured: true,
            download_count: 452_817,
            created_at: ts("2024-01-20T09:00:00Z"),
            updated_at: ts("2024-02-28T15:00:00Z"),
        },
        SoftwarePackage {
            id: uid(PKG3_ID),
            name: "Fleet Monitor Dashboard".to_string(),
            slug: "fleet-monitor".to_string(),
            description: "Real-time monitoring dashboard for your robot fleet. Track connectivity, performance metrics, and alerts.".to_string(),
            long_description: "<h2>Fleet Monitor Dashboard</h2><p>A standalone Electron application providing a rich real-time view of your entire robot fleet. See connection status, CPU/memory usage, network latency, and trigger alerts when devices go offline or exceed thresholds.</p><h3>Features</h3><ul><li>Live connectivity status for all robots</li><li>Performance metrics with historical charts</li><li>Configurable alert rules and notifications</li><li>Export reports as PDF or CSV</li><li>Dark and light themes</li></ul>".to_string(),
            category: "monitoring".to_string(),
            tags: vec!["monitoring".to_string(), "dashboard".to_string(), "electron".to_string()],
            icon: "📊".to_string(),
            repository_url: Some("https://github.com/dexmate/fleet-monitor".to_string()),
            author_id: uid(BOB_ID),
            is_featured: false,
            download_count: 231_456,
            created_at: ts("2024-02-01T10:00:00Z"),
            updated_at: ts("2024-02-20T11:00:00Z"),
        },
        SoftwarePackage {
            id: uid(PKG4_ID),
            name: "Certificate Manager".to_string(),
            slug: "cert-manager".to_string(),
            description: "Automated TLS certificate lifecycle management for robot fleets. Handles renewal, distribution, and expiry alerts.".to_string(),
            long_description: "<h2>Certificate Manager</h2><p>Managing TLS certificates across a large robot fleet is complex. The Certificate Manager automates the entire lifecycle — from issuance to renewal — so you never have a robot go offline due to an expired certificate.</p><h3>Features</h3><ul><li>Automatic renewal 30 days before expiry</li><li>Bulk certificate distribution to fleet</li><li>Expiry dashboard and email alerts</li><li>Integration with Let's Encrypt and internal CAs</li><li>Audit trail for all certificate operations</li></ul>".to_string(),
            category: "security".to_string(),
            tags: vec!["security".to_string(), "tls".to_string(), "certificates".to_string(), "automation".to_string()],
            icon: "🔐".to_string(),
            repository_url: Some("https://github.com/dexmate/cert-manager".to_string()),
            author_id: uid(ALICE_ID),
            is_featured: false,
            download_count: 123_890,
            created_at: ts("2024-02-05T14:00:00Z"),
            updated_at: ts("2024-02-10T09:00:00Z"),
        },
        SoftwarePackage {
            id: uid(PKG5_ID),
            name: "DexHub Python SDK".to_string(),
            slug: "python-sdk".to_string(),
            description: "Official Python SDK for DexHub. Build automation scripts, integrations, and custom tooling with a clean Pythonic API.".to_string(),
            long_description: "<h2>DexHub Python SDK</h2><p>The official Python SDK gives you full programmatic access to the DexHub platform. Ideal for automation scripts, CI/CD pipelines, data science workflows, and building custom integrations.</p><h3>Installation</h3><pre><code>pip install dexhub-sdk</code></pre><h3>Quick Example</h3><pre><code>import dexhub\n\nclient = dexhub.Client(api_key='your_key')\n\nfor robot in client.robots.list():\n    print(f'{robot.name}: {robot.status}')\n    if robot.cert_expires_in_days &lt; 30:\n        client.robots.renew_certificate(robot.id)\n        print(f'  → Renewed certificate')</code></pre>".to_string(),
            category: "sdk".to_string(),
            tags: vec!["python".to_string(), "sdk".to_string(), "official".to_string(), "api".to_string()],
            icon: "🐍".to_string(),
            repository_url: Some("https://github.com/dexmate/dexhub-python".to_string()),
            author_id: uid(BOB_ID),
            is_featured: true,
            download_count: 563_724,
            created_at: ts("2024-01-25T11:00:00Z"),
            updated_at: ts("2024-03-05T10:00:00Z"),
        },
        SoftwarePackage {
            id: uid(PKG6_ID),
            name: "DexHub VS Code Extension".to_string(),
            slug: "vscode-extension".to_string(),
            description: "VS Code extension for DexHub development. Syntax highlighting, robot connection panel, log viewer, and API key management.".to_string(),
            long_description: "<h2>DexHub VS Code Extension</h2><p>Supercharge your DexHub development workflow directly in VS Code. Connect to robots, view live logs, manage API keys, and get IntelliSense for the DexHub SDK — all without leaving your editor.</p><h3>Features</h3><ul><li>Robot connection panel in the sidebar</li><li>Live log streaming from connected robots</li><li>API key management UI</li><li>Code snippets for common DexHub operations</li><li>IntelliSense for Python SDK</li></ul><h3>Installation</h3><p>Search for <code>DexHub</code> in the VS Code Extensions marketplace, or install via command palette: <code>ext install dexmate.dexhub-vscode</code></p>".to_string(),
            category: "ide-tool".to_string(),
            tags: vec!["vscode".to_string(), "ide".to_string(), "extension".to_string(), "developer-tools".to_string()],
            icon: "🔵".to_string(),
            repository_url: Some("https://github.com/dexmate/vscode-dexhub".to_string()),
            author_id: uid(BOB_ID),
            is_featured: false,
            download_count: 341_209,
            created_at: ts("2024-02-10T13:00:00Z"),
            updated_at: ts("2024-02-25T16:00:00Z"),
        },
    ];
    for p in pkgs { map.insert(p.id, p); }
    map
}

fn seed_versions() -> HashMap<Uuid, PackageVersion> {
    let mut map = HashMap::new();

    let versions = vec![
        // ── PKG1: DexHub CLI ─────────────────────────────────────────────────
        PackageVersion {
            id: Uuid::new_v4(),
            package_id: uid(PKG1_ID),
            version: "1.0.0".to_string(),
            changelog: "Initial public release. Core commands for robot management, package deployment, and API key operations.".to_string(),
            platforms: vec![
                pf("windows", "https://releases.dexmate.ai/cli/1.0.0/dexhub-cli-1.0.0-windows-x64.exe", 18_432_000, "a3f2c1d4e5b6a7f8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2"),
                pf("macos",   "https://releases.dexmate.ai/cli/1.0.0/dexhub-cli-1.0.0-macos-arm64.tar.gz", 16_777_216, "b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5"),
                pf("linux",   "https://releases.dexmate.ai/cli/1.0.0/dexhub-cli-1.0.0-linux-x64.tar.gz",  15_728_640, "c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6"),
            ],
            created_at: ts("2024-01-15T10:00:00Z"),
        },
        PackageVersion {
            id: Uuid::new_v4(),
            package_id: uid(PKG1_ID),
            version: "1.1.0".to_string(),
            changelog: "Added shell completions for bash/zsh/fish. Improved error messages. Fixed timeout issues on slow connections. New `robots bulk-connect` command.".to_string(),
            platforms: vec![
                pf("windows", "https://releases.dexmate.ai/cli/1.1.0/dexhub-cli-1.1.0-windows-x64.exe", 19_005_440, "d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7"),
                pf("macos",   "https://releases.dexmate.ai/cli/1.1.0/dexhub-cli-1.1.0-macos-arm64.tar.gz", 17_301_504, "e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8"),
                pf("linux",   "https://releases.dexmate.ai/cli/1.1.0/dexhub-cli-1.1.0-linux-x64.tar.gz",  16_252_928, "f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9"),
            ],
            created_at: ts("2024-02-01T12:00:00Z"),
        },
        PackageVersion {
            id: Uuid::new_v4(),
            package_id: uid(PKG1_ID),
            version: "1.2.0".to_string(),
            changelog: "Certificate renewal command now supports bulk operations. Added `--output json` flag to all list commands. Performance improvements for large fleets (1000+ robots). Deprecated `robots connect-all` in favor of `robots bulk-connect`.".to_string(),
            platforms: vec![
                pf("windows", "https://releases.dexmate.ai/cli/1.2.0/dexhub-cli-1.2.0-windows-x64.exe", 19_922_944, "a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2"),
                pf("macos",   "https://releases.dexmate.ai/cli/1.2.0/dexhub-cli-1.2.0-macos-arm64.tar.gz", 18_087_936, "b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3"),
                pf("linux",   "https://releases.dexmate.ai/cli/1.2.0/dexhub-cli-1.2.0-linux-x64.tar.gz",  17_039_360, "c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4"),
            ],
            created_at: ts("2024-03-01T12:00:00Z"),
        },
        // ── PKG2: Robot Firmware Updater ─────────────────────────────────────
        PackageVersion {
            id: Uuid::new_v4(),
            package_id: uid(PKG2_ID),
            version: "2.0.0".to_string(),
            changelog: "Major rewrite with atomic update support. Parallel updates across fleet. Automatic rollback on failure. SHA-256 verification before flashing.".to_string(),
            platforms: vec![
                pf("windows", "https://releases.dexmate.ai/firmware-updater/2.0.0/firmware-updater-2.0.0-win.exe", 32_505_856, "d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5"),
                pf("macos",   "https://releases.dexmate.ai/firmware-updater/2.0.0/firmware-updater-2.0.0-mac.dmg",  30_408_704, "e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6"),
                pf("linux",   "https://releases.dexmate.ai/firmware-updater/2.0.0/firmware-updater-2.0.0-linux.AppImage", 29_360_128, "f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7"),
            ],
            created_at: ts("2024-01-20T09:00:00Z"),
        },
        PackageVersion {
            id: Uuid::new_v4(),
            package_id: uid(PKG2_ID),
            version: "2.1.0".to_string(),
            changelog: "Fixed connection state machine bug causing intermittent offline status (firmware 2.1.4 → 2.1.5). Added dry-run mode. Improved progress reporting for large fleets.".to_string(),
            platforms: vec![
                pf("windows", "https://releases.dexmate.ai/firmware-updater/2.1.0/firmware-updater-2.1.0-win.exe", 33_030_144, "a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8"),
                pf("macos",   "https://releases.dexmate.ai/firmware-updater/2.1.0/firmware-updater-2.1.0-mac.dmg",  30_932_992, "b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9"),
                pf("linux",   "https://releases.dexmate.ai/firmware-updater/2.1.0/firmware-updater-2.1.0-linux.AppImage", 29_884_416, "c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0"),
            ],
            created_at: ts("2024-02-28T15:00:00Z"),
        },
        // ── PKG3: Fleet Monitor ───────────────────────────────────────────────
        PackageVersion {
            id: Uuid::new_v4(),
            package_id: uid(PKG3_ID),
            version: "1.0.0".to_string(),
            changelog: "Initial release. Real-time fleet overview, connectivity status, and basic alert rules.".to_string(),
            platforms: vec![
                pf("windows", "https://releases.dexmate.ai/fleet-monitor/1.0.0/fleet-monitor-1.0.0-setup.exe", 89_128_960, "d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1"),
                pf("macos",   "https://releases.dexmate.ai/fleet-monitor/1.0.0/fleet-monitor-1.0.0.dmg",       82_837_504, "e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2"),
                pf("linux",   "https://releases.dexmate.ai/fleet-monitor/1.0.0/fleet-monitor-1.0.0.AppImage",  81_788_928, "f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3"),
            ],
            created_at: ts("2024-02-01T10:00:00Z"),
        },
        PackageVersion {
            id: Uuid::new_v4(),
            package_id: uid(PKG3_ID),
            version: "1.1.0".to_string(),
            changelog: "Performance metrics charts with 7/30/90-day history. PDF/CSV export. Dark mode. Fixed memory leak on long-running sessions.".to_string(),
            platforms: vec![
                pf("windows", "https://releases.dexmate.ai/fleet-monitor/1.1.0/fleet-monitor-1.1.0-setup.exe", 91_226_112, "a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4"),
                pf("macos",   "https://releases.dexmate.ai/fleet-monitor/1.1.0/fleet-monitor-1.1.0.dmg",       84_934_656, "b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5"),
                pf("linux",   "https://releases.dexmate.ai/fleet-monitor/1.1.0/fleet-monitor-1.1.0.AppImage",  83_886_080, "c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6"),
            ],
            created_at: ts("2024-02-20T11:00:00Z"),
        },
        // ── PKG4: Certificate Manager ─────────────────────────────────────────
        PackageVersion {
            id: Uuid::new_v4(),
            package_id: uid(PKG4_ID),
            version: "1.0.0".to_string(),
            changelog: "Initial release. Automated renewal, expiry dashboard, email alerts, and Let's Encrypt integration.".to_string(),
            platforms: vec![
                pf("windows", "https://releases.dexmate.ai/cert-manager/1.0.0/cert-manager-1.0.0-win.exe",   14_680_064, "d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7"),
                pf("macos",   "https://releases.dexmate.ai/cert-manager/1.0.0/cert-manager-1.0.0-mac.tar.gz", 13_107_200, "e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8"),
                pf("linux",   "https://releases.dexmate.ai/cert-manager/1.0.0/cert-manager-1.0.0-linux.tar.gz",12_582_912, "f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9"),
            ],
            created_at: ts("2024-02-05T14:00:00Z"),
        },
        // ── PKG5: Python SDK ──────────────────────────────────────────────────
        PackageVersion {
            id: Uuid::new_v4(),
            package_id: uid(PKG5_ID),
            version: "0.1.0".to_string(),
            changelog: "Alpha release. Core robot management, API key operations.".to_string(),
            platforms: vec![pf("universal", "https://pypi.org/packages/dexhub-sdk-0.1.0.tar.gz", 102_400, "a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0")],
            created_at: ts("2024-01-25T11:00:00Z"),
        },
        PackageVersion {
            id: Uuid::new_v4(),
            package_id: uid(PKG5_ID),
            version: "0.2.0".to_string(),
            changelog: "Added certificate management, wiki and forum read APIs. Improved async support. Type stubs for mypy.".to_string(),
            platforms: vec![pf("universal", "https://pypi.org/packages/dexhub-sdk-0.2.0.tar.gz", 118_784, "b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1")],
            created_at: ts("2024-02-15T14:00:00Z"),
        },
        PackageVersion {
            id: Uuid::new_v4(),
            package_id: uid(PKG5_ID),
            version: "0.3.0".to_string(),
            changelog: "Full Software Hub API support. Group management. Bulk fleet operations with progress callbacks. Python 3.12 support. Dropped Python 3.8 support.".to_string(),
            platforms: vec![pf("universal", "https://pypi.org/packages/dexhub-sdk-0.3.0.tar.gz", 135_168, "c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2")],
            created_at: ts("2024-03-05T10:00:00Z"),
        },
        // ── PKG6: VS Code Extension ───────────────────────────────────────────
        PackageVersion {
            id: Uuid::new_v4(),
            package_id: uid(PKG6_ID),
            version: "1.0.0".to_string(),
            changelog: "Initial release. Robot connection panel, live log streaming, API key management UI.".to_string(),
            platforms: vec![pf("universal", "https://marketplace.visualstudio.com/items/dexmate.dexhub-vscode/1.0.0/dexhub-1.0.0.vsix", 2_097_152, "d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3")],
            created_at: ts("2024-02-10T13:00:00Z"),
        },
        PackageVersion {
            id: Uuid::new_v4(),
            package_id: uid(PKG6_ID),
            version: "1.1.0".to_string(),
            changelog: "Python SDK IntelliSense support. Code snippets for 20+ common operations. Fixed sidebar not refreshing after reconnect.".to_string(),
            platforms: vec![pf("universal", "https://marketplace.visualstudio.com/items/dexmate.dexhub-vscode/1.1.0/dexhub-1.1.0.vsix", 2_359_296, "e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4")],
            created_at: ts("2024-02-25T16:00:00Z"),
        },
    ];
    for v in versions { map.insert(v.id, v); }
    map
}

fn seed_reviews() -> HashMap<Uuid, Review> {
    let mut map = HashMap::new();
    let reviews = vec![
        // PKG1: DexHub CLI reviews
        Review { id: Uuid::new_v4(), package_id: uid(PKG1_ID), user_id: uid(CHARLIE_ID), rating: 5, title: "Best CLI tool for robot management".to_string(), body: "Absolutely love this tool. The bulk-connect command saved us hours of work when we scaled up to 200 robots. Shell completions work perfectly in zsh.".to_string(), created_at: ts("2024-02-05T10:00:00Z"), updated_at: ts("2024-02-05T10:00:00Z") },
        Review { id: Uuid::new_v4(), package_id: uid(PKG1_ID), user_id: uid(DIANA_ID),   rating: 4, title: "Solid tool, minor UX improvements needed".to_string(), body: "Does everything I need. Would love better error messages when auth fails — took me a while to figure out the JWT had expired. JSON output mode is great for scripting.".to_string(), created_at: ts("2024-02-10T14:00:00Z"), updated_at: ts("2024-02-10T14:00:00Z") },
        Review { id: Uuid::new_v4(), package_id: uid(PKG1_ID), user_id: uid(BOB_ID),     rating: 5, title: "Essential for our CI/CD pipeline".to_string(), body: "We use this in every deployment pipeline. The `--output json` flag makes it trivial to parse in bash scripts. Certificate renewal automation is flawless.".to_string(), created_at: ts("2024-03-02T09:00:00Z"), updated_at: ts("2024-03-02T09:00:00Z") },
        // PKG2: Firmware Updater reviews
        Review { id: Uuid::new_v4(), package_id: uid(PKG2_ID), user_id: uid(CHARLIE_ID), rating: 5, title: "Rollback saved us during a bad firmware push".to_string(), body: "We accidentally pushed a bad firmware build to 50 robots. The automatic rollback kicked in immediately and recovered all of them. This tool is a lifesaver.".to_string(), created_at: ts("2024-02-15T11:00:00Z"), updated_at: ts("2024-02-15T11:00:00Z") },
        Review { id: Uuid::new_v4(), package_id: uid(PKG2_ID), user_id: uid(DIANA_ID),   rating: 4, title: "Great tool, parallel updates are fast".to_string(), body: "Updated 150 robots in under 10 minutes. The dry-run mode is excellent — always run it first! Minor complaint: the progress bar could be more informative.".to_string(), created_at: ts("2024-03-01T15:00:00Z"), updated_at: ts("2024-03-01T15:00:00Z") },
        // PKG3: Fleet Monitor reviews
        Review { id: Uuid::new_v4(), package_id: uid(PKG3_ID), user_id: uid(CHARLIE_ID), rating: 4, title: "Beautiful dashboard, some performance issues".to_string(), body: "The UI looks great and the real-time metrics are very useful. Had some memory issues with 500+ robots but the 1.1.0 update seems to have fixed it.".to_string(), created_at: ts("2024-02-22T10:00:00Z"), updated_at: ts("2024-02-22T10:00:00Z") },
        Review { id: Uuid::new_v4(), package_id: uid(PKG3_ID), user_id: uid(BOB_ID),     rating: 5, title: "Exactly what we needed".to_string(), body: "Replaced our custom Grafana setup with this. The PDF reports are perfect for weekly stakeholder updates. Dark mode is a nice touch.".to_string(), created_at: ts("2024-03-01T09:00:00Z"), updated_at: ts("2024-03-01T09:00:00Z") },
        // PKG4: Cert Manager reviews
        Review { id: Uuid::new_v4(), package_id: uid(PKG4_ID), user_id: uid(DIANA_ID),   rating: 5, title: "Never worry about expired certs again".to_string(), body: "Set it up once, forgot about it. Gets email alerts 30 days before expiry and auto-renews. Zero expired certificates in 3 months of use.".to_string(), created_at: ts("2024-02-18T16:00:00Z"), updated_at: ts("2024-02-18T16:00:00Z") },
        Review { id: Uuid::new_v4(), package_id: uid(PKG4_ID), user_id: uid(CHARLIE_ID), rating: 4, title: "Works great with Let's Encrypt".to_string(), body: "Integration with Let's Encrypt was straightforward. Internal CA support took a bit more config but the docs are clear. Would give 5 stars with a web UI.".to_string(), created_at: ts("2024-02-20T11:00:00Z"), updated_at: ts("2024-02-20T11:00:00Z") },
        // PKG5: Python SDK reviews
        Review { id: Uuid::new_v4(), package_id: uid(PKG5_ID), user_id: uid(CHARLIE_ID), rating: 5, title: "Pythonic and well-documented".to_string(), body: "The API design is clean and intuitive. Type stubs work perfectly with mypy and pylance. The async support in 0.2.0 was the missing piece for our FastAPI integration.".to_string(), created_at: ts("2024-02-20T10:00:00Z"), updated_at: ts("2024-02-20T10:00:00Z") },
        Review { id: Uuid::new_v4(), package_id: uid(PKG5_ID), user_id: uid(DIANA_ID),   rating: 5, title: "Replaced 500 lines of requests calls".to_string(), body: "Migrated from raw HTTP calls to the SDK in an afternoon. The certificate renewal script from the wiki is exactly what we needed — works perfectly with 0.3.0.".to_string(), created_at: ts("2024-03-06T09:00:00Z"), updated_at: ts("2024-03-06T09:00:00Z") },
        Review { id: Uuid::new_v4(), package_id: uid(PKG5_ID), user_id: uid(BOB_ID),     rating: 4, title: "Great SDK, waiting for 1.0 stable".to_string(), body: "Very capable SDK. A few breaking changes between 0.x versions made upgrading tricky, but the changelog is detailed. Looking forward to the stable 1.0 release.".to_string(), created_at: ts("2024-03-07T14:00:00Z"), updated_at: ts("2024-03-07T14:00:00Z") },
        // PKG6: VS Code Extension reviews
        Review { id: Uuid::new_v4(), package_id: uid(PKG6_ID), user_id: uid(CHARLIE_ID), rating: 5, title: "Indispensable for daily development".to_string(), body: "The robot connection panel is always open in my sidebar. Being able to stream logs without switching terminals is a huge productivity boost. Snippets cover 90% of what I need.".to_string(), created_at: ts("2024-02-28T10:00:00Z"), updated_at: ts("2024-02-28T10:00:00Z") },
        Review { id: Uuid::new_v4(), package_id: uid(PKG6_ID), user_id: uid(DIANA_ID),   rating: 4, title: "Great extension, needs more snippets".to_string(), body: "Very useful for day-to-day work. The IntelliSense for the Python SDK is accurate. Would love more snippets for certificate and group management operations.".to_string(), created_at: ts("2024-03-01T11:00:00Z"), updated_at: ts("2024-03-01T11:00:00Z") },
    ];
    for r in reviews { map.insert(r.id, r); }
    map
}

fn seed_robots() -> RobotStore {
    use chrono::Duration;

    let now = Utc::now();

    // ── Robots ─────────────────────────────────────────────────────────────────
    let robots_vec = vec![
        Robot {
            id:               uid(ROBOT_1_ID),
            serial_number:    "DX-A1-20230915".to_string(),
            name:             "Alpha Unit".to_string(),
            model:            "DexBot Pro X1".to_string(),
            firmware_version: "2.4.1".to_string(),
            ip_address:       Some("192.168.1.101".to_string()),
            status:           ConnectionStatus::Online,
            config:           serde_json::json!({
                "max_speed": 1.5,
                "sensor_rate_hz": 30,
                "arm_enabled": true,
                "log_level": "info"
            }),
            created_at: ts("2023-09-15T08:00:00Z"),
            updated_at: ts("2024-11-20T14:30:00Z"),
        },
        Robot {
            id:               uid(ROBOT_2_ID),
            serial_number:    "DX-B2-20231102".to_string(),
            name:             "Beta Scout".to_string(),
            model:            "DexBot Lite S2".to_string(),
            firmware_version: "1.9.5".to_string(),
            ip_address:       Some("192.168.1.102".to_string()),
            status:           ConnectionStatus::Offline,
            config:           serde_json::json!({
                "max_speed": 0.8,
                "sensor_rate_hz": 15,
                "arm_enabled": false,
                "log_level": "warn"
            }),
            created_at: ts("2023-11-02T09:00:00Z"),
            updated_at: ts("2024-10-05T10:00:00Z"),
        },
        Robot {
            id:               uid(ROBOT_3_ID),
            serial_number:    "DX-C3-20240115".to_string(),
            name:             "Gamma Arm".to_string(),
            model:            "DexBot Pro X1".to_string(),
            firmware_version: "2.4.1".to_string(),
            ip_address:       Some("192.168.1.103".to_string()),
            status:           ConnectionStatus::Online,
            config:           serde_json::json!({
                "max_speed": 1.2,
                "sensor_rate_hz": 30,
                "arm_enabled": true,
                "gripper_force_n": 50,
                "log_level": "debug"
            }),
            created_at: ts("2024-01-15T11:00:00Z"),
            updated_at: ts("2024-12-01T09:15:00Z"),
        },
        Robot {
            id:               uid(ROBOT_4_ID),
            serial_number:    "DX-D4-20240301".to_string(),
            name:             "Delta Explorer".to_string(),
            model:            "DexBot Explorer E3".to_string(),
            firmware_version: "3.1.0".to_string(),
            ip_address:       None,
            status:           ConnectionStatus::Error,
            config:           serde_json::json!({
                "max_speed": 2.0,
                "sensor_rate_hz": 60,
                "arm_enabled": true,
                "gps_enabled": true,
                "log_level": "info"
            }),
            created_at: ts("2024-03-01T13:00:00Z"),
            updated_at: ts("2024-12-10T16:45:00Z"),
        },
    ];

    // ── API Keys ───────────────────────────────────────────────────────────────
    let api_keys_vec = vec![
        RobotApiKey {
            id:           uid("88000000-0000-0000-0000-000000000001"),
            robot_id:     uid(ROBOT_1_ID),
            name:         "Production Key".to_string(),
            key:          "dxr_a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4".to_string(),
            key_prefix:   "dxr_a1b2".to_string(),
            expires_at:   Some(ts("2025-09-15T00:00:00Z")),
            last_used_at: Some(ts("2024-12-10T08:00:00Z")),
            is_active:    true,
            created_at:   ts("2023-09-15T08:30:00Z"),
        },
        RobotApiKey {
            id:           uid("88000000-0000-0000-0000-000000000002"),
            robot_id:     uid(ROBOT_1_ID),
            name:         "Dev Testing Key".to_string(),
            key:          "dxr_f9e8d7c6b5a4f9e8d7c6b5a4f9e8d7c6b5a4f9e8d7c6".to_string(),
            key_prefix:   "dxr_f9e8".to_string(),
            expires_at:   None,
            last_used_at: Some(ts("2024-11-25T14:00:00Z")),
            is_active:    true,
            created_at:   ts("2024-01-10T10:00:00Z"),
        },
        RobotApiKey {
            id:           uid("88000000-0000-0000-0000-000000000003"),
            robot_id:     uid(ROBOT_2_ID),
            name:         "Scout Monitoring Key".to_string(),
            key:          "dxr_1122334455661122334455661122334455661122334455".to_string(),
            key_prefix:   "dxr_1122".to_string(),
            expires_at:   Some(ts("2025-06-01T00:00:00Z")),
            last_used_at: None,
            is_active:    true,
            created_at:   ts("2023-11-02T09:30:00Z"),
        },
        RobotApiKey {
            id:           uid("88000000-0000-0000-0000-000000000004"),
            robot_id:     uid(ROBOT_3_ID),
            name:         "Factory Arm Key".to_string(),
            key:          "dxr_deadbeefcafe0000deadbeefcafe0000deadbeefcafe0000".to_string(),
            key_prefix:   "dxr_dead".to_string(),
            expires_at:   Some(ts("2026-01-15T00:00:00Z")),
            last_used_at: Some(ts("2024-12-09T07:00:00Z")),
            is_active:    true,
            created_at:   ts("2024-01-15T11:30:00Z"),
        },
    ];

    // ── Permissions ────────────────────────────────────────────────────────────
    let permissions_vec = vec![
        // Charlie can access Alpha Unit
        RobotPermission {
            id:           uid("99000000-0000-0000-0000-000000000001"),
            robot_id:     uid(ROBOT_1_ID),
            subject_type: PermissionSubjectType::User,
            subject_id:   uid(CHARLIE_ID),
            granted_by:   uid(ALICE_ID),
            created_at:   ts("2023-10-01T10:00:00Z"),
        },
        // Diana can access Gamma Arm
        RobotPermission {
            id:           uid("99000000-0000-0000-0000-000000000002"),
            robot_id:     uid(ROBOT_3_ID),
            subject_type: PermissionSubjectType::User,
            subject_id:   uid(DIANA_ID),
            granted_by:   uid(ALICE_ID),
            created_at:   ts("2024-02-01T10:00:00Z"),
        },
        // Group "engineering" can access Beta Scout (group id placeholder)
        RobotPermission {
            id:           uid("99000000-0000-0000-0000-000000000003"),
            robot_id:     uid(ROBOT_2_ID),
            subject_type: PermissionSubjectType::Group,
            subject_id:   uid("aa000000-0000-0000-0000-000000000001"),
            granted_by:   uid(ALICE_ID),
            created_at:   ts("2023-12-01T09:00:00Z"),
        },
    ];

    // ── Certificates ───────────────────────────────────────────────────────────
    let certificates_vec = vec![
        RobotCertificate {
            id:         uid("cc000000-0000-0000-0000-000000000001"),
            robot_id:   uid(ROBOT_1_ID),
            issued_at:  ts("2024-09-15T00:00:00Z"),
            expires_at: ts("2025-09-15T00:00:00Z"),
            renewed_at: Some(ts("2024-09-15T00:00:00Z")),
            is_valid:   true,
        },
        RobotCertificate {
            id:         uid("cc000000-0000-0000-0000-000000000002"),
            robot_id:   uid(ROBOT_2_ID),
            issued_at:  ts("2023-11-02T00:00:00Z"),
            expires_at: ts("2024-11-02T00:00:00Z"), // expired — needs renewal
            renewed_at: None,
            is_valid:   false,
        },
        RobotCertificate {
            id:         uid("cc000000-0000-0000-0000-000000000003"),
            robot_id:   uid(ROBOT_3_ID),
            issued_at:  ts("2024-12-01T00:00:00Z"),
            expires_at: ts("2025-12-01T00:00:00Z"),
            renewed_at: None,
            is_valid:   true,
        },
        RobotCertificate {
            id:         uid("cc000000-0000-0000-0000-000000000004"),
            robot_id:   uid(ROBOT_4_ID),
            issued_at:  ts("2024-03-01T00:00:00Z"),
            expires_at: now + Duration::days(45), // expires soon — within warning window
            renewed_at: None,
            is_valid:   true,
        },
    ];

    let mut robots_map = HashMap::new();
    for r in robots_vec { robots_map.insert(r.id, r); }

    RobotStore {
        robots:       Arc::new(RwLock::new(robots_map)),
        api_keys:     Arc::new(RwLock::new(api_keys_vec)),
        permissions:  Arc::new(RwLock::new(permissions_vec)),
        certificates: Arc::new(RwLock::new(certificates_vec)),
    }
}

fn seed_groups() -> GroupStore {
    // ── Groups ─────────────────────────────────────────────────────────────────
    let groups_vec = vec![
        Group {
            id:          uid("aa000000-0000-0000-0000-000000000001"),
            name:        "Engineering".to_string(),
            slug:        "engineering".to_string(),
            description: Some("Core engineering team — platform, infra, and robotics".to_string()),
            metadata:    serde_json::json!({ "department": "engineering", "slack": "#eng" }),
            created_by:  uid(ALICE_ID),
            created_at:  ts("2023-08-01T09:00:00Z"),
            updated_at:  ts("2024-01-15T10:00:00Z"),
        },
        Group {
            id:          uid("aa000000-0000-0000-0000-000000000002"),
            name:        "Field Ops".to_string(),
            slug:        "field-ops".to_string(),
            description: Some("On-site robot deployment and operations team".to_string()),
            metadata:    serde_json::json!({ "department": "operations", "slack": "#field-ops" }),
            created_by:  uid(BOB_ID),
            created_at:  ts("2023-10-10T11:00:00Z"),
            updated_at:  ts("2024-03-01T09:00:00Z"),
        },
        Group {
            id:          uid("aa000000-0000-0000-0000-000000000003"),
            name:        "Research".to_string(),
            slug:        "research".to_string(),
            description: Some("AI/ML research and prototyping".to_string()),
            metadata:    serde_json::json!({ "department": "research", "slack": "#research" }),
            created_by:  uid(ALICE_ID),
            created_at:  ts("2024-01-05T08:00:00Z"),
            updated_at:  ts("2024-01-05T08:00:00Z"),
        },
    ];

    // ── Members ────────────────────────────────────────────────────────────────
    let members_vec = vec![
        // Engineering: Alice admin, Bob admin, Charlie member
        GroupMember { id: Uuid::new_v4(), group_id: uid("aa000000-0000-0000-0000-000000000001"), user_id: uid(ALICE_ID),   role: GroupRole::Admin,  joined_at: ts("2023-08-01T09:00:00Z") },
        GroupMember { id: Uuid::new_v4(), group_id: uid("aa000000-0000-0000-0000-000000000001"), user_id: uid(BOB_ID),     role: GroupRole::Admin,  joined_at: ts("2023-08-01T09:05:00Z") },
        GroupMember { id: Uuid::new_v4(), group_id: uid("aa000000-0000-0000-0000-000000000001"), user_id: uid(CHARLIE_ID), role: GroupRole::Member, joined_at: ts("2023-09-01T10:00:00Z") },
        // Field Ops: Bob admin, Diana member
        GroupMember { id: Uuid::new_v4(), group_id: uid("aa000000-0000-0000-0000-000000000002"), user_id: uid(BOB_ID),     role: GroupRole::Admin,  joined_at: ts("2023-10-10T11:00:00Z") },
        GroupMember { id: Uuid::new_v4(), group_id: uid("aa000000-0000-0000-0000-000000000002"), user_id: uid(DIANA_ID),   role: GroupRole::Member, joined_at: ts("2023-11-01T09:00:00Z") },
        // Research: Alice admin, Charlie member, Diana member
        GroupMember { id: Uuid::new_v4(), group_id: uid("aa000000-0000-0000-0000-000000000003"), user_id: uid(ALICE_ID),   role: GroupRole::Admin,  joined_at: ts("2024-01-05T08:00:00Z") },
        GroupMember { id: Uuid::new_v4(), group_id: uid("aa000000-0000-0000-0000-000000000003"), user_id: uid(CHARLIE_ID), role: GroupRole::Member, joined_at: ts("2024-01-10T09:00:00Z") },
        GroupMember { id: Uuid::new_v4(), group_id: uid("aa000000-0000-0000-0000-000000000003"), user_id: uid(DIANA_ID),   role: GroupRole::Member, joined_at: ts("2024-01-12T14:00:00Z") },
    ];

    // ── Invitations ────────────────────────────────────────────────────────────
    let invitations_vec = vec![
        // Pending: invite an external email to Engineering
        GroupInvitation {
            id:              uid("bb000000-0000-0000-0000-000000000001"),
            group_id:        uid("aa000000-0000-0000-0000-000000000001"),
            token:           "inv_pending_engineering_external_0000000001".to_string(),
            invitee_user_id: None,
            invitee_email:   Some("newengineer@example.com".to_string()),
            invited_by:      uid(ALICE_ID),
            role:            GroupRole::Member,
            expires_at:      ts("2026-04-01T00:00:00Z"),
            accepted_at:     None,
            declined_at:     None,
            created_at:      ts("2026-03-10T10:00:00Z"),
        },
        // Accepted: Charlie already joined Research via this invite
        GroupInvitation {
            id:              uid("bb000000-0000-0000-0000-000000000002"),
            group_id:        uid("aa000000-0000-0000-0000-000000000003"),
            token:           "inv_accepted_research_charlie_00000000002".to_string(),
            invitee_user_id: Some(uid(CHARLIE_ID)),
            invitee_email:   None,
            invited_by:      uid(ALICE_ID),
            role:            GroupRole::Member,
            expires_at:      ts("2024-02-10T00:00:00Z"),
            accepted_at:     Some(ts("2024-01-10T09:00:00Z")),
            declined_at:     None,
            created_at:      ts("2024-01-05T08:30:00Z"),
        },
        // Expired: old invite to Field Ops that was never acted on
        GroupInvitation {
            id:              uid("bb000000-0000-0000-0000-000000000003"),
            group_id:        uid("aa000000-0000-0000-0000-000000000002"),
            token:           "inv_expired_fieldops_old_0000000000003".to_string(),
            invitee_user_id: None,
            invitee_email:   Some("contractor@partner.com".to_string()),
            invited_by:      uid(BOB_ID),
            role:            GroupRole::Member,
            expires_at:      ts("2024-01-01T00:00:00Z"), // already expired
            accepted_at:     None,
            declined_at:     None,
            created_at:      ts("2023-12-15T11:00:00Z"),
        },
    ];

    let mut groups_map = HashMap::new();
    for g in groups_vec { groups_map.insert(g.id, g); }

    GroupStore {
        groups:      Arc::new(RwLock::new(groups_map)),
        members:     Arc::new(RwLock::new(members_vec)),
        invitations: Arc::new(RwLock::new(invitations_vec)),
    }
}

fn seed_notifications() -> NotificationStore {
    let alice   = uid(ALICE_ID);
    let bob     = uid(BOB_ID);
    let charlie = uid(CHARLIE_ID);
    let diana   = uid(DIANA_ID);

    let notifications_vec = vec![
        // Alice — system announcement (unread)
        Notification {
            id: uid("ff000000-0000-0000-0000-000000000001"),
            user_id: alice,
            kind: NotificationType::SystemAnnouncement,
            title: "Platform maintenance on 2026-03-15".to_string(),
            body: "Scheduled maintenance window from 02:00–04:00 UTC. APIs will be unavailable.".to_string(),
            metadata: serde_json::json!({}),
            is_read: false,
            read_at: None,
            created_at: ts("2026-03-12T09:00:00Z"),
        },
        // Alice — robot cert expiry warning (unread)
        Notification {
            id: uid("ff000000-0000-0000-0000-000000000002"),
            user_id: alice,
            kind: NotificationType::RobotCertExpiry,
            title: "Delta Explorer certificate expiring in 45 days".to_string(),
            body: "The certificate for Delta Explorer (DX-D4-20240301) will expire on 2026-04-27. Renew it before it expires to avoid connection issues.".to_string(),
            metadata: serde_json::json!({ "robot_id": ROBOT_4_ID, "days_left": 45 }),
            is_read: false,
            read_at: None,
            created_at: ts("2026-03-11T08:00:00Z"),
        },
        // Alice — forum reply (read)
        Notification {
            id: uid("ff000000-0000-0000-0000-000000000003"),
            user_id: alice,
            kind: NotificationType::ForumReply,
            title: "Bob replied to your topic".to_string(),
            body: "Bob Moderator replied: \"Thanks for the heads-up, I'll look into it.\"".to_string(),
            metadata: serde_json::json!({ "topic_id": TOPIC_1_ID, "reply_author": "Bob Moderator" }),
            is_read: true,
            read_at: Some(ts("2024-01-16T10:00:00Z")),
            created_at: ts("2024-01-16T09:30:00Z"),
        },
        // Bob — group member joined (unread)
        Notification {
            id: uid("ff000000-0000-0000-0000-000000000004"),
            user_id: bob,
            kind: NotificationType::GroupMemberJoined,
            title: "Diana joined Field Ops".to_string(),
            body: "Diana Davis has joined the Field Ops group.".to_string(),
            metadata: serde_json::json!({ "group_id": "aa000000-0000-0000-0000-000000000002", "user_id": DIANA_ID }),
            is_read: false,
            read_at: None,
            created_at: ts("2023-11-01T09:05:00Z"),
        },
        // Bob — robot status change (read)
        Notification {
            id: uid("ff000000-0000-0000-0000-000000000005"),
            user_id: bob,
            kind: NotificationType::RobotStatusChange,
            title: "Delta Explorer status changed to Error".to_string(),
            body: "Robot Delta Explorer (DX-D4-20240301) transitioned from online to error. Check device logs.".to_string(),
            metadata: serde_json::json!({ "robot_id": ROBOT_4_ID, "previous": "online", "current": "error" }),
            is_read: true,
            read_at: Some(ts("2024-12-11T08:00:00Z")),
            created_at: ts("2024-12-10T16:50:00Z"),
        },
        // Charlie — group invitation (unread)
        Notification {
            id: uid("ff000000-0000-0000-0000-000000000006"),
            user_id: charlie,
            kind: NotificationType::GroupInvitation,
            title: "You've been invited to Engineering".to_string(),
            body: "Alice Chen invited you to join the Engineering group as a member.".to_string(),
            metadata: serde_json::json!({ "group_id": "aa000000-0000-0000-0000-000000000001", "token": "inv_accepted_research_charlie_00000000002" }),
            is_read: false,
            read_at: None,
            created_at: ts("2023-08-15T10:00:00Z"),
        },
        // Charlie — forum mention (unread)
        Notification {
            id: uid("ff000000-0000-0000-0000-000000000007"),
            user_id: charlie,
            kind: NotificationType::ForumMention,
            title: "Alice mentioned you in a topic".to_string(),
            body: "Alice Chen mentioned you in \"Welcome to DexHub Community Forum\".".to_string(),
            metadata: serde_json::json!({ "topic_id": TOPIC_1_ID, "author": "Alice Chen" }),
            is_read: false,
            read_at: None,
            created_at: ts("2024-01-15T12:00:00Z"),
        },
        // Diana — wiki update (unread)
        Notification {
            id: uid("ff000000-0000-0000-0000-000000000008"),
            user_id: diana,
            kind: NotificationType::WikiUpdate,
            title: "Getting Started guide was updated".to_string(),
            body: "Alice Chen published a new version of \"Getting Started\" with the summary: Initial publish of getting started guide.".to_string(),
            metadata: serde_json::json!({ "page_slug": "getting-started", "editor": "Alice Chen" }),
            is_read: false,
            read_at: None,
            created_at: ts("2024-01-16T10:00:00Z"),
        },
        // Diana — software update (read)
        Notification {
            id: uid("ff000000-0000-0000-0000-000000000009"),
            user_id: diana,
            kind: NotificationType::SoftwareUpdate,
            title: "DexHub CLI 1.3.0 released".to_string(),
            body: "A new version of DexHub CLI has been published. Changelog: Performance improvements and robot status polling fixes.".to_string(),
            metadata: serde_json::json!({ "package_slug": "dexhub-cli", "version": "1.3.0" }),
            is_read: true,
            read_at: Some(ts("2024-03-08T09:00:00Z")),
            created_at: ts("2024-03-07T18:00:00Z"),
        },
        // Diana — forum solution (unread)
        Notification {
            id: uid("ff000000-0000-0000-0000-000000000010"),
            user_id: diana,
            kind: NotificationType::ForumSolution,
            title: "Your reply was marked as the solution".to_string(),
            body: "Bob Moderator marked your reply as the accepted solution in \"Robot connection keeps dropping after firmware 2.4.0\".".to_string(),
            metadata: serde_json::json!({ "topic_id": TOPIC_3_ID }),
            is_read: false,
            read_at: None,
            created_at: ts("2024-02-01T11:00:00Z"),
        },
    ];

    // Seed preferences for Alice and Bob (others get lazily created on first request)
    let mut prefs_vec = Vec::new();
    let seed_time = ts("2023-08-01T00:00:00Z");

    for &(user_id, email_on) in &[(alice, true), (bob, true)] {
        for kind in NotificationType::all() {
            prefs_vec.push(NotificationPreference {
                id:             Uuid::new_v4(),
                user_id,
                kind,
                in_app_enabled: true,
                email_enabled:  email_on,
                sms_enabled:    false,
                updated_at:     seed_time,
            });
        }
    }

    let (broadcaster, _) = tokio::sync::broadcast::channel(128);

    NotificationStore {
        notifications: Arc::new(RwLock::new(notifications_vec)),
        preferences:   Arc::new(RwLock::new(prefs_vec)),
        broadcaster,
    }
}

fn seed_admin() -> AdminStore {
    // ── Community rules ────────────────────────────────────────────────────────
    let rules_vec = vec![
        CommunityRule {
            id:          uid("ee000000-0000-0000-0000-000000000001"),
            title:       "Be respectful".to_string(),
            description: "Treat all community members with respect. Personal attacks, harassment, and hate speech are not tolerated.".to_string(),
            order:       1,
            created_by:  uid(ALICE_ID),
            created_at:  ts("2023-08-01T00:00:00Z"),
            updated_at:  ts("2023-08-01T00:00:00Z"),
        },
        CommunityRule {
            id:          uid("ee000000-0000-0000-0000-000000000002"),
            title:       "Stay on topic".to_string(),
            description: "Keep discussions relevant to DexHub, robotics, and related technology. Off-topic posts may be moved or removed.".to_string(),
            order:       2,
            created_by:  uid(ALICE_ID),
            created_at:  ts("2023-08-01T00:00:00Z"),
            updated_at:  ts("2023-08-01T00:00:00Z"),
        },
        CommunityRule {
            id:          uid("ee000000-0000-0000-0000-000000000003"),
            title:       "No spam or self-promotion".to_string(),
            description: "Do not post unsolicited advertisements, referral links, or repetitive promotional content. Genuine project sharing is welcome in the appropriate category.".to_string(),
            order:       3,
            created_by:  uid(ALICE_ID),
            created_at:  ts("2023-08-01T00:00:00Z"),
            updated_at:  ts("2024-01-10T09:00:00Z"),
        },
        CommunityRule {
            id:          uid("ee000000-0000-0000-0000-000000000004"),
            title:       "Search before posting".to_string(),
            description: "Before creating a new topic, search for existing discussions. Duplicate topics may be merged or closed.".to_string(),
            order:       4,
            created_by:  uid(BOB_ID),
            created_at:  ts("2023-09-01T00:00:00Z"),
            updated_at:  ts("2023-09-01T00:00:00Z"),
        },
        CommunityRule {
            id:          uid("ee000000-0000-0000-0000-000000000005"),
            title:       "Protect confidential information".to_string(),
            description: "Do not share internal API keys, credentials, or proprietary data. Redact sensitive information from logs and error messages before posting.".to_string(),
            order:       5,
            created_by:  uid(ALICE_ID),
            created_at:  ts("2023-10-01T00:00:00Z"),
            updated_at:  ts("2023-10-01T00:00:00Z"),
        },
    ];

    // ── System settings ────────────────────────────────────────────────────────
    let settings_vec = vec![
        SystemSetting {
            key:         "platform.name".to_string(),
            value:       serde_json::json!("DexHub"),
            description: "Public name of the platform, shown in the header and email templates.".to_string(),
            updated_by:  Some(uid(ALICE_ID)),
            updated_at:  ts("2023-08-01T00:00:00Z"),
        },
        SystemSetting {
            key:         "platform.maintenance_mode".to_string(),
            value:       serde_json::json!(false),
            description: "When true, the platform displays a maintenance banner and restricts non-admin access.".to_string(),
            updated_by:  Some(uid(ALICE_ID)),
            updated_at:  ts("2023-08-01T00:00:00Z"),
        },
        SystemSetting {
            key:         "forum.topics_per_page".to_string(),
            value:       serde_json::json!(20),
            description: "Default number of topics shown per page in forum listing views.".to_string(),
            updated_by:  None,
            updated_at:  ts("2023-08-01T00:00:00Z"),
        },
        SystemSetting {
            key:         "forum.new_user_post_limit".to_string(),
            value:       serde_json::json!(5),
            description: "Maximum number of posts a new user (account < 7 days) can create per day.".to_string(),
            updated_by:  Some(uid(BOB_ID)),
            updated_at:  ts("2024-01-15T10:00:00Z"),
        },
        SystemSetting {
            key:         "notifications.email_enabled".to_string(),
            value:       serde_json::json!(true),
            description: "Master switch for all outbound email notifications. Overrides per-user preferences when false.".to_string(),
            updated_by:  Some(uid(ALICE_ID)),
            updated_at:  ts("2023-08-01T00:00:00Z"),
        },
        SystemSetting {
            key:         "notifications.sms_enabled".to_string(),
            value:       serde_json::json!(false),
            description: "Master switch for SMS notifications. Requires Twilio integration to be configured.".to_string(),
            updated_by:  None,
            updated_at:  ts("2023-08-01T00:00:00Z"),
        },
        SystemSetting {
            key:         "software.max_package_size_mb".to_string(),
            value:       serde_json::json!(500),
            description: "Maximum allowed file size in MB for software package uploads.".to_string(),
            updated_by:  None,
            updated_at:  ts("2023-08-01T00:00:00Z"),
        },
        SystemSetting {
            key:         "robots.cert_expiry_warning_days".to_string(),
            value:       serde_json::json!(30),
            description: "Number of days before certificate expiry to start sending renewal reminders.".to_string(),
            updated_by:  Some(uid(ALICE_ID)),
            updated_at:  ts("2024-03-01T00:00:00Z"),
        },
    ];

    // ── Audit log seed entries ─────────────────────────────────────────────────
    let audit_logs_vec = vec![
        AuditLog {
            id:            uid("dd000000-0000-0000-0000-000000000001"),
            action:        crate::models::admin::AuditAction::UserRoleUpdated,
            resource_type: crate::models::admin::ResourceType::User,
            resource_id:   Some(BOB_ID.to_string()),
            actor_id:      uid(ALICE_ID),
            metadata:      serde_json::json!({ "new_role": "moderator" }),
            created_at:    ts("2023-08-05T10:00:00Z"),
        },
        AuditLog {
            id:            uid("dd000000-0000-0000-0000-000000000002"),
            action:        crate::models::admin::AuditAction::RuleCreated,
            resource_type: crate::models::admin::ResourceType::Rule,
            resource_id:   Some("ee000000-0000-0000-0000-000000000001".to_string()),
            actor_id:      uid(ALICE_ID),
            metadata:      serde_json::json!({ "title": "Be respectful" }),
            created_at:    ts("2023-08-01T00:01:00Z"),
        },
        AuditLog {
            id:            uid("dd000000-0000-0000-0000-000000000003"),
            action:        crate::models::admin::AuditAction::TopicPinned,
            resource_type: crate::models::admin::ResourceType::Topic,
            resource_id:   Some(TOPIC_1_ID.to_string()),
            actor_id:      uid(ALICE_ID),
            metadata:      serde_json::json!({}),
            created_at:    ts("2024-01-16T08:30:00Z"),
        },
        AuditLog {
            id:            uid("dd000000-0000-0000-0000-000000000004"),
            action:        crate::models::admin::AuditAction::ReportResolved,
            resource_type: crate::models::admin::ResourceType::Report,
            resource_id:   None,
            actor_id:      uid(BOB_ID),
            metadata:      serde_json::json!({ "count": 1 }),
            created_at:    ts("2024-02-10T11:00:00Z"),
        },
        AuditLog {
            id:            uid("dd000000-0000-0000-0000-000000000005"),
            action:        crate::models::admin::AuditAction::SettingUpdated,
            resource_type: crate::models::admin::ResourceType::Setting,
            resource_id:   Some("forum.new_user_post_limit".to_string()),
            actor_id:      uid(BOB_ID),
            metadata:      serde_json::json!({ "key": "forum.new_user_post_limit" }),
            created_at:    ts("2024-01-15T10:00:00Z"),
        },
        AuditLog {
            id:            uid("dd000000-0000-0000-0000-000000000006"),
            action:        crate::models::admin::AuditAction::PackageFeatured,
            resource_type: crate::models::admin::ResourceType::Package,
            resource_id:   Some("55000000-0000-0000-0000-000000000001".to_string()),
            actor_id:      uid(ALICE_ID),
            metadata:      serde_json::json!({}),
            created_at:    ts("2024-01-20T14:00:00Z"),
        },
    ];

    let mut rules_map = HashMap::new();
    for r in rules_vec { rules_map.insert(r.id, r); }

    let mut settings_map = HashMap::new();
    for s in settings_vec { settings_map.insert(s.key.clone(), s); }

    AdminStore {
        user_statuses: Arc::new(RwLock::new(HashMap::new())), // all users default to Active
        audit_logs:    Arc::new(RwLock::new(audit_logs_vec)),
        rules:         Arc::new(RwLock::new(rules_map)),
        settings:      Arc::new(RwLock::new(settings_map)),
    }
}

// ── Onboarding seed ───────────────────────────────────────────────────────────

fn seed_onboarding() -> OnboardingStore {
    use crate::models::onboarding::{OnboardingPhase, OnboardingTask, TaskType};

    // ── Phases ─────────────────────────────────────────────────────────────────
    let phase_1_id = uid("ee000000-0000-0000-0000-000000000001");
    let phase_2_id = uid("ee000000-0000-0000-0000-000000000002");
    let phase_3_id = uid("ee000000-0000-0000-0000-000000000003");

    let phases_vec = vec![
        OnboardingPhase {
            id:             phase_1_id,
            title:          "Unboxing".to_string(),
            description:    "Get familiar with your robot hardware".to_string(),
            order:          1,
            is_collapsible: false,
            created_at:     ts("2024-01-01T00:00:00Z"),
            updated_at:     ts("2024-01-01T00:00:00Z"),
        },
        OnboardingPhase {
            id:             phase_2_id,
            title:          "Power On".to_string(),
            description:    "Boot up your robot and verify it's working".to_string(),
            order:          2,
            is_collapsible: true,
            created_at:     ts("2024-01-01T00:00:00Z"),
            updated_at:     ts("2024-01-01T00:00:00Z"),
        },
        OnboardingPhase {
            id:             phase_3_id,
            title:          "Network Setup".to_string(),
            description:    "Connect your robot to DexHub".to_string(),
            order:          3,
            is_collapsible: true,
            created_at:     ts("2024-01-01T00:00:00Z"),
            updated_at:     ts("2024-01-01T00:00:00Z"),
        },
    ];

    // ── Tasks ──────────────────────────────────────────────────────────────────
    let tasks_vec = vec![
        // Phase 1 – Unboxing
        OnboardingTask {
            id:          uid("ff000000-0000-0000-0000-000000000001"),
            phase_id:    phase_1_id,
            title:       "Welcome to DexHub".to_string(),
            description: "Watch a short intro to the platform".to_string(),
            task_type:   TaskType::Video,
            content:     serde_json::json!({
                "video_url": "https://www.youtube.com/embed/dQw4w9WgXcQ",
                "duration_seconds": 90,
                "thumbnail_url": "/assets/onboarding/welcome-thumb.jpg"
            }),
            order:       1,
            is_required: true,
            created_at:  ts("2024-01-01T00:00:00Z"),
            updated_at:  ts("2024-01-01T00:00:00Z"),
        },
        OnboardingTask {
            id:          uid("ff000000-0000-0000-0000-000000000002"),
            phase_id:    phase_1_id,
            title:       "What's in the Box".to_string(),
            description: "Review the hardware components".to_string(),
            task_type:   TaskType::Slide,
            content:     serde_json::json!({
                "slides": [
                    { "title": "Main Unit", "body": "The central processing unit of your robot.", "image_url": "/assets/onboarding/slide-main-unit.jpg" },
                    { "title": "Power Adapter", "body": "Use only the included 24V adapter.", "image_url": "/assets/onboarding/slide-power.jpg" },
                    { "title": "Cables", "body": "USB-C data cable and ethernet for wired setup.", "image_url": "/assets/onboarding/slide-cables.jpg" }
                ]
            }),
            order:       2,
            is_required: true,
            created_at:  ts("2024-01-01T00:00:00Z"),
            updated_at:  ts("2024-01-01T00:00:00Z"),
        },
        // Phase 2 – Power On
        OnboardingTask {
            id:          uid("ff000000-0000-0000-0000-000000000003"),
            phase_id:    phase_2_id,
            title:       "Power On Instructions".to_string(),
            description: "Step-by-step guide to booting your robot".to_string(),
            task_type:   TaskType::Text,
            content:     serde_json::json!({
                "markdown": "## Power On\n1. Connect the 24V power adapter.\n2. Hold the power button for 3 seconds.\n3. Wait for the LED ring to turn **blue**.\n4. You should hear a startup chime."
            }),
            order:       1,
            is_required: true,
            created_at:  ts("2024-01-01T00:00:00Z"),
            updated_at:  ts("2024-01-01T00:00:00Z"),
        },
        OnboardingTask {
            id:          uid("ff000000-0000-0000-0000-000000000004"),
            phase_id:    phase_2_id,
            title:       "Configure Your Profile".to_string(),
            description: "Set up your operator profile".to_string(),
            task_type:   TaskType::Interactive,
            content:     serde_json::json!({
                "component": "profile_setup",
                "config": { "require_avatar": false, "require_bio": false }
            }),
            order:       2,
            is_required: false,
            created_at:  ts("2024-01-01T00:00:00Z"),
            updated_at:  ts("2024-01-01T00:00:00Z"),
        },
        // Phase 3 – Network Setup
        OnboardingTask {
            id:          uid("ff000000-0000-0000-0000-000000000005"),
            phase_id:    phase_3_id,
            title:       "Connect Robot to DexHub".to_string(),
            description: "Register your robot and pair it to your account".to_string(),
            task_type:   TaskType::Interactive,
            content:     serde_json::json!({
                "component": "robot_connect",
                "config": { "allow_skip": false }
            }),
            order:       1,
            is_required: true,
            created_at:  ts("2024-01-01T00:00:00Z"),
            updated_at:  ts("2024-01-01T00:00:00Z"),
        },
        OnboardingTask {
            id:          uid("ff000000-0000-0000-0000-000000000006"),
            phase_id:    phase_3_id,
            title:       "Network Configuration Guide".to_string(),
            description: "Learn about firewall rules and port requirements".to_string(),
            task_type:   TaskType::Text,
            content:     serde_json::json!({
                "markdown": "## Network Requirements\n\n- **Port 443** (HTTPS/WSS) outbound must be open.\n- **Port 8883** for MQTT telemetry.\n- Your robot needs a static IP or DHCP reservation for best results."
            }),
            order:       2,
            is_required: false,
            created_at:  ts("2024-01-01T00:00:00Z"),
            updated_at:  ts("2024-01-01T00:00:00Z"),
        },
    ];

    let mut phases_map = HashMap::new();
    for p in phases_vec { phases_map.insert(p.id, p); }

    let mut tasks_map = HashMap::new();
    for t in tasks_vec { tasks_map.insert(t.id, t); }

    OnboardingStore {
        phases:   Arc::new(RwLock::new(phases_map)),
        tasks:    Arc::new(RwLock::new(tasks_map)),
        progress: Arc::new(RwLock::new(Vec::new())),
        states:   Arc::new(RwLock::new(HashMap::new())),
    }
}
