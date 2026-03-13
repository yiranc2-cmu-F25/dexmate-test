import { useEffect, useRef } from 'react';
import { getMe } from '../api/auth';
import { useAuthStore } from '../store/authStore';

/**
 * Reads ?access_token= or ?mfa_token= from the URL after WorkOS callback
 * and updates the auth store accordingly.
 */
export function CallbackHandler() {
  const { setTokens, setUser, setAuthState } = useAuthStore();
  const processed = useRef(false);

  useEffect(() => {
    if (processed.current) return;
    processed.current = true;

    const params = new URLSearchParams(window.location.search);
    const accessToken = params.get('access_token');
    const mfaToken = params.get('mfa_token');

    // Clean URL
    window.history.replaceState({}, '', window.location.pathname);

    if (accessToken) {
      setTokens({ accessToken });
      getMe(accessToken)
        .then((user) => {
          setUser(user);
          setAuthState('authenticated');
        })
        .catch(() => setAuthState('unauthenticated'));
    } else if (mfaToken) {
      setTokens({ mfaPendingToken: mfaToken });
      setAuthState('mfa_pending');
    }
  }, [setTokens, setUser, setAuthState]);

  return (
    <div className="min-h-screen flex items-center justify-center bg-gray-50">
      <div className="flex flex-col items-center gap-3 text-gray-500">
        <span className="animate-spin w-8 h-8 border-2 border-indigo-500 border-t-transparent rounded-full" />
        <p className="text-sm">Signing in...</p>
      </div>
    </div>
  );
}
