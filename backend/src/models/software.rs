use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::forum::AuthorDto;

// ── Domain entities ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoftwarePackage {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub long_description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub icon: String,
    pub repository_url: Option<String>,
    pub author_id: Uuid,
    pub is_featured: bool,
    pub download_count: u64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformFile {
    pub platform: String, // "windows" | "macos" | "linux" | "universal"
    pub download_url: String,
    pub file_size: u64,   // bytes
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageVersion {
    pub id: Uuid,
    pub package_id: Uuid,
    pub version: String,  // semver e.g. "1.2.0"
    pub changelog: String,
    pub platforms: Vec<PlatformFile>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Review {
    pub id: Uuid,
    pub package_id: Uuid,
    pub user_id: Uuid,
    pub rating: u8,       // 1–5
    pub title: String,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ── DTOs ──────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageSummaryDto {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub icon: String,
    pub repository_url: Option<String>,
    pub author: AuthorDto,
    pub is_featured: bool,
    pub download_count: u64,
    pub avg_rating: f32,
    pub review_count: usize,
    pub latest_version: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageDetailDto {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub long_description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub icon: String,
    pub repository_url: Option<String>,
    pub author: AuthorDto,
    pub is_featured: bool,
    pub download_count: u64,
    pub avg_rating: f32,
    pub review_count: usize,
    pub versions: Vec<PackageVersionDto>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageVersionDto {
    pub id: String,
    pub package_id: String,
    pub version: String,
    pub changelog: String,
    pub platforms: Vec<PlatformFileDto>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformFileDto {
    pub platform: String,
    pub download_url: String,
    pub file_size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewDto {
    pub id: String,
    pub package_id: String,
    pub author: AuthorDto,
    pub rating: u8,
    pub title: String,
    pub body: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadInfoDto {
    pub download_url: String,
    pub file_size: u64,
    pub sha256: String,
    pub platform: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoftwarePaginatedResponse<T> {
    pub data: Vec<T>,
    pub total: usize,
    pub page: usize,
    pub per_page: usize,
}

// ── Request bodies ────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CreatePackageRequest {
    pub name: String,
    pub description: String,
    pub long_description: String,
    pub category: String,
    pub tags: Option<Vec<String>>,
    pub icon: String,
    pub repository_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePackageRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub long_description: Option<String>,
    pub category: Option<String>,
    pub tags: Option<Vec<String>>,
    pub icon: Option<String>,
    pub repository_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateVersionRequest {
    pub version: String,
    pub changelog: String,
    pub platforms: Vec<CreatePlatformFileRequest>,
}

#[derive(Debug, Deserialize)]
pub struct CreatePlatformFileRequest {
    pub platform: String,
    pub download_url: String,
    pub file_size: u64,
    pub sha256: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateReviewRequest {
    pub rating: u8,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateReviewRequest {
    pub rating: Option<u8>,
    pub title: Option<String>,
    pub body: Option<String>,
}

// ── Query params ──────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize, Default)]
pub struct PackageListQuery {
    pub search: Option<String>,
    pub category: Option<String>,
    pub featured: Option<bool>,
    pub sort: Option<String>, // "downloads" | "rating" | "latest" | "name"
    pub page: Option<usize>,
    pub per_page: Option<usize>,
}

#[derive(Debug, Deserialize, Default)]
pub struct ReviewListQuery {
    pub page: Option<usize>,
    pub per_page: Option<usize>,
    pub sort: Option<String>, // "newest" | "rating_high" | "rating_low"
}
