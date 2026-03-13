import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import {
  adminGetPhases,
  adminCreatePhase,
  adminUpdatePhase,
  adminDeletePhase,
  adminGetTasks,
  adminCreateTask,
  adminUpdateTask,
  adminDeleteTask,
} from '../../../api/onboarding';
import type { AdminPhase, AdminTask, OnboardingTaskType } from '../../../types/onboarding';
import { useAuthStore } from '../../../store/authStore';

const TASK_TYPES: OnboardingTaskType[] = ['slide', 'video', 'text', 'interactive'];
const TYPE_ICON: Record<OnboardingTaskType, string> = {
  slide: '🖼️', video: '🎬', text: '📄', interactive: '🖱️',
};

// ── Phase form ────────────────────────────────────────────────────────────────

function PhaseForm({
  initial,
  onSave,
  onCancel,
  isPending,
}: {
  initial?: Partial<AdminPhase>;
  onSave: (d: { title: string; description: string; order: number }) => void;
  onCancel: () => void;
  isPending: boolean;
}) {
  const [title, setTitle] = useState(initial?.title ?? '');
  const [description, setDescription] = useState(initial?.description ?? '');
  const [order, setOrder] = useState(initial?.order ?? 0);

  return (
    <div className="bg-indigo-50 rounded-2xl border border-indigo-100 p-4 space-y-3">
      <div className="flex gap-3">
        <div className="flex-1 space-y-1">
          <label className="text-xs font-medium text-gray-600">Title <span className="text-red-500">*</span></label>
          <input value={title} onChange={(e) => setTitle(e.target.value)} placeholder="Phase title"
            className="w-full px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300 bg-white" />
        </div>
        <div className="w-24 space-y-1">
          <label className="text-xs font-medium text-gray-600">Order</label>
          <input type="number" value={order} onChange={(e) => setOrder(Number(e.target.value))}
            className="w-full px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300 bg-white" />
        </div>
      </div>
      <div className="space-y-1">
        <label className="text-xs font-medium text-gray-600">Description</label>
        <input value={description} onChange={(e) => setDescription(e.target.value)} placeholder="Short description..."
          className="w-full px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300 bg-white" />
      </div>
      <div className="flex justify-end gap-2">
        <button onClick={onCancel} className="px-3 py-1.5 text-sm text-gray-500 hover:text-gray-700">Cancel</button>
        <button onClick={() => onSave({ title, description, order })} disabled={!title.trim() || isPending}
          className="px-4 py-1.5 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 disabled:opacity-50 transition-colors">
          {isPending ? 'Saving...' : 'Save'}
        </button>
      </div>
    </div>
  );
}

// ── Task form ─────────────────────────────────────────────────────────────────

function TaskForm({
  initial,
  onSave,
  onCancel,
  isPending,
}: {
  initial?: Partial<AdminTask>;
  onSave: (d: { title: string; description: string; content: string; type: OnboardingTaskType; required: boolean; order: number }) => void;
  onCancel: () => void;
  isPending: boolean;
}) {
  const [title, setTitle]           = useState(initial?.title ?? '');
  const [description, setDesc]      = useState(initial?.description ?? '');
  const [content, setContent]       = useState(initial?.content ?? '');
  const [type, setType]             = useState<OnboardingTaskType>(initial?.type ?? 'text');
  const [required, setRequired]     = useState(initial?.required ?? true);
  const [order, setOrder]           = useState(initial?.order ?? 0);

  return (
    <div className="bg-blue-50 rounded-2xl border border-blue-100 p-4 space-y-3 ml-6">
      <div className="flex gap-3">
        <div className="flex-1 space-y-1">
          <label className="text-xs font-medium text-gray-600">Title <span className="text-red-500">*</span></label>
          <input value={title} onChange={(e) => setTitle(e.target.value)} placeholder="Task title"
            className="w-full px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300 bg-white" />
        </div>
        <div className="w-32 space-y-1">
          <label className="text-xs font-medium text-gray-600">Type</label>
          <select value={type} onChange={(e) => setType(e.target.value as OnboardingTaskType)}
            className="w-full px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300 bg-white">
            {TASK_TYPES.map((t) => (
              <option key={t} value={t}>{TYPE_ICON[t]} {t}</option>
            ))}
          </select>
        </div>
        <div className="w-20 space-y-1">
          <label className="text-xs font-medium text-gray-600">Order</label>
          <input type="number" value={order} onChange={(e) => setOrder(Number(e.target.value))}
            className="w-full px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300 bg-white" />
        </div>
      </div>
      <div className="space-y-1">
        <label className="text-xs font-medium text-gray-600">Description</label>
        <input value={description} onChange={(e) => setDesc(e.target.value)} placeholder="Brief description shown to user"
          className="w-full px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300 bg-white" />
      </div>
      <div className="space-y-1">
        <label className="text-xs font-medium text-gray-600">Content (shown in task body)</label>
        <textarea value={content} onChange={(e) => setContent(e.target.value)} placeholder="Instructions, video URL, slide content..." rows={2}
          className="w-full px-3 py-2 rounded-xl border border-gray-200 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-300 bg-white resize-none" />
      </div>
      <div className="flex items-center gap-2">
        <input type="checkbox" id="req" checked={required} onChange={(e) => setRequired(e.target.checked)}
          className="w-4 h-4 rounded text-indigo-600 focus:ring-indigo-300" />
        <label htmlFor="req" className="text-xs text-gray-600">Required (cannot be skipped)</label>
      </div>
      <div className="flex justify-end gap-2">
        <button onClick={onCancel} className="px-3 py-1.5 text-sm text-gray-500 hover:text-gray-700">Cancel</button>
        <button onClick={() => onSave({ title, description, content, type, required, order })} disabled={!title.trim() || isPending}
          className="px-4 py-1.5 bg-blue-600 text-white text-sm font-medium rounded-xl hover:bg-blue-700 disabled:opacity-50 transition-colors">
          {isPending ? 'Saving...' : 'Save Task'}
        </button>
      </div>
    </div>
  );
}

