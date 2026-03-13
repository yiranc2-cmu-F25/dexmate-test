import { useState } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { getTree, searchPages } from '../../api/wiki';
import type { WikiTreeNode } from '../../types/wiki';
import { useAuthStore } from '../../store/authStore';

function TreeNode({ node, depth = 0 }: { node: WikiTreeNode; depth?: number }) {
  const [expanded, setExpanded] = useState(depth < 1);
  const hasChildren = node.children.length > 0;

  return (
    <div>
      <div
        className="flex items-center gap-1.5 group"
        style={{ paddingLeft: `${depth * 16 + 8}px` }}
      >
        {hasChildren ? (
          <button
            onClick={() => setExpanded((v) => !v)}
            className="w-4 h-4 flex items-center justify-center text-gray-400 hover:text-gray-600 flex-shrink-0"
          >
            <svg
              className={`w-3 h-3 transition-transform ${expanded ? 'rotate-90' : ''}`}
              fill="none" viewBox="0 0 24 24" stroke="currentColor"
            >
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
            </svg>
          </button>
        ) : (
          <div className="w-4 h-4 flex-shrink-0 flex items-center justify-center">
            <div className="w-1 h-1 rounded-full bg-gray-300" />
          </div>
        )}
        <Link
          to={`/wiki/${node.page.slug}`}
          className="flex-1 py-1.5 pr-2 text-sm text-gray-700 hover:text-indigo-600 transition-colors truncate"
        >
          {node.page.title}
        </Link>
        {node.page.status === 'draft' && (
          <span className="text-xs bg-amber-100 text-amber-600 px-1.5 py-0.5 rounded font-medium flex-shrink-0">
            Draft
          </span>
        )}
      </div>
      {expanded && hasChildren && (
        <div>
          {node.children.map((child) => (
            <TreeNode key={child.page.id} node={child} depth={depth + 1} />
          ))}
        </div>
      )}
    </div>
  );
}

