export type OnboardingTaskType = 'slide' | 'video' | 'text' | 'interactive';
export type OnboardingStatus = 'not_started' | 'in_progress' | 'completed' | 'skipped';
export type OnboardingTaskStatus = 'pending' | 'completed' | 'skipped';

export interface OnboardingSplashContent {
  title: string;
  subtitle: string;
  description: string;
  illustration_url?: string;
  cta_text: string;
}

export interface OnboardingTask {
  id: string;
  phase_id: string;
  title: string;
  description?: string;
  content?: string;
  type: OnboardingTaskType;
  required: boolean;
  order: number;
  status: OnboardingTaskStatus;
}

export interface OnboardingPhase {
  id: string;
  title: string;
  description?: string;
  order: number;
  tasks: OnboardingTask[];
  completed_count: number;
  total_count: number;
}

export interface OnboardingProgress {
  status: OnboardingStatus;
  overall_percentage: number;
  phases: OnboardingPhase[];
}

// ── Admin types ───────────────────────────────────────────────────────────────

export interface AdminPhase {
  id: string;
  title: string;
  description?: string;
  order: number;
  task_count: number;
  created_at: string;
}

export interface AdminTask {
  id: string;
  phase_id: string;
  title: string;
  description?: string;
  content?: string;
  type: OnboardingTaskType;
  required: boolean;
  order: number;
  created_at: string;
}

export interface CreatePhaseRequest {
  title: string;
  description?: string;
  order?: number;
}

export interface UpdatePhaseRequest {
  title?: string;
  description?: string;
  order?: number;
}

export interface CreateTaskRequest {
  title: string;
  description?: string;
  content?: string;
  type: OnboardingTaskType;
  required?: boolean;
  order?: number;
}

export interface UpdateTaskRequest {
  title?: string;
  description?: string;
  content?: string;
  type?: OnboardingTaskType;
  required?: boolean;
  order?: number;
}
