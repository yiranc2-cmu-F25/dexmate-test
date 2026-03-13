import { useState } from 'react';
import { Navigate } from 'react-router-dom';
import { useAuthStore } from '../../store/authStore';
import { UsersSection } from './sections/UsersSection';
import { AuditLogSection } from './sections/AuditLogSection';
import { ModerationSection } from './sections/ModerationSection';
import { RulesSection } from './sections/RulesSection';
import { SettingsSection } from './sections/SettingsSection';
import { OnboardingSection } from './sections/OnboardingSection';

type AdminTab = 'users' | 'audit' | 'moderation' | 'rules' | 'settings' | 'onboarding';

const NAV: { key: AdminTab; label: string; icon: string; description: string }[] = [
  { key: 'users',      label: 'Users',      icon: '👥', description: 'Manage roles and status'      },
  { key: 'moderation', label: 'Moderation', icon: '🛡️', description: 'Review reported content'       },
  { key: 'audit',      label: 'Audit Log',  icon: '📋', description: 'Track system actions'          },
  { key: 'rules',      label: 'Rules',      icon: '📜', description: 'Community guidelines'          },
  { key: 'onboarding', label: 'Onboarding', icon: '🚀', description: 'Manage phases and tasks'       },
  { key: 'settings',   label: 'Settings',   icon: '⚙️', description: 'System configuration'          },
];

export function AdminPage() {
  const { user } = useAuthStore();
  const [tab, setTab] = useState<AdminTab>('users');

  if (!user || user.role !== 'admin') {
    return <Navigate to="/dashboard" replace />;
  }

  const current = NAV.find((n) => n.key === tab)!;

  return (
    <div className="flex min-h-[calc(100vh-57px)]">
      {/* Sidebar */}
      <aside className="w-56 bg-white border-r border-gray-100 flex-shrink-0 p-4 space-y-1">
        <p className="text-xs font-semibold text-gray-400 uppercase tracking-wider px-3 py-2">
          Admin Panel
        </p>
        {NAV.map(({ key, label, icon }) => (
          <button
            key={key}
            onClick={() => setTab(key)}
            className={`w-full flex items-center gap-2.5 px-3 py-2.5 rounded-xl text-sm font-medium text-left transition-colors ${
              tab === key
                ? 'bg-indigo-50 text-indigo-700'
                : 'text-gray-600 hover:text-gray-900 hover:bg-gray-50'
            }`}
          >
            <span>{icon}</span>
            <span>{label}</span>
          </button>
        ))}
      </aside>

      {/* Main content */}
      <main className="flex-1 p-6 min-w-0">
        <div className="mb-5">
          <h1 className="text-xl font-bold text-gray-900 flex items-center gap-2">
            <span>{current.icon}</span>
            <span>{current.label}</span>
          </h1>
          <p className="text-sm text-gray-400 mt-0.5">{current.description}</p>
        </div>

        {tab === 'users'      && <UsersSection />}
        {tab === 'moderation' && <ModerationSection />}
        {tab === 'audit'      && <AuditLogSection />}
        {tab === 'rules'      && <RulesSection />}
        {tab === 'onboarding' && <OnboardingSection />}
        {tab === 'settings'   && <SettingsSection />}
      </main>
    </div>
  );
}
