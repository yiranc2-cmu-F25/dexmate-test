use std::collections::HashMap;
use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::models::group::{
    CreateGroupRequest, Group, GroupDetailDto, GroupInvitation, GroupInvitationDto, GroupListQuery,
    GroupMember, GroupMemberDto, GroupPaginatedResponse, GroupRole, GroupSummaryDto,
    InviteByEmailRequest, InviteByUserRequest, UpdateGroupRequest, UpdateMemberRoleRequest,
};
use crate::models::user::UserRole;

// ── Private helpers ───────────────────────────────────────────────────────────

fn to_slug(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn generate_token() -> String {
    // Deterministic-ish token for mock env using UUID
    format!("inv_{}", Uuid::new_v4().to_string().replace('-', ""))
}

async fn member_to_dto(m: &GroupMember, state: &AppState) -> GroupMemberDto {
    let users = state.users.read().await;
    let user = users.get(&m.user_id);
    GroupMemberDto {
        id:         m.id.to_string(),
        group_id:   m.group_id.to_string(),
        user_id:    m.user_id.to_string(),
        name:       user.map(|u| u.name.clone()).unwrap_or_else(|| "Unknown".to_string()),
        email:      user.map(|u| u.email.clone()).unwrap_or_default(),
        avatar_url: user.and_then(|u| u.avatar_url.clone()),
        role:       m.role.clone(),
        joined_at:  m.joined_at.to_rfc3339(),
    }
}

async fn invitation_to_dto(inv: &GroupInvitation, state: &AppState) -> GroupInvitationDto {
    let group_name = {
        let g = state.groups.groups.read().await;
        g.get(&inv.group_id)
            .map(|g| g.name.clone())
            .unwrap_or_default()
    };
    GroupInvitationDto {
        id:              inv.id.to_string(),
        group_id:        inv.group_id.to_string(),
        group_name,
        token:           inv.token.clone(),
        invitee_user_id: inv.invitee_user_id.map(|id| id.to_string()),
        invitee_email:   inv.invitee_email.clone(),
        invited_by:      inv.invited_by.to_string(),
        role:            inv.role.clone(),
        status:          inv.status(),
        expires_at:      inv.expires_at.to_rfc3339(),
        accepted_at:     inv.accepted_at.map(|t| t.to_rfc3339()),
        declined_at:     inv.declined_at.map(|t| t.to_rfc3339()),
        created_at:      inv.created_at.to_rfc3339(),
    }
}

async fn group_members(group_id: Uuid, state: &AppState) -> Vec<GroupMember> {
    let g = state.groups.members.read().await;
    g.iter().filter(|m| m.group_id == group_id).cloned().collect()
}

async fn group_to_summary(group: &Group, state: &AppState) -> GroupSummaryDto {
    let members = group_members(group.id, state).await;
    GroupSummaryDto {
        id:           group.id.to_string(),
        name:         group.name.clone(),
        slug:         group.slug.clone(),
        description:  group.description.clone(),
        member_count: members.len(),
        created_at:   group.created_at.to_rfc3339(),
        updated_at:   group.updated_at.to_rfc3339(),
    }
}

async fn group_to_detail(group: &Group, state: &AppState) -> GroupDetailDto {
    let raw_members = group_members(group.id, state).await;
    let mut member_dtos = Vec::with_capacity(raw_members.len());
    for m in &raw_members {
        member_dtos.push(member_to_dto(m, state).await);
    }
    member_dtos.sort_by(|a, b| a.joined_at.cmp(&b.joined_at));

    GroupDetailDto {
        id:           group.id.to_string(),
        name:         group.name.clone(),
        slug:         group.slug.clone(),
        description:  group.description.clone(),
        metadata:     group.metadata.clone(),
        member_count: raw_members.len(),
        members:      member_dtos,
        created_at:   group.created_at.to_rfc3339(),
        updated_at:   group.updated_at.to_rfc3339(),
    }
}

// ── Platform-role helpers ─────────────────────────────────────────────────────

pub async fn is_platform_admin(user_id: Uuid, state: &AppState) -> bool {
    let users: HashMap<Uuid, crate::models::user::User> = {
        let g = state.users.read().await;
        g.clone()
    };
    users.get(&user_id).map(|u| u.role == UserRole::Admin).unwrap_or(false)
}

/// Returns true if `user_id` is an Admin-role member of `group_id`
pub async fn is_group_admin(user_id: Uuid, group_id: Uuid, state: &AppState) -> bool {
    if is_platform_admin(user_id, state).await {
        return true;
    }
    let g = state.groups.members.read().await;
    g.iter().any(|m| m.group_id == group_id && m.user_id == user_id && m.role == GroupRole::Admin)
}

pub async fn is_group_member(user_id: Uuid, group_id: Uuid, state: &AppState) -> bool {
    let g = state.groups.members.read().await;
    g.iter().any(|m| m.group_id == group_id && m.user_id == user_id)
}

// ── Group CRUD ────────────────────────────────────────────────────────────────

pub async fn list_groups(
    query: GroupListQuery,
    state: &AppState,
) -> GroupPaginatedResponse<GroupSummaryDto> {
    let groups: HashMap<Uuid, Group> = {
        let g = state.groups.groups.read().await;
        g.clone()
    };

    let search_lower = query.search.as_deref().map(|s| s.to_lowercase());

    let mut filtered: Vec<&Group> = groups
        .values()
        .filter(|g| {
            if let Some(ref s) = search_lower {
                let name_match = g.name.to_lowercase().contains(s.as_str());
                let desc_match = g.description.as_deref()
                    .map(|d| d.to_lowercase().contains(s.as_str()))
                    .unwrap_or(false);
                if !name_match && !desc_match {
                    return false;
                }
            }
            true
        })
        .collect();

    filtered.sort_by(|a, b| a.name.cmp(&b.name));

    let total = filtered.len();
    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).max(1);
    let offset = (page - 1) * per_page;
    let page_slice: Vec<&Group> = filtered.into_iter().skip(offset).take(per_page).collect();

    let mut data = Vec::with_capacity(page_slice.len());
    for g in page_slice {
        data.push(group_to_summary(g, state).await);
    }

    GroupPaginatedResponse { data, total, page, per_page }
}

