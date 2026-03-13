import { useState, useEffect } from 'react';
import { useParams, useNavigate, Link } from 'react-router-dom';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { getPageBySlug, updatePage, createPage, getTree } from '../../api/wiki';
import { useAuthStore } from '../../store/authStore';

export function WikiEditPage() {
  const { slug } = useParams<{ slug?: string }>();
  const navigate = useNavigate();
  const qc = useQueryClient();
  const { accessToken } = useAuthStore();

  const isNew = !slug || slug === 'new';

  const { data: pageData } = useQuery({
    queryKey: ['wiki', 'page', slug],
    queryFn: () => getPageBySlug(slug!),
    enabled: !isNew && !!slug,
  });

  const { data: treeData } = useQuery({
    queryKey: ['wiki', 'tree'],
    queryFn: getTree,
  });

  const page = pageData?.data;
  const allPages = treeData?.data?.map((n) => n.page) ?? [];

  const [title, setTitle] = useState('');
  const [content, setContent] = useState('');
  const [changeSummary, setChangeSummary] = useState('');
  const [pageSlug, setPageSlug] = useState('');
  const [parentId, setParentId] = useState('');

  useEffect(() => {
    if (page) {
      setTitle(page.title);
      setContent(page.content.replace(/<[^>]+>/g, '')); // strip html for textarea
      setPageSlug(page.slug);
    }
  }, [page]);

  const updateMutation = useMutation({
    mutationFn: () =>
      updatePage(accessToken!, page!.id, {
        title,
        content: `<p>${content.replace(/\n/g, '</p><p>')}</p>`,
        change_summary: changeSummary || 'Updated',
      }),
    onSuccess: (res) => {
      qc.invalidateQueries({ queryKey: ['wiki'] });
      navigate(`/wiki/${res.data.slug}`);
    },
  });

  const createMutation = useMutation({
    mutationFn: () =>
      createPage(accessToken!, {
        title,
        slug: pageSlug || undefined,
        content: `<p>${content.replace(/\n/g, '</p><p>')}</p>`,
        parent_id: parentId || undefined,
        change_summary: changeSummary || 'Initial version',
      }),
    onSuccess: (res) => {
      qc.invalidateQueries({ queryKey: ['wiki'] });
      navigate(`/wiki/${res.data.slug}`);
    },
  });

  const isValid = title.trim() && content.trim();
  const mutation = isNew ? createMutation : updateMutation;

  return (
    <div className="max-w-3xl mx-auto p-6 space-y-5">
      {/* Back */}
      <Link
        to={isNew ? '/wiki' : `/wiki/${slug}`}
        className="inline-flex items-center gap-1.5 text-sm text-gray-500 hover:text-indigo-600 transition-colors"
      >
        <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
        </svg>
        {isNew ? 'Back to Wiki' : `Back to "${page?.title ?? '...'}"`}
      </Link>

      <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-6 space-y-5">
        <h1 className="text-xl font-bold text-gray-900">
          {isNew ? 'New Page' : 'Edit Page'}
        </h1>

        {/* Title */}
        <div className="space-y-1.5">
          <label className="text-sm font-medium text-gray-700">
            Title <span className="text-red-500">*</span>
          </label>
          <input
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder="Page title..."
            className="w-full px-4 py-2.5 rounded-xl border border-gray-200 text-sm text-gray-800 placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-indigo-300"
          />
        </div>

        {/* Slug (new only) */}
        {isNew && (
          <div className="space-y-1.5">
            <label className="text-sm font-medium text-gray-700">
              Slug <span className="text-xs font-normal text-gray-400">(optional — auto-generated from title)</span>
            </label>
            <div className="flex items-center">
              <span className="px-3 py-2.5 bg-gray-50 border border-r-0 border-gray-200 rounded-l-xl text-xs text-gray-400">/wiki/</span>
              <input
                value={pageSlug}
                onChange={(e) => setPageSlug(e.target.value.toLowerCase().replace(/\s+/g, '-').replace(/[^a-z0-9-]/g, ''))}
                placeholder="my-page-slug"
                className="flex-1 px-4 py-2.5 rounded-r-xl border border-gray-200 text-sm text-gray-800 placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-indigo-300"
              />
            </div>
          </div>
        )}

        {/* Parent (new only) */}
        {isNew && allPages.length > 0 && (
          <div className="space-y-1.5">
            <label className="text-sm font-medium text-gray-700">
              Parent Page <span className="text-xs font-normal text-gray-400">(optional)</span>
            </label>
            <select
              value={parentId}
              onChange={(e) => setParentId(e.target.value)}
              className="w-full px-4 py-2.5 rounded-xl border border-gray-200 text-sm text-gray-700 focus:outline-none focus:ring-2 focus:ring-indigo-300 bg-white"
            >
              <option value="">None (top-level)</option>
              {allPages.map((p) => (
                <option key={p.id} value={p.id}>{p.title}</option>
              ))}
            </select>
          </div>
        )}

        {/* Content */}
        <div className="space-y-1.5">
          <label className="text-sm font-medium text-gray-700">
            Content <span className="text-red-500">*</span>
          </label>
          <textarea
            value={content}
            onChange={(e) => setContent(e.target.value)}
            placeholder="Write page content here..."
            rows={16}
            className="w-full px-4 py-3 rounded-xl border border-gray-200 text-sm text-gray-700 placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-indigo-300 resize-none font-mono"
          />
        </div>

        {/* Change summary */}
        <div className="space-y-1.5">
          <label className="text-sm font-medium text-gray-700">
            Change Summary <span className="text-xs font-normal text-gray-400">(optional)</span>
          </label>
          <input
            value={changeSummary}
            onChange={(e) => setChangeSummary(e.target.value)}
            placeholder={isNew ? 'Initial version' : 'Describe your changes...'}
            className="w-full px-4 py-2.5 rounded-xl border border-gray-200 text-sm text-gray-700 placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-indigo-300"
          />
        </div>

        {/* Error */}
        {mutation.isError && (
          <p className="text-sm text-red-500 bg-red-50 rounded-xl px-4 py-2">
            {(mutation.error as Error).message}
          </p>
        )}

        {/* Actions */}
        <div className="flex items-center justify-end gap-3 pt-1">
          <Link
            to={isNew ? '/wiki' : `/wiki/${slug}`}
            className="px-4 py-2 text-sm text-gray-500 hover:text-gray-700 transition-colors"
          >
            Cancel
          </Link>
          <button
            onClick={() => mutation.mutate()}
            disabled={!isValid || mutation.isPending}
            className="px-6 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
          >
            {mutation.isPending ? 'Saving...' : isNew ? 'Create Page' : 'Save Changes'}
          </button>
        </div>
      </div>
    </div>
  );
}
