export interface PlatformSummary {
  forum_topic_count: number;
  forum_reply_count: number;
  wiki_page_count: number;
  software_package_count: number;
  total_downloads: number;
  registered_users: number;
}

export interface UserStats {
  topic_count: number;
  reply_count: number;
  bookmark_count: number;
  reaction_given_count: number;
  wiki_page_count: number;
  software_review_count: number;
  joined_group_count: number;
  joined_at: string;
}

export type FeedItemType =
  | 'forum_topic'
  | 'forum_reply'
  | 'wiki_page'
  | 'wiki_edit'
  | 'software_release'
  | 'software_review'
  | 'robot_registered'
  | 'group_joined'
  | 'group_created';

export interface FeedItem {
  id: string;
  type: FeedItemType;
  title: string;
  excerpt?: string;
  url: string;
  actor_name: string;
  actor_id: string;
  created_at: string;
}

export interface SystemStats {
  total_users: number;
  active_users_today: number;
  active_users_week: number;
  total_forum_topics: number;
  total_forum_replies: number;
  total_wiki_pages: number;
  total_software_packages: number;
  total_robots: number;
  total_groups: number;
  pending_reports: number;
  storage_used_mb?: number;
}
