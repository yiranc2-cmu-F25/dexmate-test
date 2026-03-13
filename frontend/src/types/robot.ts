export type ConnectionStatus = 'online' | 'offline' | 'error';
export type PermissionSubjectType = 'user' | 'group';

export interface RobotSummary {
  id: string;
  serial_number: string;
  name: string;
  model: string;
  firmware_version: string;
  ip_address: string | null;
  status: ConnectionStatus;
  created_at: string;
  updated_at: string;
}

export interface CertificateDto {
  id: string;
  robot_id: string;
  issued_at: string;
  expires_at: string;
  renewed_at: string | null;
  is_valid: boolean;
  days_until_expiry: number;
}

export interface RobotDetail extends RobotSummary {
  config: Record<string, unknown>;
  certificate: CertificateDto | null;
}

export interface ApiKeyDto {
  id: string;
  robot_id: string;
  name: string;
  key_prefix: string;
  expires_at: string | null;
  last_used_at: string | null;
  is_active: boolean;
  created_at: string;
}

export interface ApiKeyCreatedDto {
  id: string;
  robot_id: string;
  name: string;
  key: string;
  key_prefix: string;
  expires_at: string | null;
  created_at: string;
}

export interface RobotPermissionDto {
  id: string;
  robot_id: string;
  subject_type: PermissionSubjectType;
  subject_id: string;
  granted_by: string;
  created_at: string;
}

export interface RobotPaginatedResponse<T> {
  data: T[];
  total: number;
  page: number;
  per_page: number;
}

export interface RobotListQuery {
  status?: ConnectionStatus;
  model?: string;
  search?: string;
  page?: number;
  per_page?: number;
}
