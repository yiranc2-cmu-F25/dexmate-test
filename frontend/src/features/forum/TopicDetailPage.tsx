import { useState } from 'react';
import { useParams, useNavigate, Link } from 'react-router-dom';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import {
  getTopic,
  getReplies,
  createReply,
  deleteReply,
  markSolution,
  unmarkSolution,
  addTopicReaction,
  removeTopicReaction,
  addReplyReaction,
  removeReplyReaction,
  addBookmark,
  removeBookmark,
  deleteTopic,
  pinTopic,
  lockTopic,
} from '../../api/forum';
import type { Reply } from '../../types/forum';
import { useAuthStore } from '../../store/authStore';

const PRESET_EMOJIS = ['👍', '❤️', '😂', '🎉', '😮', '🤔'];

function timeAgo(dateStr: string) {
  const diff = Date.now() - new Date(dateStr).getTime();
  const m = Math.floor(diff / 60000);
  if (m < 1) return 'just now';
  if (m < 60) return `${m}m ago`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}h ago`;
  return `${Math.floor(h / 24)}d ago`;
}

function Avatar({ name, url, size = 8 }: { name: string; url: string; size?: number }) {
  if (url && !url.includes('placeholder')) {
    return <img src={url} alt={name} className={`w-${size} h-${size} rounded-full object-cover`} />;
  }
  const initials = name.split(' ').map((w) => w[0]).join('').slice(0, 2).toUpperCase();
  return (
    <div className={`w-${size} h-${size} rounded-full bg-indigo-100 text-indigo-600 text-xs font-bold flex items-center justify-center flex-shrink-0`}>
      {initials}
    </div>
  );
}

function ReactionBar({
  reactions,
  onAdd,
  onRemove,
}: {
  reactions: { emoji: string; count: number; reacted_by_me: boolean }[];
  onAdd: (emoji: string) => void;
  onRemove: (emoji: string) => void;
}) {
  const [showPicker, setShowPicker] = useState(false);

  return (
    <div className="flex items-center gap-2 flex-wrap mt-3">
      {reactions.filter((r) => r.count > 0).map((r) => (
        <button
          key={r.emoji}
          onClick={() => r.reacted_by_me ? onRemove(r.emoji) : onAdd(r.emoji)}
          className={`flex items-center gap-1 px-2.5 py-1 rounded-full text-sm border transition-colors ${
            r.reacted_by_me
              ? 'bg-indigo-50 border-indigo-300 text-indigo-700'
              : 'bg-gray-50 border-gray-200 text-gray-600 hover:bg-gray-100'
          }`}
        >
          {r.emoji} <span className="text-xs font-medium">{r.count}</span>
        </button>
      ))}
      <div className="relative">
        <button
          onClick={() => setShowPicker((v) => !v)}
          className="flex items-center gap-1 px-2.5 py-1 rounded-full text-sm border border-dashed border-gray-300 text-gray-400 hover:border-gray-400 hover:text-gray-600 transition-colors"
        >
          + React
        </button>
        {showPicker && (
          <div className="absolute left-0 bottom-full mb-1 bg-white border border-gray-200 rounded-xl shadow-lg p-2 flex gap-1 z-10">
            {PRESET_EMOJIS.map((e) => (
              <button
                key={e}
                onClick={() => { onAdd(e); setShowPicker(false); }}
                className="text-lg hover:scale-125 transition-transform px-1"
              >
                {e}
              </button>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

function ReplyItem({
  reply,
  topicAuthorId,
  onMarkSolution,
  onDelete,
  onReact,
  onReply,
}: {
  reply: Reply;
  topicAuthorId: string;
  onMarkSolution: (id: string, mark: boolean) => void;
  onDelete: (id: string) => void;
  onReact: (replyId: string, emoji: string, remove: boolean) => void;
  onReply: (replyId: string) => void;
}) {
  const { user, accessToken } = useAuthStore();
  const canModerate = user?.role === 'admin' || user?.role === 'moderator';
  const canDelete = canModerate || user?.id === reply.author.id;
  const canMarkSolution = canModerate || user?.id === topicAuthorId;

  return (
    <div className={`flex gap-3 p-4 rounded-2xl ${reply.is_solution ? 'bg-green-50 border border-green-200' : 'bg-white border border-gray-100'} shadow-sm`}>
      <Avatar name={reply.author.name} url={reply.author.avatar_url} />
      <div className="flex-1 min-w-0">
        <div className="flex items-center gap-2 mb-2">
          <span className="text-sm font-semibold text-gray-800">{reply.author.name}</span>
          {reply.is_solution && (
            <span className="text-xs bg-green-100 text-green-700 px-2 py-0.5 rounded-full font-medium">✅ Solution</span>
          )}
          <span className="text-xs text-gray-400 ml-auto">{timeAgo(reply.created_at)}</span>
        </div>
        <div
          className="prose prose-sm max-w-none text-gray-700"
          dangerouslySetInnerHTML={{ __html: reply.content }}
        />
        <ReactionBar
          reactions={reply.reaction_counts}
          onAdd={(emoji) => accessToken && onReact(reply.id, emoji, false)}
          onRemove={(emoji) => accessToken && onReact(reply.id, emoji, true)}
        />
        <div className="flex items-center gap-3 mt-2">
          <button
            onClick={() => onReply(reply.id)}
            className="text-xs text-gray-400 hover:text-indigo-600 transition-colors"
          >
            Reply
          </button>
          {canMarkSolution && (
            <button
              onClick={() => onMarkSolution(reply.id, !reply.is_solution)}
              className={`text-xs transition-colors ${reply.is_solution ? 'text-green-600 hover:text-red-500' : 'text-gray-400 hover:text-green-600'}`}
            >
              {reply.is_solution ? 'Unmark Solution' : 'Mark as Solution'}
            </button>
          )}
          {canDelete && (
            <button
              onClick={() => onDelete(reply.id)}
              className="text-xs text-gray-400 hover:text-red-500 transition-colors ml-auto"
            >
              Delete
            </button>
          )}
        </div>
      </div>
    </div>
  );
}

export function TopicDetailPage() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const qc = useQueryClient();
  const { user, accessToken } = useAuthStore();
  const [replyContent, setReplyContent] = useState('');
  const [replyTo, setReplyTo] = useState<string | undefined>();
  const [repliesPage, setRepliesPage] = useState(1);

  const canModerate = user?.role === 'admin' || user?.role === 'moderator';

  const { data: topicData, isLoading: topicLoading } = useQuery({
    queryKey: ['forum', 'topic', id],
    queryFn: () => getTopic(id!),
    enabled: !!id,
  });

  const { data: repliesData, isLoading: repliesLoading } = useQuery({
    queryKey: ['forum', 'replies', id, repliesPage],
    queryFn: () => getReplies(id!, repliesPage),
    enabled: !!id,
  });

  const topic = topicData?.data;
  const replies = repliesData?.data ?? [];
  const totalRepliesPages = Math.ceil((repliesData?.total ?? 0) / 20);

  const invalidateTopic = () => qc.invalidateQueries({ queryKey: ['forum', 'topic', id] });
  const invalidateReplies = () => qc.invalidateQueries({ queryKey: ['forum', 'replies', id] });
  const invalidateTopics = () => qc.invalidateQueries({ queryKey: ['forum', 'topics'] });

  const replyMutation = useMutation({
    mutationFn: () => createReply(accessToken!, id!, { content: `<p>${replyContent}</p>`, parent_id: replyTo }),
    onSuccess: () => { setReplyContent(''); setReplyTo(undefined); invalidateReplies(); invalidateTopic(); },
  });

  const deleteReplyMutation = useMutation({
    mutationFn: (replyId: string) => deleteReply(accessToken!, replyId),
    onSuccess: () => { invalidateReplies(); invalidateTopic(); },
  });

  const solutionMutation = useMutation({
    mutationFn: ({ replyId, mark }: { replyId: string; mark: boolean }) =>
      mark ? markSolution(accessToken!, replyId) : unmarkSolution(accessToken!, replyId),
    onSuccess: () => invalidateReplies(),
  });

  const topicReactMutation = useMutation({
    mutationFn: ({ emoji, remove }: { emoji: string; remove: boolean }) =>
      remove ? removeTopicReaction(accessToken!, id!, emoji) : addTopicReaction(accessToken!, id!, emoji),
    onSuccess: () => invalidateTopic(),
  });

  const replyReactMutation = useMutation({
    mutationFn: ({ replyId, emoji, remove }: { replyId: string; emoji: string; remove: boolean }) =>
      remove ? removeReplyReaction(accessToken!, replyId, emoji) : addReplyReaction(accessToken!, replyId, emoji),
    onSuccess: () => invalidateReplies(),
  });

  const bookmarkMutation = useMutation({
    mutationFn: (bookmark: boolean) =>
      bookmark ? addBookmark(accessToken!, id!) : removeBookmark(accessToken!, id!),
    onSuccess: () => invalidateTopic(),
  });

  const deleteTopicMutation = useMutation({
    mutationFn: () => deleteTopic(accessToken!, id!),
    onSuccess: () => { invalidateTopics(); navigate('/forum'); },
  });

  const pinMutation = useMutation({
    mutationFn: (pin: boolean) => pinTopic(accessToken!, id!, pin),
    onSuccess: () => invalidateTopic(),
  });

  const lockMutation = useMutation({
    mutationFn: (lock: boolean) => lockTopic(accessToken!, id!, lock),
    onSuccess: () => invalidateTopic(),
  });

  if (topicLoading) {
    return (
      <div className="max-w-3xl mx-auto p-6 space-y-4">
        <div className="h-10 bg-gray-100 rounded-xl animate-pulse w-1/3" />
        <div className="h-40 bg-gray-100 rounded-2xl animate-pulse" />
      </div>
    );
  }

  if (!topic) {
    return (
      <div className="max-w-3xl mx-auto p-6 text-center py-20 text-gray-400">
        <div className="text-4xl mb-3">🔍</div>
        <div>Topic not found</div>
      </div>
    );
  }

  const canEdit = canModerate || user?.id === topic.author.id;

  return (
    <div className="max-w-3xl mx-auto p-6 space-y-5">
      {/* Back */}
      <Link to="/forum" className="inline-flex items-center gap-1.5 text-sm text-gray-500 hover:text-indigo-600 transition-colors">
        <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
        </svg>
        Back to Forum
      </Link>

      {/* Topic Card */}
      <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-6">
        {/* Header */}
        <div className="flex items-start gap-3 mb-4">
          <Avatar name={topic.author.name} url={topic.author.avatar_url} size={10} />
          <div className="flex-1 min-w-0">
            <div className="flex items-center gap-2 flex-wrap mb-1">
              {topic.is_pinned && <span className="text-xs bg-amber-100 text-amber-700 px-2 py-0.5 rounded-full">📌 Pinned</span>}
              {topic.is_locked && <span className="text-xs bg-gray-100 text-gray-500 px-2 py-0.5 rounded-full">🔒 Locked</span>}
            </div>
            <h1 className="text-xl font-bold text-gray-900 leading-snug">{topic.title}</h1>
            <div className="flex items-center gap-2 mt-1 text-xs text-gray-400">
              <span className="font-medium text-gray-600">{topic.author.name}</span>
              <span>·</span>
              <span>{timeAgo(topic.created_at)}</span>
              <span>·</span>
              <span>{topic.view_count} views</span>
            </div>
          </div>
          {/* Actions */}
          <div className="flex items-center gap-2 flex-shrink-0">
            {accessToken && (
              <button
                onClick={() => bookmarkMutation.mutate(!topic.is_bookmarked)}
                className={`p-2 rounded-xl transition-colors ${topic.is_bookmarked ? 'text-indigo-600 bg-indigo-50' : 'text-gray-400 hover:text-indigo-500 hover:bg-gray-50'}`}
                title={topic.is_bookmarked ? 'Remove bookmark' : 'Bookmark'}
              >
                <svg className="w-4 h-4" fill={topic.is_bookmarked ? 'currentColor' : 'none'} viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 5a2 2 0 012-2h10a2 2 0 012 2v16l-7-3.5L5 21V5z" />
                </svg>
              </button>
            )}
            {canModerate && (
              <>
                <button
                  onClick={() => pinMutation.mutate(!topic.is_pinned)}
                  className={`p-2 rounded-xl transition-colors text-xs font-medium ${topic.is_pinned ? 'text-amber-600 bg-amber-50' : 'text-gray-400 hover:bg-gray-50'}`}
                  title={topic.is_pinned ? 'Unpin' : 'Pinned'}
                >
                  📌
                </button>
                <button
                  onClick={() => lockMutation.mutate(!topic.is_locked)}
                  className={`p-2 rounded-xl transition-colors text-xs ${topic.is_locked ? 'text-gray-600 bg-gray-100' : 'text-gray-400 hover:bg-gray-50'}`}
                  title={topic.is_locked ? 'Unlock' : 'Lock'}
                >
                  🔒
                </button>
              </>
            )}
            {canEdit && (
              <button
                onClick={() => { if (confirm('Delete this topic?')) deleteTopicMutation.mutate(); }}
                className="p-2 rounded-xl text-gray-400 hover:text-red-500 hover:bg-red-50 transition-colors"
                title="Delete"
              >
                <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                </svg>
              </button>
            )}
          </div>
        </div>

        {/* Tags */}
        {topic.tags.length > 0 && (
          <div className="flex gap-1.5 flex-wrap mb-4">
            {topic.tags.map((t) => (
              <span key={t.id} className="text-xs bg-gray-100 text-gray-500 px-2.5 py-1 rounded-full">
                {t.name}
              </span>
            ))}
          </div>
        )}

        {/* Content */}
        <div
          className="prose prose-sm max-w-none text-gray-700 leading-relaxed"
          dangerouslySetInnerHTML={{ __html: topic.content }}
        />

        {/* Reactions */}
        <ReactionBar
          reactions={topic.reaction_counts}
          onAdd={(emoji) => accessToken && topicReactMutation.mutate({ emoji, remove: false })}
          onRemove={(emoji) => accessToken && topicReactMutation.mutate({ emoji, remove: true })}
        />
      </div>

      {/* Replies */}
      <div className="space-y-3">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-gray-700">
            {repliesData?.total ?? 0} replies
          </h2>
        </div>

        {repliesLoading ? (
          <div className="space-y-3">
            {[...Array(3)].map((_, i) => (
              <div key={i} className="h-24 bg-gray-100 rounded-2xl animate-pulse" />
            ))}
          </div>
        ) : replies.length === 0 ? (
          <div className="text-center py-10 text-gray-400 text-sm bg-gray-50 rounded-2xl">
            No replies yet. Be the first to reply!
          </div>
        ) : (
          <div className="space-y-3">
            {replies.map((reply) => (
              <ReplyItem
                key={reply.id}
                reply={reply}
                topicAuthorId={topic.author.id}
                onMarkSolution={(replyId, mark) => solutionMutation.mutate({ replyId, mark })}
                onDelete={(replyId) => { if (confirm('Delete this reply?')) deleteReplyMutation.mutate(replyId); }}
                onReact={(replyId, emoji, remove) => replyReactMutation.mutate({ replyId, emoji, remove })}
                onReply={(replyId) => setReplyTo(replyId)}
              />
            ))}
          </div>
        )}

        {/* Reply Pagination */}
        {totalRepliesPages > 1 && (
          <div className="flex items-center justify-center gap-2">
            <button disabled={repliesPage <= 1} onClick={() => setRepliesPage((p) => p - 1)} className="px-3 py-1.5 text-sm rounded-lg border border-gray-200 text-gray-600 hover:bg-gray-50 disabled:opacity-40 disabled:cursor-not-allowed">Previous</button>
            <span className="text-sm text-gray-500">{repliesPage} / {totalRepliesPages}</span>
            <button disabled={repliesPage >= totalRepliesPages} onClick={() => setRepliesPage((p) => p + 1)} className="px-3 py-1.5 text-sm rounded-lg border border-gray-200 text-gray-600 hover:bg-gray-50 disabled:opacity-40 disabled:cursor-not-allowed">Next</button>
          </div>
        )}
      </div>

      {/* Reply Form */}
      {accessToken ? (
        topic.is_locked ? (
          <div className="text-center py-4 text-sm text-gray-400 bg-gray-50 rounded-2xl">
            🔒 This topic is locked
          </div>
        ) : (
          <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-5">
            {replyTo && (
              <div className="flex items-center gap-2 text-xs text-indigo-600 bg-indigo-50 rounded-xl px-3 py-2 mb-3">
                <span>Replying to: {replies.find((r) => r.id === replyTo)?.author.name ?? 'a reply'}</span>
                <button onClick={() => setReplyTo(undefined)} className="ml-auto text-gray-400 hover:text-gray-600">✕</button>
              </div>
            )}
            <h3 className="text-sm font-semibold text-gray-700 mb-3">Post a Reply</h3>
            <textarea
              value={replyContent}
              onChange={(e) => setReplyContent(e.target.value)}
              placeholder="Write a reply..."
              rows={4}
              className="w-full px-4 py-3 rounded-xl border border-gray-200 text-sm text-gray-700 placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-indigo-300 resize-none"
            />
            <div className="flex justify-end mt-3">
              <button
                onClick={() => replyMutation.mutate()}
                disabled={!replyContent.trim() || replyMutation.isPending}
                className="px-5 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
              >
                {replyMutation.isPending ? 'Posting...' : 'Post Reply'}
              </button>
            </div>
            {replyMutation.isError && (
              <p className="text-xs text-red-500 mt-2">{(replyMutation.error as Error).message}</p>
            )}
          </div>
        )
      ) : (
        <div className="text-center py-4 text-sm text-gray-400 bg-gray-50 rounded-2xl">
          Sign in to reply
        </div>
      )}
    </div>
  );
}
