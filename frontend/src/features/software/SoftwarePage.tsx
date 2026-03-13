import { useState } from 'react';
import { Link } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { getPackages, getFeaturedPackages } from '../../api/software';
import type { PackageSummary, PackageListQuery } from '../../types/software';

const CATEGORIES = ['All', 'Robotics', 'Tools', 'SDK', 'Firmware', 'Simulation', 'UI', 'Other'];

const PLATFORM_ICONS: Record<string, string> = {
  windows: '🪟',
  macos: '🍎',
  linux: '🐧',
  universal: '🌐',
};

function StarRating({ rating, count }: { rating: number; count: number }) {
  return (
    <div className="flex items-center gap-1">
      <div className="flex">
        {[1, 2, 3, 4, 5].map((s) => (
          <svg
            key={s}
            className={`w-3.5 h-3.5 ${s <= Math.round(rating) ? 'text-amber-400' : 'text-gray-200'}`}
            fill="currentColor"
            viewBox="0 0 20 20"
          >
            <path d="M9.049 2.927c.3-.921 1.603-.921 1.902 0l1.07 3.292a1 1 0 00.95.69h3.462c.969 0 1.371 1.24.588 1.81l-2.8 2.034a1 1 0 00-.364 1.118l1.07 3.292c.3.921-.755 1.688-1.54 1.118l-2.8-2.034a1 1 0 00-1.175 0l-2.8 2.034c-.784.57-1.838-.197-1.539-1.118l1.07-3.292a1 1 0 00-.364-1.118L2.98 8.72c-.783-.57-.38-1.81.588-1.81h3.461a1 1 0 00.951-.69l1.07-3.292z" />
          </svg>
        ))}
      </div>
      <span className="text-xs text-gray-400">
        {rating > 0 ? rating.toFixed(1) : '—'} ({count})
      </span>
    </div>
  );
}

