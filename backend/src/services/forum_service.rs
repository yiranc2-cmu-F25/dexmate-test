use std::collections::HashMap;
use uuid::Uuid;
use chrono::Utc;

use crate::app_state::AppState;
use crate::models::forum::{
    AuthorDto, Bookmark, BookmarkDto, Category, CategoryDto, PaginatedResponse, Reaction,
    ReactionCountDto, ReactionTarget, Reply, ReplyDto, Report, ReportDto, ReportListQuery,
    ReportStatus, ReportTarget, Tag, TagDto, Topic, TopicDetailDto, TopicListQuery,
    TopicSummaryDto,
};
use crate::models::user::UserRole;

// ── Internal helpers ──────────────────────────────────────────────────────────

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
    out.chars().take(200).collect()
}

fn reaction_counts(
    target_type: &ReactionTarget,
    target_id: Uuid,
    viewer_id: Option<Uuid>,
    reactions: &[Reaction],
) -> Vec<ReactionCountDto> {
    let mut map: HashMap<String, (usize, bool)> = HashMap::new();
    for r in reactions.iter().filter(|r| r.target_type == *target_type && r.target_id == target_id) {
        let e = map.entry(r.emoji.clone()).or_insert((0, false));
        e.0 += 1;
        if viewer_id == Some(r.user_id) {
            e.1 = true;
        }
    }
    let mut v: Vec<ReactionCountDto> = map
        .into_iter()
        .map(|(emoji, (count, reacted_by_me))| ReactionCountDto { emoji, count, reacted_by_me })
        .collect();
    v.sort_by(|a, b| b.count.cmp(&a.count));
    v
}

fn tags_for_topic(tag_ids: &[Uuid], tags: &HashMap<Uuid, Tag>) -> Vec<TagDto> {
    tag_ids
        .iter()
        .filter_map(|id| tags.get(id))
        .map(|t| TagDto { id: t.id.to_string(), name: t.name.clone(), slug: t.slug.clone() })
        .collect()
}

async fn author_dto(user_id: Uuid, state: &AppState) -> AuthorDto {
    let users = state.users.read().await;
    if let Some(u) = users.get(&user_id) {
        AuthorDto { id: u.id.to_string(), name: u.name.clone(), avatar_url: u.avatar_url.clone() }
    } else {
        AuthorDto { id: user_id.to_string(), name: "Unknown".to_string(), avatar_url: None }
    }
}

fn paginate<T>(mut items: Vec<T>, page: usize, per_page: usize) -> PaginatedResponse<T> {
    let total = items.len();
    let page = page.max(1);
    let per_page = per_page.clamp(1, 100);
    let skip = (page - 1) * per_page;
    let data = if skip >= total {
        vec![]
    } else {
        items.drain(skip..).take(per_page).collect()
    };
    PaginatedResponse { data, total, page, per_page }
}

// ── Role helpers ──────────────────────────────────────────────────────────────

pub async fn is_admin(user_id: Uuid, state: &AppState) -> bool {
    let users = state.users.read().await;
    users.get(&user_id).map(|u| u.role == UserRole::Admin).unwrap_or(false)
}

pub async fn is_mod_or_admin(user_id: Uuid, state: &AppState) -> bool {
    let users = state.users.read().await;
    users
        .get(&user_id)
        .map(|u| u.role == UserRole::Admin || u.role == UserRole::Moderator)
        .unwrap_or(false)
}

// ── Category service ──────────────────────────────────────────────────────────

pub async fn list_categories(state: &AppState) -> Vec<CategoryDto> {
    let cats = {
        let g = state.forum.categories.read().await;
        g.values().cloned().collect::<Vec<_>>()
    };
    let topics = {
        let g = state.forum.topics.read().await;
        g.values().cloned().collect::<Vec<_>>()
    };

    let mut result: Vec<CategoryDto> = cats
        .into_iter()
        .map(|c| {
            let topic_count = topics.iter().filter(|t| t.category_id == c.id && !t.is_hidden).count();
            CategoryDto {
                id: c.id.to_string(),
                name: c.name.clone(),
                slug: c.slug.clone(),
                color: c.color.clone(),
                icon: c.icon.clone(),
                display_order: c.display_order,
                topic_count,
                created_at: c.created_at.to_rfc3339(),
            }
        })
        .collect();
    result.sort_by_key(|c| c.display_order);
    result
}