pub async fn get_group(id: Uuid, state: &AppState) -> Option<GroupDetailDto> {
    let group: Option<Group> = {
        let g = state.groups.groups.read().await;
        g.get(&id).cloned()
    };
    let group = group?;
    Some(group_to_detail(&group, state).await)
}

pub async fn create_group(
    req: CreateGroupRequest,
    creator_id: Uuid,
    state: &AppState,
) -> Result<GroupDetailDto, &'static str> {
    // unique name check
    {
        let g = state.groups.groups.read().await;
        let slug = to_slug(&req.name);
        if g.values().any(|g| g.slug == slug) {
            return Err("name_taken");
        }
    }

    let now = Utc::now();
    let id = Uuid::new_v4();
    let group = Group {
        id,
        slug:        to_slug(&req.name),
        name:        req.name,
        description: req.description,
        metadata:    req.metadata.unwrap_or(serde_json::json!({})),
        created_by:  creator_id,
        created_at:  now,
        updated_at:  now,
    };

    {
        let mut g = state.groups.groups.write().await;
        g.insert(id, group);
    }

    // creator becomes group admin automatically
    let member = GroupMember {
        id:        Uuid::new_v4(),
        group_id:  id,
        user_id:   creator_id,
        role:      GroupRole::Admin,
        joined_at: now,
    };
    {
        let mut g = state.groups.members.write().await;
        g.push(member);
    }

    get_group(id, state).await.ok_or("not_found")
}

pub async fn update_group(
    id: Uuid,
    req: UpdateGroupRequest,
    state: &AppState,
) -> Option<GroupDetailDto> {
    {
        let mut g = state.groups.groups.write().await;
        let group = g.get_mut(&id)?;
        if let Some(name) = req.name {
            group.slug = to_slug(&name);
            group.name = name;
        }
        if let Some(v) = req.description { group.description = Some(v); }
        if let Some(v) = req.metadata    { group.metadata = v; }
        group.updated_at = Utc::now();
    }
    get_group(id, state).await
}

pub async fn delete_group(id: Uuid, state: &AppState) -> bool {
    let removed = {
        let mut g = state.groups.groups.write().await;
        g.remove(&id).is_some()
    };
    if removed {
        { let mut g = state.groups.members.write().await;     g.retain(|m| m.group_id != id); }
        { let mut g = state.groups.invitations.write().await; g.retain(|i| i.group_id != id); }
    }
    removed
}

// ── Membership ────────────────────────────────────────────────────────────────

