import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { getProgress, completeTask, skipTask } from '../../api/onboarding';
import type { OnboardingPhase, OnboardingTask } from '../../types/onboarding';
import { useAuthStore } from '../../store/authStore';

const TASK_TYPE_ICON: Record<string, string> = {
  slide:       '🖼️',
  video:       '🎬',
  text:        '📄',
  interactive: '🖱️',
};

function ProgressBar({ value, className = '' }: { value: number; className?: string }) {
  return (
    <div className={`h-2 bg-gray-100 rounded-full overflow-hidden ${className}`}>
      <div
        className="h-full bg-indigo-500 rounded-full transition-all duration-500"
        style={{ width: `${Math.min(100, Math.max(0, value))}%` }}
      />
    </div>
  );
}

function TaskCard({
  task,
  onComplete,
  onSkip,
  isLoading,
}: {
  task: OnboardingTask;
  onComplete: (id: string) => void;
  onSkip: (id: string) => void;
  isLoading: boolean;
}) {
  const done     = task.status === 'completed';
  const skipped  = task.status === 'skipped';
  const inactive = done || skipped;

  return (
    <div className={`rounded-2xl border p-4 transition-all ${
      done    ? 'bg-green-50 border-green-200' :
      skipped ? 'bg-gray-50 border-gray-200 opacity-60' :
                'bg-white border-gray-100 shadow-sm hover:border-indigo-200'
    }`}>
      <div className="flex items-start gap-3">
        {/* Status icon */}
        <div className={`w-8 h-8 rounded-full flex items-center justify-center flex-shrink-0 mt-0.5 ${
          done    ? 'bg-green-500' :
          skipped ? 'bg-gray-300'  :
                    'bg-indigo-100'
        }`}>
          {done ? (
            <svg className="w-4 h-4 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2.5} d="M5 13l4 4L19 7" />
            </svg>
          ) : skipped ? (
            <svg className="w-4 h-4 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 5l7 7-7 7M5 5l7 7-7 7" />
            </svg>
          ) : (
            <span className="text-sm">{TASK_TYPE_ICON[task.type] ?? '📋'}</span>
          )}
        </div>

        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2 mb-0.5">
            <p className={`text-sm font-semibold ${done ? 'text-green-800 line-through' : 'text-gray-900'}`}>
              {task.title}
            </p>
            {task.required && !done && !skipped && (
              <span className="text-xs bg-red-100 text-red-600 px-1.5 py-0.5 rounded-full font-medium">Required</span>
            )}
            <span className="text-xs text-gray-400 capitalize">{task.type}</span>
          </div>
          {task.description && (
            <p className="text-xs text-gray-500 mb-2 leading-relaxed">{task.description}</p>
          )}
          {task.content && !inactive && (
            <div className="bg-gray-50 rounded-xl p-3 text-xs text-gray-600 mb-2 leading-relaxed">
              {task.content}
            </div>
          )}
        </div>

        {/* Actions */}
        {!inactive && (
          <div className="flex items-center gap-2 flex-shrink-0">
            {!task.required && (
              <button
                onClick={() => onSkip(task.id)}
                disabled={isLoading}
                className="text-xs text-gray-400 hover:text-gray-600 px-2 py-1 rounded-lg hover:bg-gray-100 transition-colors disabled:opacity-40"
              >
                Skip
              </button>
            )}
            <button
              onClick={() => onComplete(task.id)}
              disabled={isLoading}
              className="text-xs px-3 py-1.5 bg-indigo-600 text-white font-medium rounded-xl hover:bg-indigo-700 disabled:opacity-50 transition-colors"
            >
              {isLoading ? '...' : 'Done'}
            </button>
          </div>
        )}
      </div>
    </div>
  );
}

