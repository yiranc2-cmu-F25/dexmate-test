import { useState } from 'react';
import { Link } from 'react-router-dom';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { getRobots, registerRobot } from '../../api/robot';
import type { ConnectionStatus, RobotListQuery } from '../../types/robot';
import { useAuthStore } from '../../store/authStore';

const STATUS_CONFIG: Record<ConnectionStatus, { label: string; dot: string; badge: string }> = {
  online:  { label: 'Online',  dot: 'bg-green-500',  badge: 'bg-green-100 text-green-700' },
  offline: { label: 'Offline', dot: 'bg-gray-400',   badge: 'bg-gray-100 text-gray-500'  },
  error:   { label: 'Error',   dot: 'bg-red-500',    badge: 'bg-red-100 text-red-700'    },
};

function RegisterModal({
  token,
  onClose,
}: {
  token: string;
  onClose: () => void;
}) {
  const qc = useQueryClient();
  const [form, setForm] = useState({
    serial_number: '',
    name: '',
    model: '',
    firmware_version: '',
    ip_address: '',
  });

  const mutation = useMutation({
    mutationFn: () =>
      registerRobot(token, {
        ...form,
        ip_address: form.ip_address || undefined,
      }),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['robots'] });
      onClose();
    },
  });

  const isValid = form.serial_number && form.name && form.model && form.firmware_version;

  return (
    <div className="fixed inset-0 bg-black/30 backdrop-blur-sm flex items-center justify-center z-50 p-4">
      <div className="w-full max-w-md bg-white rounded-2xl shadow-xl border border-gray-100 p-6 space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="text-lg font-bold text-gray-900">Register Robot</h2>
          <button onClick={onClose} className="text-gray-400 hover:text-gray-600">
            <svg className="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
        </div>

        {(['serial_number', 'name', 'model', 'firmware_version', 'ip_address'] as const).map((field) => (
          <div key={field} className="space-y-1">
            <label className="text-xs font-medium text-gray-600 capitalize">
              {field.replace('_', ' ')}
              {field !== 'ip_address' && <span className="text-red-500 ml-0.5">*</span>}
            </label>
            <input
              value={form[field]}
              onChange={(e) => setForm((f) => ({ ...f, [field]: e.target.value }))}
              placeholder={field === 'ip_address' ? 'Optional' : ''}
              className="w-full px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300"
            />
          </div>
        ))}

        {mutation.isError && (
          <p className="text-xs text-red-500 bg-red-50 rounded-lg px-3 py-2">
            {(mutation.error as Error).message}
          </p>
        )}

        <div className="flex justify-end gap-2 pt-1">
          <button onClick={onClose} className="px-4 py-2 text-sm text-gray-500 hover:text-gray-700">Cancel</button>
          <button
            onClick={() => mutation.mutate()}
            disabled={!isValid || mutation.isPending}
            className="px-5 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 disabled:opacity-50 transition-colors"
          >
            {mutation.isPending ? 'Registering...' : 'Register'}
          </button>
        </div>
      </div>
    </div>
  );
}