pub async fn create_category(
    name: String,
    color: String,
    icon: String,
    state: &AppState,
) -> CategoryDto {
    let now = Utc::now();
    let mut cats = state.forum.categories.write().await;

    // Find next display_order
    let max_order = cats.values().map(|c| c.display_order).max().unwrap_or(0);
    let cat = Category {
        id: Uuid::new_v4(),
        slug: to_slug(&name),
        name,
        color,
        icon,
        display_order: max_order + 1,
        created_at: now,
        updated_at: now,
    };
    let dto = CategoryDto {
        id: cat.id.to_string(),
        name: cat.name.clone(),
        slug: cat.slug.clone(),
        color: cat.color.clone(),
        icon: cat.icon.clone(),
        display_order: cat.display_order,
        topic_count: 0,
        created_at: cat.created_at.to_rfc3339(),
    };
    cats.insert(cat.id, cat);
    dto
}

pub async fn update_category(
    id: Uuid,
    name: Option<String>,
    color: Option<String>,
    icon: Option<String>,
    display_order: Option<i32>,
    state: &AppState,
) -> Option<CategoryDto> {
    let mut cats = state.forum.categories.write().await;
    let cat = cats.get_mut(&id)?;
    if let Some(n) = name { cat.slug = to_slug(&n); cat.name = n; }
    if let Some(c) = color { cat.color = c; }
    if let Some(i) = icon { cat.icon = i; }
    if let Some(o) = display_order { cat.display_order = o; }
    cat.updated_at = Utc::now();
    Some(CategoryDto {
        id: cat.id.to_string(),
        name: cat.name.clone(),
        slug: cat.slug.clone(),
        color: cat.color.clone(),
        icon: cat.icon.clone(),
        display_order: cat.display_order,
        topic_count: 0,
        created_at: cat.created_at.to_rfc3339(),
    })
}

pub async fn delete_category(id: Uuid, state: &AppState) -> bool {
    let mut cats = state.forum.categories.write().await;
    cats.remove(&id).is_some()
}

pub async fn reorder_categories(category_ids: Vec<Uuid>, state: &AppState) -> Vec<CategoryDto> {
    {
        let mut cats = state.forum.categories.write().await;
        for (i, id) in category_ids.iter().enumerate() {
            if let Some(c) = cats.get_mut(id) {
                c.display_order = (i + 1) as i32;
                c.updated_at = Utc::now();
            }
        }
    }
    list_categories(state).await
}

// ── Topic service ─────────────────────────────────────────────────────────────

pub async fn list_topics(
    query: TopicListQuery,
    viewer_id: Option<Uuid>,
    state: &AppState,
) -> PaginatedResponse<TopicSummaryDto> {
    let topics = {
        let g = state.forum.topics.read().await;
        g.values().cloned().collect::<Vec<_>>()
    };
    let tags_map: HashMap<Uuid, Tag> = {
        let g = state.forum.tags.read().await;
        g.clone()
    };
    let reactions: Vec<Reaction> = {
        let g = state.forum.reactions.read().await;
        g.clone()
    };
    let replies_map: Vec<Reply> = {
        let g = state.forum.replies.read().await;
        g.values().cloned().collect::<Vec<_>>()
    };

    let is_privileged = if let Some(uid) = viewer_id {
        is_mod_or_admin(uid, state).await
    } else {
        false
    };

    let search_lower = query.search.as_deref().map(|s| s.to_lowercase());

    let mut filtered: Vec<&Topic> = topics.iter().filter(|t| {
        if t.is_hidden && !is_privileged { return false; }
        if let Some(cat_id) = query.category { if t.category_id != cat_id { return false; } }
        if let Some(tag_id) = query.tag { if !t.tag_ids.contains(&tag_id) { return false; } }
        if let Some(ref s) = search_lower {
            let title_low = t.title.to_lowercase();
            let excerpt = strip_html(&t.content).to_lowercase();
            if !title_low.contains(s.as_str()) && !excerpt.contains(s.as_str()) { return false; }
        }
        true
    }).collect();

    // Sort
    match query.sort.as_deref().unwrap_or("latest") {
        "popular" => filtered.sort_by(|a, b| b.view_count.cmp(&a.view_count)),
        _ => filtered.sort_by(|a, b| {
            // Pinned first, then by created_at desc
            match (b.is_pinned, a.is_pinned) {
                (true, false) => std::cmp::Ordering::Greater,
                (false, true) => std::cmp::Ordering::Less,
                _ => b.created_at.cmp(&a.created_at),
            }
        }),
    }

    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(20);
    let total = filtered.len();
    let skip = ((page - 1) * per_page).min(total);
    let page_items: Vec<Topic> = filtered.into_iter().skip(skip).take(per_page).cloned().collect();

    // We need to await author_dto for each topic — collect futures sequentially to avoid holding locks
    let mut dtos = Vec::new();
    for t in &page_items {
        let author = author_dto(t.author_id, state).await;
        let reply_count = replies_map.iter().filter(|r| r.topic_id == t.id && !r.is_hidden).count();
        let rxns = reaction_counts(&ReactionTarget::Topic, t.id, viewer_id, &reactions);
        let tags = tags_for_topic(&t.tag_ids, &tags_map);
        dtos.push(TopicSummaryDto {
            id: t.id.to_string(),
            category_id: t.category_id.to_string(),
            author,
            title: t.title.clone(),
            content_excerpt: strip_html(&t.content),
            is_pinned: t.is_pinned,
            is_locked: t.is_locked,
            is_hidden: t.is_hidden,
            view_count: t.view_count,
            reply_count,
            tags,
            reaction_counts: rxns,
            created_at: t.created_at.to_rfc3339(),
            updated_at: t.updated_at.to_rfc3339(),
        });
    }

    PaginatedResponse { data: dtos, total, page, per_page }
}

