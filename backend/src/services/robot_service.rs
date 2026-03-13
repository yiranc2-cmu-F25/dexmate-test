use std::collections::HashMap;
use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::app_state::AppState;
use crate::models::robot::{
    ApiKeyCreatedDto, ApiKeyDto, CertificateDto, ConnectionStatus, CreateApiKeyRequest,
    GrantPermissionRequest, RegisterRobotRequest, Robot, RobotApiKey, RobotCertificate,
    RobotDetailDto, RobotListQuery, RobotPaginatedResponse, RobotPermission, RobotPermissionDto,
    RobotSummaryDto, UpdateRobotRequest,
};
use crate::models::user::UserRole;

// ── Role helpers ──────────────────────────────────────────────────────────────

pub async fn is_admin(user_id: Uuid, state: &AppState) -> bool {
    let users: HashMap<Uuid, crate::models::user::User> = {
        let g = state.users.read().await;
        g.clone()
    };
    users.get(&user_id).map(|u| u.role == UserRole::Admin).unwrap_or(false)
}

pub async fn is_mod_or_admin(user_id: Uuid, state: &AppState) -> bool {
    let users: HashMap<Uuid, crate::models::user::User> = {
        let g = state.users.read().await;
        g.clone()
    };
    users
        .get(&user_id)
        .map(|u| matches!(u.role, UserRole::Admin | UserRole::Moderator))
        .unwrap_or(false)
}

/// Returns true if `user_id` is admin/mod OR has an explicit permission on this robot
pub async fn can_access_robot(user_id: Uuid, robot_id: Uuid, state: &AppState) -> bool {
    if is_mod_or_admin(user_id, state).await {
        return true;
    }
    let perms: Vec<RobotPermission> = {
        let g = state.robots.permissions.read().await;
        g.clone()
    };
    perms.iter().any(|p| {
        use crate::models::robot::PermissionSubjectType;
        p.robot_id == robot_id
            && matches!(p.subject_type, PermissionSubjectType::User)
            && p.subject_id == user_id
    })
}

// ── Private helpers ───────────────────────────────────────────────────────────

fn generate_api_key() -> String {
    use std::fmt::Write;
    let mut rng_bytes = [0u8; 24];
    for (i, b) in rng_bytes.iter_mut().enumerate() {
        *b = ((Utc::now().timestamp_nanos_opt().unwrap_or(0) as usize + i * 37 + i * i) % 256) as u8;
    }
    let mut hex = String::with_capacity(48);
    for b in &rng_bytes {
        write!(hex, "{:02x}", b).ok();
    }
    format!("dxr_{}", hex)
}

fn cert_to_dto(c: &RobotCertificate) -> CertificateDto {
    let days = (c.expires_at - Utc::now()).num_days();
    CertificateDto {
        id:         c.id.to_string(),
        robot_id:   c.robot_id.to_string(),
        issued_at:  c.issued_at.to_rfc3339(),
        expires_at: c.expires_at.to_rfc3339(),
        renewed_at: c.renewed_at.map(|t| t.to_rfc3339()),
        is_valid:   c.is_valid,
        days_until_expiry: days,
    }
}

fn robot_to_summary(r: &Robot) -> RobotSummaryDto {
    RobotSummaryDto {
        id:               r.id.to_string(),
        serial_number:    r.serial_number.clone(),
        name:             r.name.clone(),
        model:            r.model.clone(),
        firmware_version: r.firmware_version.clone(),
        ip_address:       r.ip_address.clone(),
        status:           r.status.clone(),
        created_at:       r.created_at.to_rfc3339(),
        updated_at:       r.updated_at.to_rfc3339(),
    }
}

