use crate::app_state::AppState;
use crate::models::search::{
    GlobalSearchQuery, GroupedSearchResponse, SearchResultItem, SearchResultType, UserSearchItem,
    UserSearchQuery,
};
use crate::models::wiki::WikiPageStatus;

// ── HTML stripping ────────────────────────────────────────────────────────────

fn strip_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _   => if !in_tag { out.push(c); }
        }
    }
    // collapse whitespace
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn excerpt(text: &str, query: &str, max_len: usize) -> String {
    let lower = text.to_lowercase();
    let q_lower = query.to_lowercase();
    let start = lower.find(&q_lower).unwrap_or(0);
    let from = start.saturating_sub(60);
    let raw: String = text.chars().skip(from).take(max_len).collect();
    if from > 0 {
        format!("…{}", raw.trim())
    } else {
        raw.trim().to_string()
    }
}

// ── Type filter parsing ───────────────────────────────────────────────────────

struct TypeFilter {
    forum:   bool,
    wiki:    bool,
    software: bool,
    users:   bool,
}

impl TypeFilter {
    fn from_str(s: Option<&str>) -> Self {
        match s {
            None | Some("") => Self { forum: true, wiki: true, software: true, users: true },
            Some(types) => {
                let parts: Vec<&str> = types.split(',').map(str::trim).collect();
                Self {
                    forum:    parts.contains(&"forum"),
                    wiki:     parts.contains(&"wiki"),
                    software: parts.contains(&"software"),
                    users:    parts.contains(&"users"),
                }
            }
        }
    }
}

// ── Global search ─────────────────────────────────────────────────────────────

pub async fn global_search(
    query: GlobalSearchQuery,
    state: &AppState,
) -> GroupedSearchResponse {
    let q = query.q.trim().to_string();
    if q.is_empty() {
        return GroupedSearchResponse {
            query: q,
            total: 0,
            forum_topics: vec![],
            wiki_pages:   vec![],
            packages:     vec![],
            users:        vec![],
        };
    }

    let limit = query.limit.unwrap_or(10).min(50);
    let filter = TypeFilter::from_str(query.types.as_deref());
    let q_lower = q.to_lowercase();

    let forum_topics = if filter.forum {
        search_forum_topics(&q_lower, limit, state).await
    } else {
        vec![]
    };

    let wiki_pages = if filter.wiki {
        search_wiki_pages(&q_lower, limit, state).await
    } else {
        vec![]
    };

    let packages = if filter.software {
        search_packages(&q_lower, limit, state).await
    } else {
        vec![]
    };

    let users = if filter.users {
        search_users_internal(&q_lower, limit, state).await
    } else {
        vec![]
    };

    let total = forum_topics.len() + wiki_pages.len() + packages.len() + users.len();

    GroupedSearchResponse { query: q, total, forum_topics, wiki_pages, packages, users }
}

async fn search_forum_topics(
    q: &str,
    limit: usize,
    state: &AppState,
) -> Vec<SearchResultItem> {
    let topics = { state.forum.topics.read().await.clone() };
    let categories = { state.forum.categories.read().await.clone() };

    let mut results: Vec<SearchResultItem> = topics
        .values()
        .filter(|t| {
            !t.is_hidden
                && (t.title.to_lowercase().contains(q)
                    || strip_html(&t.content).to_lowercase().contains(q))
        })
        .map(|t| {
            let plain = strip_html(&t.content);
            let cat_name = categories
                .get(&t.category_id)
                .map(|c| c.name.clone())
                .unwrap_or_default();
            SearchResultItem {
                result_type: SearchResultType::ForumTopic,
                id:          t.id.to_string(),
                title:       t.title.clone(),
                excerpt:     excerpt(&plain, q, 160),
                url:         format!("/forum/topics/{}", t.id),
                meta:        Some(cat_name),
                created_at:  Some(t.created_at.to_rfc3339()),
                updated_at:  Some(t.updated_at.to_rfc3339()),
            }
        })
        .collect();

    // rank: title matches first, then by recency
    results.sort_by(|a, b| {
        let a_title = a.title.to_lowercase().contains(q);
        let b_title = b.title.to_lowercase().contains(q);
        b_title.cmp(&a_title)
            .then_with(|| b.updated_at.cmp(&a.updated_at))
    });
    results.truncate(limit);
    results
}