pub async fn create_topic(
    category_id: Uuid,
    title: String,
    content: String,
    tag_ids: Option<Vec<Uuid>>,
    author_id: Uuid,
    state: &AppState,
) -> TopicDetailDto {
    let now = Utc::now();
    let topic = Topic {
        id: Uuid::new_v4(),
        category_id,
        author_id,
        title,
        content,
        is_pinned: false,
        is_locked: false,
        is_hidden: false,
        view_count: 0,
        tag_ids: tag_ids.unwrap_or_default(),
        created_at: now,
        updated_at: now,
    };
    let id = topic.id;
    {
        let mut topics = state.forum.topics.write().await;
        topics.insert(id, topic);
    }
    get_topic(id, Some(author_id), state).await.unwrap()
}

pub async fn get_topic(
    id: Uuid,
    viewer_id: Option<Uuid>,
    state: &AppState,
) -> Option<TopicDetailDto> {
    // Increment view count
    {
        let mut topics = state.forum.topics.write().await;
        if let Some(t) = topics.get_mut(&id) {
            t.view_count += 1;
        }
    }

    let topic = {
        let g = state.forum.topics.read().await;
        g.get(&id).cloned()?
    };

    let is_privileged = if let Some(uid) = viewer_id {
        is_mod_or_admin(uid, state).await
    } else {
        false
    };
    if topic.is_hidden && !is_privileged { return None; }

    let tags_map: HashMap<Uuid, Tag> = { let g = state.forum.tags.read().await; g.clone() };
    let reactions: Vec<Reaction> = { let g = state.forum.reactions.read().await; g.clone() };
    let replies: Vec<Reply> = { let g = state.forum.replies.read().await; g.values().cloned().collect::<Vec<_>>() };
    let bookmarks: Vec<Bookmark> = { let g = state.forum.bookmarks.read().await; g.clone() };

    let author = author_dto(topic.author_id, state).await;
    let reply_count = replies.iter().filter(|r| r.topic_id == topic.id && !r.is_hidden).count();
    let rxns = reaction_counts(&ReactionTarget::Topic, topic.id, viewer_id, &reactions);
    let tags = tags_for_topic(&topic.tag_ids, &tags_map);
    let is_bookmarked = viewer_id.map(|uid| {
        bookmarks.iter().any(|b| b.user_id == uid && b.topic_id == topic.id)
    }).unwrap_or(false);

    Some(TopicDetailDto {
        id: topic.id.to_string(),
        category_id: topic.category_id.to_string(),
        author,
        title: topic.title.clone(),
        content: topic.content.clone(),
        is_pinned: topic.is_pinned,
        is_locked: topic.is_locked,
        is_hidden: topic.is_hidden,
        view_count: topic.view_count,
        reply_count,
        tags,
        reaction_counts: rxns,
        is_bookmarked,
        created_at: topic.created_at.to_rfc3339(),
        updated_at: topic.updated_at.to_rfc3339(),
    })
}

