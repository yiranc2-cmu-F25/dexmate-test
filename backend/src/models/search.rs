use serde::{Deserialize, Serialize};

// ── Result item ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchResultType {
    ForumTopic,
    WikiPage,
    SoftwarePackage,
    User,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResultItem {
    #[serde(rename = "type")]
    pub result_type: SearchResultType,
    pub id:          String,
    pub title:       String,
    pub excerpt:     String,
    pub url:         String,
    /// Extra context — category name, wiki path, package category, user role etc.
    pub meta:        Option<String>,
    pub created_at:  Option<String>,
    pub updated_at:  Option<String>,
}

// ── Grouped response ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupedSearchResponse {
    pub query:          String,
    pub total:          usize,
    pub forum_topics:   Vec<SearchResultItem>,
    pub wiki_pages:     Vec<SearchResultItem>,
    pub packages:       Vec<SearchResultItem>,
    pub users:          Vec<SearchResultItem>,
}

// ── User search response ──────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSearchItem {
    pub id:         String,
    pub name:       String,
    pub email:      String,
    pub avatar_url: Option<String>,
    pub role:       String,
}

// ── Query params ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct GlobalSearchQuery {
    pub q:        String,
    /// Comma-separated filter: "forum,wiki,software,users"
    /// If omitted, searches all types.
    pub types:    Option<String>,
    pub limit:    Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UserSearchQuery {
    pub q:     String,
    pub limit: Option<usize>,
}