export function RobotPage() {
  const { user, accessToken } = useAuthStore();
  const [searchInput, setSearchInput] = useState('');
  const [search, setSearch] = useState('');
  const [status, setStatus] = useState<ConnectionStatus | ''>('');
  const [page, setPage] = useState(1);
  const [showRegister, setShowRegister] = useState(false);

  const isAdmin = user?.role === 'admin';
  const isMod = user?.role === 'moderator' || isAdmin;

  const query: RobotListQuery = {
    search: search || undefined,
    status: status || undefined,
    page,
    per_page: 12,
  };

  const { data, isLoading } = useQuery({
    queryKey: ['robots', query],
    queryFn: () => getRobots(accessToken!, query),
    enabled: !!accessToken && isMod,
  });

  const robots = data?.data ?? [];
  const total = data?.total ?? 0;
  const totalPages = Math.ceil(total / 12);

  function handleSearch(e: React.FormEvent) {
    e.preventDefault();
    setSearch(searchInput);
    setPage(1);
  }

  // Count by status for the summary
  const onlineCount = robots.filter((r) => r.status === 'online').length;
  const errorCount  = robots.filter((r) => r.status === 'error').length;

  return (
    <div className="max-w-6xl mx-auto p-6 space-y-5">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-xl font-bold text-gray-900">Robot Fleet</h1>
          <p className="text-sm text-gray-400 mt-0.5">{total} robot{total !== 1 ? 's' : ''} registered</p>
        </div>
        {isAdmin && (
          <button
            onClick={() => setShowRegister(true)}
            className="px-4 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 transition-colors"
          >
            + Register Robot
          </button>
        )}
      </div>

      {/* Status summary */}
      {robots.length > 0 && (
        <div className="grid grid-cols-3 gap-3">
          {(['online', 'offline', 'error'] as ConnectionStatus[]).map((s) => {
            const count = robots.filter((r) => r.status === s).length;
            const cfg = STATUS_CONFIG[s];
            return (
              <button
                key={s}
                onClick={() => { setStatus(status === s ? '' : s); setPage(1); }}
                className={`bg-white rounded-2xl border p-4 text-left transition-all ${status === s ? 'border-indigo-300 ring-1 ring-indigo-300' : 'border-gray-100 hover:border-gray-200'} shadow-sm`}
              >
                <div className="flex items-center gap-2 mb-1">
                  <div className={`w-2.5 h-2.5 rounded-full ${cfg.dot}`} />
                  <span className="text-xs font-medium text-gray-500">{cfg.label}</span>
                </div>
                <div className="text-2xl font-bold text-gray-900">{count}</div>
              </button>
            );
          })}
        </div>
      )}

      {/* Search + filter */}
      <div className="flex gap-3 flex-wrap">
        <form onSubmit={handleSearch} className="flex-1 min-w-48 relative">
          <input
            value={searchInput}
            onChange={(e) => setSearchInput(e.target.value)}
            placeholder="Search by name or serial..."
            className="w-full pl-10 pr-4 py-2 rounded-xl border border-gray-200 bg-white text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300"
          />
          <svg className="absolute left-3 top-2.5 w-4 h-4 text-gray-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
          </svg>
        </form>
        <select
          value={status}
          onChange={(e) => { setStatus(e.target.value as ConnectionStatus | ''); setPage(1); }}
          className="px-3 py-2 rounded-xl border border-gray-200 bg-white text-sm text-gray-600 focus:outline-none focus:ring-2 focus:ring-indigo-300"
        >
          <option value="">All Status</option>
          <option value="online">Online</option>
          <option value="offline">Offline</option>
          <option value="error">Error</option>
        </select>
      </div>

      {/* Robot grid */}
      {isLoading ? (
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
          {[...Array(6)].map((_, i) => (
            <div key={i} className="h-44 bg-gray-100 rounded-2xl animate-pulse" />
          ))}
        </div>
      ) : robots.length === 0 ? (
        <div className="text-center py-20 text-gray-400">
          <div className="text-4xl mb-3">🤖</div>
          <div className="text-sm">No robots found</div>
        </div>
      ) : (
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
          {robots.map((robot) => {
            const cfg = STATUS_CONFIG[robot.status];
            return (
              <Link
                key={robot.id}
                to={`/robots/${robot.id}`}
                className="bg-white rounded-2xl border border-gray-100 shadow-sm p-5 hover:border-indigo-200 hover:shadow-md transition-all group"
              >
                <div className="flex items-start justify-between mb-3">
                  <div className="w-10 h-10 rounded-xl bg-gray-100 flex items-center justify-center text-xl">
                    🤖
                  </div>
                  <span className={`flex items-center gap-1.5 text-xs font-medium px-2.5 py-1 rounded-full ${cfg.badge}`}>
                    <span className={`w-1.5 h-1.5 rounded-full ${cfg.dot}`} />
                    {cfg.label}
                  </span>
                </div>
                <h3 className="text-sm font-bold text-gray-900 group-hover:text-indigo-600 transition-colors mb-0.5">
                  {robot.name}
                </h3>
                <p className="text-xs text-gray-400 font-mono mb-2">{robot.serial_number}</p>
                <div className="space-y-1 text-xs text-gray-500">
                  <div className="flex justify-between">
                    <span>Model</span>
                    <span className="font-medium text-gray-700">{robot.model}</span>
                  </div>
                  <div className="flex justify-between">
                    <span>Firmware</span>
                    <span className="font-medium text-gray-700 font-mono">{robot.firmware_version}</span>
                  </div>
                  {robot.ip_address && (
                    <div className="flex justify-between">
                      <span>IP</span>
                      <span className="font-medium text-gray-700 font-mono">{robot.ip_address}</span>
                    </div>
                  )}
                </div>
              </Link>
            );
          })}
        </div>
      )}

      {/* Pagination */}
      {totalPages > 1 && (
        <div className="flex items-center justify-center gap-2">
          <button disabled={page <= 1} onClick={() => setPage((p) => p - 1)} className="px-3 py-1.5 text-sm rounded-lg border border-gray-200 text-gray-600 hover:bg-gray-50 disabled:opacity-40 transition-colors">Previous</button>
          <span className="text-sm text-gray-500">{page} / {totalPages}</span>
          <button disabled={page >= totalPages} onClick={() => setPage((p) => p + 1)} className="px-3 py-1.5 text-sm rounded-lg border border-gray-200 text-gray-600 hover:bg-gray-50 disabled:opacity-40 transition-colors">Next</button>
        </div>
      )}

      {showRegister && accessToken && (
        <RegisterModal token={accessToken} onClose={() => setShowRegister(false)} />
      )}
    </div>
  );
}