pub async fn update_topic(
    id: Uuid,
    title: Option<String>,
    content: Option<String>,
    category_id: Option<Uuid>,
    tag_ids: Option<Vec<Uuid>>,
    requester_id: Uuid,
    state: &AppState,
) -> Result<TopicDetailDto, &'static str> {
    let is_privileged = is_mod_or_admin(requester_id, state).await;
    {
        let mut topics = state.forum.topics.write().await;
        let topic = topics.get_mut(&id).ok_or("not_found")?;
        if topic.author_id != requester_id && !is_privileged {
            return Err("forbidden");
        }
        if let Some(t) = title   { topic.title = t; }
        if let Some(c) = content { topic.content = c; }
        if let Some(cid) = category_id { topic.category_id = cid; }
        if let Some(tids) = tag_ids { topic.tag_ids = tids; }
        topic.updated_at = Utc::now();
    }
    get_topic(id, Some(requester_id), state).await.ok_or("not_found")
}

pub async fn delete_topic(id: Uuid, requester_id: Uuid, state: &AppState) -> Result<(), &'static str> {
    let is_privileged = is_mod_or_admin(requester_id, state).await;
    let mut topics = state.forum.topics.write().await;
    let topic = topics.get(&id).ok_or("not_found")?;
    if topic.author_id != requester_id && !is_privileged {
        return Err("forbidden");
    }
    topics.remove(&id);
    Ok(())
}

macro_rules! topic_toggle {
    ($fn_name:ident, $field:ident, $val:expr) => {
        pub async fn $fn_name(id: Uuid, state: &AppState) -> bool {
            let mut topics = state.forum.topics.write().await;
            if let Some(t) = topics.get_mut(&id) {
                t.$field = $val;
                t.updated_at = Utc::now();
                true
            } else {
                false
            }
        }
    };
}

topic_toggle!(pin_topic,    is_pinned, true);
topic_toggle!(unpin_topic,  is_pinned, false);
topic_toggle!(lock_topic,   is_locked, true);
topic_toggle!(unlock_topic, is_locked, false);
topic_toggle!(hide_topic,   is_hidden, true);
topic_toggle!(unhide_topic, is_hidden, false);

// ── Reply service ─────────────────────────────────────────────────────────────

async fn build_reply_dto(reply: &Reply, viewer_id: Option<Uuid>, reactions: &[Reaction], state: &AppState) -> ReplyDto {
    let author = author_dto(reply.author_id, state).await;
    let rxns = reaction_counts(&ReactionTarget::Reply, reply.id, viewer_id, reactions);
    let replies = { let g = state.forum.replies.read().await; g.values().cloned().collect::<Vec<_>>() };
    let children_count = replies.iter().filter(|r| r.parent_id == Some(reply.id)).count();
    ReplyDto {
        id: reply.id.to_string(),
        topic_id: reply.topic_id.to_string(),
        author,
        parent_id: reply.parent_id.map(|id| id.to_string()),
        content: reply.content.clone(),
        is_hidden: reply.is_hidden,
        is_solution: reply.is_solution,
        reaction_counts: rxns,
        children_count,
        created_at: reply.created_at.to_rfc3339(),
        updated_at: reply.updated_at.to_rfc3339(),
    }
}

pub async fn list_replies(
    topic_id: Uuid,
    page: usize,
    per_page: usize,
    viewer_id: Option<Uuid>,
    state: &AppState,
) -> PaginatedResponse<ReplyDto> {
    let is_privileged = if let Some(uid) = viewer_id { is_mod_or_admin(uid, state).await } else { false };

    let mut replies: Vec<Reply> = {
        let g = state.forum.replies.read().await;
        g.values()
            .filter(|r| r.topic_id == topic_id && (is_privileged || !r.is_hidden))
            .cloned()
            .collect()
    };
    replies.sort_by_key(|r| r.created_at);

    let total = replies.len();
    let skip = ((page - 1) * per_page).min(total);
    let page_items: Vec<Reply> = replies.into_iter().skip(skip).take(per_page).collect();

    let reactions: Vec<Reaction> = { let g = state.forum.reactions.read().await; g.clone() };
    let mut dtos = Vec::new();
    for r in &page_items {
        dtos.push(build_reply_dto(r, viewer_id, &reactions, state).await);
    }
    PaginatedResponse { data: dtos, total, page, per_page }
}

