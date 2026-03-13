import { Link } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { getSummary, getUserStats, getFeed, getSystemStats } from '../../api/dashboard';
import type { FeedItem, FeedItemType } from '../../types/dashboard';
import { useAuthStore } from '../../store/authStore';

// ── Helpers ───────────────────────────────────────────────────────────────────

function timeAgo(iso: string) {
  const diff = Date.now() - new Date(iso).getTime();
  const m = Math.floor(diff / 60000);
  if (m < 1) return 'just now';
  if (m < 60) return `${m}m ago`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}h ago`;
  return `${Math.floor(h / 24)}d ago`;
}

function formatNumber(n: number) {
  if (n >= 1_000_000) return (n / 1_000_000).toFixed(1) + 'M';
  if (n >= 1_000) return (n / 1_000).toFixed(1) + 'K';
  return String(n);
}

const FEED_CONFIG: Record<FeedItemType, { icon: string; color: string; label: string }> = {
  forum_topic:       { icon: '💬', color: 'bg-blue-100',   label: 'New topic'   },
  forum_reply:       { icon: '↩️', color: 'bg-blue-50',    label: 'Replied'     },
  wiki_page:         { icon: '📖', color: 'bg-purple-100', label: 'Wiki page'   },
  wiki_edit:         { icon: '✏️', color: 'bg-purple-50',  label: 'Wiki edit'   },
  software_release:  { icon: '📦', color: 'bg-green-100',  label: 'New release' },
  software_review:   { icon: '⭐', color: 'bg-green-50',   label: 'Review'      },
  robot_registered:  { icon: '🤖', color: 'bg-orange-100', label: 'Robot'       },
  group_joined:      { icon: '👥', color: 'bg-indigo-100', label: 'Group join'  },
  group_created:     { icon: '🆕', color: 'bg-indigo-50',  label: 'New group'   },
};

// ── Sub-components ────────────────────────────────────────────────────────────

function StatCard({
  label,
  value,
  icon,
  sub,
  warn,
}: {
  label: string;
  value: number | string;
  icon: string;
  sub?: string;
  warn?: boolean;
}) {
  return (
    <div className={`bg-white rounded-2xl border shadow-sm p-5 ${warn && Number(value) > 0 ? 'border-red-200' : 'border-gray-100'}`}>
      <div className="flex items-center justify-between mb-3">
        <span className="text-2xl">{icon}</span>
        {warn && Number(value) > 0 && (
          <span className="text-xs bg-red-100 text-red-600 px-2 py-0.5 rounded-full font-medium">Needs attention</span>
        )}
      </div>
      <div className={`text-2xl font-bold mb-0.5 ${warn && Number(value) > 0 ? 'text-red-600' : 'text-gray-900'}`}>
        {typeof value === 'number' ? formatNumber(value) : value}
      </div>
      <div className="text-sm text-gray-500">{label}</div>
      {sub && <div className="text-xs text-gray-400 mt-0.5">{sub}</div>}
    </div>
  );
}

function SkeletonCard() {
  return <div className="h-28 bg-gray-100 rounded-2xl animate-pulse" />;
}

function FeedRow({ item }: { item: FeedItem }) {
  const cfg = FEED_CONFIG[item.type] ?? { icon: '•', color: 'bg-gray-100', label: item.type };
  return (
    <Link
      to={item.url}
      className="flex items-start gap-3 px-4 py-3 hover:bg-gray-50 transition-colors group"
    >
      <div className={`w-8 h-8 rounded-full ${cfg.color} flex items-center justify-center text-sm flex-shrink-0 mt-0.5`}>
        {cfg.icon}
      </div>
      <div className="flex-1 min-w-0">
        <div className="flex items-center gap-1.5 mb-0.5">
          <span className="text-xs text-gray-400 font-medium">{cfg.label}</span>
          <span className="text-xs text-gray-300">·</span>
          <span className="text-xs font-medium text-gray-600">{item.actor_name}</span>
        </div>
        <p className="text-sm text-gray-800 group-hover:text-indigo-600 transition-colors line-clamp-1 font-medium">
          {item.title}
        </p>
        {item.excerpt && (
          <p className="text-xs text-gray-500 line-clamp-1 mt-0.5">{item.excerpt}</p>
        )}
      </div>
      <span className="text-xs text-gray-400 flex-shrink-0 mt-1">{timeAgo(item.created_at)}</span>
    </Link>
  );
}

// ── Main Page ─────────────────────────────────────────────────────────────────

export function DashboardPage() {
  const { user, accessToken } = useAuthStore();
  const isAdmin = user?.role === 'admin';

  const { data: summary, isLoading: loadingSummary } = useQuery({
    queryKey: ['dashboard-summary'],
    queryFn: getSummary,
    staleTime: 60_000,
  });

  const { data: myStats, isLoading: loadingMyStats } = useQuery({
    queryKey: ['dashboard-me'],
    queryFn: () => getUserStats(accessToken!),
    enabled: !!accessToken,
  });

  const { data: feed = [], isLoading: loadingFeed } = useQuery({
    queryKey: ['dashboard-feed'],
    queryFn: () => getFeed(accessToken!, 30),
    enabled: !!accessToken,
  });

  const { data: systemStats, isLoading: loadingSystem } = useQuery({
    queryKey: ['dashboard-system'],
    queryFn: () => getSystemStats(accessToken!),
    enabled: !!accessToken && isAdmin,
  });

  const displayName = user?.display_name ?? user?.username ?? user?.email ?? 'there';
  const hour = new Date().getHours();
  const greeting = hour < 12 ? 'Good morning' : hour < 18 ? 'Good afternoon' : 'Good evening';

  return (
    <div className="max-w-6xl mx-auto p-6 space-y-6">

      {/* Welcome */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">{greeting}, {displayName} 👋</h1>
          <p className="text-sm text-gray-400 mt-0.5">
            {new Date().toLocaleDateString('en-US', { weekday: 'long', month: 'long', day: 'numeric' })}
          </p>
        </div>
      </div>

      {/* ── Platform Summary ────────────────────────────────────────────────── */}
      <section>
        <h2 className="text-sm font-semibold text-gray-500 uppercase tracking-wide mb-3">Platform Overview</h2>
        <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-3">
          {loadingSummary ? (
            [...Array(6)].map((_, i) => <SkeletonCard key={i} />)
          ) : summary ? (
            <>
              <StatCard label="Forum Topics"   value={summary.forum_topic_count}       icon="💬" />
              <StatCard label="Forum Replies"  value={summary.forum_reply_count}       icon="↩️" />
              <StatCard label="Wiki Pages"     value={summary.wiki_page_count}         icon="📖" />
              <StatCard label="Packages"       value={summary.software_package_count}  icon="📦" />
              <StatCard label="Downloads"      value={summary.total_downloads}         icon="⬇️" />
              <StatCard label="Members"        value={summary.registered_users}        icon="👤" />
            </>
          ) : null}
        </div>
      </section>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">

        {/* ── Activity Feed ─────────────────────────────────────────────────── */}
        <div className="lg:col-span-2">
          <h2 className="text-sm font-semibold text-gray-500 uppercase tracking-wide mb-3">Activity Feed</h2>
          <div className="bg-white rounded-2xl border border-gray-100 shadow-sm overflow-hidden">
            {loadingFeed ? (
              <div className="p-8 flex justify-center">
                <div className="w-6 h-6 border-2 border-indigo-500 border-t-transparent rounded-full animate-spin" />
              </div>
            ) : feed.length === 0 ? (
              <div className="p-10 text-center text-sm text-gray-400">
                <div className="text-3xl mb-2">📭</div>
                No recent activity
              </div>
            ) : (
              <div className="divide-y divide-gray-50">
                {feed.map((item) => (
                  <FeedRow key={item.id} item={item} />
                ))}
              </div>
            )}
          </div>
        </div>

        {/* ── Right column ──────────────────────────────────────────────────── */}
        <div className="space-y-5">

          {/* Personal Stats */}
          <div>
            <h2 className="text-sm font-semibold text-gray-500 uppercase tracking-wide mb-3">Your Activity</h2>
            <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-4 space-y-2">
              {loadingMyStats ? (
                [...Array(5)].map((_, i) => (
                  <div key={i} className="h-8 bg-gray-100 rounded-lg animate-pulse" />
                ))
              ) : myStats ? (
                <>
                  {[
                    { label: 'Topics posted',   value: myStats.topic_count,          icon: '💬' },
                    { label: 'Replies',          value: myStats.reply_count,          icon: '↩️' },
                    { label: 'Bookmarks',        value: myStats.bookmark_count,       icon: '🔖' },
                    { label: 'Wiki pages',       value: myStats.wiki_page_count,      icon: '📖' },
                    { label: 'Software reviews', value: myStats.software_review_count,icon: '⭐' },
                    { label: 'Groups joined',    value: myStats.joined_group_count,   icon: '👥' },
                  ].map(({ label, value, icon }) => (
                    <div key={label} className="flex items-center justify-between py-1.5 px-2 rounded-xl hover:bg-gray-50 transition-colors">
                      <div className="flex items-center gap-2 text-sm text-gray-600">
                        <span>{icon}</span>
                        <span>{label}</span>
                      </div>
                      <span className="text-sm font-bold text-gray-900">{formatNumber(value)}</span>
                    </div>
                  ))}
                  {user?.created_at && (
                    <div className="pt-2 border-t border-gray-50 px-2">
                      <p className="text-xs text-gray-400">
                        Member since {new Date(user.created_at).toLocaleDateString('en-US', { month: 'long', year: 'numeric' })}
                      </p>
                    </div>
                  )}
                </>
              ) : (
                <p className="text-sm text-gray-400 text-center py-4">Sign in to see your stats</p>
              )}
            </div>
          </div>

          {/* Quick links */}
          <div>
            <h2 className="text-sm font-semibold text-gray-500 uppercase tracking-wide mb-3">Quick Access</h2>
            <div className="grid grid-cols-2 gap-2">
              {[
                { to: '/forum/new',  label: 'New Topic',    icon: '✏️', color: 'hover:bg-blue-50 hover:border-blue-200'    },
                { to: '/wiki/new',   label: 'New Wiki',     icon: '📝', color: 'hover:bg-purple-50 hover:border-purple-200' },
                { to: '/robots',     label: 'Robots',       icon: '🤖', color: 'hover:bg-orange-50 hover:border-orange-200' },
                { to: '/software',   label: 'Software',     icon: '📦', color: 'hover:bg-green-50 hover:border-green-200'   },
                { to: '/groups',     label: 'Groups',       icon: '👥', color: 'hover:bg-indigo-50 hover:border-indigo-200' },
                { to: '/profile',    label: 'Profile',      icon: '👤', color: 'hover:bg-gray-100 hover:border-gray-300'    },
              ].map(({ to, label, icon, color }) => (
                <Link
                  key={to}
                  to={to}
                  className={`flex items-center gap-2 px-3 py-2.5 bg-white rounded-xl border border-gray-100 text-sm font-medium text-gray-700 transition-colors ${color}`}
                >
                  <span>{icon}</span>
                  <span>{label}</span>
                </Link>
              ))}
            </div>
          </div>

          {/* System Stats (admin only) */}
          {isAdmin && (
            <div>
              <div className="flex items-center justify-between mb-3">
                <h2 className="text-sm font-semibold text-gray-500 uppercase tracking-wide">System Stats</h2>
                <Link to="/admin" className="text-xs text-indigo-600 hover:text-indigo-700 font-medium">Admin →</Link>
              </div>
              <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-4 space-y-2">
                {loadingSystem ? (
                  [...Array(5)].map((_, i) => (
                    <div key={i} className="h-8 bg-gray-100 rounded-lg animate-pulse" />
                  ))
                ) : systemStats ? (
                  <>
                    {[
                      { label: 'Total users',       value: systemStats.total_users,          icon: '👥', warn: false },
                      { label: 'Active today',       value: systemStats.active_users_today,   icon: '🟢', warn: false },
                      { label: 'Active this week',   value: systemStats.active_users_week,    icon: '📈', warn: false },
                      { label: 'Total robots',       value: systemStats.total_robots,         icon: '🤖', warn: false },
                      { label: 'Pending reports',    value: systemStats.pending_reports,      icon: '🛡️', warn: true  },
                    ].map(({ label, value, icon, warn }) => (
                      <div
                        key={label}
                        className={`flex items-center justify-between py-1.5 px-2 rounded-xl transition-colors ${warn && value > 0 ? 'bg-red-50' : 'hover:bg-gray-50'}`}
                      >
                        <div className="flex items-center gap-2 text-sm text-gray-600">
                          <span>{icon}</span>
                          <span>{label}</span>
                        </div>
                        <span className={`text-sm font-bold ${warn && value > 0 ? 'text-red-600' : 'text-gray-900'}`}>
                          {formatNumber(value)}
                        </span>
                      </div>
                    ))}
                    {systemStats.storage_used_mb !== undefined && (
                      <div className="pt-2 border-t border-gray-50 px-2">
                        <p className="text-xs text-gray-400">
                          Storage: {(systemStats.storage_used_mb / 1024).toFixed(1)} GB used
                        </p>
                      </div>
                    )}
                  </>
                ) : null}
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
