export type WikiPageStatus = 'draft' | 'published';

export interface WikiAuthor {
  id: string;
  name: string;
  avatar_url: string;
}

export interface WikiPageSummary {
  id: string;
  parent_id: string | null;
  title: string;
  slug: string;
  status: WikiPageStatus;
  author: WikiAuthor;
  display_order: number;
  children_count: number;
  current_version: number;
  created_at: string;
  updated_at: string;
  published_at: string | null;
}

export interface WikiPageDetail extends WikiPageSummary {
  content: string;
}

export interface WikiVersion {
  id: string;
  page_id: string;
  version_num: number;
  title: string;
  content: string;
  editor: WikiAuthor;
  change_summary: string;
  created_at: string;
}

export interface WikiTreeNode {
  page: WikiPageSummary;
  children: WikiTreeNode[];
}

export interface WikiPaginatedResponse<T> {
  data: T[];
  total: number;
  page: number;
  per_page: number;
}