// ── Phase row with inline task management ─────────────────────────────────────

function PhaseRow({ phase }: { phase: AdminPhase }) {
  const { accessToken } = useAuthStore();
  const qc = useQueryClient();
  const [expanded, setExpanded] = useState(false);
  const [editingPhase, setEditingPhase] = useState(false);
  const [addingTask, setAddingTask] = useState(false);
  const [editingTaskId, setEditingTaskId] = useState<string | null>(null);

  const { data: tasks = [] } = useQuery({
    queryKey: ['admin-onboarding-tasks', phase.id],
    queryFn: () => adminGetTasks(accessToken!, phase.id),
    enabled: !!accessToken && expanded,
  });

  const updatePhaseMutation = useMutation({
    mutationFn: (d: Parameters<typeof adminUpdatePhase>[2]) =>
      adminUpdatePhase(accessToken!, phase.id, d),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['admin-onboarding-phases'] });
      setEditingPhase(false);
    },
  });

  const deletePhaseMutation = useMutation({
    mutationFn: () => adminDeletePhase(accessToken!, phase.id),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['admin-onboarding-phases'] }),
  });

  const createTaskMutation = useMutation({
    mutationFn: (d: Parameters<typeof adminCreateTask>[2]) =>
      adminCreateTask(accessToken!, phase.id, d),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['admin-onboarding-tasks', phase.id] });
      setAddingTask(false);
    },
  });

  const updateTaskMutation = useMutation({
    mutationFn: ({ id, ...d }: { id: string } & Parameters<typeof adminUpdateTask>[2]) =>
      adminUpdateTask(accessToken!, id, d),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['admin-onboarding-tasks', phase.id] });
      setEditingTaskId(null);
    },
  });

  const deleteTaskMutation = useMutation({
    mutationFn: (id: string) => adminDeleteTask(accessToken!, id),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['admin-onboarding-tasks', phase.id] }),
  });

  if (editingPhase) {
    return (
      <PhaseForm
        initial={phase}
        onSave={(d) => updatePhaseMutation.mutate(d)}
        onCancel={() => setEditingPhase(false)}
        isPending={updatePhaseMutation.isPending}
      />
    );
  }

  return (
    <div className="bg-white rounded-2xl border border-gray-100 shadow-sm overflow-hidden">
      {/* Phase header */}
      <div className="flex items-center gap-3 px-5 py-4">
        <button onClick={() => setExpanded((v) => !v)} className="flex items-center gap-3 flex-1 text-left group">
          <div className="w-8 h-8 rounded-xl bg-indigo-100 flex items-center justify-center text-sm font-bold text-indigo-700 flex-shrink-0">
            {phase.order}
          </div>
          <div className="flex-1 min-w-0">
            <p className="text-sm font-semibold text-gray-900 group-hover:text-indigo-600 transition-colors">{phase.title}</p>
            {phase.description && <p className="text-xs text-gray-500 truncate">{phase.description}</p>}
          </div>
          <span className="text-xs text-gray-400">{phase.task_count} task{phase.task_count !== 1 ? 's' : ''}</span>
          <svg className={`w-4 h-4 text-gray-400 transition-transform ${expanded ? 'rotate-180' : ''}`}
            fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
          </svg>
        </button>
        <div className="flex gap-1">
          <button onClick={() => setEditingPhase(true)}
            className="text-xs text-indigo-600 hover:text-indigo-700 px-2 py-1 rounded-lg hover:bg-indigo-50 transition-colors">
            Edit
          </button>
          <button onClick={() => { if (confirm('Delete this phase and all its tasks?')) deletePhaseMutation.mutate(); }}
            disabled={deletePhaseMutation.isPending}
            className="text-xs text-red-400 hover:text-red-600 px-2 py-1 rounded-lg hover:bg-red-50 transition-colors disabled:opacity-40">
            Delete
          </button>
        </div>
      </div>

      {/* Tasks */}
      {expanded && (
        <div className="border-t border-gray-100 px-5 pb-4 pt-3 space-y-2">
          {tasks.map((task) => (
            editingTaskId === task.id ? (
              <TaskForm
                key={task.id}
                initial={task}
                onSave={(d) => updateTaskMutation.mutate({ id: task.id, ...d })}
                onCancel={() => setEditingTaskId(null)}
                isPending={updateTaskMutation.isPending}
              />
            ) : (
              <div key={task.id} className="flex items-center gap-3 px-3 py-2.5 bg-gray-50 rounded-xl group">
                <span className="text-sm">{TYPE_ICON[task.type]}</span>
                <div className="flex-1 min-w-0">
                  <p className="text-xs font-medium text-gray-800">{task.title}</p>
                  {task.description && <p className="text-xs text-gray-500 truncate">{task.description}</p>}
                </div>
                <div className="flex items-center gap-2 opacity-0 group-hover:opacity-100 transition-opacity">
                  {task.required && <span className="text-xs bg-red-100 text-red-500 px-1.5 py-0.5 rounded-full">Required</span>}
                  <span className="text-xs text-gray-400 capitalize">{task.type}</span>
                  <button onClick={() => setEditingTaskId(task.id)}
                    className="text-xs text-indigo-600 hover:text-indigo-700 px-1.5 py-0.5 rounded hover:bg-indigo-50 transition-colors">
                    Edit
                  </button>
                  <button onClick={() => { if (confirm('Delete this task?')) deleteTaskMutation.mutate(task.id); }}
                    disabled={deleteTaskMutation.isPending}
                    className="text-xs text-red-400 hover:text-red-600 px-1.5 py-0.5 rounded hover:bg-red-50 transition-colors disabled:opacity-40">
                    Delete
                  </button>
                </div>
              </div>
            )
          ))}

          {addingTask ? (
            <TaskForm
              onSave={(d) => createTaskMutation.mutate(d)}
              onCancel={() => setAddingTask(false)}
              isPending={createTaskMutation.isPending}
            />
          ) : (
            <button onClick={() => setAddingTask(true)}
              className="w-full py-2 border-2 border-dashed border-gray-200 rounded-xl text-xs text-gray-400 hover:border-indigo-300 hover:text-indigo-500 transition-colors">
              + Add Task
            </button>
          )}
        </div>
      )}
    </div>
  );
}