async fn robot_to_detail(r: &Robot, state: &AppState) -> RobotDetailDto {
    let certs: Vec<RobotCertificate> = {
        let g = state.robots.certificates.read().await;
        g.clone()
    };
    let cert = certs.iter().find(|c| c.robot_id == r.id).map(cert_to_dto);

    RobotDetailDto {
        id:               r.id.to_string(),
        serial_number:    r.serial_number.clone(),
        name:             r.name.clone(),
        model:            r.model.clone(),
        firmware_version: r.firmware_version.clone(),
        ip_address:       r.ip_address.clone(),
        status:           r.status.clone(),
        config:           r.config.clone(),
        certificate:      cert,
        created_at:       r.created_at.to_rfc3339(),
        updated_at:       r.updated_at.to_rfc3339(),
    }
}

fn key_to_dto(k: &RobotApiKey) -> ApiKeyDto {
    ApiKeyDto {
        id:          k.id.to_string(),
        robot_id:    k.robot_id.to_string(),
        name:        k.name.clone(),
        key_prefix:  k.key_prefix.clone(),
        expires_at:  k.expires_at.map(|t| t.to_rfc3339()),
        last_used_at: k.last_used_at.map(|t| t.to_rfc3339()),
        is_active:   k.is_active,
        created_at:  k.created_at.to_rfc3339(),
    }
}

fn key_to_created_dto(k: &RobotApiKey) -> ApiKeyCreatedDto {
    ApiKeyCreatedDto {
        id:         k.id.to_string(),
        robot_id:   k.robot_id.to_string(),
        name:       k.name.clone(),
        key:        k.key.clone(),
        key_prefix: k.key_prefix.clone(),
        expires_at: k.expires_at.map(|t| t.to_rfc3339()),
        created_at: k.created_at.to_rfc3339(),
    }
}

fn perm_to_dto(p: &RobotPermission) -> RobotPermissionDto {
    RobotPermissionDto {
        id:           p.id.to_string(),
        robot_id:     p.robot_id.to_string(),
        subject_type: p.subject_type.clone(),
        subject_id:   p.subject_id.to_string(),
        granted_by:   p.granted_by.to_string(),
        created_at:   p.created_at.to_rfc3339(),
    }
}

// ── Robot CRUD ────────────────────────────────────────────────────────────────

pub async fn list_robots(
    query: RobotListQuery,
    state: &AppState,
) -> RobotPaginatedResponse<RobotSummaryDto> {
    let robots: HashMap<Uuid, Robot> = {
        let g = state.robots.robots.read().await;
        g.clone()
    };

    let search_lower = query.search.as_deref().map(|s| s.to_lowercase());

    let mut filtered: Vec<&Robot> = robots
        .values()
        .filter(|r| {
            if let Some(ref s) = search_lower {
                let name_match = r.name.to_lowercase().contains(s.as_str());
                let serial_match = r.serial_number.to_lowercase().contains(s.as_str());
                if !name_match && !serial_match {
                    return false;
                }
            }
            if let Some(ref model) = query.model {
                if &r.model != model {
                    return false;
                }
            }
            if let Some(ref status) = query.status {
                let expected = match status.as_str() {
                    "online"  => ConnectionStatus::Online,
                    "error"   => ConnectionStatus::Error,
                    _         => ConnectionStatus::Offline,
                };
                if r.status != expected {
                    return false;
                }
            }
            true
        })
        .collect();

    filtered.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    let total = filtered.len();
    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).max(1);
    let offset = (page - 1) * per_page;

    let data = filtered
        .into_iter()
        .skip(offset)
        .take(per_page)
        .map(robot_to_summary)
        .collect();

    RobotPaginatedResponse { data, total, page, per_page }
}

pub async fn get_robot(id: Uuid, state: &AppState) -> Option<RobotDetailDto> {
    let robot: Option<Robot> = {
        let g = state.robots.robots.read().await;
        g.get(&id).cloned()
    };
    let robot = robot?;
    Some(robot_to_detail(&robot, state).await)
}

