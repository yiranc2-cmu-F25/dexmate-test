import { useState, useEffect, type ReactNode } from 'react';
import { useQueryClient } from '@tanstack/react-query';
import { BrowserRouter, Routes, Route, Navigate, Link, useLocation } from 'react-router-dom';
import { useAuthStore } from './store/authStore';
import { LoginPanel } from './components/LoginPanel';
import { MfaVerifyPanel } from './components/MfaVerifyPanel';
import { CallbackHandler } from './components/CallbackHandler';
import { ForumPage } from './features/forum/ForumPage';
import { TopicDetailPage } from './features/forum/TopicDetailPage';
import { NewTopicPage } from './features/forum/NewTopicPage';
import { SoftwarePage } from './features/software/SoftwarePage';
import { SoftwareDetailPage } from './features/software/SoftwareDetailPage';
import { RobotPage } from './features/robot/RobotPage';
import { RobotDetailPage } from './features/robot/RobotDetailPage';
import { WikiPage } from './features/wiki/WikiPage';
import { WikiDetailPage } from './features/wiki/WikiDetailPage';
import { WikiEditPage } from './features/wiki/WikiEditPage';
import { GroupsPage } from './features/groups/GroupsPage';
import { GroupDetailPage } from './features/groups/GroupDetailPage';
import { InvitationPage } from './features/groups/InvitationPage';
import { SearchModal } from './features/search/SearchModal';
import { AdminPage } from './features/admin/AdminPage';
import { NotificationBell } from './features/notifications/NotificationPanel';
import { useNotificationSocket } from './hooks/useNotificationSocket';
import { DashboardPage } from './features/dashboard/DashboardPage';
import { OnboardingSplash } from './features/onboarding/OnboardingSplash';
import { OnboardingFlow } from './features/onboarding/OnboardingFlow';
import { UserDashboard } from './components/UserDashboard';

function AppLayout() {
  const { user, logout, accessToken } = useAuthStore();
  const location = useLocation();
  const [searchOpen, setSearchOpen] = useState(false);

  // Connect WebSocket for real-time notification updates
  useNotificationSocket(accessToken ?? null);

  const navLinks = [
    { to: '/dashboard', label: 'Home', icon: '🏠' },
    { to: '/forum', label: 'Forum', icon: '💬' },
    { to: '/robots', label: 'Robots', icon: '🤖' },
    { to: '/software', label: 'Software', icon: '📦' },
    { to: '/wiki', label: 'Wiki', icon: '📖' },
    { to: '/groups', label: 'Groups', icon: '👥' },
    { to: '/profile', label: 'Profile', icon: '👤' },
    ...(user?.role === 'admin' ? [{ to: '/admin', label: 'Admin', icon: '⚙️' }] : []),
  ];

  // Cmd+K / Ctrl+K to open search
  useEffect(() => {
    function handleKeyDown(e: KeyboardEvent) {
      if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
        e.preventDefault();
        setSearchOpen((v) => !v);
      }
    }
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, []);

  return (
    <div className="min-h-screen bg-gray-50 flex flex-col">
      {/* Top Nav */}
      <header className="bg-white border-b border-gray-100 px-6 py-3 flex items-center justify-between sticky top-0 z-20">
        <div className="flex items-center gap-6">
          <Link to="/forum" className="flex items-center gap-2.5">
            <div className="w-8 h-8 rounded-lg bg-indigo-600 flex items-center justify-center">
              <svg className="w-5 h-5 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                  d="M9 3H5a2 2 0 00-2 2v4m6-6h10a2 2 0 012 2v4M9 3v18m0 0h10a2 2 0 002-2V9M9 21H5a2 2 0 01-2-2V9m0 0h18" />
              </svg>
            </div>
            <span className="text-lg font-semibold text-gray-900">DexHub</span>
          </Link>
          <nav className="flex items-center gap-1">
            {navLinks.map(({ to, label, icon }) => {
              const active = location.pathname.startsWith(to);
              return (
                <Link
                  key={to}
                  to={to}
                  className={`flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-sm font-medium transition-colors ${
                    active ? 'bg-indigo-50 text-indigo-700' : 'text-gray-500 hover:text-gray-700 hover:bg-gray-50'
                  }`}
                >
                  <span>{icon}</span>
                  <span>{label}</span>
                </Link>
              );
            })}
          </nav>
        </div>
        <div className="flex items-center gap-3">
          {/* Notification bell */}
          <NotificationBell />

          {/* Search trigger */}
          <button
            onClick={() => setSearchOpen(true)}
            className="flex items-center gap-2 px-3 py-1.5 rounded-lg border border-gray-200 text-sm text-gray-400 hover:text-gray-600 hover:border-gray-300 transition-colors bg-white"
          >
            <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
            </svg>
            <span className="hidden sm:inline">Search</span>
            <kbd className="hidden sm:inline text-xs bg-gray-100 px-1.5 py-0.5 rounded font-mono">⌘K</kbd>
          </button>

          {user && (
            <span className="text-sm text-gray-600 font-medium">
              {user.display_name ?? user.username ?? user.email}
            </span>
          )}
          <button
            onClick={logout}
            className="text-sm text-gray-400 hover:text-gray-600 flex items-center gap-1.5 transition-colors"
          >
            <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                d="M17 16l4-4m0 0l-4-4m4 4H7m6 4v1a3 3 0 01-3 3H6a3 3 0 01-3-3V7a3 3 0 013-3h4a3 3 0 013 3v1" />
            </svg>
            Sign out
          </button>
        </div>
      </header>

      {/* Page Content */}
      <main className="flex-1">
        <Routes>
          <Route path="/" element={<Navigate to="/dashboard" replace />} />
          <Route path="/dashboard" element={<DashboardPage />} />
          <Route path="/forum" element={<ForumPage />} />
          <Route path="/forum/new" element={<NewTopicPage />} />
          <Route path="/forum/topics/:id" element={<TopicDetailPage />} />
          <Route path="/robots" element={<RobotPage />} />
          <Route path="/robots/:id" element={<RobotDetailPage />} />
          <Route path="/software" element={<SoftwarePage />} />
          <Route path="/software/:slug" element={<SoftwareDetailPage />} />
          <Route path="/wiki" element={<WikiPage />} />
          <Route path="/wiki/new" element={<WikiEditPage />} />
          <Route path="/wiki/:slug/edit" element={<WikiEditPage />} />
          <Route path="/wiki/:slug" element={<WikiDetailPage />} />
          <Route path="/groups" element={<GroupsPage />} />
          <Route path="/groups/:id" element={<GroupDetailPage />} />
          <Route path="/profile" element={<UserDashboard />} />
          <Route path="/admin" element={<AdminPage />} />
          <Route path="/admin/*" element={<AdminPage />} />
          <Route path="*" element={<Navigate to="/dashboard" replace />} />
        </Routes>
      </main>

      {searchOpen && <SearchModal onClose={() => setSearchOpen(false)} />}
    </div>
  );
}

