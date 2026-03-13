use uuid::Uuid;
use chrono::Utc;

use crate::app_state::AppState;
use crate::models::onboarding::{
    CreatePhaseRequest, CreateTaskRequest, OnboardingPhase, OnboardingProgressDto,
    OnboardingTask, PhaseProgressDto, SplashDto, TaskDto, TaskProgressDto,
    UpdatePhaseRequest, UpdateTaskRequest, UserOnboardingState, UserTaskProgress,
};

// ── Splash ─────────────────────────────────────────────────────────────────

pub fn get_splash() -> SplashDto {
    SplashDto {
        title:        "Welcome to DexHub".to_string(),
        subtitle:     "Let's get your robot set up in just a few minutes.".to_string(),
        illustration: "/assets/onboarding/welcome.svg".to_string(),
        cta_start:    "Get Started".to_string(),
        cta_skip:     "Skip for now".to_string(),
    }
}

// ── Progress ───────────────────────────────────────────────────────────────

pub async fn get_progress(user_id: Uuid, state: &AppState) -> OnboardingProgressDto {
    let phases     = state.onboarding.phases.read().await;
    let tasks      = state.onboarding.tasks.read().await;
    let progresses = state.onboarding.progress.read().await;
    let states     = state.onboarding.states.read().await;

    let user_state = states.get(&user_id).cloned();
    let started    = user_state.as_ref().map(|s| s.started_at.is_some()).unwrap_or(false);
    let skipped    = user_state.as_ref().map(|s| s.skipped_at.is_some()).unwrap_or(false);
    let completed  = user_state.as_ref().map(|s| s.completed_at.is_some()).unwrap_or(false);
    let current_phase_id = user_state.as_ref().and_then(|s| s.current_phase_id).map(|id| id.to_string());

    let mut phase_list: Vec<&OnboardingPhase> = phases.values().collect();
    phase_list.sort_by_key(|p| p.order);

    let mut phase_dtos: Vec<PhaseProgressDto> = Vec::new();
    let mut overall_required  = 0usize;
    let mut overall_completed = 0usize;

    for phase in &phase_list {
        let mut phase_tasks: Vec<&OnboardingTask> = tasks.values()
            .filter(|t| t.phase_id == phase.id)
            .collect();
        phase_tasks.sort_by_key(|t| t.order);

        let total_tasks    = phase_tasks.len();
        let required_tasks = phase_tasks.iter().filter(|t| t.is_required).count();

        let mut completed_required = 0usize;
        let mut task_dtos: Vec<TaskProgressDto> = Vec::new();

        for task in &phase_tasks {
            let prog = progresses.iter().find(|p| p.user_id == user_id && p.task_id == task.id);
            let is_completed = prog.map(|p| p.completed_at.is_some()).unwrap_or(false);
            let is_skipped   = prog.map(|p| p.skipped_at.is_some()).unwrap_or(false);
            let completed_at = prog.and_then(|p| p.completed_at).map(|t| t.to_rfc3339());
            let skipped_at   = prog.and_then(|p| p.skipped_at).map(|t| t.to_rfc3339());

            if task.is_required && is_completed {
                completed_required += 1;
            }

            task_dtos.push(TaskProgressDto {
                task: task_to_dto(task),
                is_completed,
                is_skipped,
                completed_at,
                skipped_at,
            });
        }

        overall_required  += required_tasks;
        overall_completed += completed_required;

        let progress_pct = if total_tasks == 0 {
            0.0
        } else {
            (completed_required as f32 / required_tasks.max(1) as f32) * 100.0
        };

        let is_complete = required_tasks > 0 && completed_required == required_tasks;

        phase_dtos.push(PhaseProgressDto {
            id:              phase.id.to_string(),
            title:           phase.title.clone(),
            description:     phase.description.clone(),
            order:           phase.order,
            is_collapsible:  phase.is_collapsible,
            tasks:           task_dtos,
            total_tasks,
            required_tasks,
            completed_tasks: completed_required,
            is_complete,
            progress_pct,
        });
    }

    let phases_complete = phase_dtos.iter().filter(|p| p.is_complete).count();
    let phases_total    = phase_dtos.len();
    let overall_pct = if overall_required == 0 {
        0.0
    } else {
        (overall_completed as f32 / overall_required as f32) * 100.0
    };

    OnboardingProgressDto {
        started,
        skipped,
        completed,
        current_phase_id,
        overall_pct,
        phases_complete,
        phases_total,
        phases: phase_dtos,
    }
}

