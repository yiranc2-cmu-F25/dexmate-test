use std::collections::HashMap;
use chrono::Utc;
use uuid::Uuid;
use serde_json::Value;

use crate::app_state::AppState;
use crate::models::admin::{
    AdminPaginatedResponse, AdminUserDto, AdminUserListQuery, AuditAction, AuditLog, AuditLogDto,
    AuditLogQuery, BulkModerationRequest, BulkUpdateSettingsRequest, CommunityRule,
    CommunityRuleDto, CreateRuleRequest, ModerationItemDto, ModerationQueueQuery, ResourceType,
    SystemSetting, SystemSettingDto, UpdateRuleRequest, UpdateSettingRequest, UpdateUserRoleRequest,
    UpdateUserStatusRequest, UserMetrics, UserStatus,
};
use crate::models::forum::{ReportStatus, ReportTarget};
use crate::models::user::{User, UserRole};

// ── Role helpers ──────────────────────────────────────────────────────────────

pub async fn is_admin(user_id: Uuid, state: &AppState) -> bool {
    let g = state.users.read().await;
    g.get(&user_id).map(|u| u.role == UserRole::Admin).unwrap_or(false)
}

// ── Audit log ─────────────────────────────────────────────────────────────────

pub async fn record(
    action: AuditAction,
    resource_type: ResourceType,
    resource_id: Option<String>,
    actor_id: Uuid,
    metadata: Value,
    state: &AppState,
) {
    let entry = AuditLog {
        id: Uuid::new_v4(),
        action,
        resource_type,
        resource_id,
        actor_id,
        metadata,
        created_at: Utc::now(),
    };
    state.admin.audit_logs.write().await.push(entry);
}

pub async fn list_audit_logs(
    query: AuditLogQuery,
    state: &AppState,
) -> AdminPaginatedResponse<AuditLogDto> {
    let logs: Vec<AuditLog> = { state.admin.audit_logs.read().await.clone() };
    let users: HashMap<Uuid, User> = { state.users.read().await.clone() };

    let mut filtered: Vec<&AuditLog> = logs
        .iter()
        .filter(|l| {
            if let Some(ref a) = query.action {
                if &l.action != a { return false; }
            }
            if let Some(ref rt) = query.resource_type {
                if &l.resource_type != rt { return false; }
            }
            if let Some(actor) = query.actor_id {
                if l.actor_id != actor { return false; }
            }
            true
        })
        .collect();

    // newest first
    filtered.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    let total    = filtered.len();
    let page     = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(30).max(1);
    let offset   = (page - 1) * per_page;

    let data: Vec<AuditLogDto> = filtered
        .into_iter()
        .skip(offset)
        .take(per_page)
        .map(|l| {
            let actor_name = users.get(&l.actor_id)
                .map(|u| u.name.clone())
                .unwrap_or_else(|| "Unknown".to_string());
            AuditLogDto {
                id:            l.id.to_string(),
                action:        l.action.clone(),
                resource_type: l.resource_type.clone(),
                resource_id:   l.resource_id.clone(),
                actor_id:      l.actor_id.to_string(),
                actor_name,
                metadata:      l.metadata.clone(),
                created_at:    l.created_at.to_rfc3339(),
            }
        })
        .collect();

    AdminPaginatedResponse { data, total, page, per_page }
}

// ── User management ───────────────────────────────────────────────────────────

fn compute_metrics(user_id: Uuid, state_snapshot: &MetricsSnapshot) -> UserMetrics {
    let topic_count  = state_snapshot.topics.values().filter(|t| t.author_id == user_id).count();
    let reply_count  = state_snapshot.replies.values().filter(|r| r.author_id == user_id).count();
    // reports received (reported content belonging to this user)
    let report_count = state_snapshot.reports.values().filter(|r| {
        let target_author = match r.target_type {
            ReportTarget::Topic => state_snapshot.topics.get(&r.target_id).map(|t| t.author_id),
            ReportTarget::Reply => state_snapshot.replies.get(&r.target_id).map(|r| r.author_id),
        };
        target_author == Some(user_id)
    }).count();
    let warning_count = state_snapshot.reports.values().filter(|r| {
        r.status == ReportStatus::Resolved && {
            let target_author = match r.target_type {
                ReportTarget::Topic => state_snapshot.topics.get(&r.target_id).map(|t| t.author_id),
                ReportTarget::Reply => state_snapshot.replies.get(&r.target_id).map(|r| r.author_id),
            };
            target_author == Some(user_id)
        }
    }).count();

    UserMetrics { topic_count, reply_count, report_count, warning_count }
}