// Shows splash → flow for new users, then renders children once done/skipped
function OnboardingGate({ children }: { children: ReactNode }) {
  const { accessToken } = useAuthStore();
  const qc = useQueryClient();
  const [phase, setPhase] = useState<'checking' | 'splash' | 'flow' | 'done'>('checking');

  // Fetch progress once on mount to decide initial state
  useEffect(() => {
    if (!accessToken) return;
    fetch('http://localhost:8080/api/onboarding/progress', {
      headers: { Authorization: `Bearer ${accessToken}` },
    })
      .then((r) => r.json())
      .then((data) => {
        const status: string = data?.status ?? 'not_started';
        if (status === 'not_started') setPhase('splash');
        else if (status === 'in_progress') setPhase('flow');
        else setPhase('done'); // completed or skipped
      })
      .catch(() => setPhase('done')); // on error, don't block
  }, [accessToken]);

  if (phase === 'checking') {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center">
        <div className="w-6 h-6 border-2 border-indigo-500 border-t-transparent rounded-full animate-spin" />
      </div>
    );
  }

  if (phase === 'splash') {
    return (
      <OnboardingSplash
        onStart={() => setPhase('flow')}
        onSkip={() => setPhase('done')}
      />
    );
  }

  if (phase === 'flow') {
    return (
      <OnboardingFlow
        onFinish={() => {
          qc.invalidateQueries({ queryKey: ['onboarding-progress'] });
          setPhase('done');
        }}
      />
    );
  }

  return <>{children}</>;
}

function App() {
  const authState = useAuthStore((s) => s.authState);

  const isCallback =
    window.location.search.includes('access_token') ||
    window.location.search.includes('mfa_token');

  if (window.location.pathname.startsWith('/invite/')) {
    return (
      <BrowserRouter>
        <Routes>
          <Route path="/invite/:token" element={<InvitationPage />} />
        </Routes>
      </BrowserRouter>
    );
  }

  if (isCallback && authState === 'unauthenticated') {
    return <CallbackHandler />;
  }

  if (authState === 'unauthenticated') return <LoginPanel />;
  if (authState === 'mfa_pending') return <MfaVerifyPanel />;

  return (
    <BrowserRouter>
      <OnboardingGate>
        <AppLayout />
      </OnboardingGate>
    </BrowserRouter>
  );
}

export default App;
