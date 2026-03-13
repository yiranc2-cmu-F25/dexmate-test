import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { getModerationQueue, resolveReport, dismissReport, bulkModerate } from '../../../api/admin';
import type { ReportStatus, ModerationQueueQuery } from '../../../types/admin';
import { useAuthStore } from '../../../store/authStore';

const STATUS_CONFIG: Record<ReportStatus, { label: string; color: string }> = {
  pending:   { label: 'Pending',   color: 'bg-yellow-100 text-yellow-700' },
  resolved:  { label: 'Resolved',  color: 'bg-green-100 text-green-700'  },
  dismissed: { label: 'Dismissed', color: 'bg-gray-100 text-gray-500'    },
};

function timeAgo(iso: string) {
  const m = Math.floor((Date.now() - new Date(iso).getTime()) / 60000);
  if (m < 1) return 'just now';
  if (m < 60) return `${m}m ago`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}h ago`;
  return `${Math.floor(h / 24)}d ago`;
}

export function ModerationSection() {
  const { accessToken } = useAuthStore();
  const qc = useQueryClient();
  const [statusFilter, setStatusFilter] = useState<ReportStatus>('pending');
  const [page, setPage] = useState(1);
  const [selected, setSelected] = useState<Set<string>>(new Set());

  const query: ModerationQueueQuery = { status: statusFilter, page, per_page: 15 };

  const { data, isLoading } = useQuery({
    queryKey: ['admin-moderation', query],
    queryFn: () => getModerationQueue(accessToken!, query),
    enabled: !!accessToken,
  });
  const reports = data?.data ?? [];
  const total = data?.total ?? 0;
  const totalPages = Math.ceil(total / 15);

  function invalidate() {
    qc.invalidateQueries({ queryKey: ['admin-moderation'] });
    setSelected(new Set());
  }

  const resolveMutation = useMutation({
    mutationFn: (id: string) => resolveReport(accessToken!, id),
    onSuccess: invalidate,
  });
  const dismissMutation = useMutation({
    mutationFn: (id: string) => dismissReport(accessToken!, id),
    onSuccess: invalidate,
  });
  const bulkMutation = useMutation({
    mutationFn: (action: 'resolve' | 'dismiss') =>
      bulkModerate(accessToken!, { ids: [...selected], action }),
    onSuccess: invalidate,
  });

  function toggleSelect(id: string) {
    setSelected((prev) => {
      const next = new Set(prev);
      next.has(id) ? next.delete(id) : next.add(id);
      return next;
    });
  }

  function toggleAll() {
    if (selected.size === reports.length) {
      setSelected(new Set());
    } else {
      setSelected(new Set(reports.map((r) => r.id)));
    }
  }

  return (
    <div className="space-y-4">
      {/* Header row */}
      <div className="flex items-center justify-between flex-wrap gap-3">
        <div className="flex gap-1 bg-gray-100 rounded-xl p-1">
          {(['pending', 'resolved', 'dismissed'] as ReportStatus[]).map((s) => (
            <button
              key={s}
              onClick={() => { setStatusFilter(s); setPage(1); setSelected(new Set()); }}
              className={`px-3 py-1.5 rounded-lg text-sm font-medium capitalize transition-colors ${
                statusFilter === s ? 'bg-white shadow-sm text-gray-900' : 'text-gray-500 hover:text-gray-700'
              }`}
            >
              {s}
            </button>
          ))}
        </div>

        {selected.size > 0 && (
          <div className="flex items-center gap-2">
            <span className="text-sm text-gray-500">{selected.size} selected</span>
            <button
              onClick={() => bulkMutation.mutate('resolve')}
              disabled={bulkMutation.isPending}
              className="px-3 py-1.5 bg-green-600 text-white text-sm rounded-xl hover:bg-green-700 disabled:opacity-50 transition-colors"
            >
              Resolve All
            </button>
            <button
              onClick={() => bulkMutation.mutate('dismiss')}
              disabled={bulkMutation.isPending}
              className="px-3 py-1.5 bg-gray-500 text-white text-sm rounded-xl hover:bg-gray-600 disabled:opacity-50 transition-colors"
            >
              Dismiss All
            </button>
          </div>
        )}
        <span className="text-sm text-gray-400">{total} reports</span>
      </div>

      {/* List */}
      <div className="bg-white rounded-2xl border border-gray-100 shadow-sm overflow-hidden">
        {isLoading ? (
          <div className="p-8 text-center">
            <div className="w-6 h-6 border-2 border-indigo-500 border-t-transparent rounded-full animate-spin mx-auto" />
          </div>
        ) : reports.length === 0 ? (
          <div className="p-12 text-center text-sm text-gray-400">No reports in this queue</div>
        ) : (
          <>
            {/* Select-all header */}
            {statusFilter === 'pending' && (
              <div className="px-4 py-2.5 border-b border-gray-100 flex items-center gap-3">
                <input
                  type="checkbox"
                  checked={selected.size === reports.length && reports.length > 0}
                  onChange={toggleAll}
                  className="w-4 h-4 rounded text-indigo-600 focus:ring-indigo-300"
                />
                <span className="text-xs text-gray-400">Select all on this page</span>
              </div>
            )}

            <div className="divide-y divide-gray-50">
              {reports.map((report) => {
                const cfg = STATUS_CONFIG[report.status];
                return (
                  <div key={report.id} className={`px-4 py-4 hover:bg-gray-50 transition-colors ${selected.has(report.id) ? 'bg-indigo-50/40' : ''}`}>
                    <div className="flex items-start gap-3">
                      {statusFilter === 'pending' && (
                        <input
                          type="checkbox"
                          checked={selected.has(report.id)}
                          onChange={() => toggleSelect(report.id)}
                          className="w-4 h-4 rounded text-indigo-600 focus:ring-indigo-300 mt-0.5"
                        />
                      )}
                      <div className="flex-1 min-w-0">
                        <div className="flex items-center gap-2 flex-wrap mb-1">
                          <span className={`text-xs font-medium px-2 py-0.5 rounded-full ${cfg.color}`}>
                            {cfg.label}
                          </span>
                          <span className="text-xs bg-gray-100 text-gray-600 px-2 py-0.5 rounded-full font-medium">
                            {report.resource_type}
                          </span>
                          <span className="text-xs text-gray-400 font-mono">#{report.resource_id.slice(0, 8)}</span>
                        </div>

                        <p className="text-xs font-semibold text-gray-700 mb-0.5">{report.reason}</p>
                        {report.description && (
                          <p className="text-xs text-gray-500 mb-1">{report.description}</p>
                        )}

                        <div className="bg-gray-50 rounded-lg px-3 py-2 text-xs text-gray-600 line-clamp-2 mb-2">
                          {report.content_preview}
                        </div>

                        <div className="flex items-center justify-between">
                          <span className="text-xs text-gray-400">
                            Reported by <span className="font-medium text-gray-600">{report.reporter_name}</span> · {timeAgo(report.created_at)}
                          </span>
                          {report.status === 'pending' && (
                            <div className="flex gap-2">
                              <button
                                onClick={() => resolveMutation.mutate(report.id)}
                                disabled={resolveMutation.isPending}
                                className="text-xs px-2.5 py-1 bg-green-600 text-white rounded-lg hover:bg-green-700 disabled:opacity-50 transition-colors"
                              >
                                Resolve
                              </button>
                              <button
                                onClick={() => dismissMutation.mutate(report.id)}
                                disabled={dismissMutation.isPending}
                                className="text-xs px-2.5 py-1 border border-gray-200 text-gray-600 rounded-lg hover:bg-gray-100 disabled:opacity-50 transition-colors"
                              >
                                Dismiss
                              </button>
                            </div>
                          )}
                        </div>
                      </div>
                    </div>
                  </div>
                );
              })}
            </div>
          </>
        )}
      </div>

      {totalPages > 1 && (
        <div className="flex items-center justify-center gap-2">
          <button disabled={page <= 1} onClick={() => setPage((p) => p - 1)}
            className="px-3 py-1.5 text-sm rounded-lg border border-gray-200 text-gray-600 hover:bg-gray-50 disabled:opacity-40">Previous</button>
          <span className="text-sm text-gray-500">{page} / {totalPages}</span>
          <button disabled={page >= totalPages} onClick={() => setPage((p) => p + 1)}
            className="px-3 py-1.5 text-sm rounded-lg border border-gray-200 text-gray-600 hover:bg-gray-50 disabled:opacity-40">Next</button>
        </div>
      )}
    </div>
  );
}
