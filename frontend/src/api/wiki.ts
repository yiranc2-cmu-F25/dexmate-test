import type {
  WikiPageSummary,
  WikiPageDetail,
  WikiVersion,
  WikiTreeNode,
  WikiPaginatedResponse,
} from '../types/wiki';

const BASE = 'http://localhost:8080/api/wiki';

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

// ── Pages ────────────────────────────────────────────────────────────────────

export async function getPages(params?: {
  parent_id?: string;
  status?: 'draft' | 'published';
  page?: number;
  per_page?: number;
}): Promise<WikiPaginatedResponse<WikiPageSummary>> {
  const q = new URLSearchParams();
  if (params?.parent_id) q.set('parent_id', params.parent_id);
  if (params?.status) q.set('status', params.status);
  if (params?.page) q.set('page', String(params.page));
  if (params?.per_page) q.set('per_page', String(params.per_page));
  const res = await fetch(`${BASE}/pages?${q}`);
  return handleResponse(res);
}

export async function getTree(): Promise<{ data: WikiTreeNode[] }> {
  const res = await fetch(`${BASE}/pages/tree`);
  return handleResponse(res);
}

export async function searchPages(
  q: string,
  page = 1,
): Promise<WikiPaginatedResponse<WikiPageSummary>> {
  const params = new URLSearchParams({ q, page: String(page) });
  const res = await fetch(`${BASE}/pages/search?${params}`);
  return handleResponse(res);
}

export async function getPageBySlug(slug: string): Promise<{ data: WikiPageDetail }> {
  const res = await fetch(`${BASE}/pages/slug/${slug}`);
  return handleResponse(res);
}

export async function getPage(id: string): Promise<{ data: WikiPageDetail }> {
  const res = await fetch(`${BASE}/pages/${id}`);
  return handleResponse(res);
}

export async function createPage(
  token: string,
  body: { parent_id?: string; title: string; slug?: string; content: string; change_summary?: string },
): Promise<{ data: WikiPageDetail }> {
  const res = await fetch(`${BASE}/pages`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  });
  return handleResponse(res);
}

export async function updatePage(
  token: string,
  id: string,
  body: { title?: string; content?: string; change_summary: string },
): Promise<{ data: WikiPageDetail }> {
  const res = await fetch(`${BASE}/pages/${id}`, {
    method: 'PUT',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  });
  return handleResponse(res);
}

export async function deletePage(token: string, id: string): Promise<void> {
  const res = await fetch(`${BASE}/pages/${id}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

export async function publishPage(token: string, id: string): Promise<void> {
  const res = await fetch(`${BASE}/pages/${id}/publish`, {
    method: 'POST',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

export async function unpublishPage(token: string, id: string): Promise<void> {
  const res = await fetch(`${BASE}/pages/${id}/unpublish`, {
    method: 'POST',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

export async function getChildren(id: string): Promise<{ data: WikiPageSummary[] }> {
  const res = await fetch(`${BASE}/pages/${id}/children`);
  return handleResponse(res);
}

// ── Versions ─────────────────────────────────────────────────────────────────

export async function getVersions(id: string): Promise<{ data: WikiVersion[] }> {
  const res = await fetch(`${BASE}/pages/${id}/versions`);
  return handleResponse(res);
}

export async function getVersion(id: string, versionNum: number): Promise<{ data: WikiVersion }> {
  const res = await fetch(`${BASE}/pages/${id}/versions/${versionNum}`);
  return handleResponse(res);
}