struct MetricsSnapshot {
    topics:  HashMap<Uuid, crate::models::forum::Topic>,
    replies: HashMap<Uuid, crate::models::forum::Reply>,
    reports: HashMap<Uuid, crate::models::forum::Report>,
}

async fn metrics_snapshot(state: &AppState) -> MetricsSnapshot {
    MetricsSnapshot {
        topics:  state.forum.topics.read().await.clone(),
        replies: state.forum.replies.read().await.clone(),
        reports: state.forum.reports.read().await.clone(),
    }
}

fn user_to_dto(user: &User, status: &UserStatus, metrics: UserMetrics) -> AdminUserDto {
    AdminUserDto {
        id:          user.id.to_string(),
        email:       user.email.clone(),
        name:        user.name.clone(),
        avatar_url:  user.avatar_url.clone(),
        role:        format!("{:?}", user.role).to_lowercase(),
        status:      status.clone(),
        mfa_enabled: user.mfa_enabled,
        metrics,
        created_at:  user.created_at.to_rfc3339(),
    }
}

pub async fn list_users(
    query: AdminUserListQuery,
    state: &AppState,
) -> AdminPaginatedResponse<AdminUserDto> {
    let users: HashMap<Uuid, User> = { state.users.read().await.clone() };
    let statuses: HashMap<Uuid, UserStatus> = { state.admin.user_statuses.read().await.clone() };
    let snap = metrics_snapshot(state).await;
    let search_lower = query.search.as_deref().map(|s| s.to_lowercase());

    let mut filtered: Vec<(&User, &UserStatus)> = users.values()
        .filter(|u| {
            let status = statuses.get(&u.id).unwrap_or(&UserStatus::Active);

            if let Some(ref s) = search_lower {
                if !u.name.to_lowercase().contains(s.as_str())
                    && !u.email.to_lowercase().contains(s.as_str()) {
                    return false;
                }
            }
            if let Some(ref role) = query.role {
                let role_str = format!("{:?}", u.role).to_lowercase();
                if &role_str != role { return false; }
            }
            if let Some(ref st) = query.status {
                let status_str = format!("{:?}", status).to_lowercase();
                if &status_str != st { return false; }
            }
            true
        })
        .map(|u| {
            let status = statuses.get(&u.id).unwrap_or(&UserStatus::Active);
            (u, status)
        })
        .collect();

    filtered.sort_by(|a, b| a.0.created_at.cmp(&b.0.created_at));

    let total    = filtered.len();
    let page     = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).max(1);
    let offset   = (page - 1) * per_page;

    let data: Vec<AdminUserDto> = filtered
        .into_iter()
        .skip(offset)
        .take(per_page)
        .map(|(u, st)| {
            let metrics = compute_metrics(u.id, &snap);
            user_to_dto(u, st, metrics)
        })
        .collect();

    AdminPaginatedResponse { data, total, page, per_page }
}

pub async fn get_user_detail(user_id: Uuid, state: &AppState) -> Option<AdminUserDto> {
    let user: Option<User> = { state.users.read().await.get(&user_id).cloned() };
    let user = user?;
    let statuses = state.admin.user_statuses.read().await;
    let status = statuses.get(&user_id).unwrap_or(&UserStatus::Active);
    let snap = metrics_snapshot(state).await;
    let metrics = compute_metrics(user_id, &snap);
    Some(user_to_dto(&user, status, metrics))
}

pub async fn update_user_role(
    user_id: Uuid,
    req: UpdateUserRoleRequest,
    actor_id: Uuid,
    state: &AppState,
) -> Result<AdminUserDto, &'static str> {
    let new_role = match req.role.as_str() {
        "admin"     => UserRole::Admin,
        "moderator" => UserRole::Moderator,
        "member"    => UserRole::Member,
        _           => return Err("invalid_role"),
    };
    {
        let mut g = state.users.write().await;
        let user = g.get_mut(&user_id).ok_or("not_found")?;
        user.role = new_role.clone();
    }
    record(
        AuditAction::UserRoleUpdated, ResourceType::User,
        Some(user_id.to_string()), actor_id,
        serde_json::json!({ "new_role": format!("{:?}", new_role).to_lowercase() }),
        state,
    ).await;
    get_user_detail(user_id, state).await.ok_or("not_found")
}

