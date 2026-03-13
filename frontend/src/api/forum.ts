import type {
  Category,
  Tag,
  TopicSummary,
  TopicDetail,
  Reply,
  PaginatedResponse,
  TopicsQuery,
} from '../types/forum';

const BASE = 'http://localhost:8080/api/forum';

function authHeaders(token?: string | null) {
  const headers: Record<string, string> = { 'Content-Type': 'application/json' };
  if (token) headers['Authorization'] = `Bearer ${token}`;
  return headers;
}

async function handleResponse<T>(res: Response): Promise<T> {
  if (!res.ok) {
    const body = await res.json().catch(() => ({}));
    throw new Error((body as { error?: string }).error ?? `HTTP ${res.status}`);
  }
  return res.json();
}

// ── Categories ──────────────────────────────────────────────────────────────

export async function getCategories(): Promise<{ data: Category[] }> {
  const res = await fetch(`${BASE}/categories`);
  return handleResponse(res);
}

// ── Topics ──────────────────────────────────────────────────────────────────

export async function getTopics(query: TopicsQuery = {}): Promise<PaginatedResponse<TopicSummary>> {
  const params = new URLSearchParams();
  if (query.category) params.set('category', query.category);
  if (query.tag) params.set('tag', query.tag);
  if (query.search) params.set('search', query.search);
  if (query.sort) params.set('sort', query.sort);
  if (query.page) params.set('page', String(query.page));
  if (query.per_page) params.set('per_page', String(query.per_page));
  const res = await fetch(`${BASE}/topics?${params}`);
  return handleResponse(res);
}

export async function getTopic(id: string): Promise<{ data: TopicDetail }> {
  const res = await fetch(`${BASE}/topics/${id}`);
  return handleResponse(res);
}

export async function createTopic(
  token: string,
  body: { category_id: string; title: string; content: string; tag_ids: string[] },
): Promise<{ data: TopicDetail }> {
  const res = await fetch(`${BASE}/topics`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  });
  return handleResponse(res);
}

export async function deleteTopic(token: string, id: string): Promise<void> {
  const res = await fetch(`${BASE}/topics/${id}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

// ── Replies ─────────────────────────────────────────────────────────────────

export async function getReplies(
  topicId: string,
  page = 1,
  per_page = 20,
): Promise<PaginatedResponse<Reply>> {
  const params = new URLSearchParams({ page: String(page), per_page: String(per_page) });
  const res = await fetch(`${BASE}/topics/${topicId}/replies?${params}`);
  return handleResponse(res);
}

export async function createReply(
  token: string,
  topicId: string,
  body: { content: string; parent_id?: string },
): Promise<{ data: Reply }> {
  const res = await fetch(`${BASE}/topics/${topicId}/replies`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  });
  return handleResponse(res);
}

export async function deleteReply(token: string, id: string): Promise<void> {
  const res = await fetch(`${BASE}/replies/${id}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

export async function markSolution(token: string, replyId: string): Promise<void> {
  const res = await fetch(`${BASE}/replies/${replyId}/solution`, {
    method: 'POST',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

export async function unmarkSolution(token: string, replyId: string): Promise<void> {
  const res = await fetch(`${BASE}/replies/${replyId}/solution`, {
    method: 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

// ── Reactions ───────────────────────────────────────────────────────────────

export async function addTopicReaction(token: string, topicId: string, emoji: string): Promise<void> {
  const res = await fetch(`${BASE}/topics/${topicId}/reactions`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify({ emoji }),
  });
  return handleResponse(res);
}

export async function removeTopicReaction(token: string, topicId: string, emoji: string): Promise<void> {
  const res = await fetch(`${BASE}/topics/${topicId}/reactions/${encodeURIComponent(emoji)}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

export async function addReplyReaction(token: string, replyId: string, emoji: string): Promise<void> {
  const res = await fetch(`${BASE}/replies/${replyId}/reactions`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify({ emoji }),
  });
  return handleResponse(res);
}

export async function removeReplyReaction(token: string, replyId: string, emoji: string): Promise<void> {
  const res = await fetch(`${BASE}/replies/${replyId}/reactions/${encodeURIComponent(emoji)}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

// ── Bookmarks ───────────────────────────────────────────────────────────────

export async function addBookmark(token: string, topicId: string): Promise<void> {
  const res = await fetch(`${BASE}/bookmarks/${topicId}`, {
    method: 'POST',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

export async function removeBookmark(token: string, topicId: string): Promise<void> {
  const res = await fetch(`${BASE}/bookmarks/${topicId}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

// ── Tags ─────────────────────────────────────────────────────────────────────

export async function getTags(q?: string): Promise<{ data: Tag[] }> {
  const params = q ? `?q=${encodeURIComponent(q)}` : '';
  const res = await fetch(`${BASE}/tags${params}`);
  return handleResponse(res);
}

// ── Moderation (moderator/admin only) ───────────────────────────────────────

export async function pinTopic(token: string, id: string, pin: boolean): Promise<void> {
  const res = await fetch(`${BASE}/topics/${id}/pin`, {
    method: pin ? 'POST' : 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

export async function lockTopic(token: string, id: string, lock: boolean): Promise<void> {
  const res = await fetch(`${BASE}/topics/${id}/lock`, {
    method: lock ? 'POST' : 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

export async function submitReport(
  token: string,
  body: { target_type: 'topic' | 'reply'; target_id: string; reason: string; description?: string },
): Promise<void> {
  const res = await fetch(`${BASE}/reports`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  });
  return handleResponse(res);
}
