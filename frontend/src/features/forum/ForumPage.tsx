import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { Link } from 'react-router-dom';
import { getCategories, getTopics } from '../../api/forum';
import type { TopicsQuery } from '../../types/forum';

function timeAgo(dateStr: string) {
  const diff = Date.now() - new Date(dateStr).getTime();
  const m = Math.floor(diff / 60000);
  if (m < 1) return 'just now';
  if (m < 60) return `${m}m ago`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}h ago`;
  const d = Math.floor(h / 24);
  return `${d}d ago`;
}

function Avatar({ name, url }: { name: string; url: string }) {
  if (url && !url.includes('placeholder')) {
    return <img src={url} alt={name} className="w-8 h-8 rounded-full object-cover" />;
  }
  const initials = name.split(' ').map((w) => w[0]).join('').slice(0, 2).toUpperCase();
  return (
    <div className="w-8 h-8 rounded-full bg-indigo-100 text-indigo-600 text-xs font-bold flex items-center justify-center flex-shrink-0">
      {initials}
    </div>
  );
}

export function ForumPage() {
  const [selectedCategory, setSelectedCategory] = useState<string>('');
  const [search, setSearch] = useState('');
  const [searchInput, setSearchInput] = useState('');
  const [sort, setSort] = useState<'latest' | 'popular'>('latest');
  const [page, setPage] = useState(1);

  const { data: categoriesData } = useQuery({
    queryKey: ['forum', 'categories'],
    queryFn: getCategories,
  });

  const query: TopicsQuery = {
    category: selectedCategory || undefined,
    search: search || undefined,
    sort,
    page,
    per_page: 20,
  };

  const { data: topicsData, isLoading } = useQuery({
    queryKey: ['forum', 'topics', query],
    queryFn: () => getTopics(query),
  });

  const categories = categoriesData?.data ?? [];
  const topics = topicsData?.data ?? [];
  const total = topicsData?.total ?? 0;
  const totalPages = Math.ceil(total / 20);

  function handleSearch(e: React.FormEvent) {
    e.preventDefault();
    setSearch(searchInput);
    setPage(1);
  }

  function handleCategoryClick(id: string) {
    setSelectedCategory(id === selectedCategory ? '' : id);
    setPage(1);
  }

  return (
    <div className="flex gap-6 max-w-6xl mx-auto w-full p-6">
      {/* Sidebar */}
      <aside className="w-56 flex-shrink-0 space-y-1">
        <div className="text-xs font-semibold text-gray-400 uppercase tracking-wider px-3 py-2">
          Categories
        </div>
        <button
          onClick={() => handleCategoryClick('')}
          className={`w-full text-left px-3 py-2 rounded-xl text-sm font-medium transition-colors flex items-center justify-between ${
            selectedCategory === '' ? 'bg-indigo-50 text-indigo-700' : 'text-gray-600 hover:bg-gray-100'
          }`}
        >
          <span className="flex items-center gap-2">
            <span>🌐</span> All Topics
          </span>
        </button>
        {categories.map((cat) => (
          <button
            key={cat.id}
            onClick={() => handleCategoryClick(cat.id)}
            className={`w-full text-left px-3 py-2 rounded-xl text-sm font-medium transition-colors flex items-center justify-between ${
              selectedCategory === cat.id
                ? 'bg-indigo-50 text-indigo-700'
                : 'text-gray-600 hover:bg-gray-100'
            }`}
          >
            <span className="flex items-center gap-2">
              <span>{cat.icon}</span>
              <span className="truncate">{cat.name}</span>
            </span>
            <span className="text-xs text-gray-400 ml-1">{cat.topic_count}</span>
          </button>
        ))}
      </aside>

      {/* Main */}
      <main className="flex-1 min-w-0 space-y-4">
        {/* Toolbar */}
        <div className="flex items-center gap-3">
          <form onSubmit={handleSearch} className="flex-1 relative">
            <input
              value={searchInput}
              onChange={(e) => setSearchInput(e.target.value)}
              placeholder="Search topics..."
              className="w-full pl-10 pr-4 py-2 rounded-xl border border-gray-200 bg-white text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300"
            />
            <svg className="absolute left-3 top-2.5 w-4 h-4 text-gray-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
            </svg>
          </form>
          <select
            value={sort}
            onChange={(e) => { setSort(e.target.value as 'latest' | 'popular'); setPage(1); }}
            className="px-3 py-2 rounded-xl border border-gray-200 bg-white text-sm text-gray-600 focus:outline-none focus:ring-2 focus:ring-indigo-300"
          >
            <option value="latest">Latest</option>
            <option value="popular">Popular</option>
          </select>
          <Link
            to="/forum/new"
            className="px-4 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 transition-colors whitespace-nowrap"
          >
            + New Post
          </Link>
        </div>

        {/* Topic List */}
        {isLoading ? (
          <div className="space-y-3">
            {[...Array(5)].map((_, i) => (
              <div key={i} className="h-20 bg-gray-100 rounded-2xl animate-pulse" />
            ))}
          </div>
        ) : topics.length === 0 ? (
          <div className="text-center py-20 text-gray-400">
            <div className="text-4xl mb-3">💬</div>
            <div className="text-sm">No topics yet</div>
          </div>
        ) : (
          <div className="space-y-2">
            {topics.map((topic) => (
              <Link
                key={topic.id}
                to={`/forum/topics/${topic.id}`}
                className="block bg-white rounded-2xl border border-gray-100 shadow-sm px-5 py-4 hover:border-indigo-200 hover:shadow-md transition-all group"
              >
                <div className="flex items-start gap-3">
                  <Avatar name={topic.author.name} url={topic.author.avatar_url} />
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-2 flex-wrap mb-1">
                      {topic.is_pinned && (
                        <span className="text-xs bg-amber-100 text-amber-700 px-2 py-0.5 rounded-full font-medium">📌 Pinned</span>
                      )}
                      {topic.is_locked && (
                        <span className="text-xs bg-gray-100 text-gray-500 px-2 py-0.5 rounded-full font-medium">🔒 Locked</span>
                      )}
                      <h3 className="text-sm font-semibold text-gray-900 group-hover:text-indigo-600 transition-colors truncate">
                        {topic.title}
                      </h3>
                    </div>
                    <p className="text-xs text-gray-500 line-clamp-1 mb-2">{topic.content_excerpt}</p>
                    <div className="flex items-center gap-3 flex-wrap">
                      {topic.tags.map((tag) => (
                        <span key={tag.id} className="text-xs bg-gray-100 text-gray-500 px-2 py-0.5 rounded-full">
                          {tag.name}
                        </span>
                      ))}
                      <span className="text-xs text-gray-400 ml-auto">{topic.author.name}</span>
                      <span className="text-xs text-gray-400">{timeAgo(topic.created_at)}</span>
                    </div>
                  </div>
                  <div className="flex flex-col items-end gap-1 text-xs text-gray-400 flex-shrink-0 ml-2">
                    <span className="flex items-center gap-1">
                      <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 12h.01M12 12h.01M16 12h.01M21 12c0 4.418-4.03 8-9 8a9.863 9.863 0 01-4.255-.949L3 20l1.395-3.72C3.512 15.042 3 13.574 3 12c0-4.418 4.03-8 9-8s9 3.582 9 8z" />
                      </svg>
                      {topic.reply_count}
                    </span>
                    <span className="flex items-center gap-1">
                      <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z" />
                      </svg>
                      {topic.view_count}
                    </span>
                  </div>
                </div>
              </Link>
            ))}
          </div>
        )}

        {/* Pagination */}
        {totalPages > 1 && (
          <div className="flex items-center justify-center gap-2 pt-2">
            <button
              disabled={page <= 1}
              onClick={() => setPage((p) => p - 1)}
              className="px-3 py-1.5 text-sm rounded-lg border border-gray-200 text-gray-600 hover:bg-gray-50 disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
            >
              Previous
            </button>
            <span className="text-sm text-gray-500">
              {page} / {totalPages}
            </span>
            <button
              disabled={page >= totalPages}
              onClick={() => setPage((p) => p + 1)}
              className="px-3 py-1.5 text-sm rounded-lg border border-gray-200 text-gray-600 hover:bg-gray-50 disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
            >
              Next
            </button>
          </div>
        )}
      </main>
    </div>
  );
}