export function WikiPage() {
  const navigate = useNavigate();
  const { user } = useAuthStore();
  const [search, setSearch] = useState('');
  const [searchInput, setSearchInput] = useState('');

  const { data: treeData, isLoading } = useQuery({
    queryKey: ['wiki', 'tree'],
    queryFn: getTree,
  });

  const { data: searchData } = useQuery({
    queryKey: ['wiki', 'search', search],
    queryFn: () => searchPages(search),
    enabled: search.length > 1,
  });

  const tree = treeData?.data ?? [];
  const searchResults = searchData?.data ?? [];
  const canCreate = !!user?.email?.endsWith('@dexmate.ai') || user?.role === 'admin';

  function handleSearch(e: React.FormEvent) {
    e.preventDefault();
    setSearch(searchInput);
  }

  return (
    <div className="flex gap-0 max-w-6xl mx-auto w-full p-6">
      {/* Sidebar */}
      <aside className="w-64 flex-shrink-0 mr-6">
        <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-4 sticky top-24">
          <div className="flex items-center justify-between mb-3">
            <span className="text-xs font-semibold text-gray-400 uppercase tracking-wider">Pages</span>
            {canCreate && (
              <Link
                to="/wiki/new"
                className="text-xs text-indigo-600 hover:text-indigo-700 font-medium transition-colors"
              >
                + New
              </Link>
            )}
          </div>
          {isLoading ? (
            <div className="space-y-2">
              {[...Array(5)].map((_, i) => (
                <div key={i} className="h-6 bg-gray-100 rounded animate-pulse" />
              ))}
            </div>
          ) : tree.length === 0 ? (
            <p className="text-xs text-gray-400 py-2">No pages yet.</p>
          ) : (
            <div className="space-y-0.5">
              {tree.map((node) => (
                <TreeNode key={node.page.id} node={node} />
              ))}
            </div>
          )}
        </div>
      </aside>

      {/* Main */}
      <main className="flex-1 min-w-0 space-y-5">
        {/* Header */}
        <div className="flex items-center gap-3">
          <form onSubmit={handleSearch} className="flex-1 relative">
            <input
              value={searchInput}
              onChange={(e) => setSearchInput(e.target.value)}
              placeholder="Search wiki..."
              className="w-full pl-10 pr-4 py-2 rounded-xl border border-gray-200 bg-white text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300"
            />
            <svg className="absolute left-3 top-2.5 w-4 h-4 text-gray-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
            </svg>
          </form>
          {canCreate && (
            <Link
              to="/wiki/new"
              className="px-4 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 transition-colors whitespace-nowrap"
            >
              + New Page
            </Link>
          )}
        </div>

        {/* Search results */}
        {search && (
          <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-5">
            <div className="flex items-center justify-between mb-3">
              <h2 className="text-sm font-semibold text-gray-700">
                Results for "{search}"
              </h2>
              <button
                onClick={() => { setSearch(''); setSearchInput(''); }}
                className="text-xs text-gray-400 hover:text-gray-600"
              >
                Clear
              </button>
            </div>
            {searchResults.length === 0 ? (
              <p className="text-sm text-gray-400 py-2">No results found.</p>
            ) : (
              <div className="divide-y divide-gray-50">
                {searchResults.map((page) => (
                  <Link
                    key={page.id}
                    to={`/wiki/${page.slug}`}
                    className="block py-3 hover:text-indigo-600 transition-colors group"
                  >
                    <div className="flex items-center gap-2">
                      <span className="text-sm font-medium text-gray-800 group-hover:text-indigo-600">{page.title}</span>
                      {page.status === 'draft' && (
                        <span className="text-xs bg-amber-100 text-amber-600 px-1.5 py-0.5 rounded">Draft</span>
                      )}
                    </div>
                    <p className="text-xs text-gray-400 mt-0.5">/wiki/{page.slug}</p>
                  </Link>
                ))}
              </div>
            )}
          </div>
        )}

        {/* Welcome card (shown when not searching) */}
        {!search && (
          <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-8 text-center">
            <div className="text-5xl mb-4">📖</div>
            <h1 className="text-2xl font-bold text-gray-900 mb-2">DexHub Wiki</h1>
            <p className="text-sm text-gray-500 max-w-md mx-auto mb-6">
              A collaborative knowledge base. Browse pages in the sidebar or search for what you need.
            </p>
            <div className="flex items-center justify-center gap-3">
              {tree.length > 0 && (
                <button
                  onClick={() => navigate(`/wiki/${tree[0].page.slug}`)}
                  className="px-5 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 transition-colors"
                >
                  Browse →
                </button>
              )}
              {canCreate && (
                <Link
                  to="/wiki/new"
                  className="px-5 py-2 border border-gray-200 text-sm font-medium rounded-xl text-gray-600 hover:bg-gray-50 transition-colors"
                >
                  Create a page
                </Link>
              )}
            </div>
          </div>
        )}

        {/* All pages grid (when not searching) */}
        {!search && tree.length > 0 && (
          <div>
            <h2 className="text-sm font-semibold text-gray-500 mb-3">All Pages</h2>
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              {tree.map((node) => (
                <Link
                  key={node.page.id}
                  to={`/wiki/${node.page.slug}`}
                  className="bg-white rounded-2xl border border-gray-100 shadow-sm p-4 hover:border-indigo-200 hover:shadow-md transition-all group"
                >
                  <div className="flex items-start justify-between gap-2">
                    <div className="min-w-0">
                      <h3 className="text-sm font-semibold text-gray-800 group-hover:text-indigo-600 transition-colors truncate">
                        {node.page.title}
                      </h3>
                      <p className="text-xs text-gray-400 mt-0.5 truncate">/wiki/{node.page.slug}</p>
                    </div>
                    <div className="flex flex-col items-end gap-1 flex-shrink-0">
                      {node.page.status === 'draft' && (
                        <span className="text-xs bg-amber-100 text-amber-600 px-1.5 py-0.5 rounded font-medium">Draft</span>
                      )}
                      {node.page.children_count > 0 && (
                        <span className="text-xs text-gray-400">{node.page.children_count} sub-pages</span>
                      )}
                    </div>
                  </div>
                  <div className="flex items-center gap-2 mt-3 text-xs text-gray-400">
                    <span>v{node.page.current_version}</span>
                    <span>·</span>
                    <span>by {node.page.author.name}</span>
                  </div>
                </Link>
              ))}
            </div>
          </div>
        )}
      </main>
    </div>
  );
}
