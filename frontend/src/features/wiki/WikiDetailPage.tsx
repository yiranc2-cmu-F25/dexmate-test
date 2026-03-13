import { useState } from 'react';
import { useParams, useNavigate, Link } from 'react-router-dom';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import {
  getPageBySlug,
  getChildren,
  getVersions,
  publishPage,
  unpublishPage,
  deletePage,
} from '../../api/wiki';
import { useAuthStore } from '../../store/authStore';

function timeAgo(dateStr: string) {
  const diff = Date.now() - new Date(dateStr).getTime();
  const m = Math.floor(diff / 60000);
  if (m < 1) return 'just now';
  if (m < 60) return `${m}m ago`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}h ago`;
  return `${Math.floor(h / 24)}d ago`;
}

export function WikiDetailPage() {
  const { slug } = useParams<{ slug: string }>();
  const navigate = useNavigate();
  const qc = useQueryClient();
  const { user, accessToken } = useAuthStore();
  const [showVersions, setShowVersions] = useState(false);

  const canEdit = !!user?.email?.endsWith('@dexmate.ai') || user?.role === 'admin';
  const canDelete = user?.role === 'admin';

  const { data: pageData, isLoading } = useQuery({
    queryKey: ['wiki', 'page', slug],
    queryFn: () => getPageBySlug(slug!),
    enabled: !!slug,
  });

  const page = pageData?.data;

  const { data: childrenData } = useQuery({
    queryKey: ['wiki', 'children', page?.id],
    queryFn: () => getChildren(page!.id),
    enabled: !!page?.id && page.children_count > 0,
  });

  const { data: versionsData } = useQuery({
    queryKey: ['wiki', 'versions', page?.id],
    queryFn: () => getVersions(page!.id),
    enabled: !!page?.id && showVersions,
  });

  const publishMutation = useMutation({
    mutationFn: (pub: boolean) =>
      pub ? publishPage(accessToken!, page!.id) : unpublishPage(accessToken!, page!.id),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['wiki', 'page', slug] }),
  });

  const deleteMutation = useMutation({
    mutationFn: () => deletePage(accessToken!, page!.id),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['wiki'] });
      navigate('/wiki');
    },
  });

  if (isLoading) {
    return (
      <div className="max-w-4xl mx-auto p-6 space-y-4">
        <div className="h-8 bg-gray-100 rounded-xl animate-pulse w-1/2" />
        <div className="h-64 bg-gray-100 rounded-2xl animate-pulse" />
      </div>
    );
  }

  if (!page) {
    return (
      <div className="max-w-4xl mx-auto p-6 text-center py-20 text-gray-400">
        <div className="text-4xl mb-3">📄</div>
        <div>Page not found</div>
        <Link to="/wiki" className="mt-4 inline-block text-sm text-indigo-600 hover:underline">
          Back to Wiki
        </Link>
      </div>
    );
  }

  const children = childrenData?.data ?? [];
  const versions = versionsData?.data ?? [];

  return (
    <div className="max-w-4xl mx-auto p-6 space-y-5">
      {/* Breadcrumb */}
      <div className="flex items-center gap-2 text-sm text-gray-400">
        <Link to="/wiki" className="hover:text-indigo-600 transition-colors">Wiki</Link>
        {page.parent_id && <span>/</span>}
        <span className="text-gray-700 font-medium">{page.title}</span>
      </div>

      {/* Page Card */}
      <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-8">
        {/* Header */}
        <div className="flex items-start gap-4 mb-6">
          <div className="flex-1 min-w-0">
            <div className="flex items-center gap-2 mb-1 flex-wrap">
              {page.status === 'draft' && (
                <span className="text-xs bg-amber-100 text-amber-600 px-2 py-0.5 rounded-full font-medium">
                  Draft
                </span>
              )}
              <h1 className="text-2xl font-bold text-gray-900 leading-snug">{page.title}</h1>
            </div>
            <div className="flex items-center gap-3 text-xs text-gray-400 flex-wrap">
              <span>by <span className="font-medium text-gray-600">{page.author.name}</span></span>
              <span>·</span>
              <span>v{page.current_version}</span>
              <span>·</span>
              <span>Updated {timeAgo(page.updated_at)}</span>
              {page.published_at && (
                <>
                  <span>·</span>
                  <span>Published {new Date(page.published_at).toLocaleDateString('en-US')}</span>
                </>
              )}
            </div>
          </div>

          {/* Actions */}
          <div className="flex items-center gap-2 flex-shrink-0">
            {canEdit && (
              <Link
                to={`/wiki/${slug}/edit`}
                className="flex items-center gap-1.5 px-3 py-1.5 text-sm border border-gray-200 rounded-xl text-gray-600 hover:bg-gray-50 transition-colors"
              >
                <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" />
                </svg>
                Edit
              </Link>
            )}
            {canEdit && (
              <button
                onClick={() => publishMutation.mutate(page.status === 'draft')}
                disabled={publishMutation.isPending}
                className={`px-3 py-1.5 text-sm rounded-xl font-medium transition-colors ${
                  page.status === 'draft'
                    ? 'bg-green-600 text-white hover:bg-green-700'
                    : 'border border-gray-200 text-gray-600 hover:bg-gray-50'
                }`}
              >
                {page.status === 'draft' ? 'Publish' : 'Unpublish'}
              </button>
            )}
            {canDelete && (
              <button
                onClick={() => { if (confirm('Delete this page?')) deleteMutation.mutate(); }}
                className="p-1.5 text-gray-400 hover:text-red-500 rounded-xl hover:bg-red-50 transition-colors"
                title="Delete"
              >
                <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                </svg>
              </button>
            )}
          </div>
        </div>

        {/* Content */}
        <div
          className="prose prose-gray max-w-none text-gray-700 leading-relaxed"
          dangerouslySetInnerHTML={{ __html: page.content }}
        />
      </div>

      {/* Sub-pages */}
      {children.length > 0 && (
        <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-5">
          <h2 className="text-sm font-semibold text-gray-700 mb-3">Sub-pages</h2>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
            {children.map((child) => (
              <Link
                key={child.id}
                to={`/wiki/${child.slug}`}
                className="flex items-center gap-3 p-3 rounded-xl hover:bg-gray-50 transition-colors group"
              >
                <div className="w-8 h-8 bg-indigo-50 rounded-lg flex items-center justify-center text-indigo-600 flex-shrink-0">
                  <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
                  </svg>
                </div>
                <div className="min-w-0">
                  <div className="flex items-center gap-1.5">
                    <span className="text-sm font-medium text-gray-700 group-hover:text-indigo-600 transition-colors truncate">
                      {child.title}
                    </span>
                    {child.status === 'draft' && (
                      <span className="text-xs bg-amber-100 text-amber-600 px-1.5 py-0.5 rounded flex-shrink-0">Draft</span>
                    )}
                  </div>
                  <p className="text-xs text-gray-400">v{child.current_version}</p>
                </div>
              </Link>
            ))}
          </div>
        </div>
      )}

      {/* Version History */}
      {canEdit && (
        <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-5">
          <button
            onClick={() => setShowVersions((v) => !v)}
            className="flex items-center justify-between w-full text-sm font-semibold text-gray-700"
          >
            <span>Version History</span>
            <svg
              className={`w-4 h-4 text-gray-400 transition-transform ${showVersions ? 'rotate-180' : ''}`}
              fill="none" viewBox="0 0 24 24" stroke="currentColor"
            >
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
            </svg>
          </button>
          {showVersions && (
            <div className="mt-4 divide-y divide-gray-50">
              {versions.length === 0 ? (
                <p className="text-sm text-gray-400 py-2">No versions available.</p>
              ) : (
                versions.map((v) => (
                  <div key={v.id} className="py-3 flex items-start gap-3">
                    <div className="w-7 h-7 rounded-full bg-gray-100 flex items-center justify-center text-xs font-bold text-gray-500 flex-shrink-0">
                      {v.version_num}
                    </div>
                    <div className="flex-1 min-w-0">
                      <p className="text-sm font-medium text-gray-700">{v.title}</p>
                      {v.change_summary && (
                        <p className="text-xs text-gray-500 mt-0.5">{v.change_summary}</p>
                      )}
                      <div className="flex items-center gap-2 mt-1 text-xs text-gray-400">
                        <span>{v.editor.name}</span>
                        <span>·</span>
                        <span>{timeAgo(v.created_at)}</span>
                      </div>
                    </div>
                  </div>
                ))
              )}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