pub async fn update_user_status(
    user_id: Uuid,
    req: UpdateUserStatusRequest,
    actor_id: Uuid,
    state: &AppState,
) -> Result<AdminUserDto, &'static str> {
    // verify user exists
    { let g = state.users.read().await; if !g.contains_key(&user_id) { return Err("not_found"); } }

    {
        let mut g = state.admin.user_statuses.write().await;
        g.insert(user_id, req.status.clone());
    }
    record(
        AuditAction::UserStatusUpdated, ResourceType::User,
        Some(user_id.to_string()), actor_id,
        serde_json::json!({ "new_status": format!("{:?}", req.status).to_lowercase() }),
        state,
    ).await;
    get_user_detail(user_id, state).await.ok_or("not_found")
}

// ── Moderation queue ──────────────────────────────────────────────────────────

fn strip_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c { '<' => in_tag = true, '>' => in_tag = false, _ => if !in_tag { out.push(c); } }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub async fn list_moderation_queue(
    query: ModerationQueueQuery,
    state: &AppState,
) -> AdminPaginatedResponse<ModerationItemDto> {
    let reports: HashMap<Uuid, crate::models::forum::Report> =
        { state.forum.reports.read().await.clone() };
    let users:   HashMap<Uuid, User>  = { state.users.read().await.clone() };
    let topics:  HashMap<Uuid, crate::models::forum::Topic>  =
        { state.forum.topics.read().await.clone() };
    let replies: HashMap<Uuid, crate::models::forum::Reply>  =
        { state.forum.replies.read().await.clone() };

    let status_filter = query.status.as_deref().unwrap_or("pending");

    let mut items: Vec<ModerationItemDto> = reports.values()
        .filter(|r| {
            let st = match r.status {
                ReportStatus::Pending   => "pending",
                ReportStatus::Resolved  => "resolved",
                ReportStatus::Dismissed => "dismissed",
            };
            st == status_filter
        })
        .map(|r| {
            let target_preview = match r.target_type {
                ReportTarget::Topic => topics.get(&r.target_id)
                    .map(|t| {
                        let plain = strip_html(&t.content);
                        format!("[{}] {}", t.title, plain.chars().take(200).collect::<String>())
                    })
                    .unwrap_or_else(|| "(deleted content)".to_string()),
                ReportTarget::Reply => replies.get(&r.target_id)
                    .map(|rep| strip_html(&rep.content).chars().take(200).collect())
                    .unwrap_or_else(|| "(deleted content)".to_string()),
            };
            let reporter_name = users.get(&r.reporter_id)
                .map(|u| u.name.clone())
                .unwrap_or_else(|| "Unknown".to_string());

            ModerationItemDto {
                id:             r.id.to_string(),
                target_type:    format!("{:?}", r.target_type).to_lowercase(),
                target_id:      r.target_id.to_string(),
                target_preview,
                reporter_id:    r.reporter_id.to_string(),
                reporter_name,
                reason:         r.reason.clone(),
                description:    r.description.clone(),
                status:         format!("{:?}", r.status).to_lowercase(),
                resolved_by:    r.resolved_by.map(|id| id.to_string()),
                resolved_at:    r.resolved_at.map(|t| t.to_rfc3339()),
                created_at:     r.created_at.to_rfc3339(),
            }
        })
        .collect();

    items.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    let total    = items.len();
    let page     = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).max(1);
    let offset   = (page - 1) * per_page;
    let data = items.into_iter().skip(offset).take(per_page).collect();

    AdminPaginatedResponse { data, total, page, per_page }
}

pub async fn resolve_report(
    report_id: Uuid,
    actor_id: Uuid,
    state: &AppState,
) -> Result<ModerationItemDto, &'static str> {
    let now = Utc::now();
    {
        let mut g = state.forum.reports.write().await;
        let r = g.get_mut(&report_id).ok_or("not_found")?;
        if r.status != ReportStatus::Pending { return Err("already_actioned"); }
        r.status      = ReportStatus::Resolved;
        r.resolved_by = Some(actor_id);
        r.resolved_at = Some(now);
    }
    record(
        AuditAction::ReportResolved, ResourceType::Report,
        Some(report_id.to_string()), actor_id, serde_json::json!({}), state,
    ).await;
    get_moderation_item(report_id, state).await.ok_or("not_found")
}

