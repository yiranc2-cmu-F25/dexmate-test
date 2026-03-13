use std::collections::HashMap;
use uuid::Uuid;
use chrono::Utc;

use crate::app_state::AppState;
use crate::models::forum::AuthorDto;
use crate::models::user::UserRole;
use crate::models::software::{
    CreatePackageRequest, CreateReviewRequest, CreateVersionRequest, DownloadInfoDto,
    PackageDetailDto, PackageListQuery, PackageSummaryDto, PackageVersion, PackageVersionDto,
    PlatformFile, PlatformFileDto, Review, ReviewDto, ReviewListQuery, SoftwarePackage,
    SoftwarePaginatedResponse, UpdatePackageRequest, UpdateReviewRequest,
};

// ── Private helpers ───────────────────────────────────────────────────────────

fn to_slug(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

async fn author_dto(user_id: Uuid, state: &AppState) -> AuthorDto {
    let users = state.users.read().await;
    if let Some(u) = users.get(&user_id) {
        AuthorDto { id: u.id.to_string(), name: u.name.clone(), avatar_url: u.avatar_url.clone() }
    } else {
        AuthorDto { id: user_id.to_string(), name: "Unknown".to_string(), avatar_url: None }
    }
}

fn compute_avg_rating(package_id: Uuid, reviews: &HashMap<Uuid, Review>) -> f32 {
    let pkg_reviews: Vec<&Review> = reviews.values().filter(|r| r.package_id == package_id).collect();
    if pkg_reviews.is_empty() {
        return 0.0;
    }
    let sum: u32 = pkg_reviews.iter().map(|r| r.rating as u32).sum();
    sum as f32 / pkg_reviews.len() as f32
}

fn latest_version_str(package_id: Uuid, versions: &HashMap<Uuid, PackageVersion>) -> Option<String> {
    versions
        .values()
        .filter(|v| v.package_id == package_id)
        .max_by_key(|v| v.created_at)
        .map(|v| v.version.clone())
}

fn review_count(package_id: Uuid, reviews: &HashMap<Uuid, Review>) -> usize {
    reviews.values().filter(|r| r.package_id == package_id).count()
}

fn version_to_dto(v: &PackageVersion) -> PackageVersionDto {
    PackageVersionDto {
        id: v.id.to_string(),
        package_id: v.package_id.to_string(),
        version: v.version.clone(),
        changelog: v.changelog.clone(),
        platforms: v.platforms.iter().map(platform_file_to_dto).collect(),
        created_at: v.created_at.to_rfc3339(),
    }
}

fn platform_file_to_dto(p: &PlatformFile) -> PlatformFileDto {
    PlatformFileDto {
        platform: p.platform.clone(),
        download_url: p.download_url.clone(),
        file_size: p.file_size,
        sha256: p.sha256.clone(),
    }
}

async fn package_to_summary(
    pkg: &SoftwarePackage,
    versions: &HashMap<Uuid, PackageVersion>,
    reviews: &HashMap<Uuid, Review>,
    state: &AppState,
) -> PackageSummaryDto {
    let author = author_dto(pkg.author_id, state).await;
    PackageSummaryDto {
        id: pkg.id.to_string(),
        name: pkg.name.clone(),
        slug: pkg.slug.clone(),
        description: pkg.description.clone(),
        category: pkg.category.clone(),
        tags: pkg.tags.clone(),
        icon: pkg.icon.clone(),
        repository_url: pkg.repository_url.clone(),
        author,
        is_featured: pkg.is_featured,
        download_count: pkg.download_count,
        avg_rating: compute_avg_rating(pkg.id, reviews),
        review_count: review_count(pkg.id, reviews),
        latest_version: latest_version_str(pkg.id, versions),
        created_at: pkg.created_at.to_rfc3339(),
        updated_at: pkg.updated_at.to_rfc3339(),
    }
}

async fn package_to_detail(
    pkg: &SoftwarePackage,
    versions: &HashMap<Uuid, PackageVersion>,
    reviews: &HashMap<Uuid, Review>,
    state: &AppState,
) -> PackageDetailDto {
    let author = author_dto(pkg.author_id, state).await;
    let mut pkg_versions: Vec<PackageVersionDto> = versions
        .values()
        .filter(|v| v.package_id == pkg.id)
        .map(version_to_dto)
        .collect();
    pkg_versions.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    PackageDetailDto {
        id: pkg.id.to_string(),
        name: pkg.name.clone(),
        slug: pkg.slug.clone(),
        description: pkg.description.clone(),
        long_description: pkg.long_description.clone(),
        category: pkg.category.clone(),
        tags: pkg.tags.clone(),
        icon: pkg.icon.clone(),
        repository_url: pkg.repository_url.clone(),
        author,
        is_featured: pkg.is_featured,
        download_count: pkg.download_count,
        avg_rating: compute_avg_rating(pkg.id, reviews),
        review_count: review_count(pkg.id, reviews),
        versions: pkg_versions,
        created_at: pkg.created_at.to_rfc3339(),
        updated_at: pkg.updated_at.to_rfc3339(),
    }
}

// ── Public role helpers ───────────────────────────────────────────────────────

pub async fn is_admin(user_id: Uuid, state: &AppState) -> bool {
    let users: HashMap<Uuid, crate::models::user::User> = {
        let g = state.users.read().await;
        g.clone()
    };
    users.get(&user_id).map(|u| u.role == UserRole::Admin).unwrap_or(false)
}

pub async fn is_mod_or_admin(user_id: Uuid, state: &AppState) -> bool {
    let users: HashMap<Uuid, crate::models::user::User> = {
        let g = state.users.read().await;
        g.clone()
    };
    users
        .get(&user_id)
        .map(|u| matches!(u.role, UserRole::Admin | UserRole::Moderator))
        .unwrap_or(false)
}

// ── Package functions ─────────────────────────────────────────────────────────

pub async fn list_packages(
    query: PackageListQuery,
    state: &AppState,
) -> SoftwarePaginatedResponse<PackageSummaryDto> {
    let packages: HashMap<Uuid, SoftwarePackage> = {
        let g = state.software.packages.read().await;
        g.clone()
    };
    let versions: HashMap<Uuid, PackageVersion> = {
        let g = state.software.versions.read().await;
        g.clone()
    };
    let reviews: HashMap<Uuid, Review> = {
        let g = state.software.reviews.read().await;
        g.clone()
    };

    let search_lower = query.search.as_deref().map(|s| s.to_lowercase());

    let mut filtered: Vec<&SoftwarePackage> = packages
        .values()
        .filter(|pkg| {
            if let Some(ref s) = search_lower {
                let name_match = pkg.name.to_lowercase().contains(s.as_str());
                let desc_match = pkg.description.to_lowercase().contains(s.as_str());
                if !name_match && !desc_match {
                    return false;
                }
            }
            if let Some(ref cat) = query.category {
                if &pkg.category != cat {
                    return false;
                }
            }
            if let Some(featured) = query.featured {
                if pkg.is_featured != featured {
                    return false;
                }
            }
            true
        })
        .collect();

    let sort = query.sort.as_deref().unwrap_or("downloads");
    match sort {
        "rating" => {
            filtered.sort_by(|a, b| {
                let ra = compute_avg_rating(a.id, &reviews);
                let rb = compute_avg_rating(b.id, &reviews);
                rb.partial_cmp(&ra).unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        "latest" => {
            filtered.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        }
        "name" => {
            filtered.sort_by(|a, b| a.name.cmp(&b.name));
        }
        _ => {
            // "downloads" (default)
            filtered.sort_by(|a, b| b.download_count.cmp(&a.download_count));
        }
    }

    let total = filtered.len();
    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).max(1);
    let offset = (page - 1) * per_page;
    let page_slice: Vec<&SoftwarePackage> = filtered.into_iter().skip(offset).take(per_page).collect();

    let mut data = Vec::with_capacity(page_slice.len());
    for pkg in page_slice {
        data.push(package_to_summary(pkg, &versions, &reviews, state).await);
    }

    SoftwarePaginatedResponse { data, total, page, per_page }
}

pub async fn get_featured(state: &AppState) -> Vec<PackageSummaryDto> {
    let packages: HashMap<Uuid, SoftwarePackage> = {
        let g = state.software.packages.read().await;
        g.clone()
    };
    let versions: HashMap<Uuid, PackageVersion> = {
        let g = state.software.versions.read().await;
        g.clone()
    };
    let reviews: HashMap<Uuid, Review> = {
        let g = state.software.reviews.read().await;
        g.clone()
    };

    let mut featured: Vec<&SoftwarePackage> =
        packages.values().filter(|p| p.is_featured).collect();
    featured.sort_by(|a, b| b.download_count.cmp(&a.download_count));

    let mut result = Vec::with_capacity(featured.len());
    for pkg in featured {
        result.push(package_to_summary(pkg, &versions, &reviews, state).await);
    }
    result
}

pub async fn get_package_by_id(id: Uuid, state: &AppState) -> Option<PackageDetailDto> {
    let pkg: Option<SoftwarePackage> = {
        let g = state.software.packages.read().await;
        g.get(&id).cloned()
    };
    let pkg = pkg?;

    let versions: HashMap<Uuid, PackageVersion> = {
        let g = state.software.versions.read().await;
        g.clone()
    };
    let reviews: HashMap<Uuid, Review> = {
        let g = state.software.reviews.read().await;
        g.clone()
    };

    Some(package_to_detail(&pkg, &versions, &reviews, state).await)
}

pub async fn get_package_by_slug(slug: &str, state: &AppState) -> Option<PackageDetailDto> {
    let pkg: Option<SoftwarePackage> = {
        let g = state.software.packages.read().await;
        g.values().find(|p| p.slug == slug).cloned()
    };
    let pkg = pkg?;

    let versions: HashMap<Uuid, PackageVersion> = {
        let g = state.software.versions.read().await;
        g.clone()
    };
    let reviews: HashMap<Uuid, Review> = {
        let g = state.software.reviews.read().await;
        g.clone()
    };

    Some(package_to_detail(&pkg, &versions, &reviews, state).await)
}

pub async fn create_package(
    req: CreatePackageRequest,
    author_id: Uuid,
    state: &AppState,
) -> PackageDetailDto {
    let now = Utc::now();
    let id = Uuid::new_v4();
    let slug = to_slug(&req.name);

    let pkg = SoftwarePackage {
        id,
        name: req.name,
        slug,
        description: req.description,
        long_description: req.long_description,
        category: req.category,
        tags: req.tags.unwrap_or_default(),
        icon: req.icon,
        repository_url: req.repository_url,
        author_id,
        is_featured: false,
        download_count: 0,
        created_at: now,
        updated_at: now,
    };

    {
        let mut g = state.software.packages.write().await;
        g.insert(id, pkg.clone());
    }

    let versions: HashMap<Uuid, PackageVersion> = {
        let g = state.software.versions.read().await;
        g.clone()
    };
    let reviews: HashMap<Uuid, Review> = {
        let g = state.software.reviews.read().await;
        g.clone()
    };

    package_to_detail(&pkg, &versions, &reviews, state).await
}

pub async fn update_package(
    id: Uuid,
    req: UpdatePackageRequest,
    state: &AppState,
) -> Option<PackageDetailDto> {
    {
        let mut g = state.software.packages.write().await;
        let pkg = g.get_mut(&id)?;
        if let Some(v) = req.name {
            pkg.slug = to_slug(&v);
            pkg.name = v;
        }
        if let Some(v) = req.description      { pkg.description = v; }
        if let Some(v) = req.long_description { pkg.long_description = v; }
        if let Some(v) = req.category         { pkg.category = v; }
        if let Some(v) = req.tags             { pkg.tags = v; }
        if let Some(v) = req.icon             { pkg.icon = v; }
        pkg.repository_url = req.repository_url.or(pkg.repository_url.clone());
        pkg.updated_at = Utc::now();
    }

    get_package_by_id(id, state).await
}

pub async fn delete_package(id: Uuid, state: &AppState) -> bool {
    let removed = {
        let mut g = state.software.packages.write().await;
        g.remove(&id).is_some()
    };
    if removed {
        // clean up orphaned versions and reviews
        {
            let mut g = state.software.versions.write().await;
            g.retain(|_, v| v.package_id != id);
        }
        {
            let mut g = state.software.reviews.write().await;
            g.retain(|_, r| r.package_id != id);
        }
    }
    removed
}

pub async fn feature_package(id: Uuid, state: &AppState) -> bool {
    let mut g = state.software.packages.write().await;
    if let Some(pkg) = g.get_mut(&id) {
        pkg.is_featured = true;
        pkg.updated_at = Utc::now();
        true
    } else {
        false
    }
}

pub async fn unfeature_package(id: Uuid, state: &AppState) -> bool {
    let mut g = state.software.packages.write().await;
    if let Some(pkg) = g.get_mut(&id) {
        pkg.is_featured = false;
        pkg.updated_at = Utc::now();
        true
    } else {
        false
    }
}

// ── Version functions ─────────────────────────────────────────────────────────

pub async fn list_versions(package_id: Uuid, state: &AppState) -> Vec<PackageVersionDto> {
    let versions: HashMap<Uuid, PackageVersion> = {
        let g = state.software.versions.read().await;
        g.clone()
    };
    let mut pkg_versions: Vec<PackageVersionDto> = versions
        .values()
        .filter(|v| v.package_id == package_id)
        .map(version_to_dto)
        .collect();
    pkg_versions.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    pkg_versions
}

pub async fn get_version_by_semver(
    package_id: Uuid,
    version: &str,
    state: &AppState,
) -> Option<PackageVersionDto> {
    let g = state.software.versions.read().await;
    g.values()
        .find(|v| v.package_id == package_id && v.version == version)
        .map(version_to_dto)
}

pub async fn create_version(
    package_id: Uuid,
    req: CreateVersionRequest,
    state: &AppState,
) -> Result<PackageVersionDto, &'static str> {
    // check package exists
    {
        let g = state.software.packages.read().await;
        if !g.contains_key(&package_id) {
            return Err("not_found");
        }
    }
    // check version uniqueness
    {
        let g = state.software.versions.read().await;
        let already_exists = g
            .values()
            .any(|v| v.package_id == package_id && v.version == req.version);
        if already_exists {
            return Err("version_exists");
        }
    }

    let now = Utc::now();
    let id = Uuid::new_v4();
    let platforms: Vec<PlatformFile> = req
        .platforms
        .into_iter()
        .map(|p| PlatformFile {
            platform: p.platform,
            download_url: p.download_url,
            file_size: p.file_size,
            sha256: p.sha256,
        })
        .collect();

    let ver = PackageVersion {
        id,
        package_id,
        version: req.version,
        changelog: req.changelog,
        platforms,
        created_at: now,
    };

    {
        let mut g = state.software.versions.write().await;
        g.insert(id, ver.clone());
    }

    Ok(version_to_dto(&ver))
}

pub async fn track_download(
    package_id: Uuid,
    version: &str,
    platform: &str,
    state: &AppState,
) -> Option<DownloadInfoDto> {
    // find the version + platform file first (read-only, release guard before write)
    let info: Option<(String, String, u64, String, String)> = {
        let g = state.software.versions.read().await;
        let ver = g
            .values()
            .find(|v| v.package_id == package_id && v.version == version)?;
        let pf = ver.platforms.iter().find(|p| p.platform == platform)?;
        Some((
            pf.download_url.clone(),
            pf.sha256.clone(),
            pf.file_size,
            pf.platform.clone(),
            ver.version.clone(),
        ))
    };
    let (download_url, sha256, file_size, plat, ver_str) = info?;

    // increment download count
    {
        let mut g = state.software.packages.write().await;
        if let Some(pkg) = g.get_mut(&package_id) {
            pkg.download_count += 1;
        }
    }

    Some(DownloadInfoDto {
        download_url,
        file_size,
        sha256,
        platform: plat,
        version: ver_str,
    })
}

// ── Review functions ──────────────────────────────────────────────────────────

pub async fn list_reviews(
    package_id: Uuid,
    query: ReviewListQuery,
    state: &AppState,
) -> SoftwarePaginatedResponse<ReviewDto> {
    let reviews: HashMap<Uuid, Review> = {
        let g = state.software.reviews.read().await;
        g.clone()
    };

    let mut pkg_reviews: Vec<&Review> =
        reviews.values().filter(|r| r.package_id == package_id).collect();

    let sort = query.sort.as_deref().unwrap_or("newest");
    match sort {
        "rating_high" => pkg_reviews.sort_by(|a, b| b.rating.cmp(&a.rating)),
        "rating_low"  => pkg_reviews.sort_by(|a, b| a.rating.cmp(&b.rating)),
        _             => pkg_reviews.sort_by(|a, b| b.created_at.cmp(&a.created_at)),
    }

    let total = pkg_reviews.len();
    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).max(1);
    let offset = (page - 1) * per_page;
    let page_slice: Vec<Review> = pkg_reviews
        .into_iter()
        .skip(offset)
        .take(per_page)
        .cloned()
        .collect();

    let mut data = Vec::with_capacity(page_slice.len());
    for r in &page_slice {
        data.push(review_to_dto(r, state).await);
    }

    SoftwarePaginatedResponse { data, total, page, per_page }
}

pub async fn create_review(
    package_id: Uuid,
    req: CreateReviewRequest,
    user_id: Uuid,
    state: &AppState,
) -> Result<ReviewDto, &'static str> {
    if req.rating < 1 || req.rating > 5 {
        return Err("invalid_rating");
    }
    // check package exists
    {
        let g = state.software.packages.read().await;
        if !g.contains_key(&package_id) {
            return Err("not_found");
        }
    }
    // check already reviewed
    {
        let g = state.software.reviews.read().await;
        let already = g
            .values()
            .any(|r| r.package_id == package_id && r.user_id == user_id);
        if already {
            return Err("already_reviewed");
        }
    }

    let now = Utc::now();
    let id = Uuid::new_v4();
    let review = Review {
        id,
        package_id,
        user_id,
        rating: req.rating,
        title: req.title,
        body: req.body,
        created_at: now,
        updated_at: now,
    };

    {
        let mut g = state.software.reviews.write().await;
        g.insert(id, review.clone());
    }

    Ok(review_to_dto(&review, state).await)
}

