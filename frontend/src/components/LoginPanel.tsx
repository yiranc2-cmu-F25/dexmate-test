import { useState } from 'react';
import { getWorkosAuthorizeUrl } from '../api/auth';

export function LoginPanel() {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function handleSsoLogin() {
    setLoading(true);
    setError(null);
    try {
      const url = await getWorkosAuthorizeUrl();
      window.location.href = url;
    } catch (e) {
      setError('Unable to get authorization URL. Please check that the backend is running.');
      setLoading(false);
    }
  }

  return (
    <div className="min-h-screen flex items-center justify-center bg-gray-50">
      <div className="w-full max-w-sm bg-white rounded-2xl shadow-sm border border-gray-100 p-8">
        <div className="flex flex-col items-center mb-8">
          <div className="w-12 h-12 rounded-xl bg-indigo-600 flex items-center justify-center mb-4">
            <svg className="w-7 h-7 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                d="M9 3H5a2 2 0 00-2 2v4m6-6h10a2 2 0 012 2v4M9 3v18m0 0h10a2 2 0 002-2V9M9 21H5a2 2 0 01-2-2V9m0 0h18" />
            </svg>
          </div>
          <h1 className="text-2xl font-semibold text-gray-900">DexHub</h1>
          <p className="text-sm text-gray-500 mt-1">Sign in to continue</p>
        </div>

        <button
          onClick={handleSsoLogin}
          disabled={loading}
          className="w-full flex items-center justify-center gap-3 bg-indigo-600 hover:bg-indigo-700 disabled:bg-indigo-400 text-white font-medium py-3 px-4 rounded-xl transition-colors"
        >
          {loading ? (
            <span className="animate-spin w-5 h-5 border-2 border-white border-t-transparent rounded-full" />
          ) : (
            <svg className="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                d="M15 7a2 2 0 012 2m4 0a6 6 0 01-7.743 5.743L11 17H9v2H7v2H4a1 1 0 01-1-1v-2.586a1 1 0 01.293-.707l5.964-5.964A6 6 0 1121 9z" />
            </svg>
          )}
          {loading ? 'Redirecting...' : 'Sign in with WorkOS SSO'}
        </button>

        {error && (
          <p className="mt-4 text-sm text-red-500 text-center bg-red-50 rounded-lg py-2 px-3">
            {error}
          </p>
        )}

        <p className="mt-6 text-center text-xs text-gray-400">
          Enterprise authentication powered by WorkOS
        </p>
      </div>
    </div>
  );
}
