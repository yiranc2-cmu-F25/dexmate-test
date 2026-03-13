import type { FeedItemType, PlatformSummary, SystemStats, UserStats } from '../types/dashboard';
import type { FeedItem } from '../types/dashboard';

const BASE = 'http://localhost:8080/api/dashboard';

async function handleResponse<T>(res: Response): Promise<T> {
  if (!res.ok) {
    const text = await res.text().catch(() => res.statusText);
    throw new Error(text || res.statusText);
  }
  return res.json();
}

function authHeaders(token: string) {
  return { Authorization: `Bearer ${token}` };
}

// ── Summary ──────────────────────────────────────────────────────────────────

export async function getSummary(): Promise<PlatformSummary> {
  const res = await fetch(`${BASE}/summary`).then(handleResponse<any>);
  const d = res.data ?? res;
  return {
    forum_topic_count:      d.forum?.topic_count      ?? 0,
    forum_reply_count:      d.forum?.reply_count       ?? 0,
    wiki_page_count:        d.wiki?.page_count         ?? 0,
    software_package_count: d.software?.package_count  ?? 0,
    total_downloads:        d.software?.total_downloads ?? 0,
    registered_users:       d.users?.total_count       ?? 0,
  };
}

// ── Personal stats ────────────────────────────────────────────────────────────

export async function getUserStats(token: string): Promise<UserStats> {
  const res = await fetch(`${BASE}/me`, { headers: authHeaders(token) }).then(handleResponse<any>);
  const d = res.data ?? res;
  return {
    topic_count:          d.topics_created   ?? 0,
    reply_count:          d.replies_posted   ?? 0,
    bookmark_count:       d.bookmarks        ?? 0,
    reaction_given_count: d.reactions_given  ?? 0,
    wiki_page_count:      0,
    software_review_count: d.reviews_written ?? 0,
    joined_group_count:   d.groups_count     ?? 0,
    joined_at:            new Date().toISOString(),
  };
}

// ── Activity feed ─────────────────────────────────────────────────────────────

const EVENT_TYPE_MAP: Record<string, FeedItemType> = {
  forum_topic_created:  'forum_topic',
  forum_reply:          'forum_reply',
  wiki_published:       'wiki_page',
  software_released:    'software_release',
  group_member_joined:  'group_joined',
  robot_connected:      'robot_registered',
  robot_disconnected:   'robot_registered',
};

export async function getFeed(token: string, limit = 20): Promise<FeedItem[]> {
  const res = await fetch(`${BASE}/feed?limit=${limit}`, { headers: authHeaders(token) }).then(handleResponse<any>);
  const d = res.data ?? res;
  const items: any[] = Array.isArray(d) ? d : (d.items ?? []);
  return items.map((item: any): FeedItem => ({
    id:         item.id,
    type:       EVENT_TYPE_MAP[item.type] ?? 'forum_topic',
    title:      item.title ?? '',
    excerpt:    item.body  ?? undefined,
    url:        item.url   ?? '',
    actor_name: item.actor?.name ?? 'Unknown',
    actor_id:   item.actor?.id   ?? '',
    created_at: item.created_at  ?? new Date().toISOString(),
  }));
}

// ── System stats ──────────────────────────────────────────────────────────────

export async function getSystemStats(token: string): Promise<SystemStats> {
  const res = await fetch(`${BASE}/system`, { headers: authHeaders(token) }).then(handleResponse<any>);
  const d = res.data ?? res;
  return {
    total_users:            d.users?.total            ?? 0,
    active_users_today:     d.users?.active           ?? 0,
    active_users_week:      d.users?.active           ?? 0,
    total_forum_topics:     d.forum?.topics           ?? 0,
    total_forum_replies:    d.forum?.replies          ?? 0,
    total_wiki_pages:       d.wiki?.total             ?? 0,
    total_software_packages: d.software?.packages     ?? 0,
    total_robots:           d.robots?.total           ?? 0,
    total_groups:           d.groups?.total           ?? 0,
    pending_reports:        d.forum?.reports_pending  ?? 0,
  };
}
