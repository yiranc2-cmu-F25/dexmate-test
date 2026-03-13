use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::forum::AuthorDto;

// ── Enums ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WikiPageStatus {
    Draft,
    Published,
}

// ── Domain entities ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiPage {
    pub id: Uuid,
    pub parent_id: Option<Uuid>,
    pub title: String,
    pub slug: String,
    pub content: String, // rich HTML
    pub status: WikiPageStatus,
    pub author_id: Uuid,
    pub display_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub published_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiVersion {
    pub id: Uuid,
    pub page_id: Uuid,
    pub version_num: u32,
    pub title: String,
    pub content: String,
    pub editor_id: Uuid,
    pub change_summary: String,
    pub created_at: DateTime<Utc>,
}

// ── DTOs ──────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiPageSummaryDto {
    pub id: String,
    pub parent_id: Option<String>,
    pub title: String,
    pub slug: String,
    pub status: WikiPageStatus,
    pub author: AuthorDto,
    pub display_order: i32,
    pub children_count: usize,
    pub current_version: u32,
    pub created_at: String,
    pub updated_at: String,
    pub published_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiPageDetailDto {
    pub id: String,
    pub parent_id: Option<String>,
    pub title: String,
    pub slug: String,
    pub content: String,
    pub status: WikiPageStatus,
    pub author: AuthorDto,
    pub display_order: i32,
    pub children_count: usize,
    pub current_version: u32,
    pub created_at: String,
    pub updated_at: String,
    pub published_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiVersionDto {
    pub id: String,
    pub page_id: String,
    pub version_num: u32,
    pub title: String,
    pub content: String,
    pub editor: AuthorDto,
    pub change_summary: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiTreeNode {
    pub page: WikiPageSummaryDto,
    pub children: Vec<WikiTreeNode>,
}

// ── Request bodies ────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CreatePageRequest {
    pub parent_id: Option<Uuid>,
    pub title: String,
    pub slug: Option<String>,
    pub content: String,
    pub change_summary: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePageRequest {
    pub title: Option<String>,
    pub content: Option<String>,
    /// None = field not sent (no change).
    /// Some(None) = explicitly set to null (remove parent).
    /// Some(Some(id)) = set new parent.
    #[serde(default)]
    pub parent_id: Option<Option<Uuid>>,
    pub change_summary: String,
}

#[derive(Debug, Deserialize)]
pub struct ReorderChildrenRequest {
    pub page_ids: Vec<Uuid>,
}

// ── Query params ──────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize, Default)]
pub struct PageListQuery {
    pub parent_id: Option<Uuid>,
    pub status: Option<String>, // "draft" | "published"
    pub page: Option<usize>,
    pub per_page: Option<usize>,
}

#[derive(Debug, Deserialize, Default)]
pub struct WikiSearchQuery {
    pub q: Option<String>,
    pub page: Option<usize>,
    pub per_page: Option<usize>,
}

// ── Paginated response ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiPaginatedResponse<T> {
    pub data: Vec<T>,
    pub total: usize,
    pub page: usize,
    pub per_page: usize,
}
