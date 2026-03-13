use chrono::Utc;
use uuid::Uuid;

use crate::app_state::AppState;
use crate::models::admin::UserStatus;
use crate::models::dashboard::{
    ActivityFeedDto, ActivityFeedItem, FeedActor, FeedEventType, FeedQuery, ForumSummary,
    ForumSystemStats, GroupSystemStats, PersonalStatsDto, PublicSummaryDto, RobotSystemStats,
    SoftwareSummary, SoftwareSystemStats, SystemStatsDto, UserSystemStats, UsersSummary,
    WikiSummary, WikiSystemStats,
};
use crate::models::robot::ConnectionStatus;
use crate::models::user::UserRole;
use crate::models::wiki::WikiPageStatus;

// ── Public summary ─────────────────────────────────────────────────────────────

pub async fn get_public_summary(state: &AppState) -> PublicSummaryDto {
    let topic_count    = state.forum.topics.read().await.values().filter(|t| !t.is_hidden).count();
    let reply_count    = state.forum.replies.read().await.values().filter(|r| !r.is_hidden).count();
    let category_count = state.forum.categories.read().await.len();

    let pages          = state.wiki.pages.read().await;
    let page_count     = pages.len();
    let published_count = pages.values().filter(|p| p.status == WikiPageStatus::Published).count();
    drop(pages);

    let packages       = state.software.packages.read().await;
    let package_count  = packages.len();
    let total_downloads: u64 = packages.values().map(|p| p.download_count).sum();
    drop(packages);

    let total_count = state.users.read().await.len();

    PublicSummaryDto {
        forum:    ForumSummary { topic_count, reply_count, category_count },
        wiki:     WikiSummary  { page_count, published_count },
        software: SoftwareSummary { package_count, total_downloads },
        users:    UsersSummary { total_count },
    }
}

// ── Personal stats ─────────────────────────────────────────────────────────────

pub async fn get_personal_stats(user_id: Uuid, state: &AppState) -> PersonalStatsDto {
    let topics_created = state.forum.topics.read().await
        .values().filter(|t| t.author_id == user_id).count();

    let replies_posted = state.forum.replies.read().await
        .values().filter(|r| r.author_id == user_id).count();

    let bookmarks = state.forum.bookmarks.read().await
        .iter().filter(|b| b.user_id == user_id).count();

    let reactions_given = state.forum.reactions.read().await
        .iter().filter(|r| r.user_id == user_id).count();

    let notifications_unread = state.notifications.notifications.read().await
        .iter().filter(|n| n.user_id == user_id && !n.is_read).count();

    let groups_count = state.groups.members.read().await
        .iter().filter(|m| m.user_id == user_id).count();

    let robots_accessible = {
        let perms  = state.robots.permissions.read().await;
        let robots = state.robots.robots.read().await;
        let users  = state.users.read().await;
        let is_mod = users.get(&user_id)
            .map(|u| matches!(u.role, UserRole::Admin | UserRole::Moderator))
            .unwrap_or(false);
        if is_mod {
            robots.len()
        } else {
            use crate::models::robot::PermissionSubjectType;
            perms.iter()
                .filter(|p| matches!(p.subject_type, PermissionSubjectType::User) && p.subject_id == user_id)
                .count()
        }
    };

    let reviews_written = state.software.reviews.read().await
        .values().filter(|r| r.user_id == user_id).count();

    PersonalStatsDto {
        topics_created,
        replies_posted,
        bookmarks,
        reactions_given,
        notifications_unread,
        groups_count,
        robots_accessible,
        reviews_written,
    }
}

// ── Activity feed ──────────────────────────────────────────────────────────────