// ── Section root ──────────────────────────────────────────────────────────────

export function OnboardingSection() {
  const { accessToken } = useAuthStore();
  const qc = useQueryClient();
  const [showCreate, setShowCreate] = useState(false);

  const { data: phases = [], isLoading } = useQuery({
    queryKey: ['admin-onboarding-phases'],
    queryFn: () => adminGetPhases(accessToken!),
    enabled: !!accessToken,
  });

  const createPhaseMutation = useMutation({
    mutationFn: (d: Parameters<typeof adminCreatePhase>[1]) => adminCreatePhase(accessToken!, d),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['admin-onboarding-phases'] });
      setShowCreate(false);
    },
  });

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <p className="text-sm text-gray-500">{phases.length} phase{phases.length !== 1 ? 's' : ''}</p>
        {!showCreate && (
          <button onClick={() => setShowCreate(true)}
            className="px-4 py-2 bg-indigo-600 text-white text-sm font-medium rounded-xl hover:bg-indigo-700 transition-colors">
            + New Phase
          </button>
        )}
      </div>

      {showCreate && (
        <PhaseForm
          onSave={(d) => createPhaseMutation.mutate(d)}
          onCancel={() => setShowCreate(false)}
          isPending={createPhaseMutation.isPending}
        />
      )}

      {isLoading ? (
        [...Array(3)].map((_, i) => (
          <div key={i} className="h-16 bg-gray-100 rounded-2xl animate-pulse" />
        ))
      ) : phases.length === 0 ? (
        <div className="bg-white rounded-2xl border border-gray-100 shadow-sm p-12 text-center text-sm text-gray-400">
          No onboarding phases yet. Create one to get started.
        </div>
      ) : (
        <div className="space-y-3">
          {phases.map((phase) => <PhaseRow key={phase.id} phase={phase} />)}
        </div>
      )}
    </div>
  );
}