pub async fn list_members(group_id: Uuid, state: &AppState) -> Vec<GroupMemberDto> {
    let members = group_members(group_id, state).await;
    let mut dtos = Vec::with_capacity(members.len());
    for m in &members {
        dtos.push(member_to_dto(m, state).await);
    }
    dtos.sort_by(|a, b| a.joined_at.cmp(&b.joined_at));
    dtos
}

pub async fn update_member_role(
    group_id: Uuid,
    user_id: Uuid,
    req: UpdateMemberRoleRequest,
    state: &AppState,
) -> Result<GroupMemberDto, &'static str> {
    let member_clone = {
        let mut g = state.groups.members.write().await;
        let m = g.iter_mut().find(|m| m.group_id == group_id && m.user_id == user_id)
            .ok_or("not_found")?;
        m.role = req.role;
        m.clone()
    };
    Ok(member_to_dto(&member_clone, state).await)
}

pub async fn remove_member(
    group_id: Uuid,
    user_id: Uuid,
    state: &AppState,
) -> Result<(), &'static str> {
    let mut g = state.groups.members.write().await;
    let before = g.len();
    g.retain(|m| !(m.group_id == group_id && m.user_id == user_id));
    if g.len() < before { Ok(()) } else { Err("not_found") }
}

// ── Invitations ───────────────────────────────────────────────────────────────

pub async fn list_invitations(group_id: Uuid, state: &AppState) -> Vec<GroupInvitationDto> {
    let invitations: Vec<GroupInvitation> = {
        let g = state.groups.invitations.read().await;
        g.iter().filter(|i| i.group_id == group_id).cloned().collect()
    };
    let mut dtos = Vec::with_capacity(invitations.len());
    for inv in &invitations {
        dtos.push(invitation_to_dto(inv, state).await);
    }
    dtos.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    dtos
}

pub async fn invite_by_user(
    group_id: Uuid,
    req: InviteByUserRequest,
    invited_by: Uuid,
    state: &AppState,
) -> Result<GroupInvitationDto, &'static str> {
    // group must exist
    {
        let g = state.groups.groups.read().await;
        if !g.contains_key(&group_id) { return Err("not_found"); }
    }
    // user must exist
    {
        let g = state.users.read().await;
        if !g.contains_key(&req.user_id) { return Err("user_not_found"); }
    }
    // already a member?
    if is_group_member(req.user_id, group_id, state).await {
        return Err("already_member");
    }
    // already has pending invite?
    {
        let g = state.groups.invitations.read().await;
        let pending = g.iter().any(|i| {
            i.group_id == group_id
                && i.invitee_user_id == Some(req.user_id)
                && i.status() == crate::models::group::InvitationStatus::Pending
        });
        if pending { return Err("already_invited"); }
    }

    let expires_at = parse_expiry(req.expires_at.as_deref())?;
    let inv = GroupInvitation {
        id:              Uuid::new_v4(),
        group_id,
        token:           generate_token(),
        invitee_user_id: Some(req.user_id),
        invitee_email:   None,
        invited_by,
        role:            req.role.unwrap_or_default(),
        expires_at,
        accepted_at:     None,
        declined_at:     None,
        created_at:      Utc::now(),
    };
    let dto = invitation_to_dto(&inv, state).await;
    {
        let mut g = state.groups.invitations.write().await;
        g.push(inv);
    }
    Ok(dto)
}

pub async fn invite_by_email(
    group_id: Uuid,
    req: InviteByEmailRequest,
    invited_by: Uuid,
    state: &AppState,
) -> Result<GroupInvitationDto, &'static str> {
    // group must exist
    {
        let g = state.groups.groups.read().await;
        if !g.contains_key(&group_id) { return Err("not_found"); }
    }
    // already pending email invite?
    {
        let g = state.groups.invitations.read().await;
        let pending = g.iter().any(|i| {
            i.group_id == group_id
                && i.invitee_email.as_deref() == Some(&req.email)
                && i.status() == crate::models::group::InvitationStatus::Pending
        });
        if pending { return Err("already_invited"); }
    }

    // resolve to a user_id if the email matches a known user
    let user_id_opt: Option<Uuid> = {
        let g = state.users.read().await;
        g.values().find(|u| u.email.to_lowercase() == req.email.to_lowercase()).map(|u| u.id)
    };

    // if they're already a member, don't invite
    if let Some(uid) = user_id_opt {
        if is_group_member(uid, group_id, state).await {
            return Err("already_member");
        }
    }

    let expires_at = parse_expiry(req.expires_at.as_deref())?;
    let inv = GroupInvitation {
        id:              Uuid::new_v4(),
        group_id,
        token:           generate_token(),
        invitee_user_id: user_id_opt,
        invitee_email:   Some(req.email),
        invited_by,
        role:            req.role.unwrap_or_default(),
        expires_at,
        accepted_at:     None,
        declined_at:     None,
        created_at:      Utc::now(),
    };
    let dto = invitation_to_dto(&inv, state).await;
    {
        let mut g = state.groups.invitations.write().await;
        g.push(inv);
    }
    Ok(dto)
}

