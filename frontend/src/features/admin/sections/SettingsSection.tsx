import { useState, useEffect } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { getSettings, bulkUpdateSettings } from '../../../api/admin';
import type { SystemSetting } from '../../../types/admin';
import { useAuthStore } from '../../../store/authStore';

function formatDate(iso: string) {
  return new Date(iso).toLocaleDateString('en-US', {
    month: 'short', day: 'numeric', year: 'numeric',
    hour: '2-digit', minute: '2-digit',
  });
}

export function SettingsSection() {
  const { accessToken } = useAuthStore();
  const qc = useQueryClient();
  const [localValues, setLocalValues] = useState<Record<string, string>>({});
  const [dirty, setDirty] = useState(false);
  const [newKey, setNewKey] = useState('');
  const [newValue, setNewValue] = useState('');

  const { data: settings = [], isLoading } = useQuery({
    queryKey: ['admin-settings'],
    queryFn: () => getSettings(accessToken!),
    enabled: !!accessToken,
  });

  useEffect(() => {
    if (settings.length === 0) return;
    const map: Record<string, string> = {};
    settings.forEach((s) => { map[s.key] = s.value; });
    setLocalValues(map);
    setDirty(false);
  }, [settings]);

  const saveMutation = useMutation({
    mutationFn: () =>
      bulkUpdateSettings(accessToken!, {
        settings: Object.entries(localValues).map(([key, value]) => ({ key, value })),
      }),
    onSuccess: (updated) => {
      qc.setQueryData<SystemSetting[]>(['admin-settings'], updated);
      setDirty(false);
    },
  });

  function handleChange(key: string, value: string) {
    setLocalValues((prev) => ({ ...prev, [key]: value }));
    setDirty(true);
  }

  function addNewKey() {
    if (!newKey.trim()) return;
    setLocalValues((prev) => ({ ...prev, [newKey.trim()]: newValue }));
    setDirty(true);
    setNewKey('');
    setNewValue('');
  }

  if (isLoading) {
    return (
      <div className="space-y-3">
        {[...Array(4)].map((_, i) => (
          <div key={i} className="h-16 bg-gray-100 rounded-2xl animate-pulse" />
        ))}
      </div>
    );
  }

  const allKeys = Array.from(new Set([...settings.map((s) => s.key), ...Object.keys(localValues)])).sort();
  const settingsMeta = Object.fromEntries(settings.map((s) => [s.key, s]));

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <p className="text-sm text-gray-500">{allKeys.length} setting{allKeys.length !== 1 ? 's' : ''}</p>
      </div>

      {/* Settings list */}
      <div className="bg-white rounded-2xl border border-gray-100 shadow-sm overflow-hidden">
        <div className="divide-y divide-gray-50">
          {allKeys.map((key) => {
            const meta: SystemSetting | undefined = settingsMeta[key];
            const value = localValues[key] ?? '';
            const changed = meta ? value !== meta.value : true;
            return (
              <div key={key} className={`px-5 py-4 transition-colors ${changed ? 'bg-amber-50/30' : 'hover:bg-gray-50'}`}>
                <div className="flex items-start gap-4">
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-2 mb-1">
                      <code className="text-sm font-semibold text-gray-800 font-mono">{key}</code>
                      {changed && (
                        <span className="text-xs bg-amber-100 text-amber-700 px-1.5 py-0.5 rounded-full font-medium">
                          Modified
                        </span>
                      )}
                      {meta?.description && (
                        <span className="text-xs text-gray-400">{meta.description}</span>
                      )}
                    </div>
                    <input
                      value={value}
                      onChange={(e) => handleChange(key, e.target.value)}
                      className="w-full px-3 py-2 rounded-xl border border-gray-200 text-sm font-mono focus:outline-none focus:ring-2 focus:ring-indigo-300 bg-white"
                    />
                  </div>
                  {meta && (
                    <span className="text-xs text-gray-400 flex-shrink-0 mt-7">
                      Updated {formatDate(meta.updated_at)}
                    </span>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      </div>

      {/* Add new key */}
      <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-4">
        <p className="text-xs font-semibold text-gray-500 uppercase tracking-wide mb-3">Add New Setting</p>
        <div className="flex gap-3">
          <input
            value={newKey}
            onChange={(e) => setNewKey(e.target.value)}
            placeholder="setting_key"
            className="flex-1 px-3 py-2 rounded-xl border border-gray-200 text-sm font-mono focus:outline-none focus:ring-2 focus:ring-indigo-300"
          />
          <input
            value={newValue}
            onChange={(e) => setNewValue(e.target.value)}
            placeholder="value"
            className="flex-1 px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300"
          />
          <button
            onClick={addNewKey}
            disabled={!newKey.trim()}
            className="px-4 py-2 bg-gray-800 text-white text-sm font-medium rounded-xl hover:bg-gray-900 disabled:opacity-40 transition-colors"
          >
            Add
          </button>
        </div>
      </div>

      {/* Save bar */}
      {dirty && (
        <div className="sticky bottom-4 flex justify-end">
          <div className="bg-white border border-gray-200 rounded-2xl shadow-lg px-4 py-3 flex items-center gap-3">
            <span className="text-sm text-gray-600">Unsaved changes</span>
            <button
              onClick={() => {
                const map: Record<string, string> = {};
                settings.forEach((s) => { map[s.key] = s.value; });
                setLocalValues(map);
                setDirty(false);
              }}
              className="text-sm text-gray-400 hover:text-gray-600"
            >
              Discard
            </button>
            <button
              onClick={() => saveMutation.mutate()}
              disabled={saveMutation.isPending}
              className="px-4 py-1.5 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 disabled:opacity-50 transition-colors"
            >
              {saveMutation.isPending ? 'Saving...' : 'Save All'}
            </button>
          </div>
        </div>
      )}

      {saveMutation.isError && (
        <p className="text-xs text-red-500 bg-red-50 rounded-lg px-4 py-2">
          {(saveMutation.error as Error).message}
        </p>
      )}
    </div>
  );
}