// ── User actions ───────────────────────────────────────────────────────────

pub async fn start_onboarding(user_id: Uuid, state: &AppState) {
    let mut states = state.onboarding.states.write().await;
    let phases     = state.onboarding.phases.read().await;

    let first_phase = {
        let mut list: Vec<&OnboardingPhase> = phases.values().collect();
        list.sort_by_key(|p| p.order);
        list.first().map(|p| p.id)
    };

    let entry = states.entry(user_id).or_insert(UserOnboardingState {
        user_id,
        started_at:       None,
        completed_at:     None,
        skipped_at:       None,
        current_phase_id: None,
    });

    entry.started_at       = Some(Utc::now());
    entry.skipped_at       = None;
    entry.current_phase_id = first_phase;
}

pub async fn skip_onboarding(user_id: Uuid, state: &AppState) {
    let mut states = state.onboarding.states.write().await;
    let entry = states.entry(user_id).or_insert(UserOnboardingState {
        user_id,
        started_at:       None,
        completed_at:     None,
        skipped_at:       None,
        current_phase_id: None,
    });
    entry.skipped_at = Some(Utc::now());
}

pub async fn complete_task(user_id: Uuid, task_id: Uuid, state: &AppState) -> bool {
    let tasks = state.onboarding.tasks.read().await;
    if !tasks.contains_key(&task_id) {
        return false;
    }
    drop(tasks);

    let mut progress = state.onboarding.progress.write().await;
    if let Some(p) = progress.iter_mut().find(|p| p.user_id == user_id && p.task_id == task_id) {
        p.completed_at = Some(Utc::now());
        p.skipped_at   = None;
    } else {
        progress.push(UserTaskProgress {
            id:           Uuid::new_v4(),
            user_id,
            task_id,
            completed_at: Some(Utc::now()),
            skipped_at:   None,
        });
    }
    drop(progress);

    // Check overall completion
    check_and_mark_complete(user_id, state).await;
    true
}

pub async fn skip_task(user_id: Uuid, task_id: Uuid, state: &AppState) -> bool {
    let tasks = state.onboarding.tasks.read().await;
    if !tasks.contains_key(&task_id) {
        return false;
    }
    drop(tasks);

    let mut progress = state.onboarding.progress.write().await;
    if let Some(p) = progress.iter_mut().find(|p| p.user_id == user_id && p.task_id == task_id) {
        p.skipped_at   = Some(Utc::now());
        p.completed_at = None;
    } else {
        progress.push(UserTaskProgress {
            id:           Uuid::new_v4(),
            user_id,
            task_id,
            completed_at: None,
            skipped_at:   Some(Utc::now()),
        });
    }
    true
}

async fn check_and_mark_complete(user_id: Uuid, state: &AppState) {
    let tasks    = state.onboarding.tasks.read().await;
    let progress = state.onboarding.progress.read().await;

    let all_required_done = tasks.values()
        .filter(|t| t.is_required)
        .all(|t| {
            progress.iter()
                .any(|p| p.user_id == user_id && p.task_id == t.id && p.completed_at.is_some())
        });

    drop(tasks);
    drop(progress);

    if all_required_done {
        let mut states = state.onboarding.states.write().await;
        if let Some(s) = states.get_mut(&user_id) {
            if s.completed_at.is_none() {
                s.completed_at = Some(Utc::now());
            }
        }
    }
}

// ── Admin: phases ─────────────────────────────────────────────────────────

pub async fn list_phases(state: &AppState) -> Vec<OnboardingPhase> {
    let mut list: Vec<OnboardingPhase> = state.onboarding.phases.read().await
        .values().cloned().collect();
    list.sort_by_key(|p| p.order);
    list
}

pub async fn create_phase(req: CreatePhaseRequest, state: &AppState) -> OnboardingPhase {
    let mut phases = state.onboarding.phases.write().await;
    let order = req.order.unwrap_or_else(|| phases.len() as i32 + 1);
    let now   = Utc::now();
    let phase = OnboardingPhase {
        id:             Uuid::new_v4(),
        title:          req.title,
        description:    req.description,
        order,
        is_collapsible: req.is_collapsible.unwrap_or(false),
        created_at:     now,
        updated_at:     now,
    };
    phases.insert(phase.id, phase.clone());
    phase
}

