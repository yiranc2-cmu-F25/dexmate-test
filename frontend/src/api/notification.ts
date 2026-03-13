import type {
  NotificationItem,
  NotificationPaginatedResponse,
  UnreadCountResponse,
  MarkAllReadResponse,
  NotificationPreference,
  NotificationListQuery,
  UpdatePreferenceRequest,
  BulkUpdatePreferencesRequest,
} from '../types/notification';

const BASE = 'http://localhost:8080/api/notifications';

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

export function getNotifications(
  token: string,
  query: NotificationListQuery = {},
): Promise<NotificationPaginatedResponse> {
  const params = new URLSearchParams();
  if (query.unread_only) params.set('unread_only', 'true');
  if (query.kind) params.set('kind', query.kind);
  if (query.page) params.set('page', String(query.page));
  if (query.per_page) params.set('per_page', String(query.per_page));
  return fetch(`${BASE}/?${params}`, { headers: authHeaders(token) }).then(handleResponse);
}

export function getUnreadCount(token: string): Promise<UnreadCountResponse> {
  return fetch(`${BASE}/unread-count`, { headers: authHeaders(token) }).then(handleResponse);
}

export function markAsRead(token: string, id: string): Promise<NotificationItem> {
  return fetch(`${BASE}/${id}/read`, {
    method: 'PUT',
    headers: authHeaders(token),
  }).then(handleResponse);
}

export function markAllRead(token: string): Promise<MarkAllReadResponse> {
  return fetch(`${BASE}/read-all`, {
    method: 'PUT',
    headers: authHeaders(token),
  }).then(handleResponse);
}

export function deleteNotification(token: string, id: string): Promise<void> {
  return fetch(`${BASE}/${id}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  }).then(handleResponse);
}

export function clearAllNotifications(token: string): Promise<void> {
  return fetch(`${BASE}/`, {
    method: 'DELETE',
    headers: authHeaders(token),
  }).then(handleResponse);
}

export function getPreferences(token: string): Promise<NotificationPreference[]> {
  return fetch(`${BASE}/preferences`, { headers: authHeaders(token) }).then(handleResponse);
}

export function updatePreference(
  token: string,
  kind: string,
  body: UpdatePreferenceRequest,
): Promise<NotificationPreference> {
  return fetch(`${BASE}/preferences/${kind}`, {
    method: 'PUT',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}

export function bulkUpdatePreferences(
  token: string,
  body: BulkUpdatePreferencesRequest,
): Promise<NotificationPreference[]> {
  return fetch(`${BASE}/preferences`, {
    method: 'PUT',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}
