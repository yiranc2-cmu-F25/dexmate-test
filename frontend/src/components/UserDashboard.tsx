import { useState } from 'react';
import { useAuthStore } from '../store/authStore';
import { MfaEnrollPanel } from './MfaEnrollPanel';
import { MfaUnenrollModal } from './MfaUnenrollModal';
import { NotificationPreferencesPage } from '../features/notifications/NotificationPreferencesPage';

const ROLE_LABELS: Record<string, string> = {
  admin: 'Admin',
  moderator: 'Moderator',
  member: 'Member',
};

const ROLE_COLORS: Record<string, string> = {
  admin: 'bg-red-100 text-red-700',
  moderator: 'bg-amber-100 text-amber-700',
  member: 'bg-blue-100 text-blue-700',
};

type DashTab = 'profile' | 'notifications';

export function UserDashboard() {
  const { user } = useAuthStore();
  const [showEnroll, setShowEnroll] = useState(false);
  const [showUnenroll, setShowUnenroll] = useState(false);
  const [tab, setTab] = useState<DashTab>('profile');

  if (!user) return null;

  const initials = (user.display_name ?? user.email)
    .split(/\s+/)
    .map((w) => w[0])
    .join('')
    .slice(0, 2)
    .toUpperCase();

  return (
    <div className="flex flex-col">
      <div className="flex-1 p-6 max-w-2xl mx-auto w-full space-y-4">

        {/* Tab bar */}
        <div className="flex border-b border-gray-200 gap-1">
          {([
            { key: 'profile',       label: 'Profile',                  icon: '👤' },
            { key: 'notifications', label: 'Notification Preferences', icon: '🔔' },
          ] as { key: DashTab; label: string; icon: string }[]).map(({ key, label, icon }) => (
            <button
              key={key}
              onClick={() => setTab(key)}
              className={`flex items-center gap-1.5 px-4 py-2.5 text-sm font-medium transition-colors border-b-2 -mb-px ${
                tab === key
                  ? 'border-indigo-600 text-indigo-600'
                  : 'border-transparent text-gray-500 hover:text-gray-700'
              }`}
            >
              <span>{icon}</span>
              <span>{label}</span>
            </button>
          ))}
        </div>

        {/* Profile tab */}
        {tab === 'profile' && (
          <>
            {/* Profile Card */}
            <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-6">
              <div className="flex items-center gap-4 mb-6">
                <div className="w-16 h-16 rounded-2xl bg-indigo-100 flex items-center justify-center text-indigo-600 text-xl font-bold">
                  {initials}
                </div>
                <div>
                  <div className="flex items-center gap-2">
                    <h2 className="text-lg font-semibold text-gray-900">
                      {user.display_name ?? user.username ?? user.email}
                    </h2>
                    <span className={`text-xs font-medium px-2 py-0.5 rounded-full ${ROLE_COLORS[user.role] ?? 'bg-gray-100 text-gray-600'}`}>
                      {ROLE_LABELS[user.role] ?? user.role}
                    </span>
                  </div>
                  <p className="text-sm text-gray-500 mt-0.5">{user.email}</p>
                </div>
              </div>

              <div className="grid grid-cols-2 gap-3 text-sm">
                <InfoRow label="User ID" value={user.id} mono />
                {user.username && <InfoRow label="Username" value={`@${user.username}`} />}
                <InfoRow label="Joined" value={new Date(user.created_at).toLocaleDateString('en-US')} />
              </div>
            </div>

            {/* MFA Card */}
            <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-6">
              <div className="flex items-center justify-between">
                <div>
                  <h3 className="text-base font-semibold text-gray-900">Two-Factor Authentication (MFA)</h3>
                  <p className="text-sm text-gray-500 mt-0.5">
                    {user.mfa_enabled
                      ? 'MFA is enabled. Your account is protected.'
                      : 'MFA is not enabled. We recommend enabling it.'}
                  </p>
                </div>
                <span className={`text-xs font-medium px-2.5 py-1 rounded-full ${user.mfa_enabled ? 'bg-green-100 text-green-700' : 'bg-gray-100 text-gray-500'}`}>
                  {user.mfa_enabled ? 'Enabled' : 'Disabled'}
                </span>
              </div>

              <div className="mt-4 pt-4 border-t border-gray-50">
                {user.mfa_enabled ? (
                  <button
                    onClick={() => setShowUnenroll(true)}
                    className="text-sm text-red-600 hover:text-red-700 font-medium transition-colors"
                  >
                    Disable MFA →
                  </button>
                ) : (
                  <button
                    onClick={() => setShowEnroll(true)}
                    className="text-sm text-indigo-600 hover:text-indigo-700 font-medium transition-colors"
                  >
                    Enable MFA →
                  </button>
                )}
              </div>
            </div>
          </>
        )}

        {/* Notification preferences tab */}
        {tab === 'notifications' && <NotificationPreferencesPage />}
      </div>

      {showEnroll && <MfaEnrollPanel onClose={() => setShowEnroll(false)} />}
      {showUnenroll && <MfaUnenrollModal onClose={() => setShowUnenroll(false)} />}
    </div>
  );
}

function InfoRow({ label, value, mono }: { label: string; value: string; mono?: boolean }) {
  return (
    <div className="bg-gray-50 rounded-xl px-4 py-3">
      <p className="text-xs text-gray-400 mb-0.5">{label}</p>
      <p className={`text-gray-800 font-medium truncate ${mono ? 'font-mono text-xs' : 'text-sm'}`}>{value}</p>
    </div>
  );
}
