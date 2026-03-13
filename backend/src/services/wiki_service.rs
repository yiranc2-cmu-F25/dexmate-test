use std::collections::HashMap;
use uuid::Uuid;
use chrono::Utc;

use crate::app_state::AppState;
use crate::models::forum::AuthorDto;
use crate::models::wiki::{
    WikiPage, WikiPageDetailDto, WikiPageStatus, WikiPageSummaryDto, WikiPaginatedResponse,
    WikiTreeNode, WikiVersion, WikiVersionDto,
};

// ── Helpers ───────────────────────────────────────────────────────────────────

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

fn strip_html(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

async fn author_dto(user_id: Uuid, state: &AppState) -> AuthorDto {
    let users = state.users.read().await;
    if let Some(u) = users.get(&user_id) {
        AuthorDto { id: u.id.to_string(), name: u.name.clone(), avatar_url: u.avatar_url.clone() }
    } else {
        AuthorDto { id: user_id.to_string(), name: "Unknown".to_string(), avatar_url: None }
    }
}

fn children_count(page_id: Uuid, pages: &HashMap<Uuid, WikiPage>) -> usize {
    pages.values().filter(|p| p.parent_id == Some(page_id)).count()
}

fn current_version_num(page_id: Uuid, versions: &[WikiVersion]) -> u32 {
    versions.iter().filter(|v| v.page_id == page_id).map(|v| v.version_num).max().unwrap_or(0)
}

async fn page_to_summary(
    page: &WikiPage,
    pages: &HashMap<Uuid, WikiPage>,
    versions: &[WikiVersion],
    state: &AppState,
) -> WikiPageSummaryDto {
    let author = author_dto(page.author_id, state).await;
    WikiPageSummaryDto {
        id: page.id.to_string(),
        parent_id: page.parent_id.map(|id| id.to_string()),
        title: page.title.clone(),
        slug: page.slug.clone(),
        status: page.status.clone(),
        author,
        display_order: page.display_order,
        children_count: children_count(page.id, pages),
        current_version: current_version_num(page.id, versions),
        created_at: page.created_at.to_rfc3339(),
        updated_at: page.updated_at.to_rfc3339(),
        published_at: page.published_at.map(|t| t.to_rfc3339()),
    }
}

async fn page_to_detail(
    page: &WikiPage,
    pages: &HashMap<Uuid, WikiPage>,
    versions: &[WikiVersion],
    state: &AppState,
) -> WikiPageDetailDto {
    let author = author_dto(page.author_id, state).await;
    WikiPageDetailDto {
        id: page.id.to_string(),
        parent_id: page.parent_id.map(|id| id.to_string()),
        title: page.title.clone(),
        slug: page.slug.clone(),
        content: page.content.clone(),
        status: page.status.clone(),
        author,
        display_order: page.display_order,
        children_count: children_count(page.id, pages),
        current_version: current_version_num(page.id, versions),
        created_at: page.created_at.to_rfc3339(),
        updated_at: page.updated_at.to_rfc3339(),
        published_at: page.published_at.map(|t| t.to_rfc3339()),
    }
}

// ── Access control ────────────────────────────────────────────────────────────

pub async fn is_dexmate_user(user_id: Uuid, state: &AppState) -> bool {
    let users = state.users.read().await;
    users.get(&user_id).map(|u| u.email.ends_with("@dexmate.ai")).unwrap_or(false)
}

pub async fn is_admin(user_id: Uuid, state: &AppState) -> bool {
    use crate::models::user::UserRole;
    let users = state.users.read().await;
    users.get(&user_id).map(|u| u.role == UserRole::Admin).unwrap_or(false)
}

pub async fn can_see_drafts(user_id: Uuid, state: &AppState) -> bool {
    // dexmate.ai users can see drafts
    is_dexmate_user(user_id, state).await
}

// ── Page service ──────────────────────────────────────────────────────────────

pub async fn list_pages(
    parent_id: Option<Uuid>,
    status_filter: Option<&str>,
    page: usize,
    per_page: usize,
    viewer_id: Option<Uuid>,
    state: &AppState,
) -> WikiPaginatedResponse<WikiPageSummaryDto> {
    let show_drafts = match viewer_id {
        Some(uid) => can_see_drafts(uid, state).await,
        None => false,
    };

    let all_pages: HashMap<Uuid, WikiPage> = {
        let g = state.wiki.pages.read().await;
        g.clone()
    };
    let versions: Vec<WikiVersion> = {
        let g = state.wiki.versions.read().await;
        g.clone()
    };

    let mut filtered: Vec<&WikiPage> = all_pages.values().filter(|p| {
        // Draft visibility
        if p.status == WikiPageStatus::Draft && !show_drafts { return false; }
        // Status filter
        match status_filter {
            Some("draft")      => { if p.status != WikiPageStatus::Draft     { return false; } }
            Some("published")  => { if p.status != WikiPageStatus::Published  { return false; } }
            _ => {}
        }
        // Parent filter
        match parent_id {
            Some(pid) => p.parent_id == Some(pid),
            None => true,
        }
    }).collect();

    filtered.sort_by(|a, b| {
        a.display_order.cmp(&b.display_order).then(a.created_at.cmp(&b.created_at))
    });

    let total = filtered.len();
    let per_page = per_page.clamp(1, 100);
    let page = page.max(1);
    let skip = ((page - 1) * per_page).min(total);
    let page_items: Vec<WikiPage> = filtered.into_iter().skip(skip).take(per_page).cloned().collect();

    let mut dtos = Vec::new();
    for p in &page_items {
        dtos.push(page_to_summary(p, &all_pages, &versions, state).await);
    }
    WikiPaginatedResponse { data: dtos, total, page, per_page }
}

pub async fn get_page_by_id(
    id: Uuid,
    viewer_id: Option<Uuid>,
    state: &AppState,
) -> Option<WikiPageDetailDto> {
    let all_pages: HashMap<Uuid, WikiPage> = {
        let g = state.wiki.pages.read().await;
        g.clone()
    };
    let page = all_pages.get(&id).cloned()?;

    // Draft visibility check
    if page.status == WikiPageStatus::Draft {
        let can_see = match viewer_id {
            Some(uid) => can_see_drafts(uid, state).await,
            None => false,
        };
        if !can_see { return None; }
    }

    let versions: Vec<WikiVersion> = {
        let g = state.wiki.versions.read().await;
        g.clone()
    };
    Some(page_to_detail(&page, &all_pages, &versions, state).await)
}

pub async fn get_page_by_slug(
    slug: &str,
    viewer_id: Option<Uuid>,
    state: &AppState,
) -> Option<WikiPageDetailDto> {
    let page_id = {
        let g = state.wiki.pages.read().await;
        g.values().find(|p| p.slug == slug).map(|p| p.id)?
    };
    get_page_by_id(page_id, viewer_id, state).await
}

pub async fn get_children(
    parent_id: Uuid,
    viewer_id: Option<Uuid>,
    state: &AppState,
) -> Vec<WikiPageSummaryDto> {
    let show_drafts = match viewer_id {
        Some(uid) => can_see_drafts(uid, state).await,
        None => false,
    };
    let all_pages: HashMap<Uuid, WikiPage> = {
        let g = state.wiki.pages.read().await;
        g.clone()
    };
    let versions: Vec<WikiVersion> = {
        let g = state.wiki.versions.read().await;
        g.clone()
    };

    let mut children: Vec<&WikiPage> = all_pages.values().filter(|p| {
        p.parent_id == Some(parent_id)
            && (p.status == WikiPageStatus::Published || show_drafts)
    }).collect();
    children.sort_by_key(|p| (p.display_order, p.created_at));

    let mut dtos = Vec::new();
    for p in children {
        dtos.push(page_to_summary(p, &all_pages, &versions, state).await);
    }
    dtos
}

pub async fn get_tree(viewer_id: Option<Uuid>, state: &AppState) -> Vec<WikiTreeNode> {
    let show_drafts = match viewer_id {
        Some(uid) => can_see_drafts(uid, state).await,
        None => false,
    };
    let all_pages: HashMap<Uuid, WikiPage> = {
        let g = state.wiki.pages.read().await;
        g.clone()
    };
    let versions: Vec<WikiVersion> = {
        let g = state.wiki.versions.read().await;
        g.clone()
    };

    // Build top-level pages first, then recursively attach children
    build_tree(None, &all_pages, &versions, show_drafts, state).await
}

// Recursive helper — builds tree nodes for children of `parent_id`
fn build_tree<'a>(
    parent_id: Option<Uuid>,
    all_pages: &'a HashMap<Uuid, WikiPage>,
    versions: &'a [WikiVersion],
    show_drafts: bool,
    state: &'a AppState,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Vec<WikiTreeNode>> + Send + 'a>> {
    Box::pin(async move {
        let mut nodes: Vec<&WikiPage> = all_pages.values().filter(|p| {
            p.parent_id == parent_id
                && (p.status == WikiPageStatus::Published || show_drafts)
        }).collect();
        nodes.sort_by_key(|p| (p.display_order, p.created_at));

        let mut result = Vec::new();
        for p in nodes {
            let summary = page_to_summary(p, all_pages, versions, state).await;
            let children = build_tree(Some(p.id), all_pages, versions, show_drafts, state).await;
            result.push(WikiTreeNode { page: summary, children });
        }
        result
    })
}

pub async fn create_page(
    parent_id: Option<Uuid>,
    title: String,
    slug_override: Option<String>,
    content: String,
    change_summary: Option<String>,
    author_id: Uuid,
    state: &AppState,
) -> Result<WikiPageDetailDto, &'static str> {
    let slug = slug_override.unwrap_or_else(|| to_slug(&title));
    let now = Utc::now();

    // Check slug uniqueness
    {
        let g = state.wiki.pages.read().await;
        if g.values().any(|p| p.slug == slug) {
            return Err("slug_conflict");
        }
    }

    // Find display_order (max siblings + 1)
    let display_order = {
        let g = state.wiki.pages.read().await;
        g.values()
            .filter(|p| p.parent_id == parent_id)
            .map(|p| p.display_order)
            .max()
            .unwrap_or(0) + 1
    };

    let page = WikiPage {
        id: Uuid::new_v4(),
        parent_id,
        title: title.clone(),
        slug,
        content: content.clone(),
        status: WikiPageStatus::Draft,
        author_id,
        display_order,
        created_at: now,
        updated_at: now,
        published_at: None,
    };
    let page_id = page.id;

    {
        let mut pages = state.wiki.pages.write().await;
        pages.insert(page_id, page);
    }

    // Create version 1
    let version = WikiVersion {
        id: Uuid::new_v4(),
        page_id,
        version_num: 1,
        title,
        content,
        editor_id: author_id,
        change_summary: change_summary.unwrap_or_else(|| "Initial draft".to_string()),
        created_at: now,
    };
    {
        let mut versions = state.wiki.versions.write().await;
        versions.push(version);
    }

    get_page_by_id(page_id, Some(author_id), state).await.ok_or("not_found")
}

