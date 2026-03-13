import { useState, useEffect, useRef, useCallback } from 'react';
import { useNavigate } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { globalSearch } from '../../api/search';
import type { SearchResultItem } from '../../types/search';

const TYPE_CONFIG: Record<SearchResultItem['type'], { icon: string; label: string; color: string }> = {
  topic:    { icon: '💬', label: 'Forum',    color: 'bg-blue-100 text-blue-700' },
  wiki:     { icon: '📖', label: 'Wiki',     color: 'bg-purple-100 text-purple-700' },
  software: { icon: '📦', label: 'Software', color: 'bg-green-100 text-green-700' },
  robot:    { icon: '🤖', label: 'Robot',    color: 'bg-orange-100 text-orange-700' },
  user:     { icon: '👤', label: 'User',     color: 'bg-gray-100 text-gray-700' },
};

interface SearchModalProps {
  onClose: () => void;
}

function useDebounce(value: string, delay: number) {
  const [debounced, setDebounced] = useState(value);
  useEffect(() => {
    const t = setTimeout(() => setDebounced(value), delay);
    return () => clearTimeout(t);
  }, [value, delay]);
  return debounced;
}

export function SearchModal({ onClose }: SearchModalProps) {
  const navigate = useNavigate();
  const [query, setQuery] = useState('');
  const debouncedQuery = useDebounce(query, 300);
  const inputRef = useRef<HTMLInputElement>(null);
  const [activeIndex, setActiveIndex] = useState(0);

  const { data, isLoading } = useQuery({
    queryKey: ['global-search', debouncedQuery],
    queryFn: () => globalSearch(debouncedQuery),
    enabled: debouncedQuery.trim().length >= 2,
  });

  // Flatten all results for keyboard navigation
  const allResults: SearchResultItem[] = data
    ? [
        ...data.topics,
        ...data.wiki_pages,
        ...data.software,
        ...data.users,
      ]
    : [];

  const hasResults = allResults.length > 0;

  useEffect(() => {
    inputRef.current?.focus();
  }, []);

  useEffect(() => {
    setActiveIndex(0);
  }, [debouncedQuery]);

  const handleSelect = useCallback(
    (item: SearchResultItem) => {
      navigate(item.url);
      onClose();
    },
    [navigate, onClose],
  );

  function handleKeyDown(e: React.KeyboardEvent) {
    if (e.key === 'Escape') {
      onClose();
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      setActiveIndex((i) => Math.min(i + 1, allResults.length - 1));
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      setActiveIndex((i) => Math.max(i - 1, 0));
    } else if (e.key === 'Enter') {
      if (allResults[activeIndex]) {
        handleSelect(allResults[activeIndex]);
      }
    }
  }

  const sections = data
    ? ([
        { key: 'topics',    label: 'Forum Topics', items: data.topics },
        { key: 'wiki_pages', label: 'Wiki Pages',   items: data.wiki_pages },
        { key: 'software',  label: 'Software',      items: data.software },
        { key: 'users',     label: 'Users',          items: data.users },
      ] as const).filter((s) => s.items.length > 0)
    : [];

  // Track global index per item for highlight
  let globalIdx = 0;

  return (
    <div
      className="fixed inset-0 bg-black/40 backdrop-blur-sm flex items-start justify-center z-50 pt-[10vh] px-4"
      onClick={onClose}
    >
      <div
        className="w-full max-w-xl bg-white rounded-2xl shadow-2xl border border-gray-100 overflow-hidden"
        onClick={(e) => e.stopPropagation()}
      >
        {/* Input */}
        <div className="flex items-center gap-3 px-4 py-3.5 border-b border-gray-100">
          <svg className="w-5 h-5 text-gray-400 flex-shrink-0" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
          </svg>
          <input
            ref={inputRef}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder="Search across forum, wiki, software, robots..."
            className="flex-1 text-sm text-gray-900 placeholder-gray-400 focus:outline-none"
          />
          {query && (
            <button onClick={() => setQuery('')} className="text-gray-400 hover:text-gray-600">
              <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
              </svg>
            </button>
          )}
          <kbd className="text-xs text-gray-400 bg-gray-100 px-1.5 py-0.5 rounded font-mono">Esc</kbd>
        </div>

        {/* Body */}
        <div className="max-h-[60vh] overflow-y-auto">
          {/* Empty / initial state */}
          {!query && (
            <div className="px-4 py-8 text-center text-sm text-gray-400">
              Type to search across all content
            </div>
          )}

          {/* Too short */}
          {query && debouncedQuery.length < 2 && (
            <div className="px-4 py-8 text-center text-sm text-gray-400">
              Type at least 2 characters...
            </div>
          )}

          {/* Loading */}
          {isLoading && debouncedQuery.length >= 2 && (
            <div className="px-4 py-8 text-center">
              <div className="w-5 h-5 border-2 border-indigo-500 border-t-transparent rounded-full animate-spin mx-auto" />
            </div>
          )}

          {/* No results */}
          {!isLoading && debouncedQuery.length >= 2 && data && !hasResults && (
            <div className="px-4 py-8 text-center text-sm text-gray-400">
              No results for &ldquo;{debouncedQuery}&rdquo;
            </div>
          )}

          {/* Results grouped by section */}
          {sections.map((section) => (
            <div key={section.key}>
              <div className="px-4 pt-3 pb-1">
                <span className="text-xs font-semibold text-gray-400 uppercase tracking-wide">
                  {section.label}
                </span>
              </div>
              {section.items.map((item) => {
                const idx = globalIdx++;
                const isActive = idx === activeIndex;
                const cfg = TYPE_CONFIG[item.type];
                return (
                  <button
                    key={item.id}
                    onClick={() => handleSelect(item)}
                    onMouseEnter={() => setActiveIndex(idx)}
                    className={`w-full flex items-start gap-3 px-4 py-3 text-left transition-colors ${
                      isActive ? 'bg-indigo-50' : 'hover:bg-gray-50'
                    }`}
                  >
                    <span className="text-lg flex-shrink-0 mt-0.5">{cfg.icon}</span>
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center gap-2">
                        <span className="text-sm font-medium text-gray-900 truncate">
                          {item.title}
                        </span>
                        <span className={`text-xs px-1.5 py-0.5 rounded-full font-medium flex-shrink-0 ${cfg.color}`}>
                          {cfg.label}
                        </span>
                      </div>
                      {item.excerpt && (
                        <p className="text-xs text-gray-500 truncate mt-0.5">{item.excerpt}</p>
                      )}
                    </div>
                    {isActive && (
                      <kbd className="text-xs text-gray-400 bg-gray-100 px-1.5 py-0.5 rounded font-mono flex-shrink-0 self-center">
                        ↵
                      </kbd>
                    )}
                  </button>
                );
              })}
            </div>
          ))}

          {hasResults && (
            <div className="px-4 py-2.5 border-t border-gray-100 flex items-center justify-between text-xs text-gray-400">
              <span>{allResults.length} result{allResults.length !== 1 ? 's' : ''}</span>
              <span className="flex items-center gap-2">
                <kbd className="bg-gray-100 px-1.5 py-0.5 rounded font-mono">↑↓</kbd> navigate
                <kbd className="bg-gray-100 px-1.5 py-0.5 rounded font-mono">↵</kbd> open
              </span>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
