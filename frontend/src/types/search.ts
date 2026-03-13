export interface SearchResultItem {
  id: string;
  title: string;
  excerpt?: string;
  url: string;
  type: 'topic' | 'wiki' | 'software' | 'robot' | 'user';
  created_at?: string;
}

export interface GlobalSearchResults {
  topics: SearchResultItem[];
  wiki_pages: SearchResultItem[];
  software: SearchResultItem[];
  users: SearchResultItem[];
}

export interface UserSearchResult {
  id: string;
  username: string;
  display_name?: string;
  email: string;
  avatar_url?: string;
  role: string;
}