pub async fn update_page(
    id: Uuid,
    title: Option<String>,
    content: Option<String>,
    parent_id_update: Option<Option<Uuid>>,
    change_summary: String,
    editor_id: Uuid,
    state: &AppState,
) -> Result<WikiPageDetailDto, &'static str> {
    let now = Utc::now();

    let (new_title, new_content, new_version_num) = {
        let mut pages = state.wiki.pages.write().await;
        let page = pages.get_mut(&id).ok_or("not_found")?;

        if let Some(t) = &title    { page.title = t.clone(); }
        if let Some(c) = &content  { page.content = c.clone(); }
        if let Some(pid) = parent_id_update { page.parent_id = pid; }
        page.updated_at = now;

        // Calculate next version num
        let versions = state.wiki.versions.read().await;
        let next_ver = versions.iter().filter(|v| v.page_id == id).map(|v| v.version_num).max().unwrap_or(0) + 1;
        (page.title.clone(), page.content.clone(), next_ver)
    };

    let version = WikiVersion {
        id: Uuid::new_v4(),
        page_id: id,
        version_num: new_version_num,
        title: new_title,
        content: new_content,
        editor_id,
        change_summary,
        created_at: now,
    };
    {
        let mut versions = state.wiki.versions.write().await;
        versions.push(version);
    }

    get_page_by_id(id, Some(editor_id), state).await.ok_or("not_found")
}