pub async fn register_robot(
    req: RegisterRobotRequest,
    state: &AppState,
) -> Result<RobotDetailDto, &'static str> {
    // enforce unique serial number
    {
        let g = state.robots.robots.read().await;
        if g.values().any(|r| r.serial_number == req.serial_number) {
            return Err("serial_exists");
        }
    }

    let now = Utc::now();
    let id = Uuid::new_v4();

    let robot = Robot {
        id,
        serial_number:    req.serial_number,
        name:             req.name,
        model:            req.model,
        firmware_version: req.firmware_version,
        ip_address:       req.ip_address,
        status:           ConnectionStatus::Offline,
        config:           req.config.unwrap_or(serde_json::json!({})),
        created_at:       now,
        updated_at:       now,
    };

    {
        let mut g = state.robots.robots.write().await;
        g.insert(id, robot.clone());
    }

    // Auto-issue a 1-year certificate
    let cert = RobotCertificate {
        id:         Uuid::new_v4(),
        robot_id:   id,
        issued_at:  now,
        expires_at: now + Duration::days(365),
        renewed_at: None,
        is_valid:   true,
    };
    {
        let mut g = state.robots.certificates.write().await;
        g.push(cert);
    }

    Ok(robot_to_detail(&robot, state).await)
}

pub async fn update_robot(
    id: Uuid,
    req: UpdateRobotRequest,
    state: &AppState,
) -> Option<RobotDetailDto> {
    {
        let mut g = state.robots.robots.write().await;
        let robot = g.get_mut(&id)?;
        if let Some(v) = req.name             { robot.name = v; }
        if let Some(v) = req.model            { robot.model = v; }
        if let Some(v) = req.firmware_version { robot.firmware_version = v; }
        if let Some(v) = req.ip_address       { robot.ip_address = Some(v); }
        if let Some(v) = req.config           { robot.config = v; }
        robot.updated_at = Utc::now();
    }
    get_robot(id, state).await
}

pub async fn delete_robot(id: Uuid, state: &AppState) -> bool {
    let removed = {
        let mut g = state.robots.robots.write().await;
        g.remove(&id).is_some()
    };
    if removed {
        // cascade: remove keys, permissions, certificate
        { let mut g = state.robots.api_keys.write().await;     g.retain(|k| k.robot_id != id); }
        { let mut g = state.robots.permissions.write().await;  g.retain(|p| p.robot_id != id); }
        { let mut g = state.robots.certificates.write().await; g.retain(|c| c.robot_id != id); }
    }
    removed
}

// ── Connection management ─────────────────────────────────────────────────────

pub async fn connect_robot(id: Uuid, state: &AppState) -> Option<RobotDetailDto> {
    {
        let mut g = state.robots.robots.write().await;
        let robot = g.get_mut(&id)?;
        robot.status = ConnectionStatus::Online;
        robot.updated_at = Utc::now();
    }
    get_robot(id, state).await
}

pub async fn disconnect_robot(id: Uuid, state: &AppState) -> Option<RobotDetailDto> {
    {
        let mut g = state.robots.robots.write().await;
        let robot = g.get_mut(&id)?;
        robot.status = ConnectionStatus::Offline;
        robot.updated_at = Utc::now();
    }
    get_robot(id, state).await
}

pub async fn get_status(id: Uuid, state: &AppState) -> Option<ConnectionStatus> {
    let g = state.robots.robots.read().await;
    g.get(&id).map(|r| r.status.clone())
}

// ── API Key management ────────────────────────────────────────────────────────

pub async fn list_keys(robot_id: Uuid, state: &AppState) -> Vec<ApiKeyDto> {
    let g = state.robots.api_keys.read().await;
    let mut keys: Vec<ApiKeyDto> = g
        .iter()
        .filter(|k| k.robot_id == robot_id)
        .map(key_to_dto)
        .collect();
    keys.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    keys
}

