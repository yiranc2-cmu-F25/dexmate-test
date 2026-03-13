export type NotificationKind =
  | 'forum_reply'
  | 'forum_mention'
  | 'forum_reaction'
  | 'wiki_comment'
  | 'group_invite'
  | 'group_joined'
  | 'robot_alert'
  | 'system';

export interface NotificationItem {
  id: string;
  kind: NotificationKind;
  title: string;
  body: string;
  metadata: Record<string, unknown>;
  read: boolean;
  created_at: string;
}

export interface NotificationPaginatedResponse {
  data: NotificationItem[];
  total: number;
  page: number;
  per_page: number;
}

export interface UnreadCountResponse {
  count: number;
}

export interface MarkAllReadResponse {
  marked: number;
}

export interface NotificationPreference {
  kind: NotificationKind;
  in_app: boolean;
  email: boolean;
  sms: boolean;
}

export interface NotificationListQuery {
  unread_only?: boolean;
  kind?: NotificationKind;
  page?: number;
  per_page?: number;
}

export interface UpdatePreferenceRequest {
  in_app?: boolean;
  email?: boolean;
  sms?: boolean;
}

export interface BulkUpdatePreferencesRequest {
  preferences: { kind: NotificationKind; in_app?: boolean; email?: boolean; sms?: boolean }[];
}
