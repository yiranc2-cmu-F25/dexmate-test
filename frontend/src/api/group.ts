import type {
  GroupSummaryDto,
  GroupDetailDto,
  GroupMemberDto,
  GroupInvitationDto,
  GroupPaginatedResponse,
  GroupListQuery,
  CreateGroupRequest,
  UpdateGroupRequest,
  InviteByUserRequest,
  InviteByEmailRequest,
  UpdateMemberRoleRequest,
} from '../types/group';

const BASE = 'http://localhost:8080/api/groups';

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

// ── Groups ────────────────────────────────────────────────────────────────────

export function getGroups(token: string, query: GroupListQuery = {}): Promise<GroupPaginatedResponse<GroupSummaryDto>> {
  const params = new URLSearchParams();
  if (query.search) params.set('search', query.search);
  if (query.page) params.set('page', String(query.page));
  if (query.per_page) params.set('per_page', String(query.per_page));
  return fetch(`${BASE}/groups?${params}`, { headers: authHeaders(token) }).then(handleResponse);
}

export function getGroup(token: string, id: string): Promise<GroupDetailDto> {
  return fetch(`${BASE}/groups/${id}`, { headers: authHeaders(token) }).then(handleResponse);
}

export function createGroup(token: string, body: CreateGroupRequest): Promise<GroupDetailDto> {
  return fetch(`${BASE}/groups`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}

export function updateGroup(token: string, id: string, body: UpdateGroupRequest): Promise<GroupDetailDto> {
  return fetch(`${BASE}/groups/${id}`, {
    method: 'PUT',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}

export function deleteGroup(token: string, id: string): Promise<void> {
  return fetch(`${BASE}/groups/${id}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  }).then(handleResponse);
}

// ── Members ───────────────────────────────────────────────────────────────────

export function getMembers(token: string, groupId: string): Promise<GroupMemberDto[]> {
  return fetch(`${BASE}/groups/${groupId}/members`, { headers: authHeaders(token) }).then(handleResponse);
}

export function updateMemberRole(token: string, groupId: string, userId: string, body: UpdateMemberRoleRequest): Promise<void> {
  return fetch(`${BASE}/groups/${groupId}/members/${userId}`, {
    method: 'PUT',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}

export function removeMember(token: string, groupId: string, userId: string): Promise<void> {
  return fetch(`${BASE}/groups/${groupId}/members/${userId}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  }).then(handleResponse);
}

// ── Invitations ───────────────────────────────────────────────────────────────

export function getInvitations(token: string, groupId: string): Promise<GroupInvitationDto[]> {
  return fetch(`${BASE}/groups/${groupId}/invitations`, { headers: authHeaders(token) }).then(handleResponse);
}

export function inviteByUser(token: string, groupId: string, body: InviteByUserRequest): Promise<GroupInvitationDto> {
  return fetch(`${BASE}/groups/${groupId}/invite/user`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}

export function inviteByEmail(token: string, groupId: string, body: InviteByEmailRequest): Promise<GroupInvitationDto> {
  return fetch(`${BASE}/groups/${groupId}/invite/email`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}

// ── Token-scoped ──────────────────────────────────────────────────────────────

export function getInvitationByToken(token: string): Promise<GroupInvitationDto> {
  return fetch(`${BASE}/invitations/${token}`).then(handleResponse);
}

export function deleteInvitation(authToken: string, token: string): Promise<void> {
  return fetch(`${BASE}/invitations/${token}`, {
    method: 'DELETE',
    headers: authHeaders(authToken),
  }).then(handleResponse);
}

export function acceptInvitation(token: string): Promise<void> {
  return fetch(`${BASE}/invitations/${token}/accept`, { method: 'POST' }).then(handleResponse);
}

export function declineInvitation(token: string): Promise<void> {
  return fetch(`${BASE}/invitations/${token}/decline`, { method: 'POST' }).then(handleResponse);
}
