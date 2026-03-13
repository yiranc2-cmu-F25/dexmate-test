import type {
  OnboardingSplashContent,
  OnboardingProgress,
  AdminPhase,
  AdminTask,
  CreatePhaseRequest,
  UpdatePhaseRequest,
  CreateTaskRequest,
  UpdateTaskRequest,
} from '../types/onboarding';

const BASE = 'http://localhost:8080/api/onboarding';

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

// ── User endpoints ────────────────────────────────────────────────────────────

export function getSplash(): Promise<OnboardingSplashContent> {
  return fetch(`${BASE}/splash`).then(handleResponse);
}

export function getProgress(token: string): Promise<OnboardingProgress> {
  return fetch(`${BASE}/progress`, { headers: authHeaders(token) }).then(handleResponse);
}

export function startOnboarding(token: string): Promise<OnboardingProgress> {
  return fetch(`${BASE}/start`, {
    method: 'POST',
    headers: authHeaders(token),
  }).then(handleResponse);
}

export function skipOnboarding(token: string): Promise<void> {
  return fetch(`${BASE}/skip`, {
    method: 'POST',
    headers: authHeaders(token),
  }).then(handleResponse);
}

export function completeTask(token: string, taskId: string): Promise<OnboardingProgress> {
  return fetch(`${BASE}/tasks/${taskId}/complete`, {
    method: 'POST',
    headers: authHeaders(token),
  }).then(handleResponse);
}

export function skipTask(token: string, taskId: string): Promise<OnboardingProgress> {
  return fetch(`${BASE}/tasks/${taskId}/skip`, {
    method: 'POST',
    headers: authHeaders(token),
  }).then(handleResponse);
}

// ── Admin endpoints ───────────────────────────────────────────────────────────

export function adminGetPhases(token: string): Promise<AdminPhase[]> {
  return fetch(`${BASE}/admin/phases`, { headers: authHeaders(token) }).then(handleResponse);
}

export function adminCreatePhase(token: string, body: CreatePhaseRequest): Promise<AdminPhase> {
  return fetch(`${BASE}/admin/phases`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}

export function adminUpdatePhase(token: string, phaseId: string, body: UpdatePhaseRequest): Promise<AdminPhase> {
  return fetch(`${BASE}/admin/phases/${phaseId}`, {
    method: 'PUT',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}

export function adminDeletePhase(token: string, phaseId: string): Promise<void> {
  return fetch(`${BASE}/admin/phases/${phaseId}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  }).then(handleResponse);
}

export function adminGetTasks(token: string, phaseId: string): Promise<AdminTask[]> {
  return fetch(`${BASE}/admin/phases/${phaseId}/tasks`, { headers: authHeaders(token) }).then(handleResponse);
}

export function adminCreateTask(token: string, phaseId: string, body: CreateTaskRequest): Promise<AdminTask> {
  return fetch(`${BASE}/admin/phases/${phaseId}/tasks`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}

export function adminUpdateTask(token: string, taskId: string, body: UpdateTaskRequest): Promise<AdminTask> {
  return fetch(`${BASE}/admin/tasks/${taskId}`, {
    method: 'PUT',
    headers: authHeaders(token),
    body: JSON.stringify(body),
  }).then(handleResponse);
}

export function adminDeleteTask(token: string, taskId: string): Promise<void> {
  return fetch(`${BASE}/admin/tasks/${taskId}`, {
    method: 'DELETE',
    headers: authHeaders(token),
  }).then(handleResponse);
}