function formatSize(bytes: number) {
  if (bytes === 0) return '—';
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function PackageCard({ pkg }: { pkg: PackageSummary }) {
  const platforms = pkg.latest_version
    ? []
    : [];

  return (
    <Link
      to={`/software/${pkg.slug}`}
      className="group bg-white rounded-2xl border border-gray-100 shadow-sm p-5 hover:border-indigo-200 hover:shadow-md transition-all flex flex-col"
    >
      <div className="flex items-start gap-3 mb-3">
        <div className="w-12 h-12 rounded-xl bg-gradient-to-br from-indigo-50 to-indigo-100 flex items-center justify-center text-2xl flex-shrink-0">
          {pkg.icon}
        </div>
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2 flex-wrap">
            <h3 className="text-sm font-bold text-gray-900 group-hover:text-indigo-600 transition-colors">
              {pkg.name}
            </h3>
            {pkg.is_featured && (
              <span className="text-xs bg-amber-100 text-amber-700 px-1.5 py-0.5 rounded-full font-medium">
                ⭐ Featured
              </span>
            )}
          </div>
          <p className="text-xs text-gray-500 mt-0.5">{pkg.category}</p>
        </div>
        {pkg.latest_version && (
          <span className="text-xs text-gray-400 font-mono bg-gray-50 px-2 py-1 rounded-lg flex-shrink-0">
            v{pkg.latest_version}
          </span>
        )}
      </div>

      <p className="text-xs text-gray-600 line-clamp-2 mb-3 flex-1">{pkg.description}</p>

      <div className="flex gap-1.5 flex-wrap mb-3">
        {pkg.tags.slice(0, 3).map((tag) => (
          <span key={tag} className="text-xs bg-gray-100 text-gray-500 px-2 py-0.5 rounded-full">
            {tag}
          </span>
        ))}
      </div>

      <div className="flex items-center justify-between pt-2 border-t border-gray-50">
        <StarRating rating={pkg.avg_rating} count={pkg.review_count} />
        <div className="flex items-center gap-1 text-xs text-gray-400">
          <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" />
          </svg>
          {pkg.download_count.toLocaleString()}
        </div>
      </div>
    </Link>
  );
}

export function SoftwarePage() {
  const [searchInput, setSearchInput] = useState('');
  const [search, setSearch] = useState('');
  const [category, setCategory] = useState('All');
  const [sort, setSort] = useState<PackageListQuery['sort']>('downloads');
  const [page, setPage] = useState(1);

  const query: PackageListQuery = {
    search: search || undefined,
    category: category !== 'All' ? category : undefined,
    sort,
    page,
    per_page: 12,
  };

  const { data: packagesData, isLoading } = useQuery({
    queryKey: ['software', 'packages', query],
    queryFn: () => getPackages(query),
  });

  const { data: featuredData } = useQuery({
    queryKey: ['software', 'featured'],
    queryFn: getFeaturedPackages,
  });

  const packages = packagesData?.data ?? [];
  const total = packagesData?.total ?? 0;
  const totalPages = Math.ceil(total / 12);
  const featured = featuredData?.data ?? [];

  function handleSearch(e: React.FormEvent) {
    e.preventDefault();
    setSearch(searchInput);
    setPage(1);
  }

  return (
    <div className="max-w-6xl mx-auto p-6 space-y-6">
      {/* Featured Banner */}
      {featured.length > 0 && !search && category === 'All' && (
        <div>
          <h2 className="text-sm font-semibold text-gray-500 mb-3">Featured</h2>
          <div className="flex gap-4 overflow-x-auto pb-1 -mx-1 px-1">
            {featured.map((pkg) => (
              <Link
                key={pkg.id}
                to={`/software/${pkg.slug}`}
                className="flex-shrink-0 w-72 bg-gradient-to-br from-indigo-600 to-indigo-700 rounded-2xl p-5 text-white hover:from-indigo-700 hover:to-indigo-800 transition-all group"
              >
                <div className="flex items-center gap-3 mb-3">
                  <div className="w-10 h-10 bg-white/20 rounded-xl flex items-center justify-center text-xl">
                    {pkg.icon}
                  </div>
                  <div>
                    <div className="font-bold text-sm">{pkg.name}</div>
                    <div className="text-xs text-indigo-200">{pkg.category}</div>
                  </div>
                </div>
                <p className="text-xs text-indigo-100 line-clamp-2 mb-3">{pkg.description}</p>
                <div className="flex items-center justify-between text-xs text-indigo-200">
                  <span>{pkg.download_count.toLocaleString()} downloads</span>
                  {pkg.latest_version && <span>v{pkg.latest_version}</span>}
                </div>
              </Link>
            ))}
          </div>
        </div>
      )}

      {/* Toolbar */}
      <div className="flex flex-wrap items-center gap-3">
        <form onSubmit={handleSearch} className="flex-1 min-w-48 relative">
          <input
            value={searchInput}
            onChange={(e) => setSearchInput(e.target.value)}
            placeholder="Search packages..."
            className="w-full pl-10 pr-4 py-2 rounded-xl border border-gray-200 bg-white text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300"
          />
          <svg className="absolute left-3 top-2.5 w-4 h-4 text-gray-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
          </svg>
        </form>
        <select
          value={sort}
          onChange={(e) => { setSort(e.target.value as PackageListQuery['sort']); setPage(1); }}
          className="px-3 py-2 rounded-xl border border-gray-200 bg-white text-sm text-gray-600 focus:outline-none focus:ring-2 focus:ring-indigo-300"
        >
          <option value="downloads">Most Downloads</option>
          <option value="rating">Top Rated</option>
          <option value="latest">Latest</option>
          <option value="name">Name A–Z</option>
        </select>
      </div>

      {/* Category tabs */}
      <div className="flex gap-1.5 overflow-x-auto pb-1 -mx-1 px-1">
        {CATEGORIES.map((cat) => (
          <button
            key={cat}
            onClick={() => { setCategory(cat); setPage(1); }}
            className={`px-3 py-1.5 rounded-xl text-sm font-medium whitespace-nowrap transition-colors ${
              category === cat
                ? 'bg-indigo-600 text-white'
                : 'bg-white border border-gray-200 text-gray-600 hover:bg-gray-50'
            }`}
          >
            {cat}
          </button>
        ))}
      </div>

      {/* Grid */}
      {isLoading ? (
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
          {[...Array(6)].map((_, i) => (
            <div key={i} className="h-48 bg-gray-100 rounded-2xl animate-pulse" />
          ))}
        </div>
      ) : packages.length === 0 ? (
        <div className="text-center py-20 text-gray-400">
          <div className="text-4xl mb-3">📦</div>
          <div className="text-sm">No packages found</div>
          {search && (
            <button
              onClick={() => { setSearch(''); setSearchInput(''); }}
              className="mt-3 text-xs text-indigo-600 hover:underline"
            >
              Clear search
            </button>
          )}
        </div>
      ) : (
        <>
          <div className="text-xs text-gray-400 -mb-2">{total} package{total !== 1 ? 's' : ''}</div>
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
            {packages.map((pkg) => (
              <PackageCard key={pkg.id} pkg={pkg} />
            ))}
          </div>
        </>
      )}

      {/* Pagination */}
      {totalPages > 1 && (
        <div className="flex items-center justify-center gap-2">
          <button
            disabled={page <= 1}
            onClick={() => setPage((p) => p - 1)}
            className="px-3 py-1.5 text-sm rounded-lg border border-gray-200 text-gray-600 hover:bg-gray-50 disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
          >
            Previous
          </button>
          <span className="text-sm text-gray-500">{page} / {totalPages}</span>
          <button
            disabled={page >= totalPages}
            onClick={() => setPage((p) => p + 1)}
            className="px-3 py-1.5 text-sm rounded-lg border border-gray-200 text-gray-600 hover:bg-gray-50 disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
          >
            Next
          </button>
        </div>
      )}
    </div>
  );
}
