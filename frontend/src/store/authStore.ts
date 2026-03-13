import { create } from 'zustand';
import type { AuthState, User } from '../types/auth';

interface AuthStore {
  authState: AuthState;
  accessToken: string | null;
  mfaPendingToken: string | null;
  user: User | null;

  setTokens: (params: { accessToken?: string; mfaPendingToken?: string }) => void;
  setUser: (user: User) => void;
  setAuthState: (state: AuthState) => void;
  logout: () => void;
}

export const useAuthStore = create<AuthStore>((set) => ({
  authState: 'unauthenticated',
  accessToken: null,
  mfaPendingToken: null,
  user: null,

  setTokens: ({ accessToken, mfaPendingToken }) =>
    set((s) => ({
      accessToken: accessToken ?? s.accessToken,
      mfaPendingToken: mfaPendingToken ?? s.mfaPendingToken,
    })),

  setUser: (user) => set({ user }),

  setAuthState: (authState) => set({ authState }),

  logout: () =>
    set({ authState: 'unauthenticated', accessToken: null, mfaPendingToken: null, user: null }),
}));
