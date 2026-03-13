export type UserRole = 'admin' | 'moderator' | 'member';
export type UserStatus = 'active' | 'suspended' | 'banned';
export type ReportStatus = 'pending' | 'resolved' | 'dismissed';

export interface AdminUserSummary {
  id: string;
  username?: string;
  display_name?: string;
  email: string;
  role: UserRole;
  status: UserStatus;
  created_at: string;
  topic_count: number;
  reply_count: number;
  report_count: number;
  warning_count: number;
}

export interface AdminUserDetail extends AdminUserSummary {
  mfa_enabled: boolean;
  bio?: string;
}

export interface AuditLogEntry {
  id: string;
  action: string;
  resource_type: string;
  resource_id?: string;
  actor_id: string;
  actor_name: string;
  metadata: Record<string, unknown>;
  created_at: string;
}

export interface ModerationReport {
  id: string;
  resource_type: string;
  resource_id: string;
  content_preview: string;
  reason: string;
  description?: string;
  reporter_id: string;
  reporter_name: string;
  status: ReportStatus;
  resolved_by?: string;
  resolved_at?: string;
  created_at: string;
}

export interface CommunityRule {
  id: string;
  title: string;
  description: string;
  order: number;
  created_at: string;
  updated_at: string;
}

export interface SystemSetting {
  key: string;
  value: string;
  description?: string;
  updated_at: string;
}

// ── Paginated wrappers ────────────────────────────────────────────────────────

export interface AdminPaginatedResponse<T> {
  data: T[];
  total: number;
  page: number;
  per_page: number;
}

// ── Query params ──────────────────────────────────────────────────────────────

export interface AdminUserListQuery {
  search?: string;
  role?: UserRole;
  status?: UserStatus;
  page?: number;
  per_page?: number;
}

export interface AuditLogQuery {
  action?: string;
  resource_type?: string;
  actor_id?: string;
  page?: number;
  per_page?: number;
}

export interface ModerationQueueQuery {
  status?: ReportStatus;
  page?: number;
  per_page?: number;
}

// ── Request bodies ────────────────────────────────────────────────────────────

export interface BulkModerationRequest {
  ids: string[];
  action: 'resolve' | 'dismiss';
}

export interface CreateRuleRequest {
  title: string;
  description: string;
  order?: number;
}

export interface UpdateRuleRequest {
  title?: string;
  description?: string;
  order?: number;
}

export interface UpdateSettingRequest {
  value: string;
}

export interface BulkUpdateSettingsRequest {
  settings: { key: string; value: string }[];
}
