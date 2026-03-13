import { useState } from 'react';
import { useParams, Link, useNavigate } from 'react-router-dom';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import {
  getPackageBySlug,
  getReviews,
  createReview,
  updateReview,
  deleteReview,
  triggerDownload,
  featurePackage,
  deletePackage,
} from '../../api/software';
import type { Review } from '../../types/software';
import { useAuthStore } from '../../store/authStore';

const PLATFORM_LABELS: Record<string, { label: string; icon: string }> = {
  windows: { label: 'Windows', icon: '🪟' },
  macos: { label: 'macOS', icon: '🍎' },
  linux: { label: 'Linux', icon: '🐧' },
  universal: { label: 'Universal', icon: '🌐' },
};

function formatSize(bytes: number) {
  if (!bytes) return '';
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function timeAgo(dateStr: string) {
  const diff = Date.now() - new Date(dateStr).getTime();
  const m = Math.floor(diff / 60000);
  if (m < 1) return 'just now';
  if (m < 60) return `${m}m ago`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}h ago`;
  return `${Math.floor(h / 24)}d ago`;
}

function Stars({ value, onChange, readonly = false }: { value: number; onChange?: (v: number) => void; readonly?: boolean }) {
  const [hovered, setHovered] = useState(0);
  return (
    <div className="flex gap-0.5">
      {[1, 2, 3, 4, 5].map((s) => (
        <button
          key={s}
          type="button"
          disabled={readonly}
          onClick={() => onChange?.(s)}
          onMouseEnter={() => !readonly && setHovered(s)}
          onMouseLeave={() => !readonly && setHovered(0)}
          className={`${readonly ? 'cursor-default' : 'cursor-pointer hover:scale-110 transition-transform'}`}
        >
          <svg
            className={`w-5 h-5 ${s <= (hovered || value) ? 'text-amber-400' : 'text-gray-200'}`}
            fill="currentColor"
            viewBox="0 0 20 20"
          >
            <path d="M9.049 2.927c.3-.921 1.603-.921 1.902 0l1.07 3.292a1 1 0 00.95.69h3.462c.969 0 1.371 1.24.588 1.81l-2.8 2.034a1 1 0 00-.364 1.118l1.07 3.292c.3.921-.755 1.688-1.54 1.118l-2.8-2.034a1 1 0 00-1.175 0l-2.8 2.034c-.784.57-1.838-.197-1.539-1.118l1.07-3.292a1 1 0 00-.364-1.118L2.98 8.72c-.783-.57-.38-1.81.588-1.81h3.461a1 1 0 00.951-.69l1.07-3.292z" />
          </svg>
        </button>
      ))}
    </div>
  );
}

function ReviewItem({
  review,
  currentUserId,
  isAdmin,
  onDelete,
}: {
  review: Review;
  currentUserId?: string;
  isAdmin?: boolean;
  onDelete: (id: string) => void;
}) {
  const canDelete = isAdmin || currentUserId === review.author.id;
  return (
    <div className="py-4 border-b border-gray-50 last:border-0">
      <div className="flex items-start gap-3">
        <div className="w-8 h-8 rounded-full bg-indigo-100 text-indigo-600 text-xs font-bold flex items-center justify-center flex-shrink-0">
          {review.author.name.split(' ').map((w) => w[0]).join('').slice(0, 2).toUpperCase()}
        </div>
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2 flex-wrap mb-1">
            <span className="text-sm font-semibold text-gray-800">{review.author.name}</span>
            <Stars value={review.rating} readonly />
            <span className="text-xs text-gray-400 ml-auto">{timeAgo(review.created_at)}</span>
          </div>
          {review.title && <p className="text-sm font-medium text-gray-700 mb-1">{review.title}</p>}
          <p className="text-sm text-gray-600">{review.body}</p>
        </div>
        {canDelete && (
          <button
            onClick={() => { if (confirm('Delete this review?')) onDelete(review.id); }}
            className="text-gray-300 hover:text-red-400 transition-colors flex-shrink-0 mt-1"
          >
            <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
            </svg>
          </button>
        )}
      </div>
    </div>
  );
}

export function SoftwareDetailPage() {
  const { slug } = useParams<{ slug: string }>();
  const navigate = useNavigate();
  const qc = useQueryClient();
  const { user, accessToken } = useAuthStore();

  const [expandedVersion, setExpandedVersion] = useState<string | null>(null);
  const [reviewRating, setReviewRating] = useState(0);
  const [reviewTitle, setReviewTitle] = useState('');
  const [reviewBody, setReviewBody] = useState('');
  const [reviewsPage, setReviewsPage] = useState(1);
  const [reviewSort, setReviewSort] = useState('newest');
  const [downloadingPlatform, setDownloadingPlatform] = useState<string | null>(null);

  const isAdmin = user?.role === 'admin';
  const isMod = user?.role === 'moderator' || isAdmin;

  const { data: pkgData, isLoading } = useQuery({
    queryKey: ['software', 'package', slug],
    queryFn: () => getPackageBySlug(slug!),
    enabled: !!slug,
  });

  const pkg = pkgData?.data;

  const { data: reviewsData } = useQuery({
    queryKey: ['software', 'reviews', pkg?.id, reviewsPage, reviewSort],
    queryFn: () => getReviews(pkg!.id, { page: reviewsPage, per_page: 10, sort: reviewSort }),
    enabled: !!pkg?.id,
  });

  const reviews = reviewsData?.data ?? [];
  const totalReviewPages = Math.ceil((reviewsData?.total ?? 0) / 10);

  const invalidate = () => {
    qc.invalidateQueries({ queryKey: ['software', 'package', slug] });
    qc.invalidateQueries({ queryKey: ['software', 'reviews', pkg?.id] });
  };

  const reviewMutation = useMutation({
    mutationFn: () => createReview(accessToken!, pkg!.id, {
      rating: reviewRating,
      title: reviewTitle,
      body: reviewBody,
    }),
    onSuccess: () => {
      setReviewRating(0); setReviewTitle(''); setReviewBody('');
      invalidate();
    },
  });

  const deleteReviewMutation = useMutation({
    mutationFn: (id: string) => deleteReview(accessToken!, id),
    onSuccess: () => invalidate(),
  });

  const featureMutation = useMutation({
    mutationFn: (feat: boolean) => featurePackage(accessToken!, pkg!.id, feat),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['software', 'package', slug] }),
  });

  const deletePkgMutation = useMutation({
    mutationFn: () => deletePackage(accessToken!, pkg!.id),
    onSuccess: () => { qc.invalidateQueries({ queryKey: ['software'] }); navigate('/software'); },
  });

  async function handleDownload(version: string, platform: string, url: string) {
    setDownloadingPlatform(`${version}-${platform}`);
    try {
      await triggerDownload(pkg!.id, version, platform);
      window.open(url, '_blank');
    } finally {
      setDownloadingPlatform(null);
    }
  }

  if (isLoading) {
    return (
      <div className="max-w-4xl mx-auto p-6 space-y-4">
        <div className="h-10 bg-gray-100 rounded-xl animate-pulse w-1/3" />
        <div className="h-48 bg-gray-100 rounded-2xl animate-pulse" />
      </div>
    );
  }

  if (!pkg) {
    return (
      <div className="max-w-4xl mx-auto p-6 text-center py-20 text-gray-400">
        <div className="text-4xl mb-3">📦</div>
        <div>Package not found</div>
        <Link to="/software" className="mt-4 inline-block text-sm text-indigo-600 hover:underline">Back to Software Hub</Link>
      </div>
    );
  }

  const latestVersion = pkg.versions[0] ?? null;

  return (
    <div className="max-w-4xl mx-auto p-6 space-y-5">
      {/* Back */}
      <Link to="/software" className="inline-flex items-center gap-1.5 text-sm text-gray-500 hover:text-indigo-600 transition-colors">
        <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
        </svg>
        Back to Software Hub
      </Link>

      {/* Header */}
      <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-6">
        <div className="flex items-start gap-4">
          <div className="w-16 h-16 rounded-2xl bg-gradient-to-br from-indigo-50 to-indigo-100 flex items-center justify-center text-3xl flex-shrink-0">
            {pkg.icon}
          </div>
          <div className="flex-1 min-w-0">
            <div className="flex items-center gap-2 flex-wrap mb-1">
              <h1 className="text-2xl font-bold text-gray-900">{pkg.name}</h1>
              {pkg.is_featured && (
                <span className="text-xs bg-amber-100 text-amber-700 px-2 py-0.5 rounded-full font-medium">⭐ Featured</span>
              )}
            </div>
            <p className="text-sm text-gray-500 mb-2">{pkg.category} · by {pkg.author.name}</p>
            <p className="text-sm text-gray-700 mb-3">{pkg.description}</p>
            <div className="flex items-center gap-4 text-xs text-gray-400 flex-wrap">
              <div className="flex items-center gap-1">
                <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" />
                </svg>
                {pkg.download_count.toLocaleString()} downloads
              </div>
              <div className="flex items-center gap-1">
                {[1,2,3,4,5].map((s) => (
                  <svg key={s} className={`w-3.5 h-3.5 ${s <= Math.round(pkg.avg_rating) ? 'text-amber-400' : 'text-gray-200'}`} fill="currentColor" viewBox="0 0 20 20">
                    <path d="M9.049 2.927c.3-.921 1.603-.921 1.902 0l1.07 3.292a1 1 0 00.95.69h3.462c.969 0 1.371 1.24.588 1.81l-2.8 2.034a1 1 0 00-.364 1.118l1.07 3.292c.3.921-.755 1.688-1.54 1.118l-2.8-2.034a1 1 0 00-1.175 0l-2.8 2.034c-.784.57-1.838-.197-1.539-1.118l1.07-3.292a1 1 0 00-.364-1.118L2.98 8.72c-.783-.57-.38-1.81.588-1.81h3.461a1 1 0 00.951-.69l1.07-3.292z" />
                  </svg>
                ))}
                <span>{pkg.avg_rating > 0 ? pkg.avg_rating.toFixed(1) : '—'} ({pkg.review_count})</span>
              </div>
              {pkg.repository_url && (
                <a href={pkg.repository_url} target="_blank" rel="noreferrer" className="flex items-center gap-1 text-indigo-500 hover:text-indigo-700" onClick={(e) => e.stopPropagation()}>
                  <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14" />
                  </svg>
                  Repository
                </a>
              )}
            </div>
            {pkg.tags.length > 0 && (
              <div className="flex gap-1.5 flex-wrap mt-3">
                {pkg.tags.map((tag) => (
                  <span key={tag} className="text-xs bg-gray-100 text-gray-500 px-2 py-0.5 rounded-full">{tag}</span>
                ))}
              </div>
            )}
          </div>
          {/* Admin actions */}
          {isMod && (
            <div className="flex flex-col gap-2 flex-shrink-0">
              <button
                onClick={() => featureMutation.mutate(!pkg.is_featured)}
                className={`px-3 py-1.5 text-xs rounded-xl font-medium transition-colors ${pkg.is_featured ? 'bg-amber-100 text-amber-700 hover:bg-amber-200' : 'border border-gray-200 text-gray-500 hover:bg-gray-50'}`}
              >
                {pkg.is_featured ? 'Unfeature' : 'Feature'}
              </button>
              {isAdmin && (
                <button
                  onClick={() => { if (confirm('Delete this package and all versions/reviews?')) deletePkgMutation.mutate(); }}
                  className="px-3 py-1.5 text-xs rounded-xl border border-red-200 text-red-500 hover:bg-red-50 transition-colors"
                >
                  Delete
                </button>
              )}
            </div>
          )}
        </div>
      </div>

      {/* Long description */}
      {pkg.long_description && (
        <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-6">
          <h2 className="text-sm font-semibold text-gray-700 mb-3">About</h2>
          <div
            className="prose prose-sm max-w-none text-gray-600"
            dangerouslySetInnerHTML={{ __html: pkg.long_description }}
          />
        </div>
      )}

      {/* Quick download (latest version) */}
      {latestVersion && (
        <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-5">
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-sm font-semibold text-gray-700">
              Latest Release <span className="font-mono text-indigo-600 ml-1">v{latestVersion.version}</span>
            </h2>
            <span className="text-xs text-gray-400">{timeAgo(latestVersion.created_at)}</span>
          </div>
          <div className="flex flex-wrap gap-2">
            {latestVersion.platforms.map((pf) => {
              const info = PLATFORM_LABELS[pf.platform] ?? { label: pf.platform, icon: '💾' };
              const key = `${latestVersion.version}-${pf.platform}`;
              return (
                <button
                  key={pf.platform}
                  onClick={() => handleDownload(latestVersion.version, pf.platform, pf.download_url)}
                  disabled={downloadingPlatform === key}
                  className="flex items-center gap-2 px-4 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 disabled:opacity-60 transition-colors"
                >
                  <span>{info.icon}</span>
                  <span>Download for {info.label}</span>
                  {pf.file_size > 0 && <span className="text-indigo-200 text-xs">{formatSize(pf.file_size)}</span>}
                </button>
              );
            })}
          </div>
        </div>
      )}

      {/* All Versions */}
      {pkg.versions.length > 0 && (
        <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-5">
          <h2 className="text-sm font-semibold text-gray-700 mb-3">All Versions</h2>
          <div className="space-y-2">
            {pkg.versions.map((v) => (
              <div key={v.id} className="border border-gray-100 rounded-xl overflow-hidden">
                <button
                  onClick={() => setExpandedVersion(expandedVersion === v.id ? null : v.id)}
                  className="w-full flex items-center gap-3 px-4 py-3 hover:bg-gray-50 transition-colors text-left"
                >
                  <span className="font-mono text-sm font-semibold text-gray-800">v{v.version}</span>
                  <div className="flex gap-1.5 ml-2">
                    {v.platforms.map((pf) => (
                      <span key={pf.platform} className="text-sm" title={pf.platform}>
                        {PLATFORM_LABELS[pf.platform]?.icon ?? '💾'}
                      </span>
                    ))}
                  </div>
                  <span className="text-xs text-gray-400 ml-auto">{timeAgo(v.created_at)}</span>
                  <svg
                    className={`w-4 h-4 text-gray-400 transition-transform flex-shrink-0 ${expandedVersion === v.id ? 'rotate-180' : ''}`}
                    fill="none" viewBox="0 0 24 24" stroke="currentColor"
                  >
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
                  </svg>
                </button>
                {expandedVersion === v.id && (
                  <div className="px-4 pb-4 border-t border-gray-50 pt-3 space-y-3">
                    {v.changelog && (
                      <div>
                        <div className="text-xs font-medium text-gray-500 mb-1">Changelog</div>
                        <p className="text-sm text-gray-600 whitespace-pre-line">{v.changelog}</p>
                      </div>
                    )}
                    <div>
                      <div className="text-xs font-medium text-gray-500 mb-2">Downloads</div>
                      <div className="flex flex-wrap gap-2">
                        {v.platforms.map((pf) => {
                          const info = PLATFORM_LABELS[pf.platform] ?? { label: pf.platform, icon: '💾' };
                          const key = `${v.version}-${pf.platform}`;
                          return (
                            <button
                              key={pf.platform}
                              onClick={() => handleDownload(v.version, pf.platform, pf.download_url)}
                              disabled={downloadingPlatform === key}
                              className="flex items-center gap-1.5 px-3 py-1.5 border border-gray-200 text-gray-700 text-xs rounded-xl hover:bg-gray-50 disabled:opacity-50 transition-colors"
                            >
                              <span>{info.icon}</span>
                              <span>{info.label}</span>
                              {pf.file_size > 0 && <span className="text-gray-400">{formatSize(pf.file_size)}</span>}
                            </button>
                          );
                        })}
                      </div>
                    </div>
                    {v.platforms[0]?.sha256 && (
                      <div>
                        <div className="text-xs font-medium text-gray-500 mb-1">SHA256</div>
                        <code className="text-xs bg-gray-50 rounded-lg px-3 py-2 block text-gray-500 break-all select-all">
                          {v.platforms[0].sha256}
                        </code>
                      </div>
                    )}
                  </div>
                )}
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Reviews */}
      <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-5">
        <div className="flex items-center justify-between mb-4">
          <h2 className="text-sm font-semibold text-gray-700">
            Reviews <span className="text-gray-400 font-normal">({pkg.review_count})</span>
          </h2>
          <select
            value={reviewSort}
            onChange={(e) => setReviewSort(e.target.value)}
            className="text-xs border border-gray-200 rounded-lg px-2 py-1 text-gray-600 focus:outline-none"
          >
            <option value="newest">Newest</option>
            <option value="rating_high">Highest Rated</option>
            <option value="rating_low">Lowest Rated</option>
          </select>
        </div>

        {/* Aggregate rating */}
        {pkg.review_count > 0 && (
          <div className="flex items-center gap-4 mb-4 p-3 bg-gray-50 rounded-xl">
            <div className="text-4xl font-bold text-gray-800">{pkg.avg_rating.toFixed(1)}</div>
            <div>
              <Stars value={Math.round(pkg.avg_rating)} readonly />
              <p className="text-xs text-gray-400 mt-1">{pkg.review_count} review{pkg.review_count !== 1 ? 's' : ''}</p>
            </div>
          </div>
        )}

        {/* Review list */}
        {reviews.length === 0 ? (
          <p className="text-sm text-gray-400 py-4 text-center">No reviews yet. Be the first!</p>
        ) : (
          <div>
            {reviews.map((r) => (
              <ReviewItem
                key={r.id}
                review={r}
                currentUserId={user?.id}
                isAdmin={isAdmin}
                onDelete={(id) => deleteReviewMutation.mutate(id)}
              />
            ))}
          </div>
        )}

        {/* Review pagination */}
        {totalReviewPages > 1 && (
          <div className="flex items-center justify-center gap-2 mt-3">
            <button disabled={reviewsPage <= 1} onClick={() => setReviewsPage((p) => p - 1)} className="px-3 py-1.5 text-sm rounded-lg border border-gray-200 text-gray-600 hover:bg-gray-50 disabled:opacity-40">Previous</button>
            <span className="text-sm text-gray-500">{reviewsPage} / {totalReviewPages}</span>
            <button disabled={reviewsPage >= totalReviewPages} onClick={() => setReviewsPage((p) => p + 1)} className="px-3 py-1.5 text-sm rounded-lg border border-gray-200 text-gray-600 hover:bg-gray-50 disabled:opacity-40">Next</button>
          </div>
        )}

        {/* Write a review */}
        {accessToken ? (
          <div className="mt-5 pt-5 border-t border-gray-100">
            <h3 className="text-sm font-semibold text-gray-700 mb-3">Write a Review</h3>
            <div className="space-y-3">
              <div>
                <label className="text-xs font-medium text-gray-500 block mb-1">Rating</label>
                <Stars value={reviewRating} onChange={setReviewRating} />
              </div>
              <input
                value={reviewTitle}
                onChange={(e) => setReviewTitle(e.target.value)}
                placeholder="Review title..."
                className="w-full px-4 py-2.5 rounded-xl border border-gray-200 text-sm text-gray-700 placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-indigo-300"
              />
              <textarea
                value={reviewBody}
                onChange={(e) => setReviewBody(e.target.value)}
                placeholder="Share your experience..."
                rows={3}
                className="w-full px-4 py-3 rounded-xl border border-gray-200 text-sm text-gray-700 placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-indigo-300 resize-none"
              />
              {reviewMutation.isError && (
                <p className="text-xs text-red-500">{(reviewMutation.error as Error).message}</p>
              )}
              <div className="flex justify-end">
                <button
                  onClick={() => reviewMutation.mutate()}
                  disabled={!reviewRating || !reviewBody.trim() || reviewMutation.isPending}
                  className="px-5 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
                >
                  {reviewMutation.isPending ? 'Submitting...' : 'Submit Review'}
                </button>
              </div>
            </div>
          </div>
        ) : (
          <p className="text-sm text-gray-400 text-center mt-4">Sign in to write a review</p>
        )}
      </div>
    </div>
  );
}
