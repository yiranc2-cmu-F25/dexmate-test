import { useState, useEffect } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { getPreferences, bulkUpdatePreferences } from '../../api/notification';
import type { NotificationPreference, NotificationKind } from '../../types/notification';
import { useAuthStore } from '../../store/authStore';

const KIND_META: Record<NotificationKind, { label: string; description: string; icon: string }> = {
  forum_reply:    { label: 'Forum Replies',    description: 'Someone replied to your topic or reply',   icon: '💬' },
  forum_mention:  { label: 'Forum Mentions',   description: 'Someone mentioned you with @username',      icon: '@'  },
  forum_reaction: { label: 'Forum Reactions',  description: 'Someone reacted to your post',              icon: '❤️' },
  wiki_comment:   { label: 'Wiki Comments',    description: 'Activity on wiki pages you authored',       icon: '📖' },
  group_invite:   { label: 'Group Invitations',description: 'You were invited to join a group',          icon: '👥' },
  group_joined:   { label: 'Group Joins',      description: 'Someone joined a group you manage',         icon: '✅' },
  robot_alert:    { label: 'Robot Alerts',     description: 'Status changes or errors on your robots',   icon: '🤖' },
  system:         { label: 'System',           description: 'Platform announcements and updates',         icon: '🔔' },
};

const CHANNELS = ['in_app', 'email', 'sms'] as const;
const CHANNEL_LABEL: Record<typeof CHANNELS[number], string> = {
  in_app: 'In-App',
  email:  'Email',
  sms:    'SMS',
};

type Channel = typeof CHANNELS[number];
type PrefsMap = Record<string, Record<Channel, boolean>>;

function Toggle({
  checked,
  onChange,
  disabled,
}: {
  checked: boolean;
  onChange: (v: boolean) => void;
  disabled?: boolean;
}) {
  return (
    <button
      onClick={() => !disabled && onChange(!checked)}
      disabled={disabled}
      className={`relative w-9 h-5 rounded-full transition-colors focus:outline-none ${
        checked ? 'bg-indigo-600' : 'bg-gray-200'
      } ${disabled ? 'opacity-40 cursor-not-allowed' : 'cursor-pointer'}`}
    >
      <span
        className={`absolute top-0.5 left-0.5 w-4 h-4 bg-white rounded-full shadow transition-transform ${
          checked ? 'translate-x-4' : 'translate-x-0'
        }`}
      />
    </button>
  );
}

export function NotificationPreferencesPage() {
  const { accessToken } = useAuthStore();
  const qc = useQueryClient();
  const [localPrefs, setLocalPrefs] = useState<PrefsMap>({});
  const [dirty, setDirty] = useState(false);

  const { data: prefs = [], isLoading } = useQuery({
    queryKey: ['notification-preferences'],
    queryFn: () => getPreferences(accessToken!),
    enabled: !!accessToken,
  });

  // Initialize local state from fetched prefs
  useEffect(() => {
    if (prefs.length === 0) return;
    const map: PrefsMap = {};
    prefs.forEach((p) => {
      map[p.kind] = { in_app: p.in_app, email: p.email, sms: p.sms };
    });
    setLocalPrefs(map);
    setDirty(false);
  }, [prefs]);

  const saveMutation = useMutation({
    mutationFn: () => {
      const preferences = Object.entries(localPrefs).map(([kind, channels]) => ({
        kind: kind as NotificationKind,
        ...channels,
      }));
      return bulkUpdatePreferences(accessToken!, { preferences });
    },
    onSuccess: (updated) => {
      qc.setQueryData<NotificationPreference[]>(['notification-preferences'], updated);
      setDirty(false);
    },
  });

  function toggle(kind: string, channel: Channel, value: boolean) {
    setLocalPrefs((prev) => ({
      ...prev,
      [kind]: { ...prev[kind], [channel]: value },
    }));
    setDirty(true);
  }

  function disableAll(kind: string) {
    setLocalPrefs((prev) => ({
      ...prev,
      [kind]: { in_app: false, email: false, sms: false },
    }));
    setDirty(true);
  }

  function enableAll(kind: string) {
    setLocalPrefs((prev) => ({
      ...prev,
      [kind]: { in_app: true, email: true, sms: true },
    }));
    setDirty(true);
  }

  // All kinds from fetched data, fall back to KIND_META keys
  const kinds = prefs.length > 0
    ? prefs.map((p) => p.kind)
    : (Object.keys(KIND_META) as NotificationKind[]);

  if (isLoading) {
    return (
      <div className="space-y-3">
        {[...Array(4)].map((_, i) => (
          <div key={i} className="h-20 bg-gray-100 rounded-2xl animate-pulse" />
        ))}
      </div>
    );
  }

  return (
    <div className="space-y-4">
      {/* Column headers */}
      <div className="flex items-center px-5 py-2">
        <div className="flex-1" />
        {CHANNELS.map((ch) => (
          <div key={ch} className="w-16 text-center text-xs font-semibold text-gray-400 uppercase tracking-wide">
            {CHANNEL_LABEL[ch]}
          </div>
        ))}
        <div className="w-16" />
      </div>

      {/* Rows */}
      {kinds.map((kind) => {
        const meta = KIND_META[kind] ?? { label: kind, description: '', icon: '🔔' };
        const row = localPrefs[kind] ?? { in_app: true, email: false, sms: false };
        const allOff = !row.in_app && !row.email && !row.sms;
        const allOn  = row.in_app && row.email && row.sms;

        return (
          <div
            key={kind}
            className="bg-white rounded-2xl border border-gray-100 shadow-sm px-5 py-4 flex items-center"
          >
            <div className="flex items-center gap-3 flex-1 min-w-0">
              <span className="text-xl w-8 text-center">{meta.icon}</span>
              <div>
                <p className="text-sm font-medium text-gray-900">{meta.label}</p>
                <p className="text-xs text-gray-500">{meta.description}</p>
              </div>
            </div>

            {CHANNELS.map((ch) => (
              <div key={ch} className="w-16 flex justify-center">
                <Toggle
                  checked={row[ch]}
                  onChange={(v) => toggle(kind, ch, v)}
                />
              </div>
            ))}

            {/* Quick toggle all */}
            <div className="w-16 flex justify-center">
              <button
                onClick={() => (allOff ? enableAll(kind) : disableAll(kind))}
                className={`text-xs font-medium px-2 py-1 rounded-lg transition-colors ${
                  allOff
                    ? 'text-indigo-600 hover:bg-indigo-50'
                    : 'text-gray-400 hover:bg-gray-100'
                }`}
              >
                {allOn ? 'Off' : allOff ? 'On' : 'Off'}
              </button>
            </div>
          </div>
        );
      })}

      {/* Save bar */}
      {dirty && (
        <div className="sticky bottom-4 flex justify-end">
          <div className="bg-white border border-gray-200 rounded-2xl shadow-lg px-4 py-3 flex items-center gap-3">
            <span className="text-sm text-gray-600">You have unsaved changes</span>
            <button
              onClick={() => {
                const map: PrefsMap = {};
                prefs.forEach((p) => { map[p.kind] = { in_app: p.in_app, email: p.email, sms: p.sms }; });
                setLocalPrefs(map);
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
              {saveMutation.isPending ? 'Saving...' : 'Save'}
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
