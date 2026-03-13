import { useState } from 'react';
import { useParams, Link, useNavigate } from 'react-router-dom';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import {
  getRobot,
  connectRobot,
  disconnectRobot,
  getApiKeys,
  createApiKey,
  rotateApiKey,
  revokeApiKey,
  getPermissions,
  grantPermission,
  revokePermission,
  getCertificate,
  renewCertificate,
  deleteRobot,
} from '../../api/robot';
import type { PermissionSubjectType } from '../../types/robot';
import { useAuthStore } from '../../store/authStore';

type Tab = 'overview' | 'keys' | 'permissions' | 'certificate';

const STATUS_CONFIG = {
  online:  { label: 'Online',  dot: 'bg-green-500',  badge: 'bg-green-100 text-green-700',  ring: 'ring-green-300' },
  offline: { label: 'Offline', dot: 'bg-gray-400',   badge: 'bg-gray-100 text-gray-500',    ring: 'ring-gray-300'  },
  error:   { label: 'Error',   dot: 'bg-red-500',    badge: 'bg-red-100 text-red-700',      ring: 'ring-red-300'   },
};

function timeAgo(dateStr: string) {
  const diff = Date.now() - new Date(dateStr).getTime();
  const m = Math.floor(diff / 60000);
  if (m < 1) return 'just now';
  if (m < 60) return `${m}m ago`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}h ago`;
  return `${Math.floor(h / 24)}d ago`;
}

function CopyButton({ text }: { text: string }) {
  const [copied, setCopied] = useState(false);
  return (
    <button
      onClick={() => { navigator.clipboard.writeText(text); setCopied(true); setTimeout(() => setCopied(false), 2000); }}
      className="text-xs text-gray-400 hover:text-indigo-600 transition-colors px-1.5 py-0.5 rounded"
      title="Copy"
    >
      {copied ? '✓ Copied' : 'Copy'}
    </button>
  );
}

export function RobotDetailPage() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const qc = useQueryClient();
  const { user, accessToken } = useAuthStore();
  const [tab, setTab] = useState<Tab>('overview');

  // Key creation form
  const [newKeyName, setNewKeyName] = useState('');
  const [newKeyExpiry, setNewKeyExpiry] = useState('');
  const [createdKey, setCreatedKey] = useState<string | null>(null);

  // Permission grant form
  const [permSubjectType, setPermSubjectType] = useState<PermissionSubjectType>('user');
  const [permSubjectId, setPermSubjectId] = useState('');

  const isAdmin = user?.role === 'admin';
  const isMod = user?.role === 'moderator' || isAdmin;

  const { data: robotData, isLoading } = useQuery({
    queryKey: ['robots', 'detail', id],
    queryFn: () => getRobot(accessToken!, id!),
    enabled: !!accessToken && !!id,
  });

  const { data: keysData } = useQuery({
    queryKey: ['robots', 'keys', id],
    queryFn: () => getApiKeys(accessToken!, id!),
    enabled: !!accessToken && isMod && tab === 'keys',
  });

  const { data: permissionsData } = useQuery({
    queryKey: ['robots', 'permissions', id],
    queryFn: () => getPermissions(accessToken!, id!),
    enabled: !!accessToken && isMod && tab === 'permissions',
  });

  const { data: certData } = useQuery({
    queryKey: ['robots', 'certificate', id],
    queryFn: () => getCertificate(accessToken!, id!),
    enabled: !!accessToken && tab === 'certificate',
  });

  const robot = robotData?.data;
  const keys = keysData?.data ?? [];
  const permissions = permissionsData?.data ?? [];
  const cert = certData?.data;

  const invalidateRobot = () => qc.invalidateQueries({ queryKey: ['robots', 'detail', id] });
  const invalidateKeys = () => qc.invalidateQueries({ queryKey: ['robots', 'keys', id] });
  const invalidatePerms = () => qc.invalidateQueries({ queryKey: ['robots', 'permissions', id] });
  const invalidateCert = () => qc.invalidateQueries({ queryKey: ['robots', 'certificate', id] });

  const connectMutation = useMutation({
    mutationFn: (connect: boolean) =>
      connect ? connectRobot(accessToken!, id!) : disconnectRobot(accessToken!, id!),
    onSuccess: () => invalidateRobot(),
  });

  const deleteRobotMutation = useMutation({
    mutationFn: () => deleteRobot(accessToken!, id!),
    onSuccess: () => { qc.invalidateQueries({ queryKey: ['robots'] }); navigate('/robots'); },
  });

  const createKeyMutation = useMutation({
    mutationFn: () => createApiKey(accessToken!, id!, {
      name: newKeyName,
      expires_at: newKeyExpiry || undefined,
    }),
    onSuccess: (res) => {
      setCreatedKey(res.data.key);
      setNewKeyName('');
      setNewKeyExpiry('');
      invalidateKeys();
    },
  });

  const rotateKeyMutation = useMutation({
    mutationFn: (keyId: string) => rotateApiKey(accessToken!, keyId),
    onSuccess: (res) => { setCreatedKey(res.data.key); invalidateKeys(); },
  });

  const revokeKeyMutation = useMutation({
    mutationFn: (keyId: string) => revokeApiKey(accessToken!, keyId),
    onSuccess: () => invalidateKeys(),
  });

  const grantPermMutation = useMutation({
    mutationFn: () => grantPermission(accessToken!, id!, {
      subject_type: permSubjectType,
      subject_id: permSubjectId,
    }),
    onSuccess: () => { setPermSubjectId(''); invalidatePerms(); },
  });

  const revokePermMutation = useMutation({
    mutationFn: (permId: string) => revokePermission(accessToken!, permId),
    onSuccess: () => invalidatePerms(),
  });

  const renewCertMutation = useMutation({
    mutationFn: () => renewCertificate(accessToken!, id!),
    onSuccess: () => invalidateCert(),
  });

  if (isLoading) {
    return (
      <div className="max-w-4xl mx-auto p-6 space-y-4">
        <div className="h-8 bg-gray-100 rounded-xl animate-pulse w-1/3" />
        <div className="h-48 bg-gray-100 rounded-2xl animate-pulse" />
      </div>
    );
  }

  if (!robot) {
    return (
      <div className="max-w-4xl mx-auto p-6 text-center py-20 text-gray-400">
        <div className="text-4xl mb-3">🤖</div>
        <div>Robot not found</div>
        <Link to="/robots" className="mt-4 inline-block text-sm text-indigo-600 hover:underline">Back to Fleet</Link>
      </div>
    );
  }

  const statusCfg = STATUS_CONFIG[robot.status];
  const tabs: { key: Tab; label: string; icon: string }[] = [
    { key: 'overview',    label: 'Overview',    icon: '📊' },
    { key: 'keys',        label: 'API Keys',    icon: '🔑' },
    { key: 'permissions', label: 'Permissions', icon: '👥' },
    { key: 'certificate', label: 'Certificate', icon: '📜' },
  ];

  return (
    <div className="max-w-4xl mx-auto p-6 space-y-5">
      {/* Back */}
      <Link to="/robots" className="inline-flex items-center gap-1.5 text-sm text-gray-500 hover:text-indigo-600 transition-colors">
        <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
        </svg>
        Back to Fleet
      </Link>

      {/* Header */}
      <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-6">
        <div className="flex items-start gap-4">
          <div className={`w-14 h-14 rounded-2xl bg-gray-100 flex items-center justify-center text-3xl flex-shrink-0 ring-2 ${statusCfg.ring}`}>
            🤖
          </div>
          <div className="flex-1 min-w-0">
            <div className="flex items-center gap-2 flex-wrap mb-1">
              <h1 className="text-xl font-bold text-gray-900">{robot.name}</h1>
              <span className={`flex items-center gap-1.5 text-xs font-medium px-2.5 py-1 rounded-full ${statusCfg.badge}`}>
                <span className={`w-1.5 h-1.5 rounded-full ${statusCfg.dot} ${robot.status === 'online' ? 'animate-pulse' : ''}`} />
                {statusCfg.label}
              </span>
            </div>
            <p className="text-xs text-gray-400 font-mono mb-2">{robot.serial_number}</p>
            <div className="flex flex-wrap gap-x-4 gap-y-1 text-xs text-gray-500">
              <span>Model: <span className="font-medium text-gray-700">{robot.model}</span></span>
              <span>Firmware: <span className="font-medium text-gray-700 font-mono">{robot.firmware_version}</span></span>
              {robot.ip_address && <span>IP: <span className="font-medium text-gray-700 font-mono">{robot.ip_address}</span></span>}
            </div>
          </div>
          {/* Actions */}
          <div className="flex flex-col gap-2 flex-shrink-0">
            <button
              onClick={() => connectMutation.mutate(robot.status !== 'online')}
              disabled={connectMutation.isPending}
              className={`px-4 py-2 text-sm font-medium rounded-xl transition-colors ${
                robot.status === 'online'
                  ? 'bg-red-50 text-red-600 hover:bg-red-100 border border-red-200'
                  : 'bg-green-600 text-white hover:bg-green-700'
              }`}
            >
              {connectMutation.isPending ? '...' : robot.status === 'online' ? 'Disconnect' : 'Connect'}
            </button>
            {isAdmin && (
              <button
                onClick={() => { if (confirm('Delete this robot and all its data?')) deleteRobotMutation.mutate(); }}
                className="px-4 py-2 text-sm text-red-500 border border-red-200 rounded-xl hover:bg-red-50 transition-colors"
              >
                Delete
              </button>
            )}
          </div>
        </div>
      </div>

      {/* Tabs */}
      <div className="flex gap-1 bg-gray-100 p-1 rounded-xl">
        {tabs.map((t) => (
          <button
            key={t.key}
            onClick={() => setTab(t.key)}
            className={`flex-1 flex items-center justify-center gap-1.5 py-2 rounded-lg text-sm font-medium transition-colors ${
              tab === t.key ? 'bg-white text-gray-900 shadow-sm' : 'text-gray-500 hover:text-gray-700'
            }`}
          >
            <span>{t.icon}</span>
            <span>{t.label}</span>
          </button>
        ))}
      </div>

      {/* Tab content */}

      {/* Overview */}
      {tab === 'overview' && (
        <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-6 space-y-4">
          <h2 className="text-sm font-semibold text-gray-700">Device Info</h2>
          <div className="grid grid-cols-2 gap-3">
            {[
              { label: 'Robot ID',        value: robot.id,               mono: true  },
              { label: 'Serial Number',   value: robot.serial_number,    mono: true  },
              { label: 'Model',           value: robot.model             },
              { label: 'Firmware',        value: robot.firmware_version, mono: true  },
              { label: 'IP Address',      value: robot.ip_address ?? '—', mono: true  },
              { label: 'Registered',      value: new Date(robot.created_at).toLocaleDateString('en-US') },
              { label: 'Last Updated',    value: timeAgo(robot.updated_at) },
            ].map(({ label, value, mono }) => (
              <div key={label} className="bg-gray-50 rounded-xl px-4 py-3">
                <p className="text-xs text-gray-400 mb-0.5">{label}</p>
                <p className={`text-gray-800 font-medium truncate ${mono ? 'font-mono text-xs' : 'text-sm'}`}>{value}</p>
              </div>
            ))}
          </div>

          {/* Config */}
          {Object.keys(robot.config ?? {}).length > 0 && (
            <div>
              <h3 className="text-sm font-semibold text-gray-700 mb-2">Configuration</h3>
              <pre className="bg-gray-50 rounded-xl p-4 text-xs text-gray-600 overflow-auto max-h-40">
                {JSON.stringify(robot.config, null, 2)}
              </pre>
            </div>
          )}
        </div>
      )}

      {/* API Keys */}
      {tab === 'keys' && (
        <div className="space-y-4">
          {/* Created key banner */}
          {createdKey && (
            <div className="bg-green-50 border border-green-200 rounded-2xl p-4">
              <div className="flex items-center justify-between mb-2">
                <span className="text-sm font-semibold text-green-800">🔑 New API Key — save it now, it won't be shown again</span>
                <button onClick={() => setCreatedKey(null)} className="text-green-600 hover:text-green-800 text-xs">Dismiss</button>
              </div>
              <div className="flex items-center gap-2">
                <code className="flex-1 bg-white border border-green-200 rounded-xl px-3 py-2 text-xs font-mono text-gray-700 break-all select-all">
                  {createdKey}
                </code>
                <CopyButton text={createdKey} />
              </div>
            </div>
          )}

          <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-5">
            <h2 className="text-sm font-semibold text-gray-700 mb-4">API Keys</h2>

            {keys.length === 0 ? (
              <p className="text-sm text-gray-400 py-4 text-center">No API keys yet.</p>
            ) : (
              <div className="divide-y divide-gray-50">
                {keys.map((key) => (
                  <div key={key.id} className="py-3 flex items-center gap-3">
                    <div className="flex-1 min-w-0">
                      <div className="flex items-center gap-2">
                        <span className="text-sm font-medium text-gray-800">{key.name}</span>
                        {!key.is_active && (
                          <span className="text-xs bg-red-100 text-red-600 px-1.5 py-0.5 rounded">Revoked</span>
                        )}
                      </div>
                      <div className="flex items-center gap-3 text-xs text-gray-400 mt-0.5">
                        <span className="font-mono">{key.key_prefix}••••••••</span>
                        {key.last_used_at && <span>Last used {timeAgo(key.last_used_at)}</span>}
                        {key.expires_at && <span>Expires {new Date(key.expires_at).toLocaleDateString('en-US')}</span>}
                      </div>
                    </div>
                    {isAdmin && key.is_active && (
                      <div className="flex gap-1.5 flex-shrink-0">
                        <button
                          onClick={() => { if (confirm('Rotate this key? The old key will immediately stop working.')) rotateKeyMutation.mutate(key.id); }}
                          className="px-2.5 py-1 text-xs border border-gray-200 rounded-lg text-gray-600 hover:bg-gray-50 transition-colors"
                        >
                          Rotate
                        </button>
                        <button
                          onClick={() => { if (confirm('Revoke this key?')) revokeKeyMutation.mutate(key.id); }}
                          className="px-2.5 py-1 text-xs border border-red-200 text-red-500 rounded-lg hover:bg-red-50 transition-colors"
                        >
                          Revoke
                        </button>
                      </div>
                    )}
                  </div>
                ))}
              </div>
            )}

            {/* Create new key */}
            {isAdmin && (
              <div className="mt-4 pt-4 border-t border-gray-100 space-y-3">
                <h3 className="text-xs font-semibold text-gray-500 uppercase tracking-wider">New Key</h3>
                <div className="flex gap-2">
                  <input
                    value={newKeyName}
                    onChange={(e) => setNewKeyName(e.target.value)}
                    placeholder="Key name..."
                    className="flex-1 px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300"
                  />
                  <input
                    type="date"
                    value={newKeyExpiry}
                    onChange={(e) => setNewKeyExpiry(e.target.value)}
                    className="px-3 py-2 rounded-xl border border-gray-200 text-sm text-gray-500 focus:outline-none focus:ring-2 focus:ring-indigo-300"
                    title="Expiry date (optional)"
                  />
                  <button
                    onClick={() => createKeyMutation.mutate()}
                    disabled={!newKeyName.trim() || createKeyMutation.isPending}
                    className="px-4 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 disabled:opacity-50 transition-colors whitespace-nowrap"
                  >
                    {createKeyMutation.isPending ? '...' : 'Generate'}
                  </button>
                </div>
              </div>
            )}
          </div>
        </div>
      )}

      {/* Permissions */}
      {tab === 'permissions' && (
        <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-5 space-y-4">
          <h2 className="text-sm font-semibold text-gray-700">Access Permissions</h2>

          {permissions.length === 0 ? (
            <p className="text-sm text-gray-400 py-4 text-center">No permissions granted.</p>
          ) : (
            <div className="divide-y divide-gray-50">
              {permissions.map((perm) => (
                <div key={perm.id} className="py-3 flex items-center gap-3">
                  <div className={`w-8 h-8 rounded-full flex items-center justify-center text-sm flex-shrink-0 ${perm.subject_type === 'user' ? 'bg-indigo-100 text-indigo-600' : 'bg-purple-100 text-purple-600'}`}>
                    {perm.subject_type === 'user' ? '👤' : '👥'}
                  </div>
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-2">
                      <span className="text-xs bg-gray-100 text-gray-600 px-2 py-0.5 rounded font-medium capitalize">{perm.subject_type}</span>
                      <span className="text-sm font-mono text-gray-700 truncate">{perm.subject_id}</span>
                    </div>
                    <p className="text-xs text-gray-400 mt-0.5">Granted {timeAgo(perm.created_at)}</p>
                  </div>
                  {isAdmin && (
                    <button
                      onClick={() => { if (confirm('Revoke this permission?')) revokePermMutation.mutate(perm.id); }}
                      className="text-gray-300 hover:text-red-400 transition-colors flex-shrink-0"
                    >
                      <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                      </svg>
                    </button>
                  )}
                </div>
              ))}
            </div>
          )}

          {/* Grant permission */}
          {isAdmin && (
            <div className="pt-4 border-t border-gray-100 space-y-3">
              <h3 className="text-xs font-semibold text-gray-500 uppercase tracking-wider">Grant Access</h3>
              <div className="flex gap-2">
                <select
                  value={permSubjectType}
                  onChange={(e) => setPermSubjectType(e.target.value as PermissionSubjectType)}
                  className="px-3 py-2 rounded-xl border border-gray-200 text-sm text-gray-600 focus:outline-none focus:ring-2 focus:ring-indigo-300 bg-white"
                >
                  <option value="user">User</option>
                  <option value="group">Group</option>
                </select>
                <input
                  value={permSubjectId}
                  onChange={(e) => setPermSubjectId(e.target.value)}
                  placeholder="User or Group ID (UUID)..."
                  className="flex-1 px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300 font-mono"
                />
                <button
                  onClick={() => grantPermMutation.mutate()}
                  disabled={!permSubjectId.trim() || grantPermMutation.isPending}
                  className="px-4 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 disabled:opacity-50 transition-colors whitespace-nowrap"
                >
                  {grantPermMutation.isPending ? '...' : 'Grant'}
                </button>
              </div>
              {grantPermMutation.isError && (
                <p className="text-xs text-red-500">{(grantPermMutation.error as Error).message}</p>
              )}
            </div>
          )}
        </div>
      )}

      {/* Certificate */}
      {tab === 'certificate' && (
        <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-5 space-y-4">
          <div className="flex items-center justify-between">
            <h2 className="text-sm font-semibold text-gray-700">Device Certificate</h2>
            {isAdmin && cert && (
              <button
                onClick={() => { if (confirm('Renew certificate? This resets the 1-year validity period.')) renewCertMutation.mutate(); }}
                disabled={renewCertMutation.isPending}
                className="px-4 py-1.5 bg-indigo-600 text-white text-xs font-medium rounded-xl hover:bg-indigo-700 disabled:opacity-50 transition-colors"
              >
                {renewCertMutation.isPending ? 'Renewing...' : 'Renew Certificate'}
              </button>
            )}
          </div>

          {!cert ? (
            <p className="text-sm text-gray-400 py-4 text-center">No certificate found.</p>
          ) : (
            <div className="space-y-3">
              {/* Expiry indicator */}
              <div className={`rounded-xl p-4 ${
                cert.days_until_expiry <= 30
                  ? 'bg-red-50 border border-red-200'
                  : cert.days_until_expiry <= 90
                  ? 'bg-amber-50 border border-amber-200'
                  : 'bg-green-50 border border-green-200'
              }`}>
                <div className="flex items-center justify-between mb-2">
                  <span className="text-sm font-semibold">
                    {cert.days_until_expiry <= 0 ? '⛔ Certificate Expired' :
                     cert.days_until_expiry <= 30 ? '⚠️ Expiring Soon' :
                     cert.days_until_expiry <= 90 ? '🔔 Expiry Approaching' :
                     '✅ Certificate Valid'}
                  </span>
                  <span className={`text-xs font-bold ${
                    cert.days_until_expiry <= 30 ? 'text-red-600' :
                    cert.days_until_expiry <= 90 ? 'text-amber-600' :
                    'text-green-600'
                  }`}>
                    {cert.days_until_expiry > 0 ? `${cert.days_until_expiry} days remaining` : 'Expired'}
                  </span>
                </div>
                {/* Progress bar */}
                <div className="w-full bg-white/60 rounded-full h-2">
                  <div
                    className={`h-2 rounded-full transition-all ${
                      cert.days_until_expiry <= 30 ? 'bg-red-500' :
                      cert.days_until_expiry <= 90 ? 'bg-amber-500' : 'bg-green-500'
                    }`}
                    style={{ width: `${Math.min(100, Math.max(0, (cert.days_until_expiry / 365) * 100))}%` }}
                  />
                </div>
              </div>

              <div className="grid grid-cols-2 gap-3">
                {[
                  { label: 'Certificate ID', value: cert.id,     mono: true },
                  { label: 'Status',         value: cert.is_valid ? 'Valid' : 'Invalid' },
                  { label: 'Issued',         value: new Date(cert.issued_at).toLocaleDateString('en-US') },
                  { label: 'Expires',        value: new Date(cert.expires_at).toLocaleDateString('en-US') },
                  ...(cert.renewed_at ? [{ label: 'Last Renewed', value: new Date(cert.renewed_at).toLocaleDateString('en-US') }] : []),
                ].map(({ label, value, mono }) => (
                  <div key={label} className="bg-gray-50 rounded-xl px-4 py-3">
                    <p className="text-xs text-gray-400 mb-0.5">{label}</p>
                    <p className={`text-gray-800 font-medium truncate ${mono ? 'font-mono text-xs' : 'text-sm'}`}>{value}</p>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
