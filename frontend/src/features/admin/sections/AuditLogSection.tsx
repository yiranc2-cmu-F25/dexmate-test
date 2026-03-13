import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { getAuditLog } from '../../../api/admin';
import type { AuditLogQuery } from '../../../types/admin';
import { useAuthStore } from '../../../store/authStore';

function formatDate(iso: string) {
  const d = new Date(iso);
  return d.toLocaleDateString('en-US', { month: 'short', day: 'numeric', year: 'numeric' })
    + ' ' + d.toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit' });
}

const ACTION_COLOR: Record<string, string> = {
  create: 'bg-green-100 text-green-700',
  update: 'bg-blue-100 text-blue-700',
  delete: 'bg-red-100 text-red-700',
  login:  'bg-gray-100 text-gray-600',
  ban:    'bg-red-100 text-red-700',
  unban:  'bg-green-100 text-green-700',
};

function actionColor(action: string) {
  const key = Object.keys(ACTION_COLOR).find((k) => action.toLowerCase().includes(k));
  return key ? ACTION_COLOR[key] : 'bg-gray-100 text-gray-600';
}

export function AuditLogSection() {
  const { accessToken } = useAuthStore();
  const [actionFilter, setActionFilter] = useState('');
  const [resourceFilter, setResourceFilter] = useState('');
  const [actorFilter, setActorFilter] = useState('');
  const [page, setPage] = useState(1);

  const query: AuditLogQuery = {
    action: actionFilter || undefined,
    resource_type: resourceFilter || undefined,
    actor_id: actorFilter || undefined,
    page,
    per_page: 20,
  };

  const { data, isLoading } = useQuery({
    queryKey: ['admin-audit-log', query],
    queryFn: () => getAuditLog(accessToken!, query),
    enabled: !!accessToken,
  });
  const entries = data?.data ?? [];
  const total = data?.total ?? 0;
  const totalPages = Math.ceil(total / 20);

  return (
    <div className="space-y-4">
      {/* Filters */}
      <div className="flex gap-3 flex-wrap">
        <input
          value={actionFilter}
          onChange={(e) => { setActionFilter(e.target.value); setPage(1); }}
          placeholder="Filter by action..."
          className="px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300 bg-white min-w-36"
        />
        <input
          value={resourceFilter}
          onChange={(e) => { setResourceFilter(e.target.value); setPage(1); }}
          placeholder="Resource type..."
          className="px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300 bg-white min-w-36"
        />
        <input
          value={actorFilter}
          onChange={(e) => { setActorFilter(e.target.value); setPage(1); }}
          placeholder="Actor ID..."
          className="px-3 py-2 rounded-xl border border-gray-200 text-sm font-mono focus:outline-none focus:ring-2 focus:ring-indigo-300 bg-white min-w-48"
        />
        <span className="text-sm text-gray-400 self-center">{total} entries</span>
      </div>

      {/* List */}
      <div className="bg-white rounded-2xl border border-gray-100 shadow-sm overflow-hidden">
        {isLoading ? (
          <div className="p-8 text-center">
            <div className="w-6 h-6 border-2 border-indigo-500 border-t-transparent rounded-full animate-spin mx-auto" />
          </div>
        ) : entries.length === 0 ? (
          <div className="p-12 text-center text-sm text-gray-400">No audit log entries</div>
        ) : (
          <div className="divide-y divide-gray-50">
            {entries.map((entry) => (
              <div key={entry.id} className="px-5 py-3.5 hover:bg-gray-50 transition-colors">
                <div className="flex items-start justify-between gap-4">
                  <div className="flex items-center gap-3 min-w-0 flex-1">
                    <span className={`text-xs font-semibold px-2 py-0.5 rounded-full flex-shrink-0 ${actionColor(entry.action)}`}>
                      {entry.action}
                    </span>
                    <div className="min-w-0">
                      <span className="text-sm text-gray-700 font-medium">{entry.resource_type}</span>
                      {entry.resource_id && (
                        <span className="text-xs text-gray-400 font-mono ml-2">#{entry.resource_id.slice(0, 8)}</span>
                      )}
                      <span className="text-xs text-gray-500 ml-2">by <span className="font-medium text-gray-700">{entry.actor_name}</span></span>
                    </div>
                  </div>
                  <span className="text-xs text-gray-400 flex-shrink-0">{formatDate(entry.created_at)}</span>
                </div>
                {Object.keys(entry.metadata).length > 0 && (
                  <details className="mt-1.5">
                    <summary className="text-xs text-gray-400 cursor-pointer hover:text-gray-600">Metadata</summary>
                    <pre className="mt-1 text-xs bg-gray-50 rounded-lg p-2 overflow-x-auto text-gray-600">
                      {JSON.stringify(entry.metadata, null, 2)}
                    </pre>
                  </details>
                )}
              </div>
            ))}
          </div>
        )}
      </div>

      {totalPages > 1 && (
        <div className="flex items-center justify-center gap-2">
          <button disabled={page <= 1} onClick={() => setPage((p) => p - 1)}
            className="px-3 py-1.5 text-sm rounded-lg border border-gray-200 text-gray-600 hover:bg-gray-50 disabled:opacity-40">
            Previous
          </button>
          <span className="text-sm text-gray-500">{page} / {totalPages}</span>
          <button disabled={page >= totalPages} onClick={() => setPage((p) => p + 1)}
            className="px-3 py-1.5 text-sm rounded-lg border border-gray-200 text-gray-600 hover:bg-gray-50 disabled:opacity-40">
            Next
          </button>
        </div>
      )}
    </div>
  );
}
