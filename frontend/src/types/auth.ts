export type AuthState = 'unauthenticated' | 'mfa_pending' | 'authenticated';

export interface User {
  id: string;
  email: string;
  username?: string;
  display_name?: string;
  role: 'admin' | 'moderator' | 'member';
  mfa_enabled: boolean;
  created_at: string;
}

export interface MfaEnrollResponse {
  secret: string;
  qr_code_url: string; // data URI or URL
  totp_uri: string;
}