pub async fn update_phase(
    phase_id: Uuid,
    req: UpdatePhaseRequest,
    state: &AppState,
) -> Option<OnboardingPhase> {
    let mut phases = state.onboarding.phases.write().await;
    let phase = phases.get_mut(&phase_id)?;
    if let Some(v) = req.title          { phase.title          = v; }
    if let Some(v) = req.description    { phase.description    = v; }
    if let Some(v) = req.order          { phase.order          = v; }
    if let Some(v) = req.is_collapsible { phase.is_collapsible = v; }
    phase.updated_at = Utc::now();
    Some(phase.clone())
}

pub async fn delete_phase(phase_id: Uuid, state: &AppState) -> bool {
    let removed = state.onboarding.phases.write().await.remove(&phase_id).is_some();
    if removed {
        // Cascade: remove tasks in this phase and their progress
        let task_ids: Vec<Uuid> = state.onboarding.tasks.read().await
            .values()
            .filter(|t| t.phase_id == phase_id)
            .map(|t| t.id)
            .collect();

        let mut tasks = state.onboarding.tasks.write().await;
        for tid in &task_ids { tasks.remove(tid); }
        drop(tasks);

        let mut progress = state.onboarding.progress.write().await;
        progress.retain(|p| !task_ids.contains(&p.task_id));
    }
    removed
}

// ── Admin: tasks ──────────────────────────────────────────────────────────

pub async fn list_tasks(phase_id: Uuid, state: &AppState) -> Option<Vec<OnboardingTask>> {
    if !state.onboarding.phases.read().await.contains_key(&phase_id) {
        return None;
    }
    let mut list: Vec<OnboardingTask> = state.onboarding.tasks.read().await
        .values()
        .filter(|t| t.phase_id == phase_id)
        .cloned()
        .collect();
    list.sort_by_key(|t| t.order);
    Some(list)
}

pub async fn create_task(
    phase_id: Uuid,
    req: CreateTaskRequest,
    state: &AppState,
) -> Option<OnboardingTask> {
    if !state.onboarding.phases.read().await.contains_key(&phase_id) {
        return None;
    }
    let mut tasks = state.onboarding.tasks.write().await;
    let order = req.order.unwrap_or_else(|| {
        tasks.values().filter(|t| t.phase_id == phase_id).count() as i32 + 1
    });
    let now  = Utc::now();
    let task = OnboardingTask {
        id:          Uuid::new_v4(),
        phase_id,
        title:       req.title,
        description: req.description,
        task_type:   req.task_type,
        content:     req.content,
        order,
        is_required: req.is_required.unwrap_or(true),
        created_at:  now,
        updated_at:  now,
    };
    tasks.insert(task.id, task.clone());
    Some(task)
}

pub async fn update_task(
    task_id: Uuid,
    req: UpdateTaskRequest,
    state: &AppState,
) -> Option<OnboardingTask> {
    let mut tasks = state.onboarding.tasks.write().await;
    let task = tasks.get_mut(&task_id)?;
    if let Some(v) = req.title       { task.title       = v; }
    if let Some(v) = req.description { task.description = v; }
    if let Some(v) = req.task_type   { task.task_type   = v; }
    if let Some(v) = req.content     { task.content     = v; }
    if let Some(v) = req.order       { task.order       = v; }
    if let Some(v) = req.is_required { task.is_required = v; }
    task.updated_at = Utc::now();
    Some(task.clone())
}

pub async fn delete_task(task_id: Uuid, state: &AppState) -> bool {
    let removed = state.onboarding.tasks.write().await.remove(&task_id).is_some();
    if removed {
        state.onboarding.progress.write().await.retain(|p| p.task_id != task_id);
    }
    removed
}

// ── Helpers ───────────────────────────────────────────────────────────────

fn task_to_dto(task: &OnboardingTask) -> TaskDto {
    TaskDto {
        id:          task.id.to_string(),
        phase_id:    task.phase_id.to_string(),
        title:       task.title.clone(),
        description: task.description.clone(),
        task_type:   task.task_type.clone(),
        content:     task.content.clone(),
        order:       task.order,
        is_required: task.is_required,
    }
}
