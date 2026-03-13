import { useState } from 'react';
import { useNavigate, Link } from 'react-router-dom';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { getCategories, getTags, createTopic } from '../../api/forum';
import { useAuthStore } from '../../store/authStore';

export function NewTopicPage() {
  const navigate = useNavigate();
  const qc = useQueryClient();
  const { accessToken } = useAuthStore();

  const [title, setTitle] = useState('');
  const [categoryId, setCategoryId] = useState('');
  const [content, setContent] = useState('');
  const [selectedTagIds, setSelectedTagIds] = useState<string[]>([]);
  const [tagSearch, setTagSearch] = useState('');

  const { data: categoriesData } = useQuery({
    queryKey: ['forum', 'categories'],
    queryFn: getCategories,
  });

  const { data: tagsData } = useQuery({
    queryKey: ['forum', 'tags', tagSearch],
    queryFn: () => getTags(tagSearch || undefined),
  });

  const categories = categoriesData?.data ?? [];
  const tags = tagsData?.data ?? [];

  const mutation = useMutation({
    mutationFn: () =>
      createTopic(accessToken!, {
        category_id: categoryId,
        title,
        content: `<p>${content.replace(/\n/g, '</p><p>')}</p>`,
        tag_ids: selectedTagIds,
      }),
    onSuccess: (res) => {
      qc.invalidateQueries({ queryKey: ['forum', 'topics'] });
      navigate(`/forum/topics/${res.data.id}`);
    },
  });

  function toggleTag(id: string) {
    setSelectedTagIds((prev) =>
      prev.includes(id) ? prev.filter((t) => t !== id) : [...prev, id],
    );
  }

  const isValid = title.trim() && categoryId && content.trim();

  return (
    <div className="max-w-2xl mx-auto p-6 space-y-5">
      {/* Back */}
      <Link to="/forum" className="inline-flex items-center gap-1.5 text-sm text-gray-500 hover:text-indigo-600 transition-colors">
        <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
        </svg>
        Back to Forum
      </Link>

      <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-6 space-y-5">
        <h1 className="text-xl font-bold text-gray-900">New Topic</h1>

        {/* Title */}
        <div className="space-y-1.5">
          <label className="text-sm font-medium text-gray-700">
            Title <span className="text-red-500">*</span>
          </label>
          <input
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder="Enter topic title..."
            maxLength={200}
            className="w-full px-4 py-2.5 rounded-xl border border-gray-200 text-sm text-gray-800 placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-indigo-300"
          />
        </div>

        {/* Category */}
        <div className="space-y-1.5">
          <label className="text-sm font-medium text-gray-700">
            Category <span className="text-red-500">*</span>
          </label>
          <div className="flex gap-2 flex-wrap">
            {categories.map((cat) => (
              <button
                key={cat.id}
                type="button"
                onClick={() => setCategoryId(cat.id)}
                className={`flex items-center gap-1.5 px-3 py-1.5 rounded-xl text-sm font-medium border transition-colors ${
                  categoryId === cat.id
                    ? 'bg-indigo-50 border-indigo-300 text-indigo-700'
                    : 'border-gray-200 text-gray-600 hover:bg-gray-50'
                }`}
              >
                <span>{cat.icon}</span>
                <span>{cat.name}</span>
              </button>
            ))}
          </div>
        </div>

        {/* Tags */}
        <div className="space-y-1.5">
          <label className="text-sm font-medium text-gray-700">Tags (optional)</label>
          <input
            value={tagSearch}
            onChange={(e) => setTagSearch(e.target.value)}
            placeholder="Search tags..."
            className="w-full px-4 py-2 rounded-xl border border-gray-200 text-sm text-gray-700 placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-indigo-300 mb-2"
          />
          <div className="flex gap-2 flex-wrap">
            {tags.map((tag) => {
              const selected = selectedTagIds.includes(tag.id);
              return (
                <button
                  key={tag.id}
                  type="button"
                  onClick={() => toggleTag(tag.id)}
                  className={`px-3 py-1 rounded-full text-xs font-medium border transition-colors ${
                    selected
                      ? 'bg-indigo-50 border-indigo-300 text-indigo-700'
                      : 'border-gray-200 text-gray-500 hover:bg-gray-50'
                  }`}
                >
                  {selected ? '✓ ' : ''}{tag.name}
                </button>
              );
            })}
          </div>
        </div>

        {/* Content */}
        <div className="space-y-1.5">
          <label className="text-sm font-medium text-gray-700">
            Content <span className="text-red-500">*</span>
          </label>
          <textarea
            value={content}
            onChange={(e) => setContent(e.target.value)}
            placeholder="What's on your mind..."
            rows={10}
            className="w-full px-4 py-3 rounded-xl border border-gray-200 text-sm text-gray-700 placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-indigo-300 resize-none"
          />
        </div>

        {/* Submit */}
        {mutation.isError && (
          <p className="text-sm text-red-500 bg-red-50 rounded-xl px-4 py-2">
            {(mutation.error as Error).message}
          </p>
        )}
        <div className="flex items-center justify-end gap-3 pt-1">
          <Link to="/forum" className="px-4 py-2 text-sm text-gray-500 hover:text-gray-700 transition-colors">
            Cancel
          </Link>
          <button
            onClick={() => mutation.mutate()}
            disabled={!isValid || mutation.isPending}
            className="px-6 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
          >
            {mutation.isPending ? 'Publishing...' : 'Publish'}
          </button>
        </div>
      </div>
    </div>
  );
}
