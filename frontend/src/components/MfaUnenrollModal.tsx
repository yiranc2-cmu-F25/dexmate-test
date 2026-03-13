import { useState } from 'react';
import { mfaUnenroll, getMe } from '../api/auth';
import { useAuthStore } from '../store/authStore';

interface Props {
  onClose: () => void;
}

export function MfaUnenrollModal({ onClose }: Props) {
  const { accessToken, setUser } = useAuthStore();
  const [code, setCode] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function handleUnenroll(e: React.FormEvent) {
    e.preventDefault();
    if (!accessToken || code.length !== 6) return;
    setLoading(true);
    setError(null);
    try {
      await mfaUnenroll(accessToken, code);
      const user = await getMe(accessToken);
      setUser(user);
      onClose();
    } catch {
      setError('Invalid code or failed to disable MFA. Please try again.');
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="fixed inset-0 bg-black/30 backdrop-blur-sm flex items-center justify-center z-50 p-4">
      <div className="w-full max-w-sm bg-white rounded-2xl shadow-xl border border-gray-100 p-8 relative">
        <button onClick={onClose} className="absolute top-4 right-4 text-gray-400 hover:text-gray-600">
          <svg className="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
          </svg>
        </button>

        <div className="text-center mb-6">
          <div className="w-12 h-12 rounded-xl bg-red-100 flex items-center justify-center mx-auto mb-4">
            <svg className="w-7 h-7 text-red-600" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
            </svg>
          </div>
          <h2 className="text-xl font-semibold text-gray-900 mb-1">Disable Two-Factor Authentication</h2>
          <p className="text-sm text-gray-500">
            Enter your current authenticator code to confirm. This will reduce your account security.
          </p>
        </div>

        <form onSubmit={handleUnenroll} className="space-y-4">
          <input
            type="text"
            inputMode="numeric"
            pattern="[0-9]{6}"
            maxLength={6}
            placeholder="000000"
            value={code}
            onChange={(e) => setCode(e.target.value.replace(/\D/g, ''))}
            className="w-full text-center text-3xl font-mono tracking-[0.5em] border border-gray-200 rounded-xl py-4 px-4 focus:outline-none focus:ring-2 focus:ring-red-400 focus:border-transparent"
          />
          {error && (
            <p className="text-sm text-red-500 bg-red-50 rounded-lg py-2 px-3 text-center">{error}</p>
          )}
          <button
            type="submit"
            disabled={loading || code.length !== 6}
            className="w-full flex items-center justify-center gap-2 bg-red-600 hover:bg-red-700 disabled:bg-red-300 text-white font-medium py-3 rounded-xl transition-colors"
          >
            {loading && <span className="animate-spin w-4 h-4 border-2 border-white border-t-transparent rounded-full" />}
            {loading ? 'Processing...' : 'Confirm Disable MFA'}
          </button>
        </form>
      </div>
    </div>
  );
}
