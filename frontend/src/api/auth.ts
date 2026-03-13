import type { MfaEnrollResponse, User } from '../types/auth';

const BASE = 'http://localhost:8080';

function authHeaders(token: string) {
  return { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' };
}

// ── WorkOS ──────────────────────────────────────────────────────────────────

export async function getWorkosAuthorizeUrl(): Promise<string> {
  const res = await fetch(`${BASE}/api/auth/workos/authorize`);
  const data = await res.json();
  return data.url as string;
}

// ── MFA ─────────────────────────────────────────────────────────────────────

export async function mfaEnroll(accessToken: string): Promise<MfaEnrollResponse> {
  const res = await fetch(`${BASE}/api/auth/mfa/enroll`, {
    method: 'POST',
    headers: authHeaders(accessToken),
  });
  if (!res.ok) throw new Error(await res.text());
  return res.json();
}

export async function mfaEnrollConfirm(accessToken: string, code: string): Promise<void> {
  const res = await fetch(`${BASE}/api/auth/mfa/enroll/confirm`, {
    method: 'POST',
    headers: authHeaders(accessToken),
    body: JSON.stringify({ code }),
  });
  if (!res.ok) throw new Error(await res.text());
}

export async function mfaVerify(mfaPendingToken: string, code: string): Promise<string> {
  const res = await fetch(`${BASE}/api/auth/mfa/verify`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ token: mfaPendingToken, code }),
  });
  if (!res.ok) throw new Error(await res.text());
  const data = await res.json();
  return data.access_token as string;
}

export async function mfaUnenroll(accessToken: string, code: string): Promise<void> {
  const res = await fetch(`${BASE}/api/auth/mfa/unenroll`, {
    method: 'DELETE',
    headers: authHeaders(accessToken),
    body: JSON.stringify({ code }),
  });
  if (!res.ok) throw new Error(await res.text());
}

// ── Me ───────────────────────────────────────────────────────────────────────

export async function getMe(accessToken: string): Promise<User> {
  const res = await fetch(`${BASE}/api/auth/me`, {
    headers: authHeaders(accessToken),
  });
  if (!res.ok) throw new Error(await res.text());
  return res.json();
}