pub async fn get_activity_feed(query: FeedQuery, state: &AppState) -> ActivityFeedDto {
    let limit = query.limit.unwrap_or(20).min(50);
    let users = state.users.read().await;

    let actor_of = |id: Uuid| -> Option<FeedActor> {
        users.get(&id).map(|u| FeedActor {
            id:         u.id.to_string(),
            name:       u.name.clone(),
            avatar_url: u.avatar_url.clone(),
        })
    };

    let mut items: Vec<ActivityFeedItem> = Vec::new();

    // ── Forum topics ──────────────────────────────────────────────────────────
    {
        let topics     = state.forum.topics.read().await;
        let categories = state.forum.categories.read().await;
        for t in topics.values().filter(|t| !t.is_hidden) {
            let cat = categories.get(&t.category_id).map(|c| c.name.clone()).unwrap_or_default();
            items.push(ActivityFeedItem {
                id:         format!("topic-{}", t.id),
                event_type: FeedEventType::ForumTopicCreated,
                title:      t.title.clone(),
                body:       format!("New topic in {}", cat),
                actor:      actor_of(t.author_id),
                url:        format!("/forum/topics/{}", t.id),
                metadata:   serde_json::json!({ "topic_id": t.id, "category": cat }),
                created_at: t.created_at.to_rfc3339(),
            });
        }
    }

    // ── Forum replies ─────────────────────────────────────────────────────────
    {
        let replies = state.forum.replies.read().await;
        let topics  = state.forum.topics.read().await;
        for r in replies.values().filter(|r| !r.is_hidden) {
            let topic_title = topics.get(&r.topic_id).map(|t| t.title.clone()).unwrap_or_default();
            items.push(ActivityFeedItem {
                id:         format!("reply-{}", r.id),
                event_type: FeedEventType::ForumReply,
                title:      format!("Reply in \"{}\"", topic_title),
                body:       {
                    let plain = strip_html(&r.content);
                    plain.chars().take(120).collect::<String>()
                },
                actor:      actor_of(r.author_id),
                url:        format!("/forum/topics/{}#reply-{}", r.topic_id, r.id),
                metadata:   serde_json::json!({ "reply_id": r.id, "topic_id": r.topic_id }),
                created_at: r.created_at.to_rfc3339(),
            });
        }
    }

    // ── Wiki publications ─────────────────────────────────────────────────────
    {
        let pages = state.wiki.pages.read().await;
        for p in pages.values().filter(|p| p.status == WikiPageStatus::Published) {
            items.push(ActivityFeedItem {
                id:         format!("wiki-{}", p.id),
                event_type: FeedEventType::WikiPublished,
                title:      p.title.clone(),
                body:       "Wiki page published".to_string(),
                actor:      actor_of(p.author_id),
                url:        format!("/wiki/{}", p.slug),
                metadata:   serde_json::json!({ "page_id": p.id, "slug": p.slug }),
                created_at: p.updated_at.to_rfc3339(),
            });
        }
    }

    // ── Software releases ─────────────────────────────────────────────────────
    {
        let packages = state.software.packages.read().await;
        let versions = state.software.versions.read().await;
        for v in versions.values() {
            let pkg = packages.get(&v.package_id);
            let pkg_name = pkg.map(|p| p.name.clone()).unwrap_or_default();
            let pkg_slug = pkg.map(|p| p.slug.clone()).unwrap_or_default();
            let author_id = pkg.map(|p| p.author_id);
            items.push(ActivityFeedItem {
                id:         format!("version-{}", v.id),
                event_type: FeedEventType::SoftwareReleased,
                title:      format!("{} v{}", pkg_name, v.version),
                body:       if v.changelog.is_empty() { "New version released".to_string() } else { v.changelog.clone() },
                actor:      author_id.and_then(|id| actor_of(id)),
                url:        format!("/software/{}", pkg_slug),
                metadata:   serde_json::json!({ "package_id": v.package_id, "version": v.version }),
                created_at: v.created_at.to_rfc3339(),
            });
        }
    }

    // ── Group joins ───────────────────────────────────────────────────────────
    {
        let members = state.groups.members.read().await;
        let groups  = state.groups.groups.read().await;
        for m in members.iter() {
            let group_name = groups.get(&m.group_id).map(|g| g.name.clone()).unwrap_or_default();
            items.push(ActivityFeedItem {
                id:         format!("member-{}", m.id),
                event_type: FeedEventType::GroupMemberJoined,
                title:      format!("Joined {}", group_name),
                body:       format!("New member joined the {} group", group_name),
                actor:      actor_of(m.user_id),
                url:        format!("/groups/{}", m.group_id),
                metadata:   serde_json::json!({ "group_id": m.group_id }),
                created_at: m.joined_at.to_rfc3339(),
            });
        }
    }

    // ── Robot connections ─────────────────────────────────────────────────────
    {
        let robots = state.robots.robots.read().await;
        for r in robots.values() {
            let (event_type, body) = match r.status {
                ConnectionStatus::Online  => (FeedEventType::RobotConnected,    format!("{} came online", r.name)),
                ConnectionStatus::Offline => (FeedEventType::RobotDisconnected, format!("{} went offline", r.name)),
                ConnectionStatus::Error   => (FeedEventType::RobotDisconnected, format!("{} reported an error", r.name)),
            };
            items.push(ActivityFeedItem {
                id:         format!("robot-{}", r.id),
                event_type,
                title:      r.name.clone(),
                body,
                actor:      None,
                url:        format!("/robots/{}", r.id),
                metadata:   serde_json::json!({ "robot_id": r.id, "model": r.model }),
                created_at: r.updated_at.to_rfc3339(),
            });
        }
    }

    drop(users);

    // Sort newest first, then truncate
    items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    let total = items.len();
    items.truncate(limit);

    ActivityFeedDto { items, total }
}

