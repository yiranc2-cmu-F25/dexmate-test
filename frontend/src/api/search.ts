import type { GlobalSearchResults, UserSearchResult } from '../types/search';

const BASE = 'http://localhost:8080/api';

async function handleResponse<T>(res: Response): Promise<T> {
  if (!res.ok) {
    const text = await res.text().catch(() => res.statusText);
    throw new Error(text || res.statusText);
  }
  return res.json();
}

export function globalSearch(q: string): Promise<GlobalSearchResults> {
  return fetch(`${BASE}/search?q=${encodeURIComponent(q)}`).then(handleResponse);
}

export function searchUsers(q: string): Promise<UserSearchResult[]> {
  return fetch(`${BASE}/search/users?q=${encodeURIComponent(q)}`).then(handleResponse);
}