pub async fn delete_page(id: Uuid, state: &AppState) -> bool {
    let mut pages = state.wiki.pages.write().await;
    pages.remove(&id).is_some()
}

pub async fn publish_page(id: Uuid, state: &AppState) -> Result<WikiPageDetailDto, &'static str> {
    {
        let mut pages = state.wiki.pages.write().await;
        let page = pages.get_mut(&id).ok_or("not_found")?;
        page.status = WikiPageStatus::Published;
        page.published_at = Some(Utc::now());
        page.updated_at = Utc::now();
    }
    get_page_by_id(id, None, state).await.ok_or("not_found")
}

pub async fn unpublish_page(id: Uuid, state: &AppState) -> Result<WikiPageDetailDto, &'static str> {
    {
        let mut pages = state.wiki.pages.write().await;
        let page = pages.get_mut(&id).ok_or("not_found")?;
        page.status = WikiPageStatus::Draft;
        page.updated_at = Utc::now();
    }
    // After unpublishing, a dexmate user needs to see it — pass a dummy admin id context
    let all_pages: HashMap<Uuid, WikiPage> = {
        let g = state.wiki.pages.read().await;
        g.clone()
    };
    let versions: Vec<WikiVersion> = {
        let g = state.wiki.versions.read().await;
        g.clone()
    };
    let page = { let g = state.wiki.pages.read().await; g.get(&id).cloned() }.ok_or("not_found")?;
    Ok(page_to_detail(&page, &all_pages, &versions, state).await)
}

