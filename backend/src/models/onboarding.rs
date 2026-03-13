use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

// ── Enums ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TaskType {
    Slide,
    Video,
    Text,
    Interactive,
}

// ── Domain structs ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnboardingPhase {
    pub id:             Uuid,
    pub title:          String,
    pub description:    String,
    pub order:          i32,
    pub is_collapsible: bool,
    pub created_at:     DateTime<Utc>,
    pub updated_at:     DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnboardingTask {
    pub id:          Uuid,
    pub phase_id:    Uuid,
    pub title:       String,
    pub description: String,
    pub task_type:   TaskType,
    /// Type-specific payload:
    /// Slide:       { "slides": [{ "title", "body", "image_url" }] }
    /// Video:       { "video_url", "duration_seconds", "thumbnail_url" }
    /// Text:        { "markdown" }
    /// Interactive: { "component": "robot_connect"|"profile_setup"|..., "config": {} }
    pub content:     Value,
    pub order:       i32,
    pub is_required: bool,
    pub created_at:  DateTime<Utc>,
    pub updated_at:  DateTime<Utc>,
}

/// Per-user, per-task progress record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserTaskProgress {
    pub id:           Uuid,
    pub user_id:      Uuid,
    pub task_id:      Uuid,
    pub completed_at: Option<DateTime<Utc>>,
    pub skipped_at:   Option<DateTime<Utc>>,
}

impl UserTaskProgress {
    pub fn is_done(&self) -> bool {
        self.completed_at.is_some() || self.skipped_at.is_some()
    }
}

/// Per-user overall onboarding state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserOnboardingState {
    pub user_id:          Uuid,
    pub started_at:       Option<DateTime<Utc>>,
    pub completed_at:     Option<DateTime<Utc>>,
    pub skipped_at:       Option<DateTime<Utc>>,
    pub current_phase_id: Option<Uuid>,
}

// ── DTOs ──────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplashDto {
    pub title:        String,
    pub subtitle:     String,
    pub illustration: String, // URL or asset key
    pub cta_start:    String,
    pub cta_skip:     String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskDto {
    pub id:          String,
    pub phase_id:    String,
    pub title:       String,
    pub description: String,
    pub task_type:   TaskType,
    pub content:     Value,
    pub order:       i32,
    pub is_required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskProgressDto {
    #[serde(flatten)]
    pub task:         TaskDto,
    pub is_completed: bool,
    pub is_skipped:   bool,
    pub completed_at: Option<String>,
    pub skipped_at:   Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseProgressDto {
    pub id:              String,
    pub title:           String,
    pub description:     String,
    pub order:           i32,
    pub is_collapsible:  bool,
    pub tasks:           Vec<TaskProgressDto>,
    pub total_tasks:     usize,
    pub required_tasks:  usize,
    pub completed_tasks: usize,  // required completed
    pub is_complete:     bool,   // all required done
    pub progress_pct:    f32,    // completed / total * 100
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnboardingProgressDto {
    pub started:           bool,
    pub skipped:           bool,
    pub completed:         bool,
    pub current_phase_id:  Option<String>,
    pub overall_pct:       f32,
    pub phases_complete:   usize,
    pub phases_total:      usize,
    pub phases:            Vec<PhaseProgressDto>,
}

// ── Request bodies ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct CreatePhaseRequest {
    pub title:          String,
    pub description:    String,
    pub order:          Option<i32>,
    pub is_collapsible: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdatePhaseRequest {
    pub title:          Option<String>,
    pub description:    Option<String>,
    pub order:          Option<i32>,
    pub is_collapsible: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateTaskRequest {
    pub title:       String,
    pub description: String,
    pub task_type:   TaskType,
    pub content:     Value,
    pub order:       Option<i32>,
    pub is_required: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateTaskRequest {
    pub title:       Option<String>,
    pub description: Option<String>,
    pub task_type:   Option<TaskType>,
    pub content:     Option<Value>,
    pub order:       Option<i32>,
    pub is_required: Option<bool>,
}