pub async fn dismiss_report(
    report_id: Uuid,
    actor_id: Uuid,
    state: &AppState,
) -> Result<ModerationItemDto, &'static str> {
    let now = Utc::now();
    {
        let mut g = state.forum.reports.write().await;
        let r = g.get_mut(&report_id).ok_or("not_found")?;
        if r.status != ReportStatus::Pending { return Err("already_actioned"); }
        r.status      = ReportStatus::Dismissed;
        r.resolved_by = Some(actor_id);
        r.resolved_at = Some(now);
    }
    record(
        AuditAction::ReportDismissed, ResourceType::Report,
        Some(report_id.to_string()), actor_id, serde_json::json!({}), state,
    ).await;
    get_moderation_item(report_id, state).await.ok_or("not_found")
}

pub async fn bulk_moderate(
    req: BulkModerationRequest,
    actor_id: Uuid,
    state: &AppState,
) -> usize {
    let now = Utc::now();
    let (new_status, audit_action) = match req.action.as_str() {
        "dismiss" => (ReportStatus::Dismissed, AuditAction::ReportDismissed),
        _         => (ReportStatus::Resolved,  AuditAction::ReportResolved),
    };
    let mut count = 0;
    {
        let mut g = state.forum.reports.write().await;
        for id in &req.ids {
            if let Some(r) = g.get_mut(id) {
                if r.status == ReportStatus::Pending {
                    r.status      = new_status.clone();
                    r.resolved_by = Some(actor_id);
                    r.resolved_at = Some(now);
                    count += 1;
                }
            }
        }
    }
    if count > 0 {
        record(
            audit_action, ResourceType::Report, None, actor_id,
            serde_json::json!({ "count": count, "ids": req.ids.iter().map(|id| id.to_string()).collect::<Vec<_>>() }),
            state,
        ).await;
    }
    count
}

async fn get_moderation_item(report_id: Uuid, state: &AppState) -> Option<ModerationItemDto> {
    let result = list_moderation_queue(
        ModerationQueueQuery { status: None, page: None, per_page: None },
        state,
    ).await;
    // search across all statuses by re-fetching
    let reports = state.forum.reports.read().await;
    let r = reports.get(&report_id)?;
    let users  = state.users.read().await;
    let topics = state.forum.topics.read().await;
    let replies = state.forum.replies.read().await;

    let target_preview = match r.target_type {
        ReportTarget::Topic => topics.get(&r.target_id)
            .map(|t| format!("[{}] {}", t.title, strip_html(&t.content).chars().take(200).collect::<String>()))
            .unwrap_or_else(|| "(deleted)".to_string()),
        ReportTarget::Reply => replies.get(&r.target_id)
            .map(|rep| strip_html(&rep.content).chars().take(200).collect())
            .unwrap_or_else(|| "(deleted)".to_string()),
    };
    let reporter_name = users.get(&r.reporter_id).map(|u| u.name.clone()).unwrap_or_default();

    // suppress unused warning from the list call above
    let _ = result;

    Some(ModerationItemDto {
        id:             r.id.to_string(),
        target_type:    format!("{:?}", r.target_type).to_lowercase(),
        target_id:      r.target_id.to_string(),
        target_preview,
        reporter_id:    r.reporter_id.to_string(),
        reporter_name,
        reason:         r.reason.clone(),
        description:    r.description.clone(),
        status:         format!("{:?}", r.status).to_lowercase(),
        resolved_by:    r.resolved_by.map(|id| id.to_string()),
        resolved_at:    r.resolved_at.map(|t| t.to_rfc3339()),
        created_at:     r.created_at.to_rfc3339(),
    })
}

// ── Community rules ───────────────────────────────────────────────────────────

fn rule_to_dto(r: &CommunityRule) -> CommunityRuleDto {
    CommunityRuleDto {
        id:          r.id.to_string(),
        title:       r.title.clone(),
        description: r.description.clone(),
        order:       r.order,
        created_by:  r.created_by.to_string(),
        created_at:  r.created_at.to_rfc3339(),
        updated_at:  r.updated_at.to_rfc3339(),
    }
}

pub async fn list_rules(state: &AppState) -> Vec<CommunityRuleDto> {
    let g = state.admin.rules.read().await;
    let mut rules: Vec<CommunityRuleDto> = g.values().map(rule_to_dto).collect();
    rules.sort_by_key(|r| r.order);
    rules
}

