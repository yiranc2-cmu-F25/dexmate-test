export type GroupRole = 'admin' | 'member';

export type InvitationStatus = 'pending' | 'accepted' | 'declined' | 'expired';

export interface GroupMemberDto {
  id: string;
  group_id: string;
  user_id: string;
  name: string;
  email: string;
  avatar_url?: string;
  role: GroupRole;
  joined_at: string;
}

export interface GroupSummaryDto {
  id: string;
  name: string;
  slug: string;
  description?: string;
  member_count: number;
  created_at: string;
  updated_at: string;
}

export interface GroupDetailDto {
  id: string;
  name: string;
  slug: string;
  description?: string;
  metadata: Record<string, unknown>;
  member_count: number;
  members: GroupMemberDto[];
  created_at: string;
  updated_at: string;
}

export interface GroupInvitationDto {
  id: string;
  group_id: string;
  group_name: string;
  token: string;
  invitee_user_id?: string;
  invitee_email?: string;
  invited_by: string;
  role: GroupRole;
  status: InvitationStatus;
  expires_at: string;
  accepted_at?: string;
  declined_at?: string;
  created_at: string;
}

export interface GroupPaginatedResponse<T> {
  data: T[];
  total: number;
  page: number;
  per_page: number;
}

export interface GroupListQuery {
  search?: string;
  page?: number;
  per_page?: number;
}

export interface CreateGroupRequest {
  name: string;
  description?: string;
  metadata?: Record<string, unknown>;
}

export interface UpdateGroupRequest {
  name?: string;
  description?: string;
  metadata?: Record<string, unknown>;
}

export interface InviteByUserRequest {
  user_id: string;
  role?: GroupRole;
  expires_at?: string;
}

export interface InviteByEmailRequest {
  email: string;
  role?: GroupRole;
  expires_at?: string;
}

export interface UpdateMemberRoleRequest {
  role: GroupRole;
}