pub async fn create_key(
    robot_id: Uuid,
    req: CreateApiKeyRequest,
    state: &AppState,
) -> Result<ApiKeyCreatedDto, &'static str> {
    // verify robot exists
    {
        let g = state.robots.robots.read().await;
        if !g.contains_key(&robot_id) {
            return Err("not_found");
        }
    }

    let expires_at = if let Some(ref ts) = req.expires_at {
        Some(chrono::DateTime::parse_from_rfc3339(ts)
            .map_err(|_| "invalid_date")?
            .with_timezone(&Utc))
    } else {
        None
    };

    let key = generate_api_key();
    let key_prefix = key[..8].to_string();
    let now = Utc::now();

    let api_key = RobotApiKey {
        id:          Uuid::new_v4(),
        robot_id,
        name:        req.name,
        key:         key,
        key_prefix,
        expires_at,
        last_used_at: None,
        is_active:   true,
        created_at:  now,
    };

    let dto = key_to_created_dto(&api_key);
    {
        let mut g = state.robots.api_keys.write().await;
        g.push(api_key);
    }
    Ok(dto)
}

pub async fn rotate_key(key_id: Uuid, state: &AppState) -> Option<ApiKeyCreatedDto> {
    let new_key = generate_api_key();
    let new_prefix = new_key[..8].to_string();

    let mut g = state.robots.api_keys.write().await;
    let existing = g.iter_mut().find(|k| k.id == key_id)?;

    existing.key          = new_key;
    existing.key_prefix   = new_prefix;
    existing.is_active    = true;
    existing.last_used_at = None;

    Some(key_to_created_dto(existing))
}

pub async fn revoke_key(key_id: Uuid, state: &AppState) -> bool {
    let mut g = state.robots.api_keys.write().await;
    if let Some(k) = g.iter_mut().find(|k| k.id == key_id) {
        k.is_active = false;
        true
    } else {
        false
    }
}

// ── Permission management ─────────────────────────────────────────────────────

pub async fn list_permissions(robot_id: Uuid, state: &AppState) -> Vec<RobotPermissionDto> {
    let g = state.robots.permissions.read().await;
    let mut perms: Vec<RobotPermissionDto> = g
        .iter()
        .filter(|p| p.robot_id == robot_id)
        .map(perm_to_dto)
        .collect();
    perms.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    perms
}

pub async fn grant_permission(
    robot_id: Uuid,
    req: GrantPermissionRequest,
    granted_by: Uuid,
    state: &AppState,
) -> Result<RobotPermissionDto, &'static str> {
    // verify robot exists
    {
        let g = state.robots.robots.read().await;
        if !g.contains_key(&robot_id) {
            return Err("not_found");
        }
    }
    // prevent duplicate grants
    {
        let g = state.robots.permissions.read().await;
        let dup = g.iter().any(|p| {
            p.robot_id == robot_id
                && p.subject_type == req.subject_type
                && p.subject_id == req.subject_id
        });
        if dup {
            return Err("already_granted");
        }
    }

    let perm = RobotPermission {
        id:           Uuid::new_v4(),
        robot_id,
        subject_type: req.subject_type,
        subject_id:   req.subject_id,
        granted_by,
        created_at:   Utc::now(),
    };
    let dto = perm_to_dto(&perm);
    {
        let mut g = state.robots.permissions.write().await;
        g.push(perm);
    }
    Ok(dto)
}

pub async fn revoke_permission(perm_id: Uuid, state: &AppState) -> bool {
    let mut g = state.robots.permissions.write().await;
    let before = g.len();
    g.retain(|p| p.id != perm_id);
    g.len() < before
}

// ── Certificate management ────────────────────────────────────────────────────

pub async fn get_certificate(robot_id: Uuid, state: &AppState) -> Option<CertificateDto> {
    let g = state.robots.certificates.read().await;
    g.iter().find(|c| c.robot_id == robot_id).map(cert_to_dto)
}

pub async fn renew_certificate(robot_id: Uuid, state: &AppState) -> Option<CertificateDto> {
    let now = Utc::now();
    let mut g = state.robots.certificates.write().await;
    let cert = g.iter_mut().find(|c| c.robot_id == robot_id)?;
    cert.issued_at  = now;
    cert.expires_at = now + Duration::days(365);
    cert.renewed_at = Some(now);
    cert.is_valid   = true;
    Some(cert_to_dto(cert))
}
