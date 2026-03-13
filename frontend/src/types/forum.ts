export interface Author {
  id: string;
  name: string;
  avatar_url: string;
}

export interface Tag {
  id: string;
  name: string;
  slug: string;
}

export interface ReactionCount {
  emoji: string;
  count: number;
  reacted_by_me: boolean;
}

export interface Category {
  id: string;
  name: string;
  slug: string;
  color: string;
  icon: string;
  display_order: number;
  topic_count: number;
  created_at: string;
}

export interface TopicSummary {
  id: string;
  category_id: string;
  author: Author;
  title: string;
  content_excerpt: string;
  is_pinned: boolean;
  is_locked: boolean;
  is_hidden: boolean;
  view_count: number;
  reply_count: number;
  tags: Tag[];
  reaction_counts: ReactionCount[];
  created_at: string;
  updated_at: string;
}

export interface TopicDetail extends TopicSummary {
  content: string;
  is_bookmarked: boolean;
}

export interface Reply {
  id: string;
  topic_id: string;
  author: Author;
  parent_id: string | null;
  content: string;
  is_hidden: boolean;
  is_solution: boolean;
  reaction_counts: ReactionCount[];
  children_count: number;
  created_at: string;
  updated_at: string;
}

export interface PaginatedResponse<T> {
  data: T[];
  total: number;
  page: number;
  per_page: number;
}

export interface TopicsQuery {
  category?: string;
  tag?: string;
  search?: string;
  sort?: 'latest' | 'popular';
  page?: number;
  per_page?: number;
}