pub async fn create_reply(
    topic_id: Uuid,
    content: String,
    parent_id: Option<Uuid>,
    author_id: Uuid,
    state: &AppState,
) -> Result<ReplyDto, &'static str> {
    // Verify topic exists and is not locked
    {
        let topics = state.forum.topics.read().await;
        let topic = topics.get(&topic_id).ok_or("topic_not_found")?;
        if topic.is_locked { return Err("locked"); }
    }
    let now = Utc::now();
    let reply = Reply {
        id: Uuid::new_v4(),
        topic_id,
        author_id,
        parent_id,
        content,
        is_hidden: false,
        is_solution: false,
        created_at: now,
        updated_at: now,
    };
    let reactions: Vec<Reaction> = { let g = state.forum.reactions.read().await; g.clone() };
    let dto = build_reply_dto(&reply, Some(author_id), &reactions, state).await;
    {
        let mut replies = state.forum.replies.write().await;
        replies.insert(reply.id, reply);
    }
    Ok(dto)
}

pub async fn update_reply(
    id: Uuid,
    content: String,
    requester_id: Uuid,
    state: &AppState,
) -> Result<ReplyDto, &'static str> {
    let is_privileged = is_mod_or_admin(requester_id, state).await;
    {
        let mut replies = state.forum.replies.write().await;
        let reply = replies.get_mut(&id).ok_or("not_found")?;
        if reply.author_id != requester_id && !is_privileged { return Err("forbidden"); }
        reply.content = content;
        reply.updated_at = Utc::now();
    }
    let reply = { let g = state.forum.replies.read().await; g.get(&id).cloned().ok_or("not_found")? };
    let reactions: Vec<Reaction> = { let g = state.forum.reactions.read().await; g.clone() };
    Ok(build_reply_dto(&reply, Some(requester_id), &reactions, state).await)
}

pub async fn delete_reply(id: Uuid, requester_id: Uuid, state: &AppState) -> Result<(), &'static str> {
    let is_privileged = is_mod_or_admin(requester_id, state).await;
    let mut replies = state.forum.replies.write().await;
    let reply = replies.get(&id).ok_or("not_found")?;
    if reply.author_id != requester_id && !is_privileged { return Err("forbidden"); }
    replies.remove(&id);
    Ok(())
}

pub async fn mark_solution(reply_id: Uuid, requester_id: Uuid, state: &AppState) -> Result<(), &'static str> {
    let is_privileged = is_mod_or_admin(requester_id, state).await;
    let topic_id = {
        let replies = state.forum.replies.read().await;
        replies.get(&reply_id).map(|r| r.topic_id).ok_or("not_found")?
    };
    // Check requester is topic author or privileged
    {
        let topics = state.forum.topics.read().await;
        let topic = topics.get(&topic_id).ok_or("topic_not_found")?;
        if topic.author_id != requester_id && !is_privileged { return Err("forbidden"); }
    }
    // Clear existing solution for this topic, then mark new one
    let mut replies = state.forum.replies.write().await;
    for r in replies.values_mut().filter(|r| r.topic_id == topic_id) {
        r.is_solution = false;
    }
    if let Some(r) = replies.get_mut(&reply_id) {
        r.is_solution = true;
        r.updated_at = Utc::now();
    }
    Ok(())
}

pub async fn unmark_solution(reply_id: Uuid, requester_id: Uuid, state: &AppState) -> Result<(), &'static str> {
    let is_privileged = is_mod_or_admin(requester_id, state).await;
    let topic_id = {
        let replies = state.forum.replies.read().await;
        replies.get(&reply_id).map(|r| r.topic_id).ok_or("not_found")?
    };
    {
        let topics = state.forum.topics.read().await;
        let topic = topics.get(&topic_id).ok_or("topic_not_found")?;
        if topic.author_id != requester_id && !is_privileged { return Err("forbidden"); }
    }
    let mut replies = state.forum.replies.write().await;
    if let Some(r) = replies.get_mut(&reply_id) {
        r.is_solution = false;
        r.updated_at = Utc::now();
    }
    Ok(())
}