// ── System stats (admin) ───────────────────────────────────────────────────────

pub async fn get_system_stats(state: &AppState) -> SystemStatsDto {
    // Users
    let users_map = state.users.read().await;
    let statuses  = state.admin.user_statuses.read().await;
    let mut user_stats = UserSystemStats {
        total: users_map.len(), active: 0, suspended: 0, banned: 0,
        admins: 0, moderators: 0, members: 0,
    };
    for u in users_map.values() {
        match statuses.get(&u.id).unwrap_or(&UserStatus::Active) {
            UserStatus::Active    => user_stats.active    += 1,
            UserStatus::Suspended => user_stats.suspended += 1,
            UserStatus::Banned    => user_stats.banned    += 1,
        }
        match u.role {
            UserRole::Admin     => user_stats.admins     += 1,
            UserRole::Moderator => user_stats.moderators += 1,
            UserRole::Member    => user_stats.members    += 1,
        }
    }
    drop(users_map);
    drop(statuses);

    // Forum
    let topics  = state.forum.topics.read().await;
    let replies = state.forum.replies.read().await;
    let reports = state.forum.reports.read().await;
    let forum_stats = ForumSystemStats {
        topics:          topics.len(),
        replies:         replies.len(),
        categories:      state.forum.categories.read().await.len(),
        reports_pending: reports.values()
            .filter(|r| r.status == crate::models::forum::ReportStatus::Pending)
            .count(),
    };
    drop(topics); drop(replies); drop(reports);

    // Wiki
    let pages = state.wiki.pages.read().await;
    let published = pages.values().filter(|p| p.status == WikiPageStatus::Published).count();
    let wiki_stats = WikiSystemStats {
        total:     pages.len(),
        published,
        draft:     pages.len() - published,
    };
    drop(pages);

    // Software
    let packages = state.software.packages.read().await;
    let total_downloads: u64 = packages.values().map(|p| p.download_count).sum();
    let software_stats = SoftwareSystemStats {
        packages:        packages.len(),
        versions:        state.software.versions.read().await.len(),
        total_downloads,
        reviews:         state.software.reviews.read().await.len(),
    };
    drop(packages);

    // Robots
    let robots = state.robots.robots.read().await;
    let certs  = state.robots.certificates.read().await;
    let now    = Utc::now();
    let soon_threshold = now + chrono::Duration::days(60);
    let mut robot_stats = RobotSystemStats {
        total: robots.len(), online: 0, offline: 0, error: 0,
        certs_expiring_soon: 0, certs_expired: 0,
    };
    for r in robots.values() {
        match r.status {
            ConnectionStatus::Online  => robot_stats.online  += 1,
            ConnectionStatus::Offline => robot_stats.offline += 1,
            ConnectionStatus::Error   => robot_stats.error   += 1,
        }
    }
    for c in certs.iter() {
        if c.expires_at < now {
            robot_stats.certs_expired += 1;
        } else if c.expires_at < soon_threshold {
            robot_stats.certs_expiring_soon += 1;
        }
    }
    drop(robots); drop(certs);

    // Groups
    let group_stats = GroupSystemStats {
        total:   state.groups.groups.read().await.len(),
        members: state.groups.members.read().await.len(),
    };

    SystemStatsDto {
        users:    user_stats,
        forum:    forum_stats,
        wiki:     wiki_stats,
        software: software_stats,
        robots:   robot_stats,
        groups:   group_stats,
    }
}

// ── Private helpers ────────────────────────────────────────────────────────────

fn strip_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _   => if !in_tag { out.push(c); }
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