pub async fn accept_invitation(
    token: &str,
    user_id: Uuid,
    state: &AppState,
) -> Result<GroupDetailDto, &'static str> {
    let (group_id, role) = {
        let mut g = state.groups.invitations.write().await;
        let inv = g.iter_mut().find(|i| i.token == token).ok_or("not_found")?;

        use crate::models::group::InvitationStatus;
        match inv.status() {
            InvitationStatus::Accepted  => return Err("already_accepted"),
            InvitationStatus::Declined  => return Err("already_declined"),
            InvitationStatus::Expired   => return Err("expired"),
            InvitationStatus::Pending   => {}
        }

        // invitation must be for this user (either by id or email)
        let for_user = inv.invitee_user_id == Some(user_id) || {
            let users = state.users.read().await;
            users.get(&user_id).map(|u| {
                inv.invitee_email.as_deref()
                    .map(|e| e.to_lowercase() == u.email.to_lowercase())
                    .unwrap_or(false)
            }).unwrap_or(false)
        };
        if !for_user { return Err("forbidden"); }

        inv.accepted_at = Some(Utc::now());
        (inv.group_id, inv.role.clone())
    };

    // already a member? idempotent
    if !is_group_member(user_id, group_id, state).await {
        let member = GroupMember {
            id:        Uuid::new_v4(),
            group_id,
            user_id,
            role,
            joined_at: Utc::now(),
        };
        let mut g = state.groups.members.write().await;
        g.push(member);
    }

    get_group(group_id, state).await.ok_or("not_found")
}

pub async fn decline_invitation(
    token: &str,
    user_id: Uuid,
    state: &AppState,
) -> Result<GroupInvitationDto, &'static str> {
    let inv_clone = {
        let mut g = state.groups.invitations.write().await;
        let inv = g.iter_mut().find(|i| i.token == token).ok_or("not_found")?;

        use crate::models::group::InvitationStatus;
        match inv.status() {
            InvitationStatus::Accepted => return Err("already_accepted"),
            InvitationStatus::Declined => return Err("already_declined"),
            InvitationStatus::Expired  => return Err("expired"),
            InvitationStatus::Pending  => {}
        }

        let for_user = inv.invitee_user_id == Some(user_id) || {
            let users = state.users.read().await;
            users.get(&user_id).map(|u| {
                inv.invitee_email.as_deref()
                    .map(|e| e.to_lowercase() == u.email.to_lowercase())
                    .unwrap_or(false)
            }).unwrap_or(false)
        };
        if !for_user { return Err("forbidden"); }

        inv.declined_at = Some(Utc::now());
        inv.clone()
    };
    Ok(invitation_to_dto(&inv_clone, state).await)
}

pub async fn cancel_invitation(token: &str, state: &AppState) -> bool {
    let mut g = state.groups.invitations.write().await;
    let before = g.len();
    g.retain(|i| i.token != token);
    g.len() < before
}

/// Returns a single invitation by token (for public /accept or /decline pages)
pub async fn get_invitation_by_token(
    token: &str,
    state: &AppState,
) -> Option<GroupInvitationDto> {
    let inv: Option<GroupInvitation> = {
        let g = state.groups.invitations.read().await;
        g.iter().find(|i| i.token == token).cloned()
    };
    let inv = inv?;
    Some(invitation_to_dto(&inv, state).await)
}

// ── Private ───────────────────────────────────────────────────────────────────

fn parse_expiry(s: Option<&str>) -> Result<chrono::DateTime<Utc>, &'static str> {
    match s {
        Some(ts) => chrono::DateTime::parse_from_rfc3339(ts)
            .map(|t| t.with_timezone(&Utc))
            .map_err(|_| "invalid_date"),
        None => Ok(Utc::now() + Duration::days(7)), // default 7-day expiry
    }
}
