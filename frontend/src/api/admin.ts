import type {
  AdminUserSummary,
  AdminUserDetail,
  AuditLogEntry,
  ModerationReport,
  CommunityRule,
  SystemSetting,
  AdminPaginatedResponse,
  AdminUserListQuery,
  AuditLogQuery,
  ModerationQueueQuery,
  BulkModerationRequest,
  CreateRuleRequest,
  UpdateRuleRequest,
  UpdateSettingRequest,
  BulkUpdateSettingsRequest,
  UserRole,
  UserStatus,
} from '../types/admin';

const BASE = 'http://localhost:8080/api/admin';

function authHeaders(token: string) {
  return { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' };
}

async function handleResponse<T>(res: Response): Promise<T> {
  if (!res.ok) {
    const text = await res.text().catch(() => res.statusText);
    throw new Error(text || res.statusText);
  }
  return res.json();
}

// ── Users ─────────────────────────────────────────────────────────────────────

export function getAdminUsers(token: string, query: AdminUserListQuery = {}): Promise<AdminPaginatedResponse<AdminUserSummary>> {
  const p = new URLSearchParams();
  if (query.search) p.set('search', query.search);
  if (query.role) p.set('role', query.role);
  if (query.status) p.set('status', query.status);
  if (query.page) p.set('page', String(query.page));
  if (query.per_page) p.set('per_page', String(query.per_page));
  return fetch(`${BASE}/users?${p}`, { headers: authHeaders(token) }).then(handleResponse);
}

export function getAdminUser(token: string, id: string): Promise<AdminUserDetail> {
  return fetch(`${BASE}/users/${id}`, { headers: authHeaders(token) }).then(handleResponse);
}

export function updateUserRole(token: string, id: string, role: UserRole): Promise<AdminUserDetail> {
  return fetch(`${BASE}/users/${id}/role`, {
    method: 'PUT',
    headers: authHeaders(token),
    body: JSON.stringify({ role }),
  }).then(handleResponse);
}

export function updateUserStatus(token: string, id: string, status: UserStatus): Promise<AdminUserDetail> {
  return fetch(`${BASE}/users/${id}/status`, {
    method: 'PUT',
    headers: authHeaders(token),
    body: JSON.stringify({ status }),
  }).then(handleResponse);
}

// ── Audit Log ─────────────────────────────────────────────────────────────────

export function getAuditLog(token: string, query: AuditLogQuery = {}): Promise<AdminPaginatedResponse<AuditLogEntry>> {
  const p = new URLSearchParams();
  if (query.action) p.set('action', query.action);
  if (query.resource_type) p.set('resource_type', query.resource_type);
  if (query.actor_id) p.set('actor_id', query.actor_id);
  if (query.page) p.set('page', String(query.page));
  if (query.per_page) p.set('per_page', String(query.per_page));
  return fetch(`${BASE}/audit-log?${p}`, { headers: authHeaders(token) }).then(handleResponse);
}

// ── Moderation ────────────────────────────────────────────────────────────────

export function getModerationQueue(token: string, query: ModerationQueueQuery = {}): Promise<AdminPaginatedResponse<ModerationReport>> {
  const p = new URLSearchParams();
  if (query.status) p.set('status', query.status);
  if (query.page) p.set('page', String(query.page));
  if (query.per_page) p.set('per_page', String(query.per_page));
  return fetch(`${BASE}/moderation/queue?${p}`, { headers: authHeaders(token) }).then(handleResponse);
}

export function resolveReport(token: string, id: string): Promise<ModerationReport> {
  return fetch(`${BASE}/moderation/${id}/resolve`, {
    method: 'PUT',
    headers: authHeaders(token),
  }).then(handleResponse);
}

export function dismissReport(token: string, id: string): Promise<ModerationReport> {
  return fetch(`${BASE}/moderation/${id}/dismiss`, {
    method: 'PUT',
    headers: authHeaders(token),
  }).then(handleResponse);
}

export function bulkModerate(token: string, body: BulkModerationRequest): Promise<void> {
  return fetch(`${BASE}/moderation/bulk`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}

// ── Community Rules ───────────────────────────────────────────────────────────

export function getRules(token: string): Promise<CommunityRule[]> {
  return fetch(`${BASE}/rules`, { headers: authHeaders(token) }).then(handleResponse);
}

export function createRule(token: string, body: CreateRuleRequest): Promise<CommunityRule> {
  return fetch(`${BASE}/rules`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}

export function updateRule(token: string, id: string, body: UpdateRuleRequest): Promise<CommunityRule> {
  return fetch(`${BASE}/rules/${id}`, {
    method: 'PUT',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}

export function deleteRule(token: string, id: string): Promise<void> {
  return fetch(`${BASE}/rules/${id}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  }).then(handleResponse);
}

// ── System Settings ───────────────────────────────────────────────────────────

export function getSettings(token: string): Promise<SystemSetting[]> {
  return fetch(`${BASE}/settings`, { headers: authHeaders(token) }).then(handleResponse);
}

export function updateSetting(token: string, key: string, body: UpdateSettingRequest): Promise<SystemSetting> {
  return fetch(`${BASE}/settings/${key}`, {
    method: 'PUT',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}

export function bulkUpdateSettings(token: string, body: BulkUpdateSettingsRequest): Promise<SystemSetting[]> {
  return fetch(`${BASE}/settings`, {
    method: 'PUT',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}
