import { useState } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import {
  getGroup,
  getMembers,
  getInvitations,
  inviteByUser,
  inviteByEmail,
  updateMemberRole,
  removeMember,
  deleteInvitation,
  deleteGroup,
} from '../../api/group';
import type { GroupRole } from '../../types/group';
import { useAuthStore } from '../../store/authStore';

function timeAgo(iso: string) {
  const diff = Date.now() - new Date(iso).getTime();
  const m = Math.floor(diff / 60000);
  if (m < 1) return 'just now';
  if (m < 60) return `${m}m ago`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}h ago`;
  return `${Math.floor(h / 24)}d ago`;
}

const STATUS_BADGE: Record<string, string> = {
  pending:  'bg-yellow-100 text-yellow-700',
  accepted: 'bg-green-100 text-green-700',
  declined: 'bg-red-100 text-red-700',
  expired:  'bg-gray-100 text-gray-500',
};

type Tab = 'members' | 'invitations';

function InviteModal({
  token,
  groupId,
  onClose,
}: {
  token: string;
  groupId: string;
  onClose: () => void;
}) {
  const qc = useQueryClient();
  const [mode, setMode] = useState<'user' | 'email'>('email');
  const [value, setValue] = useState('');
  const [role, setRole] = useState<GroupRole>('member');
  const [expires, setExpires] = useState('');

  const mutation = useMutation({
    mutationFn: () =>
      mode === 'email'
        ? inviteByEmail(token, groupId, { email: value, role, expires_at: expires || undefined })
        : inviteByUser(token, groupId, { user_id: value, role, expires_at: expires || undefined }),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['group-invitations', groupId] });
      onClose();
    },
  });

  return (
    <div className="fixed inset-0 bg-black/30 backdrop-blur-sm flex items-center justify-center z-50 p-4">
      <div className="w-full max-w-md bg-white rounded-2xl shadow-xl border border-gray-100 p-6 space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="text-lg font-bold text-gray-900">Invite Member</h2>
          <button onClick={onClose} className="text-gray-400 hover:text-gray-600">
            <svg className="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
        </div>

        {/* Mode toggle */}
        <div className="flex rounded-xl border border-gray-200 overflow-hidden">
          {(['email', 'user'] as const).map((m) => (
            <button
              key={m}
              onClick={() => setMode(m)}
              className={`flex-1 py-2 text-sm font-medium transition-colors ${
                mode === m ? 'bg-indigo-600 text-white' : 'text-gray-500 hover:bg-gray-50'
              }`}
            >
              {m === 'email' ? 'By Email' : 'By User ID'}
            </button>
          ))}
        </div>

        <div className="space-y-1">
          <label className="text-xs font-medium text-gray-600">
            {mode === 'email' ? 'Email Address' : 'User ID'} <span className="text-red-500">*</span>
          </label>
          <input
            value={value}
            onChange={(e) => setValue(e.target.value)}
            placeholder={mode === 'email' ? 'user@example.com' : 'uuid...'}
            className="w-full px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300"
          />
        </div>

        <div className="flex gap-3">
          <div className="flex-1 space-y-1">
            <label className="text-xs font-medium text-gray-600">Role</label>
            <select
              value={role}
              onChange={(e) => setRole(e.target.value as GroupRole)}
              className="w-full px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300"
            >
              <option value="member">Member</option>
              <option value="admin">Admin</option>
            </select>
          </div>
          <div className="flex-1 space-y-1">
            <label className="text-xs font-medium text-gray-600">Expires At</label>
            <input
              type="datetime-local"
              value={expires}
              onChange={(e) => setExpires(e.target.value)}
              className="w-full px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300"
            />
          </div>
        </div>

        {mutation.isError && (
          <p className="text-xs text-red-500 bg-red-50 rounded-lg px-3 py-2">
            {(mutation.error as Error).message}
          </p>
        )}

        <div className="flex justify-end gap-2 pt-1">
          <button onClick={onClose} className="px-4 py-2 text-sm text-gray-500 hover:text-gray-700">
            Cancel
          </button>
          <button
            onClick={() => mutation.mutate()}
            disabled={!value.trim() || mutation.isPending}
            className="px-5 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 disabled:opacity-50 transition-colors"
          >
            {mutation.isPending ? 'Sending...' : 'Send Invite'}
          </button>
        </div>
      </div>
    </div>
  );
}

export function GroupDetailPage() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const { accessToken, user } = useAuthStore();
  const qc = useQueryClient();
  const [tab, setTab] = useState<Tab>('members');
  const [showInvite, setShowInvite] = useState(false);

  const { data: group, isLoading: loadingGroup } = useQuery({
    queryKey: ['group', id],
    queryFn: () => getGroup(accessToken!, id!),
    enabled: !!accessToken && !!id,
  });

  const { data: members = [], isLoading: loadingMembers } = useQuery({
    queryKey: ['group-members', id],
    queryFn: () => getMembers(accessToken!, id!),
    enabled: !!accessToken && !!id && tab === 'members',
  });

  const { data: invitations = [], isLoading: loadingInvitations } = useQuery({
    queryKey: ['group-invitations', id],
    queryFn: () => getInvitations(accessToken!, id!),
    enabled: !!accessToken && !!id && tab === 'invitations',
  });

  const isAdmin = user?.role === 'admin';
  const isGroupAdmin = isAdmin || members.some((m) => m.user_id === user?.id && m.role === 'admin');

  const removeRoleMutation = useMutation({
    mutationFn: ({ userId }: { userId: string }) => removeMember(accessToken!, id!, userId),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['group-members', id] }),
  });

  const changeRoleMutation = useMutation({
    mutationFn: ({ userId, role }: { userId: string; role: GroupRole }) =>
      updateMemberRole(accessToken!, id!, userId, { role }),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['group-members', id] }),
  });

  const deleteInviteMutation = useMutation({
    mutationFn: (token: string) => deleteInvitation(accessToken!, token),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['group-invitations', id] }),
  });

  const deleteGroupMutation = useMutation({
    mutationFn: () => deleteGroup(accessToken!, id!),
    onSuccess: () => navigate('/groups'),
  });

  if (loadingGroup) {
    return (
      <div className="max-w-4xl mx-auto p-6">
        <div className="h-24 bg-gray-100 rounded-2xl animate-pulse mb-4" />
        <div className="h-64 bg-gray-100 rounded-2xl animate-pulse" />
      </div>
    );
  }

  if (!group) {
    return (
      <div className="max-w-4xl mx-auto p-6 text-center py-20 text-gray-400">
        <div className="text-4xl mb-3">👥</div>
        <div>Group not found</div>
      </div>
    );
  }

  return (
    <div className="max-w-4xl mx-auto p-6 space-y-5">
      {/* Header */}
      <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-6">
        <div className="flex items-start justify-between">
          <div className="flex items-center gap-4">
            <div className="w-14 h-14 rounded-2xl bg-indigo-100 flex items-center justify-center text-2xl">
              👥
            </div>
            <div>
              <h1 className="text-xl font-bold text-gray-900">{group.name}</h1>
              <p className="text-sm text-gray-400 mt-0.5 font-mono">{group.slug}</p>
              {group.description && (
                <p className="text-sm text-gray-600 mt-1">{group.description}</p>
              )}
            </div>
          </div>
          <div className="flex items-center gap-2">
            <span className="text-sm text-gray-500">{group.member_count} member{group.member_count !== 1 ? 's' : ''}</span>
            {isGroupAdmin && (
              <button
                onClick={() => {
                  if (confirm('Delete this group? This action cannot be undone.')) {
                    deleteGroupMutation.mutate();
                  }
                }}
                disabled={deleteGroupMutation.isPending}
                className="px-3 py-1.5 text-xs text-red-500 border border-red-200 rounded-lg hover:bg-red-50 transition-colors disabled:opacity-50"
              >
                Delete Group
              </button>
            )}
          </div>
        </div>
      </div>

      {/* Tabs */}
      <div className="flex border-b border-gray-200 gap-1">
        {(['members', 'invitations'] as Tab[]).map((t) => (
          <button
            key={t}
            onClick={() => setTab(t)}
            className={`px-4 py-2.5 text-sm font-medium capitalize transition-colors border-b-2 -mb-px ${
              tab === t
                ? 'border-indigo-600 text-indigo-600'
                : 'border-transparent text-gray-500 hover:text-gray-700'
            }`}
          >
            {t}
          </button>
        ))}
      </div>

      {/* Members Tab */}
      {tab === 'members' && (
        <div className="space-y-3">
          {loadingMembers ? (
            [...Array(3)].map((_, i) => (
              <div key={i} className="h-16 bg-gray-100 rounded-2xl animate-pulse" />
            ))
          ) : members.length === 0 ? (
            <div className="text-center py-12 text-gray-400 text-sm">No members yet</div>
          ) : (
            members.map((member) => (
              <div
                key={member.id}
                className="bg-white rounded-2xl border border-gray-100 shadow-sm p-4 flex items-center justify-between"
              >
                <div className="flex items-center gap-3">
                  <div className="w-9 h-9 rounded-full bg-indigo-100 flex items-center justify-center text-sm font-bold text-indigo-600">
                    {member.name.charAt(0).toUpperCase()}
                  </div>
                  <div>
                    <p className="text-sm font-medium text-gray-900">{member.name}</p>
                    <p className="text-xs text-gray-400">{member.email}</p>
                  </div>
                </div>
                <div className="flex items-center gap-3">
                  <span className="text-xs text-gray-400">Joined {timeAgo(member.joined_at)}</span>
                  {isGroupAdmin ? (
                    <select
                      value={member.role}
                      onChange={(e) =>
                        changeRoleMutation.mutate({ userId: member.user_id, role: e.target.value as GroupRole })
                      }
                      className="text-xs px-2 py-1 rounded-lg border border-gray-200 focus:outline-none focus:ring-1 focus:ring-indigo-300"
                    >
                      <option value="member">Member</option>
                      <option value="admin">Admin</option>
                    </select>
                  ) : (
                    <span className={`text-xs px-2 py-0.5 rounded-full font-medium ${
                      member.role === 'admin' ? 'bg-indigo-100 text-indigo-700' : 'bg-gray-100 text-gray-600'
                    }`}>
                      {member.role}
                    </span>
                  )}
                  {isGroupAdmin && (
                    <button
                      onClick={() => {
                        if (confirm('Remove this member from the group?')) {
                          removeRoleMutation.mutate({ userId: member.user_id });
                        }
                      }}
                      disabled={removeRoleMutation.isPending}
                      className="text-xs text-red-400 hover:text-red-600 transition-colors disabled:opacity-40"
                    >
                      Remove
                    </button>
                  )}
                </div>
              </div>
            ))
          )}
        </div>
      )}

      {/* Invitations Tab */}
      {tab === 'invitations' && (
        <div className="space-y-3">
          {isGroupAdmin && (
            <div className="flex justify-end">
              <button
                onClick={() => setShowInvite(true)}
                className="px-4 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 transition-colors"
              >
                + Invite Member
              </button>
            </div>
          )}

          {loadingInvitations ? (
            [...Array(3)].map((_, i) => (
              <div key={i} className="h-16 bg-gray-100 rounded-2xl animate-pulse" />
            ))
          ) : invitations.length === 0 ? (
            <div className="text-center py-12 text-gray-400 text-sm">No invitations</div>
          ) : (
            invitations.map((inv) => (
              <div
                key={inv.id}
                className="bg-white rounded-2xl border border-gray-100 shadow-sm p-4 flex items-center justify-between"
              >
                <div className="space-y-0.5">
                  <div className="flex items-center gap-2">
                    <p className="text-sm font-medium text-gray-900">
                      {inv.invitee_email ?? inv.invitee_user_id ?? 'Unknown'}
                    </p>
                    <span className={`text-xs px-2 py-0.5 rounded-full font-medium ${STATUS_BADGE[inv.status]}`}>
                      {inv.status}
                    </span>
                    <span className={`text-xs px-2 py-0.5 rounded-full font-medium ${
                      inv.role === 'admin' ? 'bg-indigo-100 text-indigo-700' : 'bg-gray-100 text-gray-600'
                    }`}>
                      {inv.role}
                    </span>
                  </div>
                  <p className="text-xs text-gray-400">
                    Sent {timeAgo(inv.created_at)} · Expires {new Date(inv.expires_at).toLocaleDateString()}
                  </p>
                </div>
                {isGroupAdmin && inv.status === 'pending' && (
                  <button
                    onClick={() => deleteInviteMutation.mutate(inv.token)}
                    disabled={deleteInviteMutation.isPending}
                    className="text-xs text-red-400 hover:text-red-600 transition-colors disabled:opacity-40"
                  >
                    Revoke
                  </button>
                )}
              </div>
            ))
          )}
        </div>
      )}

      {showInvite && accessToken && id && (
        <InviteModal token={accessToken} groupId={id} onClose={() => setShowInvite(false)} />
      )}
    </div>
  );
}
