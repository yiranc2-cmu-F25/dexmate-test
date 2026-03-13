import { useQuery, useMutation } from '@tanstack/react-query';
import { getSplash, startOnboarding, skipOnboarding } from '../../api/onboarding';
import { useAuthStore } from '../../store/authStore';

interface Props {
  onStart: () => void;
  onSkip: () => void;
}

export function OnboardingSplash({ onStart, onSkip }: Props) {
  const { accessToken } = useAuthStore();

  const { data: splash, isLoading } = useQuery({
    queryKey: ['onboarding-splash'],
    queryFn: getSplash,
    staleTime: Infinity,
  });

  const startMutation = useMutation({
    mutationFn: () => startOnboarding(accessToken!),
    onSuccess: onStart,
  });

  const skipMutation = useMutation({
    mutationFn: () => skipOnboarding(accessToken!),
    onSuccess: onSkip,
  });

  if (isLoading) {
    return (
      <div className="min-h-screen bg-gradient-to-br from-indigo-50 to-white flex items-center justify-center">
        <div className="w-8 h-8 border-3 border-indigo-500 border-t-transparent rounded-full animate-spin" />
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-indigo-50 via-white to-purple-50 flex items-center justify-center p-6">
      <div className="w-full max-w-lg text-center space-y-8">

        {/* Illustration */}
        <div className="flex justify-center">
          {splash?.illustration_url ? (
            <img
              src={splash.illustration_url}
              alt="Welcome illustration"
              className="w-48 h-48 object-contain"
            />
          ) : (
            <div className="w-40 h-40 rounded-3xl bg-indigo-100 flex items-center justify-center">
              <svg className="w-20 h-20 text-indigo-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5}
                  d="M9 3H5a2 2 0 00-2 2v4m6-6h10a2 2 0 012 2v4M9 3v18m0 0h10a2 2 0 002-2V9M9 21H5a2 2 0 01-2-2V9m0 0h18" />
              </svg>
            </div>
          )}
        </div>

        {/* Text */}
        <div className="space-y-3">
          <div className="inline-flex items-center gap-1.5 px-3 py-1 bg-indigo-100 text-indigo-700 text-xs font-semibold rounded-full uppercase tracking-wide">
            Welcome to DexHub
          </div>
          <h1 className="text-3xl font-bold text-gray-900">
            {splash?.title ?? 'Get started with DexHub'}
          </h1>
          <p className="text-lg text-gray-500 font-medium">
            {splash?.subtitle ?? 'Your robotics platform'}
          </p>
          <p className="text-sm text-gray-500 max-w-sm mx-auto leading-relaxed">
            {splash?.description ?? 'Complete a quick setup to get the most out of the platform.'}
          </p>
        </div>

        {/* Actions */}
        <div className="flex flex-col sm:flex-row items-center justify-center gap-3">
          <button
            onClick={() => startMutation.mutate()}
            disabled={startMutation.isPending || skipMutation.isPending}
            className="w-full sm:w-auto px-8 py-3 bg-indigo-600 text-white font-semibold rounded-2xl hover:bg-indigo-700 disabled:opacity-50 transition-all shadow-lg shadow-indigo-200 hover:shadow-indigo-300 hover:-translate-y-0.5"
          >
            {startMutation.isPending ? (
              <span className="flex items-center gap-2 justify-center">
                <svg className="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24">
                  <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" />
                  <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z" />
                </svg>
                Starting...
              </span>
            ) : (
              splash?.cta_text ?? "Let's get started →"
            )}
          </button>
          <button
            onClick={() => skipMutation.mutate()}
            disabled={startMutation.isPending || skipMutation.isPending}
            className="w-full sm:w-auto px-6 py-3 text-gray-400 hover:text-gray-600 text-sm font-medium transition-colors disabled:opacity-40"
          >
            {skipMutation.isPending ? 'Skipping...' : 'Skip for now'}
          </button>
        </div>

        {(startMutation.isError || skipMutation.isError) && (
          <p className="text-xs text-red-500">
            {((startMutation.error ?? skipMutation.error) as Error).message}
          </p>
        )}
      </div>
    </div>
  );
}