function PhaseAccordion({
  phase,
  defaultOpen,
  onComplete,
  onSkip,
  loadingTaskId,
}: {
  phase: OnboardingPhase;
  defaultOpen: boolean;
  onComplete: (id: string) => void;
  onSkip: (id: string) => void;
  loadingTaskId: string | null;
}) {
  const [open, setOpen] = useState(defaultOpen);
  const pct = phase.total_count > 0 ? (phase.completed_count / phase.total_count) * 100 : 0;
  const allDone = phase.completed_count === phase.total_count && phase.total_count > 0;

  return (
    <div className={`rounded-2xl border overflow-hidden ${allDone ? 'border-green-200 bg-green-50/30' : 'border-gray-100 bg-white shadow-sm'}`}>
      {/* Phase header */}
      <button
        onClick={() => setOpen((v) => !v)}
        className="w-full flex items-center gap-4 px-5 py-4 text-left hover:bg-gray-50/50 transition-colors"
      >
        <div className={`w-10 h-10 rounded-xl flex items-center justify-center flex-shrink-0 font-bold text-sm ${
          allDone ? 'bg-green-500 text-white' : 'bg-indigo-100 text-indigo-700'
        }`}>
          {allDone ? (
            <svg className="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2.5} d="M5 13l4 4L19 7" />
            </svg>
          ) : (
            String(phase.order)
          )}
        </div>
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-3 mb-1">
            <p className="text-sm font-semibold text-gray-900">{phase.title}</p>
            <span className="text-xs text-gray-400">
              {phase.completed_count}/{phase.total_count} tasks
            </span>
          </div>
          <ProgressBar value={pct} />
        </div>
        <svg
          className={`w-4 h-4 text-gray-400 flex-shrink-0 transition-transform ${open ? 'rotate-180' : ''}`}
          fill="none" viewBox="0 0 24 24" stroke="currentColor"
        >
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
        </svg>
      </button>

      {/* Tasks */}
      {open && (
        <div className="px-5 pb-4 space-y-2 border-t border-gray-100">
          {phase.description && (
            <p className="text-xs text-gray-500 pt-3">{phase.description}</p>
          )}
          {phase.tasks.map((task) => (
            <TaskCard
              key={task.id}
              task={task}
              onComplete={onComplete}
              onSkip={onSkip}
              isLoading={loadingTaskId === task.id}
            />
          ))}
        </div>
      )}
    </div>
  );
}

interface Props {
  onFinish: () => void;
}

export function OnboardingFlow({ onFinish }: Props) {
  const { accessToken } = useAuthStore();
  const qc = useQueryClient();
  const [loadingTaskId, setLoadingTaskId] = useState<string | null>(null);

  const { data: progress, isLoading } = useQuery({
    queryKey: ['onboarding-progress'],
    queryFn: () => getProgress(accessToken!),
    enabled: !!accessToken,
  });

  const completeMutation = useMutation({
    mutationFn: (taskId: string) => {
      setLoadingTaskId(taskId);
      return completeTask(accessToken!, taskId);
    },
    onSuccess: (updated) => {
      qc.setQueryData(['onboarding-progress'], updated);
      setLoadingTaskId(null);
      if (updated.status === 'completed') onFinish();
    },
    onError: () => setLoadingTaskId(null),
  });

  const skipTaskMutation = useMutation({
    mutationFn: (taskId: string) => {
      setLoadingTaskId(taskId);
      return skipTask(accessToken!, taskId);
    },
    onSuccess: (updated) => {
      qc.setQueryData(['onboarding-progress'], updated);
      setLoadingTaskId(null);
    },
    onError: () => setLoadingTaskId(null),
  });

  if (isLoading || !progress) {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center">
        <div className="w-8 h-8 border-2 border-indigo-500 border-t-transparent rounded-full animate-spin" />
      </div>
    );
  }

  // Find the first phase with incomplete tasks (default open)
  const firstIncompletePhaseIdx = progress.phases.findIndex(
    (p) => p.completed_count < p.total_count,
  );

  return (
    <div className="min-h-screen bg-gray-50">
      <div className="max-w-2xl mx-auto px-4 py-10 space-y-6">

        {/* Header */}
        <div className="text-center space-y-2">
          <h1 className="text-2xl font-bold text-gray-900">Getting Started</h1>
          <p className="text-sm text-gray-500">
            Complete the steps below to set up your DexHub workspace
          </p>
        </div>

        {/* Overall progress */}
        <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-5">
          <div className="flex items-center justify-between mb-2">
            <span className="text-sm font-semibold text-gray-700">Overall Progress</span>
            <span className="text-sm font-bold text-indigo-600">{Math.round(progress.overall_percentage)}%</span>
          </div>
          <ProgressBar value={progress.overall_percentage} />
          <div className="flex items-center justify-between mt-2 text-xs text-gray-400">
            <span>{progress.phases.reduce((s, p) => s + p.completed_count, 0)} tasks completed</span>
            <span>{progress.phases.reduce((s, p) => s + p.total_count, 0)} total</span>
          </div>
        </div>

        {/* Phases */}
        <div className="space-y-3">
          {progress.phases.map((phase, idx) => (
            <PhaseAccordion
              key={phase.id}
              phase={phase}
              defaultOpen={idx === firstIncompletePhaseIdx}
              onComplete={(id) => completeMutation.mutate(id)}
              onSkip={(id) => skipTaskMutation.mutate(id)}
              loadingTaskId={loadingTaskId}
            />
          ))}
        </div>

        {/* Finish button */}
        <div className="text-center pt-2">
          <button
            onClick={onFinish}
            className="px-6 py-2.5 border border-gray-200 text-gray-500 text-sm font-medium rounded-xl hover:bg-gray-100 transition-colors"
          >
            Continue to Dashboard →
          </button>
        </div>
      </div>
    </div>
  );
}