pub async fn create_rule(
    req: CreateRuleRequest,
    actor_id: Uuid,
    state: &AppState,
) -> CommunityRuleDto {
    let now   = Utc::now();
    let id    = Uuid::new_v4();
    let order = req.order.unwrap_or_else(|| {
        let g = state.admin.rules.try_read()
            .map(|g| g.values().map(|r| r.order).max().unwrap_or(0) + 1)
            .unwrap_or(1);
        g
    });
    let rule = CommunityRule { id, title: req.title, description: req.description, order, created_by: actor_id, created_at: now, updated_at: now };
    let dto = rule_to_dto(&rule);
    state.admin.rules.write().await.insert(id, rule);
    record(AuditAction::RuleCreated, ResourceType::Rule, Some(id.to_string()), actor_id, serde_json::json!({}), state).await;
    dto
}

pub async fn update_rule(
    id: Uuid,
    req: UpdateRuleRequest,
    actor_id: Uuid,
    state: &AppState,
) -> Option<CommunityRuleDto> {
    {
        let mut g = state.admin.rules.write().await;
        let rule = g.get_mut(&id)?;
        if let Some(v) = req.title       { rule.title = v; }
        if let Some(v) = req.description { rule.description = v; }
        if let Some(v) = req.order       { rule.order = v; }
        rule.updated_at = Utc::now();
    }
    record(AuditAction::RuleUpdated, ResourceType::Rule, Some(id.to_string()), actor_id, serde_json::json!({}), state).await;
    let g = state.admin.rules.read().await;
    g.get(&id).map(rule_to_dto)
}

pub async fn delete_rule(id: Uuid, actor_id: Uuid, state: &AppState) -> bool {
    let removed = state.admin.rules.write().await.remove(&id).is_some();
    if removed {
        record(AuditAction::RuleDeleted, ResourceType::Rule, Some(id.to_string()), actor_id, serde_json::json!({}), state).await;
    }
    removed
}

// ── System settings ───────────────────────────────────────────────────────────

fn setting_to_dto(s: &SystemSetting) -> SystemSettingDto {
    SystemSettingDto {
        key:         s.key.clone(),
        value:       s.value.clone(),
        description: s.description.clone(),
        updated_by:  s.updated_by.map(|id| id.to_string()),
        updated_at:  s.updated_at.to_rfc3339(),
    }
}

pub async fn list_settings(state: &AppState) -> Vec<SystemSettingDto> {
    let g = state.admin.settings.read().await;
    let mut settings: Vec<SystemSettingDto> = g.values().map(setting_to_dto).collect();
    settings.sort_by_key(|s| s.key.clone());
    settings
}

pub async fn update_setting(
    key: &str,
    req: UpdateSettingRequest,
    actor_id: Uuid,
    state: &AppState,
) -> SystemSettingDto {
    let now = Utc::now();
    let dto = {
        let mut g = state.admin.settings.write().await;
        let entry = g.entry(key.to_string()).or_insert_with(|| SystemSetting {
            key:         key.to_string(),
            value:       serde_json::json!(null),
            description: String::new(),
            updated_by:  None,
            updated_at:  now,
        });
        entry.value      = req.value;
        if let Some(d) = req.description { entry.description = d; }
        entry.updated_by = Some(actor_id);
        entry.updated_at = now;
        setting_to_dto(entry)
    };
    record(
        AuditAction::SettingUpdated, ResourceType::Setting,
        Some(key.to_string()), actor_id,
        serde_json::json!({ "key": key }),
        state,
    ).await;
    dto
}

pub async fn bulk_update_settings(
    req: BulkUpdateSettingsRequest,
    actor_id: Uuid,
    state: &AppState,
) -> Vec<SystemSettingDto> {
    let now = Utc::now();
    {
        let mut g = state.admin.settings.write().await;
        for item in &req.settings {
            let entry = g.entry(item.key.clone()).or_insert_with(|| SystemSetting {
                key:         item.key.clone(),
                value:       serde_json::json!(null),
                description: String::new(),
                updated_by:  None,
                updated_at:  now,
            });
            entry.value      = item.value.clone();
            entry.updated_by = Some(actor_id);
            entry.updated_at = now;
        }
    }
    record(
        AuditAction::SettingUpdated, ResourceType::Setting, None, actor_id,
        serde_json::json!({ "keys": req.settings.iter().map(|i| &i.key).collect::<Vec<_>>() }),
        state,
    ).await;
    list_settings(state).await
}