async fn search_wiki_pages(
    q: &str,
    limit: usize,
    state: &AppState,
) -> Vec<SearchResultItem> {
    let pages = { state.wiki.pages.read().await.clone() };

    let mut results: Vec<SearchResultItem> = pages
        .values()
        .filter(|p| {
            p.status == WikiPageStatus::Published
                && (p.title.to_lowercase().contains(q)
                    || strip_html(&p.content).to_lowercase().contains(q))
        })
        .map(|p| {
            let plain = strip_html(&p.content);
            SearchResultItem {
                result_type: SearchResultType::WikiPage,
                id:          p.id.to_string(),
                title:       p.title.clone(),
                excerpt:     excerpt(&plain, q, 160),
                url:         format!("/wiki/{}", p.slug),
                meta:        p.published_at.map(|t| format!("Published {}", t.format("%Y-%m-%d"))),
                created_at:  Some(p.created_at.to_rfc3339()),
                updated_at:  Some(p.updated_at.to_rfc3339()),
            }
        })
        .collect();

    results.sort_by(|a, b| {
        let a_title = a.title.to_lowercase().contains(q);
        let b_title = b.title.to_lowercase().contains(q);
        b_title.cmp(&a_title)
            .then_with(|| b.updated_at.cmp(&a.updated_at))
    });
    results.truncate(limit);
    results
}

async fn search_packages(
    q: &str,
    limit: usize,
    state: &AppState,
) -> Vec<SearchResultItem> {
    let packages = { state.software.packages.read().await.clone() };

    let mut results: Vec<SearchResultItem> = packages
        .values()
        .filter(|p| {
            p.name.to_lowercase().contains(q)
                || p.description.to_lowercase().contains(q)
                || p.tags.iter().any(|t| t.to_lowercase().contains(q))
                || p.category.to_lowercase().contains(q)
        })
        .map(|p| {
            SearchResultItem {
                result_type: SearchResultType::SoftwarePackage,
                id:          p.id.to_string(),
                title:       p.name.clone(),
                excerpt:     excerpt(&p.description, q, 160),
                url:         format!("/software/{}", p.slug),
                meta:        Some(p.category.clone()),
                created_at:  Some(p.created_at.to_rfc3339()),
                updated_at:  Some(p.updated_at.to_rfc3339()),
            }
        })
        .collect();

    results.sort_by(|a, b| {
        let a_title = a.title.to_lowercase().contains(q);
        let b_title = b.title.to_lowercase().contains(q);
        b_title.cmp(&a_title)
            .then_with(|| b.updated_at.cmp(&a.updated_at))
    });
    results.truncate(limit);
    results
}

async fn search_users_internal(
    q: &str,
    limit: usize,
    state: &AppState,
) -> Vec<SearchResultItem> {
    let users = { state.users.read().await.clone() };

    let mut results: Vec<SearchResultItem> = users
        .values()
        .filter(|u| {
            u.name.to_lowercase().contains(q) || u.email.to_lowercase().contains(q)
        })
        .map(|u| {
            let role_str = format!("{:?}", u.role).to_lowercase();
            SearchResultItem {
                result_type: SearchResultType::User,
                id:          u.id.to_string(),
                title:       u.name.clone(),
                excerpt:     u.email.clone(),
                url:         format!("/users/{}", u.id),
                meta:        Some(role_str),
                created_at:  Some(u.created_at.to_rfc3339()),
                updated_at:  None,
            }
        })
        .collect();

    results.sort_by(|a, b| a.title.cmp(&b.title));
    results.truncate(limit);
    results
}

// ── Dedicated user search ─────────────────────────────────────────────────────

pub async fn search_users(
    query: UserSearchQuery,
    state: &AppState,
) -> Vec<UserSearchItem> {
    let q = query.q.trim().to_lowercase();
    if q.is_empty() {
        return vec![];
    }
    let limit = query.limit.unwrap_or(20).min(50);
    let users = { state.users.read().await.clone() };

    let mut results: Vec<UserSearchItem> = users
        .values()
        .filter(|u| u.name.to_lowercase().contains(&q) || u.email.to_lowercase().contains(&q))
        .map(|u| UserSearchItem {
            id:         u.id.to_string(),
            name:       u.name.clone(),
            email:      u.email.clone(),
            avatar_url: u.avatar_url.clone(),
            role:       format!("{:?}", u.role).to_lowercase(),
        })
        .collect();

    results.sort_by(|a, b| a.name.cmp(&b.name));
    results.truncate(limit);
    results
}
