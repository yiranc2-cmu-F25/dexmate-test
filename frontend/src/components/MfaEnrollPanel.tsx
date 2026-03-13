import { useState } from 'react';
import { mfaEnroll, mfaEnrollConfirm, getMe } from '../api/auth';
import { useAuthStore } from '../store/authStore';
import type { MfaEnrollResponse } from '../types/auth';

interface Props {
  onClose: () => void;
}

type Step = 'start' | 'scan' | 'confirm' | 'done';

export function MfaEnrollPanel({ onClose }: Props) {
  const { accessToken, setUser } = useAuthStore();
  const [step, setStep] = useState<Step>('start');
  const [enrollData, setEnrollData] = useState<MfaEnrollResponse | null>(null);
  const [code, setCode] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function startEnroll() {
    if (!accessToken) return;
    setLoading(true);
    setError(null);
    try {
      const data = await mfaEnroll(accessToken);
      setEnrollData(data);
      setStep('scan');
    } catch {
      setError('Failed to start MFA enrollment. Please try again.');
    } finally {
      setLoading(false);
    }
  }

  async function confirmEnroll(e: React.FormEvent) {
    e.preventDefault();
    if (!accessToken || code.length !== 6) return;
    setLoading(true);
    setError(null);
    try {
      await mfaEnrollConfirm(accessToken, code);
      const user = await getMe(accessToken);
      setUser(user);
      setStep('done');
    } catch {
      setError('Invalid code. Please try again.');
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="fixed inset-0 bg-black/30 backdrop-blur-sm flex items-center justify-center z-50 p-4">
      <div className="w-full max-w-md bg-white rounded-2xl shadow-xl border border-gray-100 p-8 relative">
        <button
          onClick={onClose}
          className="absolute top-4 right-4 text-gray-400 hover:text-gray-600"
        >
          <svg className="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
          </svg>
        </button>

        {step === 'start' && (
          <div className="text-center">
            <div className="w-12 h-12 rounded-xl bg-green-500 flex items-center justify-center mx-auto mb-4">
              <svg className="w-7 h-7 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                  d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z" />
              </svg>
            </div>
            <h2 className="text-xl font-semibold text-gray-900 mb-2">Enable Two-Factor Authentication</h2>
            <p className="text-sm text-gray-500 mb-6">
              Use Google Authenticator, Authy, or any TOTP app to add an extra layer of protection.
            </p>
            {error && (
              <p className="text-sm text-red-500 bg-red-50 rounded-lg py-2 px-3 mb-4">{error}</p>
            )}
            <button
              onClick={startEnroll}
              disabled={loading}
              className="w-full flex items-center justify-center gap-2 bg-green-600 hover:bg-green-700 disabled:bg-green-300 text-white font-medium py-3 rounded-xl transition-colors"
            >
              {loading && <span className="animate-spin w-4 h-4 border-2 border-white border-t-transparent rounded-full" />}
              {loading ? 'Generating...' : 'Get Started'}
            </button>
          </div>
        )}

        {step === 'scan' && enrollData && (
          <div className="text-center">
            <h2 className="text-xl font-semibold text-gray-900 mb-2">Scan QR Code</h2>
            <p className="text-sm text-gray-500 mb-4">
              Scan the QR code with your authenticator app, then click Next.
            </p>
            <div className="flex justify-center mb-4">
              <img
                src={enrollData.qr_code_url}
                alt="TOTP QR Code"
                className="w-48 h-48 rounded-xl border border-gray-200"
              />
            </div>
            <details className="text-left mb-4">
              <summary className="text-xs text-gray-400 cursor-pointer">Can't scan? Enter key manually</summary>
              <code className="mt-2 block text-xs bg-gray-50 rounded-lg p-3 break-all text-gray-600 select-all">
                {enrollData.secret}
              </code>
            </details>
            <button
              onClick={() => setStep('confirm')}
              className="w-full bg-indigo-600 hover:bg-indigo-700 text-white font-medium py-3 rounded-xl transition-colors"
            >
              Next →
            </button>
          </div>
        )}

        {step === 'confirm' && (
          <div className="text-center">
            <h2 className="text-xl font-semibold text-gray-900 mb-2">Enter Verification Code</h2>
            <p className="text-sm text-gray-500 mb-6">
              Enter the 6-digit code from your authenticator app to activate MFA.
            </p>
            <form onSubmit={confirmEnroll} className="space-y-4">
              <input
                type="text"
                inputMode="numeric"
                pattern="[0-9]{6}"
                maxLength={6}
                placeholder="000000"
                value={code}
                onChange={(e) => setCode(e.target.value.replace(/\D/g, ''))}
                className="w-full text-center text-3xl font-mono tracking-[0.5em] border border-gray-200 rounded-xl py-4 px-4 focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
              />
              {error && (
                <p className="text-sm text-red-500 bg-red-50 rounded-lg py-2 px-3">{error}</p>
              )}
              <button
                type="submit"
                disabled={loading || code.length !== 6}
                className="w-full flex items-center justify-center gap-2 bg-indigo-600 hover:bg-indigo-700 disabled:bg-indigo-300 text-white font-medium py-3 rounded-xl transition-colors"
              >
                {loading && <span className="animate-spin w-4 h-4 border-2 border-white border-t-transparent rounded-full" />}
                {loading ? 'Activating...' : 'Activate MFA'}
              </button>
            </form>
          </div>
        )}

        {step === 'done' && (
          <div className="text-center">
            <div className="w-12 h-12 rounded-xl bg-green-500 flex items-center justify-center mx-auto mb-4">
              <svg className="w-7 h-7 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
              </svg>
            </div>
            <h2 className="text-xl font-semibold text-gray-900 mb-2">MFA Enabled</h2>
            <p className="text-sm text-gray-500 mb-6">
              Two-factor authentication is now active. You'll need your code at next login.
            </p>
            <button
              onClick={onClose}
              className="w-full bg-gray-900 hover:bg-gray-800 text-white font-medium py-3 rounded-xl transition-colors"
            >
              Done
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
