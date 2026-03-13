import type {
  PackageSummary,
  PackageDetail,
  PackageVersion,
  Review,
  DownloadInfo,
  SoftwarePaginatedResponse,
  PackageListQuery,
} from '../types/software';

const BASE = 'http://localhost:8080/api/software';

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

// ── Packages ─────────────────────────────────────────────────────────────────

export async function getPackages(
  query: PackageListQuery = {},
): Promise<SoftwarePaginatedResponse<PackageSummary>> {
  const q = new URLSearchParams();
  if (query.search) q.set('search', query.search);
  if (query.category) q.set('category', query.category);
  if (query.featured !== undefined) q.set('featured', String(query.featured));
  if (query.sort) q.set('sort', query.sort);
  if (query.page) q.set('page', String(query.page));
  if (query.per_page) q.set('per_page', String(query.per_page));
  const res = await fetch(`${BASE}/packages?${q}`);
  return handleResponse(res);
}

export async function getFeaturedPackages(): Promise<{ data: PackageSummary[] }> {
  const res = await fetch(`${BASE}/packages/featured`);
  return handleResponse(res);
}

export async function getPackageBySlug(slug: string): Promise<{ data: PackageDetail }> {
  const res = await fetch(`${BASE}/packages/slug/${slug}`);
  return handleResponse(res);
}

export async function getPackage(id: string): Promise<{ data: PackageDetail }> {
  const res = await fetch(`${BASE}/packages/${id}`);
  return handleResponse(res);
}

export async function featurePackage(token: string, id: string, feature: boolean): Promise<void> {
  const res = await fetch(`${BASE}/packages/${id}/feature`, {
    method: feature ? 'POST' : 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

export async function deletePackage(token: string, id: string): Promise<void> {
  const res = await fetch(`${BASE}/packages/${id}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}

// ── Versions ─────────────────────────────────────────────────────────────────

export async function getVersions(packageId: string): Promise<{ data: PackageVersion[] }> {
  const res = await fetch(`${BASE}/packages/${packageId}/versions`);
  return handleResponse(res);
}

export async function triggerDownload(
  packageId: string,
  version: string,
  platform: string,
): Promise<{ data: DownloadInfo }> {
  const res = await fetch(
    `${BASE}/packages/${packageId}/versions/${version}/download/${platform}`,
    { method: 'POST' },
  );
  return handleResponse(res);
}

// ── Reviews ──────────────────────────────────────────────────────────────────

export async function getReviews(
  packageId: string,
  params?: { page?: number; per_page?: number; sort?: string },
): Promise<SoftwarePaginatedResponse<Review>> {
  const q = new URLSearchParams();
  if (params?.page) q.set('page', String(params.page));
  if (params?.per_page) q.set('per_page', String(params.per_page));
  if (params?.sort) q.set('sort', params.sort);
  const res = await fetch(`${BASE}/packages/${packageId}/reviews?${q}`);
  return handleResponse(res);
}

export async function createReview(
  token: string,
  packageId: string,
  body: { rating: number; title: string; body: string },
): Promise<{ data: Review }> {
  const res = await fetch(`${BASE}/packages/${packageId}/reviews`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  });
  return handleResponse(res);
}

export async function updateReview(
  token: string,
  reviewId: string,
  body: { rating?: number; title?: string; body?: string },
): Promise<{ data: Review }> {
  const res = await fetch(`${BASE}/reviews/${reviewId}`, {
    method: 'PUT',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  });
  return handleResponse(res);
}

export async function deleteReview(token: string, reviewId: string): Promise<void> {
  const res = await fetch(`${BASE}/reviews/${reviewId}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  });
  return handleResponse(res);
}