macro_rules! reply_toggle {
    ($fn_name:ident, $field:ident, $val:expr) => {
        pub async fn $fn_name(id: Uuid, state: &AppState) -> bool {
            let mut replies = state.forum.replies.write().await;
            if let Some(r) = replies.get_mut(&id) {
                r.$field = $val;
                r.updated_at = Utc::now();
                true
            } else {
                false
            }
        }
    };
}

reply_toggle!(hide_reply,   is_hidden, true);
reply_toggle!(unhide_reply, is_hidden, false);

// ── Reaction service ──────────────────────────────────────────────────────────

pub async fn add_reaction(
    target_type: ReactionTarget,
    target_id: Uuid,
    emoji: String,
    user_id: Uuid,
    state: &AppState,
) -> bool {
    let mut reactions = state.forum.reactions.write().await;
    // Idempotent: don't add duplicate
    let exists = reactions.iter().any(|r| {
        r.user_id == user_id && r.target_type == target_type && r.target_id == target_id && r.emoji == emoji
    });
    if !exists {
        reactions.push(Reaction {
            id: Uuid::new_v4(),
            user_id,
            target_type,
            target_id,
            emoji,
            created_at: Utc::now(),
        });
    }
    true
}

pub async fn remove_reaction(
    target_type: ReactionTarget,
    target_id: Uuid,
    emoji: &str,
    user_id: Uuid,
    state: &AppState,
) -> bool {
    let mut reactions = state.forum.reactions.write().await;
    let before = reactions.len();
    reactions.retain(|r| {
        !(r.user_id == user_id && r.target_type == target_type && r.target_id == target_id && r.emoji == emoji)
    });
    reactions.len() < before
}

// ── Bookmark service ──────────────────────────────────────────────────────────

pub async fn list_bookmarks(user_id: Uuid, state: &AppState) -> Vec<BookmarkDto> {
    let bms: Vec<Bookmark> = {
        let g = state.forum.bookmarks.read().await;
        g.iter().filter(|b| b.user_id == user_id).cloned().collect()
    };
    let tags_map: HashMap<Uuid, Tag> = { let g = state.forum.tags.read().await; g.clone() };
    let reactions: Vec<Reaction> = { let g = state.forum.reactions.read().await; g.clone() };
    let replies_list: Vec<Reply> = { let g = state.forum.replies.read().await; g.values().cloned().collect::<Vec<_>>() };

    let mut dtos = Vec::new();
    for bm in &bms {
        let topic = {
            let g = state.forum.topics.read().await;
            g.get(&bm.topic_id).cloned()
        };
        if let Some(t) = topic {
            let author = author_dto(t.author_id, state).await;
            let reply_count = replies_list.iter().filter(|r| r.topic_id == t.id && !r.is_hidden).count();
            let rxns = reaction_counts(&ReactionTarget::Topic, t.id, Some(user_id), &reactions);
            let tags = tags_for_topic(&t.tag_ids, &tags_map);
            dtos.push(BookmarkDto {
                id: bm.id.to_string(),
                topic: TopicSummaryDto {
                    id: t.id.to_string(),
                    category_id: t.category_id.to_string(),
                    author,
                    title: t.title.clone(),
                    content_excerpt: strip_html(&t.content),
                    is_pinned: t.is_pinned,
                    is_locked: t.is_locked,
                    is_hidden: t.is_hidden,
                    view_count: t.view_count,
                    reply_count,
                    tags,
                    reaction_counts: rxns,
                    created_at: t.created_at.to_rfc3339(),
                    updated_at: t.updated_at.to_rfc3339(),
                },
                created_at: bm.created_at.to_rfc3339(),
            });
        }
    }
    dtos.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    dtos
}

pub async fn add_bookmark(user_id: Uuid, topic_id: Uuid, state: &AppState) -> Result<(), &'static str> {
    // Verify topic exists
    { let g = state.forum.topics.read().await; g.get(&topic_id).ok_or("not_found")?; }
    let mut bms = state.forum.bookmarks.write().await;
    if bms.iter().any(|b| b.user_id == user_id && b.topic_id == topic_id) {
        return Ok(()); // already bookmarked
    }
    bms.push(Bookmark { id: Uuid::new_v4(), user_id, topic_id, created_at: Utc::now() });
    Ok(())
}