pub async fn update_review(
    id: Uuid,
    req: UpdateReviewRequest,
    user_id: Uuid,
    state: &AppState,
) -> Result<ReviewDto, &'static str> {
    {
        let mut g = state.software.reviews.write().await;
        let review = g.get_mut(&id).ok_or("not_found")?;
        if review.user_id != user_id {
            return Err("forbidden");
        }
        if let Some(r) = req.rating {
            if r < 1 || r > 5 {
                return Err("invalid_rating");
            }
            review.rating = r;
        }
        if let Some(t) = req.title { review.title = t; }
        if let Some(b) = req.body  { review.body = b; }
        review.updated_at = Utc::now();
    }

    let review: Review = {
        let g = state.software.reviews.read().await;
        g.get(&id).cloned().ok_or("not_found")?
    };

    Ok(review_to_dto(&review, state).await)
}

pub async fn delete_review(
    id: Uuid,
    user_id: Uuid,
    is_admin: bool,
    state: &AppState,
) -> Result<(), &'static str> {
    let mut g = state.software.reviews.write().await;
    let review = g.get(&id).ok_or("not_found")?;
    if !is_admin && review.user_id != user_id {
        return Err("forbidden");
    }
    g.remove(&id);
    Ok(())
}

// ── Private DTO builder ───────────────────────────────────────────────────────

async fn review_to_dto(r: &Review, state: &AppState) -> ReviewDto {
    let author = author_dto(r.user_id, state).await;
    ReviewDto {
        id: r.id.to_string(),
        package_id: r.package_id.to_string(),
        author,
        rating: r.rating,
        title: r.title.clone(),
        body: r.body.clone(),
        created_at: r.created_at.to_rfc3339(),
        updated_at: r.updated_at.to_rfc3339(),
    }
}
