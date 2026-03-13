import { useEffect, useRef } from 'react';
import { useQueryClient } from '@tanstack/react-query';

const WS_URL = 'ws://localhost:8080/api/notifications/ws';

/**
 * Connects to the notification WebSocket and invalidates TanStack Query
 * caches whenever a new notification arrives, keeping the UI in sync.
 *
 * Expected server message format:
 *   { "type": "notification", "data": { ...NotificationItem } }
 *   { "type": "read",         "data": { "id": "..." } }
 *   { "type": "read_all" }
 *   { "type": "deleted",      "data": { "id": "..." } }
 */
export function useNotificationSocket(token: string | null) {
  const qc = useQueryClient();
  const wsRef = useRef<WebSocket | null>(null);
  const retryRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    if (!token) return;

    let active = true;

    function connect() {
      if (!active) return;

      const ws = new WebSocket(`${WS_URL}?token=${encodeURIComponent(token!)}`);
      wsRef.current = ws;

      ws.onmessage = (event) => {
        try {
          const msg = JSON.parse(event.data) as { type: string; data?: unknown };

          switch (msg.type) {
            case 'notification':
              // New notification arrived — refresh list and unread count
              qc.invalidateQueries({ queryKey: ['notifications'] });
              qc.invalidateQueries({ queryKey: ['notification-unread-count'] });
              break;

            case 'read':
            case 'read_all':
            case 'deleted':
            case 'cleared':
              qc.invalidateQueries({ queryKey: ['notifications'] });
              qc.invalidateQueries({ queryKey: ['notification-unread-count'] });
              break;

            default:
              break;
          }
        } catch {
          // ignore malformed messages
        }
      };

      ws.onclose = () => {
        if (!active) return;
        // Reconnect after 3 seconds
        retryRef.current = setTimeout(connect, 3000);
      };

      ws.onerror = () => {
        ws.close();
      };
    }

    connect();

    return () => {
      active = false;
      if (retryRef.current) clearTimeout(retryRef.current);
      wsRef.current?.close();
    };
  }, [token, qc]);
}
