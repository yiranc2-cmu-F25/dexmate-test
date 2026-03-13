import { useParams } from 'react-router-dom';
import { useQuery, useMutation } from '@tanstack/react-query';
import { getInvitationByToken, acceptInvitation, declineInvitation } from '../../api/group';

export function InvitationPage() {
  const { token } = useParams<{ token: string }>();

  const { data: invitation, isLoading, isError } = useQuery({
    queryKey: ['invitation', token],
    queryFn: () => getInvitationByToken(token!),
    enabled: !!token,
  });

  const acceptMutation = useMutation({
    mutationFn: () => acceptInvitation(token!),
  });

  const declineMutation = useMutation({
    mutationFn: () => declineInvitation(token!),
  });

  if (isLoading) {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center">
        <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-8 w-full max-w-md text-center">
          <div className="w-12 h-12 rounded-full bg-gray-100 animate-pulse mx-auto mb-4" />
          <div className="h-4 bg-gray-100 rounded animate-pulse mb-2" />
          <div className="h-3 bg-gray-100 rounded animate-pulse w-2/3 mx-auto" />
        </div>
      </div>
    );
  }

  if (isError || !invitation) {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center">
        <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-8 w-full max-w-md text-center">
          <div className="text-4xl mb-4">❌</div>
          <h1 className="text-lg font-bold text-gray-900 mb-2">Invalid Invitation</h1>
          <p className="text-sm text-gray-500">
            This invitation link is invalid or has already been used.
          </p>
        </div>
      </div>
    );
  }

  const isExpired = invitation.status === 'expired';
  const isAccepted = invitation.status === 'accepted';
  const isDeclined = invitation.status === 'declined';
  const isDone = isAccepted || isDeclined || isExpired;

  return (
    <div className="min-h-screen bg-gray-50 flex items-center justify-center p-4">
      <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-8 w-full max-w-md">
        {/* Icon */}
        <div className="w-14 h-14 rounded-2xl bg-indigo-100 flex items-center justify-center text-2xl mx-auto mb-5">
          👥
        </div>

        {/* Title */}
        <h1 className="text-xl font-bold text-gray-900 text-center mb-1">Group Invitation</h1>
        <p className="text-sm text-gray-500 text-center mb-6">
          You've been invited to join{' '}
          <span className="font-semibold text-gray-800">{invitation.group_name}</span>
        </p>

        {/* Details */}
        <div className="bg-gray-50 rounded-xl p-4 space-y-2 mb-6">
          <div className="flex justify-between text-sm">
            <span className="text-gray-500">Role</span>
            <span className={`font-medium capitalize px-2 py-0.5 rounded-full text-xs ${
              invitation.role === 'admin' ? 'bg-indigo-100 text-indigo-700' : 'bg-gray-200 text-gray-700'
            }`}>
              {invitation.role}
            </span>
          </div>
          <div className="flex justify-between text-sm">
            <span className="text-gray-500">Expires</span>
            <span className="text-gray-700 font-medium">
              {new Date(invitation.expires_at).toLocaleDateString()}
            </span>
          </div>
          <div className="flex justify-between text-sm">
            <span className="text-gray-500">Status</span>
            <span className={`font-medium capitalize text-xs px-2 py-0.5 rounded-full ${
              {
                pending: 'bg-yellow-100 text-yellow-700',
                accepted: 'bg-green-100 text-green-700',
                declined: 'bg-red-100 text-red-700',
                expired: 'bg-gray-100 text-gray-500',
              }[invitation.status]
            }`}>
              {invitation.status}
            </span>
          </div>
        </div>

        {/* Final state messages */}
        {isExpired && (
          <div className="bg-gray-50 rounded-xl p-4 text-center text-sm text-gray-500">
            This invitation has expired.
          </div>
        )}

        {isAccepted && (
          <div className="bg-green-50 rounded-xl p-4 text-center text-sm text-green-700 font-medium">
            You've accepted this invitation.
          </div>
        )}

        {isDeclined && (
          <div className="bg-red-50 rounded-xl p-4 text-center text-sm text-red-600 font-medium">
            You've declined this invitation.
          </div>
        )}

        {/* Success state after accepting */}
        {acceptMutation.isSuccess && (
          <div className="bg-green-50 rounded-xl p-4 text-center text-sm text-green-700 font-medium">
            Welcome to {invitation.group_name}! You can now close this page.
          </div>
        )}

        {/* Success state after declining */}
        {declineMutation.isSuccess && (
          <div className="bg-gray-50 rounded-xl p-4 text-center text-sm text-gray-600">
            Invitation declined.
          </div>
        )}

        {/* Error states */}
        {acceptMutation.isError && (
          <p className="text-xs text-red-500 bg-red-50 rounded-lg px-3 py-2 mb-3">
            {(acceptMutation.error as Error).message}
          </p>
        )}
        {declineMutation.isError && (
          <p className="text-xs text-red-500 bg-red-50 rounded-lg px-3 py-2 mb-3">
            {(declineMutation.error as Error).message}
          </p>
        )}

        {/* Action buttons */}
        {!isDone && !acceptMutation.isSuccess && !declineMutation.isSuccess && (
          <div className="flex gap-3">
            <button
              onClick={() => declineMutation.mutate()}
              disabled={declineMutation.isPending || acceptMutation.isPending}
              className="flex-1 py-2.5 border border-gray-200 text-gray-600 text-sm font-medium rounded-xl hover:bg-gray-50 disabled:opacity-50 transition-colors"
            >
              {declineMutation.isPending ? 'Declining...' : 'Decline'}
            </button>
            <button
              onClick={() => acceptMutation.mutate()}
              disabled={acceptMutation.isPending || declineMutation.isPending}
              className="flex-1 py-2.5 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 disabled:opacity-50 transition-colors"
            >
              {acceptMutation.isPending ? 'Accepting...' : 'Accept Invitation'}
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