pub async fn reorder_children(
    parent_id: Uuid,
    page_ids: Vec<Uuid>,
    state: &AppState,
) -> Vec<WikiPageSummaryDto> {
    {
        let mut pages = state.wiki.pages.write().await;
        for (i, pid) in page_ids.iter().enumerate() {
            if let Some(p) = pages.get_mut(pid) {
                if p.parent_id == Some(parent_id) {
                    p.display_order = (i + 1) as i32;
                    p.updated_at = Utc::now();
                }
            }
        }
    }
    get_children(parent_id, None, state).await
}

// ── Version service ───────────────────────────────────────────────────────────

pub async fn list_versions(page_id: Uuid, state: &AppState) -> Vec<WikiVersionDto> {
    let versions: Vec<WikiVersion> = {
        let g = state.wiki.versions.read().await;
        g.iter().filter(|v| v.page_id == page_id).cloned().collect()
    };
    let mut sorted = versions;
    sorted.sort_by(|a, b| b.version_num.cmp(&a.version_num)); // newest first

    let mut dtos = Vec::new();
    for v in &sorted {
        let editor = author_dto(v.editor_id, state).await;
        dtos.push(WikiVersionDto {
            id: v.id.to_string(),
            page_id: v.page_id.to_string(),
            version_num: v.version_num,
            title: v.title.clone(),
            content: v.content.clone(),
            editor,
            change_summary: v.change_summary.clone(),
            created_at: v.created_at.to_rfc3339(),
        });
    }
    dtos
}

pub async fn get_version(
    page_id: Uuid,
    version_num: u32,
    state: &AppState,
) -> Option<WikiVersionDto> {
    let version = {
        let g = state.wiki.versions.read().await;
        g.iter().find(|v| v.page_id == page_id && v.version_num == version_num).cloned()?
    };
    let editor = author_dto(version.editor_id, state).await;
    Some(WikiVersionDto {
        id: version.id.to_string(),
        page_id: version.page_id.to_string(),
        version_num: version.version_num,
        title: version.title.clone(),
        content: version.content.clone(),
        editor,
        change_summary: version.change_summary.clone(),
        created_at: version.created_at.to_rfc3339(),
    })
}

// ── Search service ────────────────────────────────────────────────────────────

pub async fn search_pages(
    query: &str,
    page: usize,
    per_page: usize,
    viewer_id: Option<Uuid>,
    state: &AppState,
) -> WikiPaginatedResponse<WikiPageSummaryDto> {
    let show_drafts = match viewer_id {
        Some(uid) => can_see_drafts(uid, state).await,
        None => false,
    };
    let all_pages: HashMap<Uuid, WikiPage> = {
        let g = state.wiki.pages.read().await;
        g.clone()
    };
    let versions: Vec<WikiVersion> = {
        let g = state.wiki.versions.read().await;
        g.clone()
    };

    let q = query.to_lowercase();
    let mut matched: Vec<&WikiPage> = all_pages.values().filter(|p| {
        if p.status == WikiPageStatus::Draft && !show_drafts { return false; }
        let title_match = p.title.to_lowercase().contains(&q);
        let content_match = strip_html(&p.content).to_lowercase().contains(&q);
        title_match || content_match
    }).collect();
    matched.sort_by(|a, b| a.title.cmp(&b.title));

    let total = matched.len();
    let per_page = per_page.clamp(1, 100);
    let page = page.max(1);
    let skip = ((page - 1) * per_page).min(total);
    let page_items: Vec<WikiPage> = matched.into_iter().skip(skip).take(per_page).cloned().collect();

    let mut dtos = Vec::new();
    for p in &page_items {
        dtos.push(page_to_summary(p, &all_pages, &versions, state).await);
    }
    WikiPaginatedResponse { data: dtos, total, page, per_page }
}
