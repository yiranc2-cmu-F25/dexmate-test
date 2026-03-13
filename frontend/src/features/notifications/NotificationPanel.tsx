import { useState, useRef, useEffect } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import {
  getNotifications,
  getUnreadCount,
  markAsRead,
  markAllRead,
  deleteNotification,
  clearAllNotifications,
} from '../../api/notification';
import type { NotificationItem } from '../../types/notification';
import { useAuthStore } from '../../store/authStore';

const KIND_ICON: Record<string, string> = {
  forum_reply:    '💬',
  forum_mention:  '@',
  forum_reaction: '❤️',
  wiki_comment:   '📖',
  group_invite:   '👥',
  group_joined:   '✅',
  robot_alert:    '🤖',
  system:         '🔔',
};

function timeAgo(iso: string) {
  const diff = Date.now() - new Date(iso).getTime();
  const m = Math.floor(diff / 60000);
  if (m < 1) return 'just now';
  if (m < 60) return `${m}m ago`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}h ago`;
  return `${Math.floor(h / 24)}d ago`;
}

function NotificationRow({
  item,
  token,
}: {
  item: NotificationItem;
  token: string;
}) {
  const qc = useQueryClient();

  const readMutation = useMutation({
    mutationFn: () => markAsRead(token, item.id),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['notifications'] });
      qc.invalidateQueries({ queryKey: ['notification-unread-count'] });
    },
  });

  const deleteMutation = useMutation({
    mutationFn: () => deleteNotification(token, item.id),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['notifications'] });
      qc.invalidateQueries({ queryKey: ['notification-unread-count'] });
    },
  });

  return (
    <div
      className={`group flex items-start gap-3 px-4 py-3 hover:bg-gray-50 transition-colors ${
        !item.read ? 'bg-indigo-50/40' : ''
      }`}
    >
      {/* Icon */}
      <div className={`w-8 h-8 rounded-full flex items-center justify-center text-sm flex-shrink-0 mt-0.5 ${
        !item.read ? 'bg-indigo-100' : 'bg-gray-100'
      }`}>
        {KIND_ICON[item.kind] ?? '🔔'}
      </div>

      {/* Body */}
      <div className="flex-1 min-w-0">
        <p className={`text-sm leading-snug ${!item.read ? 'font-medium text-gray-900' : 'text-gray-700'}`}>
          {item.title}
        </p>
        {item.body && (
          <p className="text-xs text-gray-500 mt-0.5 line-clamp-2">{item.body}</p>
        )}
        <p className="text-xs text-gray-400 mt-1">{timeAgo(item.created_at)}</p>
      </div>

      {/* Actions */}
      <div className="flex items-center gap-1 opacity-0 group-hover:opacity-100 transition-opacity flex-shrink-0">
        {!item.read && (
          <button
            onClick={() => readMutation.mutate()}
            disabled={readMutation.isPending}
            title="Mark as read"
            className="p-1 rounded text-indigo-400 hover:text-indigo-600 hover:bg-indigo-50 transition-colors"
          >
            <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
            </svg>
          </button>
        )}
        <button
          onClick={() => deleteMutation.mutate()}
          disabled={deleteMutation.isPending}
          title="Delete"
          className="p-1 rounded text-gray-400 hover:text-red-500 hover:bg-red-50 transition-colors"
        >
          <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
          </svg>
        </button>
      </div>

      {/* Unread dot */}
      {!item.read && (
        <div className="w-2 h-2 rounded-full bg-indigo-500 flex-shrink-0 mt-2" />
      )}
    </div>
  );
}

export function NotificationBell() {
  const { accessToken } = useAuthStore();
  const qc = useQueryClient();
  const [open, setOpen] = useState(false);
  const [unreadOnly, setUnreadOnly] = useState(false);
  const panelRef = useRef<HTMLDivElement>(null);

  // Unread badge count
  const { data: unreadData } = useQuery({
    queryKey: ['notification-unread-count'],
    queryFn: () => getUnreadCount(accessToken!),
    enabled: !!accessToken,
    refetchInterval: 30_000,
  });
  const unreadCount = unreadData?.count ?? 0;

  // Notification list
  const { data, isLoading } = useQuery({
    queryKey: ['notifications', { unread_only: unreadOnly }],
    queryFn: () => getNotifications(accessToken!, { unread_only: unreadOnly, per_page: 20 }),
    enabled: !!accessToken && open,
  });
  const notifications = data?.data ?? [];

  const markAllMutation = useMutation({
    mutationFn: () => markAllRead(accessToken!),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['notifications'] });
      qc.invalidateQueries({ queryKey: ['notification-unread-count'] });
    },
  });

  const clearAllMutation = useMutation({
    mutationFn: () => clearAllNotifications(accessToken!),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['notifications'] });
      qc.invalidateQueries({ queryKey: ['notification-unread-count'] });
    },
  });

  // Close on outside click
  useEffect(() => {
    function handleClick(e: MouseEvent) {
      if (panelRef.current && !panelRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    }
    if (open) document.addEventListener('mousedown', handleClick);
    return () => document.removeEventListener('mousedown', handleClick);
  }, [open]);

  return (
    <div className="relative" ref={panelRef}>
      {/* Bell button */}
      <button
        onClick={() => setOpen((v) => !v)}
        className="relative p-2 rounded-lg text-gray-400 hover:text-gray-600 hover:bg-gray-100 transition-colors"
        title="Notifications"
      >
        <svg className="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
            d="M15 17h5l-1.405-1.405A2.032 2.032 0 0118 14.158V11a6.002 6.002 0 00-4-5.659V5a2 2 0 10-4 0v.341C7.67 6.165 6 8.388 6 11v3.159c0 .538-.214 1.055-.595 1.436L4 17h5m6 0v1a3 3 0 11-6 0v-1m6 0H9" />
        </svg>
        {unreadCount > 0 && (
          <span className="absolute -top-0.5 -right-0.5 w-4 h-4 bg-indigo-600 text-white text-[10px] font-bold rounded-full flex items-center justify-center">
            {unreadCount > 9 ? '9+' : unreadCount}
          </span>
        )}
      </button>

      {/* Panel */}
      {open && (
        <div className="absolute right-0 top-full mt-2 w-96 bg-white rounded-2xl shadow-xl border border-gray-100 z-50 overflow-hidden">
          {/* Header */}
          <div className="flex items-center justify-between px-4 py-3 border-b border-gray-100">
            <h3 className="text-sm font-semibold text-gray-900">
              Notifications
              {unreadCount > 0 && (
                <span className="ml-2 text-xs bg-indigo-100 text-indigo-700 px-1.5 py-0.5 rounded-full font-medium">
                  {unreadCount} unread
                </span>
              )}
            </h3>
            <div className="flex items-center gap-2">
              {unreadCount > 0 && (
                <button
                  onClick={() => markAllMutation.mutate()}
                  disabled={markAllMutation.isPending}
                  className="text-xs text-indigo-600 hover:text-indigo-700 font-medium disabled:opacity-50"
                >
                  Mark all read
                </button>
              )}
              {notifications.length > 0 && (
                <button
                  onClick={() => {
                    if (confirm('Clear all notifications?')) clearAllMutation.mutate();
                  }}
                  disabled={clearAllMutation.isPending}
                  className="text-xs text-gray-400 hover:text-red-500 disabled:opacity-50"
                >
                  Clear all
                </button>
              )}
            </div>
          </div>

          {/* Filter tabs */}
          <div className="flex border-b border-gray-100">
            {[
              { label: 'All', value: false },
              { label: 'Unread', value: true },
            ].map(({ label, value }) => (
              <button
                key={label}
                onClick={() => setUnreadOnly(value)}
                className={`flex-1 py-2 text-xs font-medium transition-colors ${
                  unreadOnly === value
                    ? 'text-indigo-600 border-b-2 border-indigo-600'
                    : 'text-gray-500 hover:text-gray-700'
                }`}
              >
                {label}
              </button>
            ))}
          </div>

          {/* List */}
          <div className="max-h-[420px] overflow-y-auto divide-y divide-gray-50">
            {isLoading ? (
              <div className="py-8 flex justify-center">
                <div className="w-5 h-5 border-2 border-indigo-500 border-t-transparent rounded-full animate-spin" />
              </div>
            ) : notifications.length === 0 ? (
              <div className="py-10 text-center text-sm text-gray-400">
                <div className="text-3xl mb-2">🔔</div>
                {unreadOnly ? 'No unread notifications' : 'No notifications yet'}
              </div>
            ) : (
              notifications.map((n) => (
                <NotificationRow key={n.id} item={n} token={accessToken!} />
              ))
            )}
          </div>

          {/* Footer total */}
          {data && data.total > 20 && (
            <div className="px-4 py-2.5 border-t border-gray-100 text-center text-xs text-gray-400">
              Showing 20 of {data.total} notifications
            </div>
          )}
        </div>
      )}
    </div>
  );
}
