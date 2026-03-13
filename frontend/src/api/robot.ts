import type {
  RobotSummary,
  RobotDetail,
  ApiKeyDto,
  ApiKeyCreatedDto,
  RobotPermissionDto,
  CertificateDto,
  RobotPaginatedResponse,
  RobotListQuery,
  PermissionSubjectType,
} from '../types/robot';

const BASE = 'http://localhost:8080/api/robot';

function authHeaders(token: string) {
  return { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' };
}

async function handleResponse<T>(res: Response): Promise<T> {
  if (!res.ok) {
    const body = await res.json().catch(() => ({}));
    throw new Error((body as { error?: string }).error ?? `HTTP ${res.status}`);
  }
  return res.json();
}

// ── Robots ───────────────────────────────────────────────────────────────────

export async function getRobots(
  token: string,
  query: RobotListQuery = {},
): Promise<RobotPaginatedResponse<RobotSummary>> {
  const q = new URLSearchParams();
  if (query.status) q.set('status', query.status);
  if (query.model) q.set('model', query.model);
  if (query.search) q.set('search', query.search);
  if (query.page) q.set('page', String(query.page));
  if (query.per_page) q.set('per_page', String(query.per_page));
  const res = await fetch(`${BASE}/robots?${q}`, { headers: authHeaders(token) });
  return handleResponse(res);
}

export async function getRobot(token: string, id: string): Promise<{ data: RobotDetail }> {
  const res = await fetch(`${BASE}/robots/${id}`, { headers: authHeaders(token) });
  return handleResponse(res);
}

export async function registerRobot(
  token: string,
  body: {
    serial_number: string;
    name: string;
    model: string;
    firmware_version: string;
    ip_address?: string;
  },
): Promise<{ data: RobotDetail }> {
  const res = await fetch(`${BASE}/robots`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  });
  return handleResponse(res);
}

export async function updateRobot(
  token: string,
  id: string,
  body: { name?: string; model?: string; firmware_version?: string; ip_address?: string },
): Promise<{ data: RobotDetail }> {
  const res = await fetch(`${BASE}/robots/${id}`, {
    method: 'PUT',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  });
  return handleResponse(res);
}

export async function deleteRobot(token: string, id: string): Promise<void> {
  const res = await fetch(`${BASE}/robots/${id}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

// ── Connection ───────────────────────────────────────────────────────────────

export async function connectRobot(token: string, id: string): Promise<{ message: string }> {
  const res = await fetch(`${BASE}/robots/${id}/connect`, {
    method: 'POST',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

export async function disconnectRobot(token: string, id: string): Promise<{ message: string }> {
  const res = await fetch(`${BASE}/robots/${id}/disconnect`, {
    method: 'POST',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

export async function getRobotStatus(
  token: string,
  id: string,
): Promise<{ data: { status: string } }> {
  const res = await fetch(`${BASE}/robots/${id}/status`, { headers: authHeaders(token) });
  return handleResponse(res);
}

// ── API Keys ─────────────────────────────────────────────────────────────────

export async function getApiKeys(
  token: string,
  robotId: string,
): Promise<{ data: ApiKeyDto[] }> {
  const res = await fetch(`${BASE}/robots/${robotId}/keys`, { headers: authHeaders(token) });
  return handleResponse(res);
}

export async function createApiKey(
  token: string,
  robotId: string,
  body: { name: string; expires_at?: string },
): Promise<{ data: ApiKeyCreatedDto }> {
  const res = await fetch(`${BASE}/robots/${robotId}/keys`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  });
  return handleResponse(res);
}

export async function rotateApiKey(
  token: string,
  keyId: string,
): Promise<{ data: ApiKeyCreatedDto }> {
  const res = await fetch(`${BASE}/keys/${keyId}/rotate`, {
    method: 'PUT',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

export async function revokeApiKey(token: string, keyId: string): Promise<void> {
  const res = await fetch(`${BASE}/keys/${keyId}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

// ── Permissions ───────────────────────────────────────────────────────────────

export async function getPermissions(
  token: string,
  robotId: string,
): Promise<{ data: RobotPermissionDto[] }> {
  const res = await fetch(`${BASE}/robots/${robotId}/permissions`, { headers: authHeaders(token) });
  return handleResponse(res);
}

export async function grantPermission(
  token: string,
  robotId: string,
  body: { subject_type: PermissionSubjectType; subject_id: string },
): Promise<{ data: RobotPermissionDto }> {
  const res = await fetch(`${BASE}/robots/${robotId}/permissions`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  });
  return handleResponse(res);
}

export async function revokePermission(token: string, permId: string): Promise<void> {
  const res = await fetch(`${BASE}/permissions/${permId}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

// ── Certificate ───────────────────────────────────────────────────────────────

export async function getCertificate(
  token: string,
  robotId: string,
): Promise<{ data: CertificateDto }> {
  const res = await fetch(`${BASE}/robots/${robotId}/certificate`, { headers: authHeaders(token) });
  return handleResponse(res);
}

export async function renewCertificate(
  token: string,
  robotId: string,
): Promise<{ data: CertificateDto }> {
  const res = await fetch(`${BASE}/robots/${robotId}/certificate/renew`, {
    method: 'POST',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}