pub async fn remove_bookmark(user_id: Uuid, topic_id: Uuid, state: &AppState) -> bool {
    let mut bms = state.forum.bookmarks.write().await;
    let before = bms.len();
    bms.retain(|b| !(b.user_id == user_id && b.topic_id == topic_id));
    bms.len() < before
}

// ── Tag service ───────────────────────────────────────────────────────────────

pub async fn list_tags(q: Option<&str>, state: &AppState) -> Vec<TagDto> {
    let tags = { let g = state.forum.tags.read().await; g.values().cloned().collect::<Vec<_>>() };
    let mut result: Vec<TagDto> = tags.iter().filter(|t| {
        match q {
            Some(s) => t.name.to_lowercase().contains(&s.to_lowercase()),
            None => true,
        }
    }).map(|t| TagDto { id: t.id.to_string(), name: t.name.clone(), slug: t.slug.clone() }).collect();
    result.sort_by(|a, b| a.name.cmp(&b.name));
    result
}

pub async fn create_tag(name: String, state: &AppState) -> TagDto {
    let tag = Tag { id: Uuid::new_v4(), slug: to_slug(&name), name, created_at: Utc::now() };
    let dto = TagDto { id: tag.id.to_string(), name: tag.name.clone(), slug: tag.slug.clone() };
    let mut tags = state.forum.tags.write().await;
    tags.insert(tag.id, tag);
    dto
}

pub async fn delete_tag(id: Uuid, state: &AppState) -> bool {
    let mut tags = state.forum.tags.write().await;
    tags.remove(&id).is_some()
}

// ── Report service ────────────────────────────────────────────────────────────

pub async fn create_report(
    reporter_id: Uuid,
    target_type: ReportTarget,
    target_id: Uuid,
    reason: String,
    description: Option<String>,
    state: &AppState,
) -> ReportDto {
    let r = Report {
        id: Uuid::new_v4(),
        reporter_id,
        target_type,
        target_id,
        reason,
        description,
        status: ReportStatus::Pending,
        resolved_by: None,
        resolved_at: None,
        created_at: Utc::now(),
    };
    let dto = ReportDto {
        id: r.id.to_string(),
        reporter_id: r.reporter_id.to_string(),
        target_type: r.target_type.clone(),
        target_id: r.target_id.to_string(),
        reason: r.reason.clone(),
        description: r.description.clone(),
        status: r.status.clone(),
        resolved_by: r.resolved_by.map(|id| id.to_string()),
        created_at: r.created_at.to_rfc3339(),
    };
    let mut reports = state.forum.reports.write().await;
    reports.insert(r.id, r);
    dto
}

pub async fn list_reports(query: ReportListQuery, state: &AppState) -> Vec<ReportDto> {
    let reports = { let g = state.forum.reports.read().await; g.values().cloned().collect::<Vec<_>>() };
    let mut result: Vec<ReportDto> = reports.iter().filter(|r| {
        match query.status.as_deref() {
            Some("pending")   => r.status == ReportStatus::Pending,
            Some("resolved")  => r.status == ReportStatus::Resolved,
            Some("dismissed") => r.status == ReportStatus::Dismissed,
            _ => true,
        }
    }).map(|r| ReportDto {
        id: r.id.to_string(),
        reporter_id: r.reporter_id.to_string(),
        target_type: r.target_type.clone(),
        target_id: r.target_id.to_string(),
        reason: r.reason.clone(),
        description: r.description.clone(),
        status: r.status.clone(),
        resolved_by: r.resolved_by.map(|id| id.to_string()),
        created_at: r.created_at.to_rfc3339(),
    }).collect();
    result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    result
}

pub async fn resolve_report(id: Uuid, resolver_id: Uuid, state: &AppState) -> bool {
    let mut reports = state.forum.reports.write().await;
    if let Some(r) = reports.get_mut(&id) {
        r.status = ReportStatus::Resolved;
        r.resolved_by = Some(resolver_id);
        r.resolved_at = Some(Utc::now());
        true
    } else { false }
}

pub async fn dismiss_report(id: Uuid, resolver_id: Uuid, state: &AppState) -> bool {
    let mut reports = state.forum.reports.write().await;
    if let Some(r) = reports.get_mut(&id) {
        r.status = ReportStatus::Dismissed;
        r.resolved_by = Some(resolver_id);
        r.resolved_at = Some(Utc::now());
        true
    } else { false }
}
