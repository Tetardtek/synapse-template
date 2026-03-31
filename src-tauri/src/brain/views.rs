use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use super::intentions::read_intentions;
use super::parsers::strip_frontmatter;
use super::projects::list_projects;

// ==================== Wiki ====================

#[derive(Serialize, Clone)]
pub struct WikiPage {
    pub slug: String,
    pub name: String,
    pub topic: String,
    pub relates_to: Vec<String>,
    pub preview: String,
}

pub fn list_wiki(brain_path: &Path) -> Vec<WikiPage> {
    let dir = brain_path.join("wiki");
    let mut pages = Vec::new();

    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }

            let slug = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();

            if let Ok(content) = fs::read_to_string(&path) {
                let mut name = slug.clone();
                let mut topic = String::new();
                let mut relates_to = Vec::new();
                let mut preview = String::new();
                let mut in_frontmatter = false;
                let mut past_frontmatter = false;

                for line in content.lines() {
                    let trimmed = line.trim();
                    if trimmed == "---" && !past_frontmatter {
                        in_frontmatter = !in_frontmatter;
                        if !in_frontmatter {
                            past_frontmatter = true;
                        }
                        continue;
                    }
                    if in_frontmatter {
                        if let Some(val) = trimmed.strip_prefix("name:") {
                            name = val.trim().to_string();
                        } else if let Some(val) = trimmed.strip_prefix("topic:") {
                            topic = val.trim().to_string();
                        } else if let Some(val) = trimmed.strip_prefix("relates_to:") {
                            let inner = val.trim().trim_start_matches('[').trim_end_matches(']');
                            relates_to = inner
                                .split(',')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect();
                        }
                    }
                    if past_frontmatter && !in_frontmatter && preview.is_empty() {
                        if !trimmed.is_empty() && !trimmed.starts_with('#') {
                            preview = trimmed.trim_start_matches("> ").to_string();
                        }
                    }
                }

                pages.push(WikiPage {
                    slug,
                    name,
                    topic,
                    relates_to,
                    preview,
                });
            }
        }
    }

    pages.sort_by(|a, b| a.topic.cmp(&b.topic).then(a.name.cmp(&b.name)));
    pages
}

pub fn read_wiki_content(brain_path: &Path, slug: &str) -> Option<String> {
    let path = brain_path.join(format!("wiki/{}.md", slug));
    let content = fs::read_to_string(&path).ok()?;
    Some(strip_frontmatter(&content))
}

// ==================== Docs (human guides) ====================

#[derive(Serialize, Clone)]
pub struct DocPage {
    pub slug: String,
    pub title: String,
    pub preview: String,
}

pub fn list_docs(brain_path: &Path) -> Vec<DocPage> {
    let dir = brain_path.join("docs");
    let mut pages = Vec::new();

    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let slug = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
            if slug.is_empty() { continue; }

            let content = fs::read_to_string(&path).unwrap_or_default();
            let clean = strip_frontmatter(&content);

            // Title = first # line or filename
            let title = clean.lines()
                .find(|l| l.starts_with("# "))
                .map(|l| l.trim_start_matches("# ").to_string())
                .unwrap_or_else(|| slug.replace('-', " "));

            // Preview = first non-empty, non-heading line
            let preview = clean.lines()
                .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with('>') && !l.starts_with("---"))
                .next()
                .unwrap_or("")
                .chars().take(120)
                .collect::<String>();

            pages.push(DocPage { slug, title, preview });
        }
    }

    // README first, then alphabetical
    pages.sort_by(|a, b| {
        let a_readme = a.slug == "README";
        let b_readme = b.slug == "README";
        b_readme.cmp(&a_readme).then(a.title.cmp(&b.title))
    });
    pages
}

pub fn read_doc_content(brain_path: &Path, slug: &str) -> Option<String> {
    let path = brain_path.join(format!("docs/{}.md", slug));
    let content = fs::read_to_string(&path).ok()?;
    Some(strip_frontmatter(&content))
}

// ==================== Agents ====================

#[derive(Serialize, Clone)]
pub struct AgentInfo {
    pub name: String,
    pub status: String,
    pub domain: String,
    pub agent_type: String,
    pub context_tier: String,
    pub description: String,
    pub required_tier: String,
}

/// Read CATALOG.yml and return a map of agent_id → tier
fn read_catalog_tiers(brain_path: &Path) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    let catalog = brain_path.join("agents/CATALOG.yml");
    if let Ok(content) = fs::read_to_string(&catalog) {
        let mut current_id = String::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(val) = trimmed.strip_prefix("- id:") {
                current_id = val.trim().to_string();
            } else if let Some(val) = trimmed.strip_prefix("tier:") {
                if !current_id.is_empty() {
                    map.insert(current_id.clone(), val.trim().to_string());
                }
            }
        }
    }
    map
}

pub fn list_agents(brain_path: &Path) -> Vec<AgentInfo> {
    let dir = brain_path.join("agents");
    let mut agents = Vec::new();
    let catalog_tiers = read_catalog_tiers(brain_path);

    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let filename = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            if filename.starts_with('_') || filename == "AGENTS" {
                continue;
            }

            if let Ok(content) = fs::read_to_string(&path) {
                let mut name = filename.to_string();
                let mut status = String::new();
                let mut domain = String::new();
                let mut agent_type = String::new();
                let mut context_tier = String::new();
                let mut description = String::new();

                let mut in_frontmatter = false;
                for line in content.lines() {
                    let trimmed = line.trim();
                    if trimmed == "---" {
                        in_frontmatter = !in_frontmatter;
                        continue;
                    }
                    if in_frontmatter {
                        if let Some(val) = trimmed.strip_prefix("name:") {
                            name = val.trim().to_string();
                        } else if let Some(val) = trimmed.strip_prefix("status:") {
                            status = val.trim().to_string();
                        } else if let Some(val) = trimmed.strip_prefix("domain:") {
                            domain = val.trim().to_string();
                        } else if let Some(val) = trimmed.strip_prefix("type:") {
                            agent_type = val.trim().to_string();
                        } else if let Some(val) = trimmed.strip_prefix("context_tier:") {
                            context_tier = val.trim().to_string();
                        }
                    }
                    if !in_frontmatter && trimmed.starts_with("> ") && description.is_empty() {
                        description = trimmed.trim_start_matches("> ").to_string();
                    }
                }

                let required_tier = catalog_tiers.get(&name).cloned().unwrap_or_else(|| "free".to_string());
                agents.push(AgentInfo {
                    name,
                    status,
                    domain,
                    agent_type,
                    context_tier,
                    description,
                    required_tier,
                });
            }
        }
    }

    agents.sort_by(|a, b| {
        let order = |s: &str| match s {
            "active" => 0,
            _ => 1,
        };
        order(&a.status)
            .cmp(&order(&b.status))
            .then(a.name.cmp(&b.name))
    });

    agents
}

// ==================== ADRs ====================

#[derive(Serialize, Clone)]
pub struct AdrInfo {
    pub filename: String,
    pub title: String,
    pub status: String,
    pub scope: String,
    pub date: String,
    pub source: String,
}

pub fn list_adrs(brain_path: &Path) -> Vec<AdrInfo> {
    let mut adrs = Vec::new();
    let brain_adr_dir = brain_path.join("profil/decisions");
    if brain_adr_dir.exists() {
        read_adrs_from_dir(&brain_adr_dir, "brain", &mut adrs);
    }
    adrs.sort_by(|a, b| b.filename.cmp(&a.filename));
    adrs
}

fn read_adrs_from_dir(dir: &Path, source: &str, adrs: &mut Vec<AdrInfo>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let filename = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();

            if let Ok(content) = fs::read_to_string(&path) {
                let mut title = String::new();
                let mut status = String::new();
                let mut scope = String::new();
                let mut date = String::new();

                for line in content.lines() {
                    let trimmed = line.trim();
                    if trimmed.starts_with("# ") && title.is_empty() {
                        title = trimmed.trim_start_matches("# ").to_string();
                    }
                    if trimmed.starts_with("**Status") || trimmed.starts_with("status:") {
                        status = trimmed
                            .split(':')
                            .nth(1)
                            .unwrap_or("")
                            .trim()
                            .trim_matches('*')
                            .trim()
                            .to_string();
                    }
                    if trimmed.starts_with("scope:") {
                        scope = trimmed.trim_start_matches("scope:").trim().to_string();
                    }
                    if trimmed.starts_with("**Date") || trimmed.starts_with("date:") {
                        date = trimmed
                            .split(':')
                            .skip(1)
                            .collect::<Vec<_>>()
                            .join(":")
                            .trim()
                            .trim_matches('*')
                            .trim()
                            .to_string();
                    }
                }

                if title.is_empty() {
                    title = filename.clone();
                }

                adrs.push(AdrInfo {
                    filename,
                    title,
                    status,
                    scope,
                    date,
                    source: source.to_string(),
                });
            }
        }
    }
}

// ==================== Sessions ====================

#[derive(Serialize, Clone)]
pub struct SessionClaim {
    pub sess_id: String,
    pub claim_type: String,
    pub status: String,
    pub opened_at: String,
    pub closed_at: String,
    pub scope: String,
    pub result: String,
    pub mode: String,
    pub zone: String,
    pub story_angle: String,
    pub instance: String,
    pub handoff_level: String,
    // ADR-046 enrichment
    pub project: String,
    pub energy: String,
    pub duration_min: Option<i64>,
    pub intention: String,
    pub tags: String,
    pub deliverables: String,
}

pub fn list_sessions(brain_path: &Path, limit: u32) -> Vec<SessionClaim> {
    let query = format!(
        "SELECT sess_id, type, status, opened_at, \
         COALESCE(closed_at,'') as closed_at, scope, \
         COALESCE(result_status,'') as result_status, \
         COALESCE(mode,'') as mode, \
         COALESCE(zone,'') as zone, \
         COALESCE(story_angle,'') as story_angle, \
         COALESCE(instance,'') as instance, \
         COALESCE(handoff_level,'') as handoff_level, \
         COALESCE(project,'') as project, \
         COALESCE(energy,'') as energy, \
         duration_min, \
         COALESCE(intention,'') as intention, \
         COALESCE(tags,'') as tags, \
         COALESCE(deliverables,'') as deliverables \
         FROM claims ORDER BY opened_at DESC LIMIT {}",
        limit
    );
    super::sqlite_query(brain_path, &query)
        .iter()
        .map(|r| {
            let s = |k: &str| r[k].as_str().unwrap_or("").to_string();
            let scope = s("scope");
            let project = s("project");
            let project = if project.is_empty() {
                scope.split('/').nth(1).unwrap_or("").to_string()
            } else {
                project
            };
            SessionClaim {
                sess_id: s("sess_id"),
                claim_type: s("type"),
                status: s("status"),
                opened_at: s("opened_at"),
                closed_at: s("closed_at"),
                scope,
                result: s("result_status"),
                mode: s("mode"),
                zone: s("zone"),
                story_angle: s("story_angle"),
                instance: s("instance"),
                handoff_level: s("handoff_level"),
                project,
                energy: s("energy"),
                duration_min: r["duration_min"].as_i64()
                    .or_else(|| r["duration_min"].as_str().and_then(|s| s.parse().ok())),
                intention: s("intention"),
                tags: s("tags"),
                deliverables: s("deliverables"),
            }
        })
        .collect()
}

// ==================== Sessions Heatmap ====================

#[derive(Serialize, Clone)]
pub struct HeatmapDay {
    pub date: String,
    pub count: usize,
    pub types: Vec<String>,
}

pub fn get_sessions_heatmap(brain_path: &Path, days: u32) -> Vec<HeatmapDay> {
    let query = format!(
        "SELECT DATE(opened_at) as day, COUNT(*) as cnt, \
         GROUP_CONCAT(DISTINCT type) as types \
         FROM claims WHERE opened_at >= date('now', '-{} days') \
         GROUP BY day ORDER BY day",
        days
    );
    super::sqlite_query(brain_path, &query)
        .iter()
        .filter_map(|r| {
            let types_str = r["types"].as_str().unwrap_or("");
            Some(HeatmapDay {
                date: r["day"].as_str()?.to_string(),
                count: r["cnt"].as_i64().unwrap_or(0) as usize,
                types: types_str
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect(),
            })
        })
        .collect()
}

// ==================== Overview ====================

#[derive(Serialize, Clone)]
pub struct BrainOverview {
    pub total_projects: usize,
    pub active_projects: usize,
    pub total_intentions: usize,
    pub active_intentions: usize,
    pub done_intentions: usize,
    pub total_agents: usize,
    pub commits_7d: usize,
    pub open_sessions: usize,
    pub kernel_version: String,
    pub brain_name: String,
    pub projects_by_status: Vec<(String, usize)>,
    pub projects_by_deploy: Vec<(String, usize)>,
    pub intentions_by_scope: Vec<(String, usize)>,
}

pub fn get_overview(brain_path: &Path) -> BrainOverview {
    let projects = list_projects(brain_path);
    let intentions = read_intentions(brain_path);
    let agents = list_agents(brain_path);
    let sessions = list_sessions(brain_path, 50);

    let commits_7d = std::process::Command::new("git")
        .args([
            "-C",
            &brain_path.to_string_lossy(),
            "log",
            "--oneline",
            "--since=7 days ago",
        ])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).lines().count())
        .unwrap_or(0);

    let mut status_map: HashMap<String, usize> = HashMap::new();
    let mut deploy_map: HashMap<String, usize> = HashMap::new();
    let mut scope_map: HashMap<String, usize> = HashMap::new();

    for p in &projects {
        if !p.status.is_empty() {
            *status_map.entry(p.status.clone()).or_default() += 1;
        }
        if !p.deploy.is_empty() {
            *deploy_map.entry(p.deploy.clone()).or_default() += 1;
        }
    }
    for i in &intentions {
        if !i.scope.is_empty() {
            *scope_map.entry(i.scope.clone()).or_default() += 1;
        }
    }

    let mut projects_by_status: Vec<_> = status_map.into_iter().collect();
    projects_by_status.sort_by(|a, b| b.1.cmp(&a.1));
    let mut projects_by_deploy: Vec<_> = deploy_map.into_iter().collect();
    projects_by_deploy.sort_by(|a, b| b.1.cmp(&a.1));
    let mut intentions_by_scope: Vec<_> = scope_map.into_iter().collect();
    intentions_by_scope.sort_by(|a, b| b.1.cmp(&a.1));

    BrainOverview {
        total_projects: projects.len(),
        active_projects: projects
            .iter()
            .filter(|p| p.context_tier == "warm" || p.context_tier == "hot")
            .count(),
        total_intentions: intentions.len(),
        active_intentions: intentions.iter().filter(|i| i.status == "active").count(),
        done_intentions: intentions.iter().filter(|i| i.status == "done").count(),
        total_agents: agents.len(),
        commits_7d,
        open_sessions: sessions.iter().filter(|s| s.status == "open").count(),
        kernel_version: super::read_kernel_version(brain_path),
        brain_name: super::read_brain_name(brain_path),
        projects_by_status,
        projects_by_deploy,
        intentions_by_scope,
    }
}

// ==================== Hub Extras ====================

#[derive(Serialize, Clone)]
pub struct HubExtras {
    pub projects_by_status: Vec<(String, usize)>,
    pub last_session: Option<LastSession>,
    pub stale_intentions: Vec<StaleIntention>,
    pub top_stack: Vec<(String, usize)>,
}

#[derive(Serialize, Clone)]
pub struct LastSession {
    pub sess_id: String,
    pub claim_type: String,
    pub scope: String,
    pub opened_at: String,
}

#[derive(Serialize, Clone)]
pub struct StaleIntention {
    pub name: String,
    pub project: String,
    pub updated: String,
    pub days_stale: i64,
}

pub fn get_hub_extras(brain_path: &Path) -> HubExtras {
    let projects = list_projects(brain_path);
    let intentions = read_intentions(brain_path);

    let mut status_map: HashMap<String, usize> = HashMap::new();
    for p in &projects {
        if !p.status.is_empty() {
            *status_map.entry(p.status.clone()).or_default() += 1;
        }
    }
    let mut projects_by_status: Vec<_> = status_map.into_iter().collect();
    projects_by_status.sort_by(|a, b| b.1.cmp(&a.1));

    // Last successful session (from brain.db)
    let last_session = {
        let rows = super::sqlite_query(
            brain_path,
            "SELECT sess_id, type, scope, opened_at FROM claims WHERE status='closed' AND (result_status='success' OR result_status IS NULL) ORDER BY opened_at DESC LIMIT 1",
        );
        rows.first().map(|v| LastSession {
            sess_id: v["sess_id"].as_str().unwrap_or("").to_string(),
            claim_type: v["type"].as_str().unwrap_or("").to_string(),
            scope: v["scope"].as_str().unwrap_or("").to_string(),
            opened_at: v["opened_at"].as_str().unwrap_or("").to_string(),
        })
    };

    // Stale intentions
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let stale_intentions: Vec<StaleIntention> = intentions
        .iter()
        .filter(|i| i.status == "active" && !i.updated.is_empty())
        .filter_map(|i| {
            let updated = chrono::NaiveDate::parse_from_str(&i.updated, "%Y-%m-%d").ok()?;
            let now = chrono::NaiveDate::parse_from_str(&today, "%Y-%m-%d").ok()?;
            let days = (now - updated).num_days();
            if days > 7 {
                Some(StaleIntention {
                    name: i.name.clone(),
                    project: i.project.clone(),
                    updated: i.updated.clone(),
                    days_stale: days,
                })
            } else {
                None
            }
        })
        .collect();

    // Top stack
    let mut stack_map: HashMap<String, usize> = HashMap::new();
    for p in &projects {
        for tag in &p.stack {
            *stack_map.entry(tag.clone()).or_default() += 1;
        }
    }
    let mut top_stack: Vec<_> = stack_map.into_iter().collect();
    top_stack.sort_by(|a, b| b.1.cmp(&a.1));
    top_stack.truncate(6);

    HubExtras {
        projects_by_status,
        last_session,
        stale_intentions,
        top_stack,
    }
}

// ==================== Handoffs ====================

#[derive(Serialize, Clone)]
pub struct HandoffFile {
    pub name: String,
    pub status: String,      // active, consumed, archived
    pub context_tier: String, // cold, warm, hot
    pub consumed_by: String,  // session ID that consumed this
    pub project: String,      // linked project
    pub preview: String,
    pub content: String,
}

pub fn get_handoffs(brain_path: &Path) -> Vec<HandoffFile> {
    let dir = brain_path.join("handoffs");
    let mut files = Vec::new();

    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let fname = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            if !fname.ends_with(".md") || fname.starts_with('_') || fname == "LATEST.md" {
                continue;
            }
            if let Ok(content) = fs::read_to_string(&path) {
                let body = strip_frontmatter(&content);
                let preview = body
                    .lines()
                    .find(|l| !l.trim().is_empty() && !l.starts_with('#'))
                    .unwrap_or("")
                    .trim()
                    .chars()
                    .take(120)
                    .collect::<String>();
                let status = super::parsers::frontmatter_field(&content, "status");
                let context_tier = super::parsers::frontmatter_field(&content, "context_tier");
                let consumed_by = super::parsers::frontmatter_field(&content, "consumed_by");
                // Extract project from body — look for "Projet" in metadata table
                let project = body.lines()
                    .find(|l| l.contains("Projet") && l.contains('|'))
                    .and_then(|l| l.split('|').nth(2))
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                files.push(HandoffFile {
                    name: fname.replace(".md", ""),
                    status: if status.is_empty() { "active".to_string() } else { status },
                    context_tier,
                    consumed_by,
                    project,
                    preview,
                    content: body,
                });
            }
        }
    }

    // Sort: active first, then by name descending
    files.sort_by(|a, b| {
        let status_order = |s: &str| match s {
            "active" => 0,
            "consumed" => 1,
            "archived" => 2,
            _ => 3,
        };
        status_order(&a.status)
            .cmp(&status_order(&b.status))
            .then(b.name.cmp(&a.name))
    });
    files
}

// ==================== Workspace ====================

#[derive(Serialize, Clone)]
pub struct WorkspaceItem {
    pub name: String,
    pub category: String,   // "backlog", "plan", "live", "log"
    pub item_type: String,  // "vision", "plan", "brief", "log", "design", "live"
    pub status: String,     // "conception", "seed", "active", "ready", "completed"
    pub project: String,    // linked project slug
    pub created: String,    // creation date
    pub ttl: String,        // "permanent", "7d", "sprint", "ephemeral"
    pub steps_done: usize,
    pub steps_total: usize,
    pub preview: String,
    pub content: String,
    pub path: String,
}

pub fn get_workspace(brain_path: &Path) -> Vec<WorkspaceItem> {
    let ws_dir = brain_path.join("workspace");
    let mut items = Vec::new();

    // 1. Root-level files
    if let Ok(entries) = fs::read_dir(&ws_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let fname = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            if fname.starts_with('_') {
                continue;
            }

            if let Ok(content) = fs::read_to_string(&path) {
                let body = strip_frontmatter(&content);
                let category = if fname.contains("live") { "live" } else { "log" };
                let preview = first_content_line(&body);
                let mut item = WorkspaceItem {
                    name: fname.replace(".md", ""),
                    category: category.to_string(),
                    item_type: String::new(),
                    status: String::new(),
                    project: String::new(),
                    created: String::new(),
                    ttl: String::new(),
                    steps_done: 0,
                    steps_total: 0,
                    preview,
                    content: body,
                    path: fname,
                };
                enrich_workspace_item(&mut item, &content);
                items.push(item);
            }
        }
    }

    // 2. Backlog
    scan_workspace_subdir(&ws_dir.join("backlog"), "backlog", &mut items);

    // 3. Plans
    scan_workspace_flat(&ws_dir.join("plans"), "plan", &mut items);

    items.sort_by(|a, b| {
        let order = |cat: &str| match cat {
            "live" => 0,
            "backlog" => 1,
            "plan" => 2,
            "log" => 3,
            _ => 4,
        };
        order(&a.category)
            .cmp(&order(&b.category))
            .then(a.name.cmp(&b.name))
    });

    items
}

fn scan_workspace_subdir(dir: &Path, category: &str, items: &mut Vec<WorkspaceItem>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let entry_path = entry.path();

            if entry_path.is_dir() {
                if let Ok(sub_entries) = fs::read_dir(&entry_path) {
                    for sub in sub_entries.flatten() {
                        let sub_path = sub.path();
                        if sub_path.extension().and_then(|e| e.to_str()) != Some("md") {
                            continue;
                        }
                        if let Ok(content) = fs::read_to_string(&sub_path) {
                            let dir_name = entry_path
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string();
                            let file_name = sub_path
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string();
                            let body = strip_frontmatter(&content);
                            let status =
                                super::parsers::frontmatter_field(&content, "status");
                            let preview = first_content_line(&body);
                            let display_name = if file_name == "vision.md" {
                                dir_name.clone()
                            } else {
                                format!("{}/{}", dir_name, file_name.replace(".md", ""))
                            };
                            let mut item = WorkspaceItem {
                                name: display_name,
                                category: category.to_string(),
                                item_type: String::new(),
                                status,
                                project: String::new(),
                                created: String::new(),
                                ttl: String::new(),
                                steps_done: 0,
                                steps_total: 0,
                                preview,
                                content: body,
                                path: format!("{}/{}/{}", category, dir_name, file_name),
                            };
                            enrich_workspace_item(&mut item, &content);
                            items.push(item);
                        }
                    }
                }
            } else if entry_path.extension().and_then(|e| e.to_str()) == Some("md") {
                if let Ok(content) = fs::read_to_string(&entry_path) {
                    let fname = entry_path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    let body = strip_frontmatter(&content);
                    let status = super::parsers::frontmatter_field(&content, "status");
                    let preview = first_content_line(&body);
                    let mut item = WorkspaceItem {
                        name: fname.replace(".md", ""),
                        category: category.to_string(),
                        item_type: String::new(),
                        status,
                        project: String::new(),
                        created: String::new(),
                        ttl: String::new(),
                        steps_done: 0,
                        steps_total: 0,
                        preview,
                        content: body,
                        path: format!("{}/{}", category, fname),
                    };
                    enrich_workspace_item(&mut item, &content);
                    items.push(item);
                }
            }
        }
    }
}

fn scan_workspace_flat(dir: &Path, category: &str, items: &mut Vec<WorkspaceItem>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            if let Ok(content) = fs::read_to_string(&path) {
                let fname = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let body = strip_frontmatter(&content);
                let status = super::parsers::frontmatter_field(&content, "status");
                let preview = first_content_line(&body);
                let mut item = WorkspaceItem {
                    name: fname.replace(".md", ""),
                    category: category.to_string(),
                    item_type: String::new(),
                    status,
                    project: String::new(),
                    created: String::new(),
                    ttl: String::new(),
                    steps_done: 0,
                    steps_total: 0,
                    preview,
                    content: body,
                    path: format!("{}/{}", category, fname),
                };
                enrich_workspace_item(&mut item, &content);
                items.push(item);
            }
        }
    }
}

fn enrich_workspace_item(item: &mut WorkspaceItem, raw_content: &str) {
    item.item_type = super::parsers::frontmatter_field(raw_content, "type");
    item.project = super::parsers::frontmatter_field(raw_content, "project");
    let created = super::parsers::frontmatter_field(raw_content, "created");
    item.created = if created.is_empty() {
        super::parsers::frontmatter_field(raw_content, "opened")
    } else {
        created
    };
    item.ttl = super::parsers::frontmatter_field(raw_content, "ttl");
    // Count steps (- [ ] and - [x]) in body
    for line in item.content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("- [ ]") {
            item.steps_total += 1;
        } else if trimmed.starts_with("- [x]") || trimmed.starts_with("- [X]") {
            item.steps_total += 1;
            item.steps_done += 1;
        }
    }
}

fn first_content_line(body: &str) -> String {
    body.lines()
        .find(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .unwrap_or("")
        .trim()
        .chars()
        .take(120)
        .collect()
}

// ==================== Alerts ====================

#[derive(Serialize, Clone)]
pub struct BrainAlert {
    pub id: String,
    pub category: String,
    pub title: String,
    pub body: String,
    pub severity: String, // "info", "warning", "critical"
}

pub fn check_alerts(brain_path: &Path) -> Vec<BrainAlert> {
    let mut alerts = Vec::new();

    // 1. Stale claims (from brain.db)
    let stale_rows = super::sqlite_query(
        brain_path,
        "SELECT sess_id, opened_at FROM claims WHERE status='open' AND opened_at < datetime('now', '-4 hours')",
    );
    for item in &stale_rows {
        let sid = item["sess_id"].as_str().unwrap_or("?");
        let opened = item["opened_at"].as_str().unwrap_or("?");
        alerts.push(BrainAlert {
            id: format!("stale-{}", sid),
            category: "claim".to_string(),
            title: "Claim stale".to_string(),
            body: format!("{} ouvert depuis {}", sid, opened),
            severity: "warning".to_string(),
        });
    }

    // 2. Stale intentions
    let intent_dir = brain_path.join("intentions");
    if let Ok(entries) = fs::read_dir(&intent_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("yml") {
                continue;
            }
            if let Ok(content) = fs::read_to_string(&path) {
                let mut status = String::new();
                let mut name = String::new();
                let mut updated = String::new();
                for line in content.lines() {
                    let t = line.trim();
                    if let Some(v) = t.strip_prefix("status:") {
                        status = v.trim().to_string();
                    }
                    if let Some(v) = t.strip_prefix("name:") {
                        name = v.trim().to_string();
                    }
                    if let Some(v) = t.strip_prefix("updated:") {
                        updated = v.trim().to_string();
                    }
                }
                if status == "active" && !updated.is_empty() {
                    if let Ok(date) = chrono::NaiveDate::parse_from_str(&updated, "%Y-%m-%d") {
                        let days = (chrono::Local::now().date_naive() - date).num_days();
                        if days > 7 {
                            alerts.push(BrainAlert {
                                id: format!("stale-intent-{}", name),
                                category: "intention".to_string(),
                                title: "Intention stale".to_string(),
                                body: format!("{} — pas MAJ depuis {}j", name, days),
                                severity: "info".to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    // 3. Brain-engine health
    let engine_running = std::process::Command::new("pgrep")
        .args(["-f", "brain-engine"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if !engine_running {
        alerts.push(BrainAlert {
            id: "engine-down".to_string(),
            category: "service".to_string(),
            title: "Brain-engine down".to_string(),
            body: "Le brain-engine n'est pas en cours d'execution".to_string(),
            severity: "warning".to_string(),
        });
    }

    alerts
}

// ==================== Health ====================

#[derive(Serialize, Clone)]
pub struct HealthStatus {
    pub brain_engine: bool,
    pub mcp: bool,
    pub vps: bool,
}

pub async fn check_health() -> HealthStatus {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(3))
        .build()
        .unwrap_or_default();

    // Health checks use the active profile's endpoint
    // Remote checks are skipped if no remote profile is configured
    let brain_engine = client
        .get("http://localhost:7700/docs")
        .send()
        .await
        .map(|r| r.status().is_success())
        .unwrap_or(false);

    let mcp = client
        .get("http://localhost:7700/mcp/")
        .send()
        .await
        .map(|r| !r.status().is_server_error())
        .unwrap_or(false);

    // VPS check disabled in template — enable with your own monitoring URL
    let vps = false;

    HealthStatus {
        brain_engine,
        mcp,
        vps,
    }
}

// ==================== Workflows ====================

#[derive(Serialize, Clone)]
pub struct WorkflowInfo {
    pub name: String,
    pub description: String,
    pub trigger: String,
    pub steps: Vec<String>,
    pub script: String,
    pub command: String,
    pub args: Vec<WorkflowArg>,
    pub last_run: Option<String>,
    pub last_status: Option<String>,
}

#[derive(Serialize, Clone)]
pub struct WorkflowArg {
    pub value: String,
    pub label: String,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct WorkflowRun {
    pub timestamp: String,
    pub status: String,
    pub output: Option<String>,
}

fn load_workflow_runs(brain_path: &Path) -> HashMap<String, WorkflowRun> {
    let path = brain_path.join("workspace/workflow-runs.json");
    if let Ok(content) = fs::read_to_string(&path) {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        HashMap::new()
    }
}

fn save_workflow_runs(brain_path: &Path, runs: &HashMap<String, WorkflowRun>) {
    let path = brain_path.join("workspace/workflow-runs.json");
    if let Ok(json) = serde_json::to_string_pretty(runs) {
        let _ = fs::write(&path, json);
    }
}

pub fn get_workflows(brain_path: &Path) -> Vec<WorkflowInfo> {
    let scripts_dir = brain_path.join("scripts");
    let runs = load_workflow_runs(brain_path);
    let mut workflows = Vec::new();

    if let Ok(entries) = fs::read_dir(&scripts_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("sh") {
                continue;
            }

            if let Ok(content) = fs::read_to_string(&path) {
                let mut name = String::new();
                let mut description = String::new();
                let mut trigger = String::new();
                let mut steps_raw = String::new();
                let mut args_raw = String::new();

                // Only parse the header (first 30 lines max, stop at first non-comment non-empty)
                for line in content.lines().take(30) {
                    let trimmed = line.trim();
                    if !trimmed.starts_with('#') && !trimmed.is_empty() && !trimmed.starts_with("set ") {
                        break;
                    }
                    if let Some(val) = trimmed.strip_prefix("# @workflow:") {
                        name = val.trim().to_string();
                    } else if let Some(val) = trimmed.strip_prefix("# @description:") {
                        description = val.trim().to_string();
                    } else if let Some(val) = trimmed.strip_prefix("# @trigger:") {
                        trigger = val.trim().to_string();
                    } else if let Some(val) = trimmed.strip_prefix("# @steps:") {
                        steps_raw = val.trim().to_string();
                    } else if let Some(val) = trimmed.strip_prefix("# @args:") {
                        args_raw = val.trim().to_string();
                    }
                }

                if name.is_empty() {
                    continue;
                }

                let steps: Vec<String> = if steps_raw.is_empty() {
                    Vec::new()
                } else {
                    steps_raw
                        .split('→')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                };

                let args: Vec<WorkflowArg> = if args_raw.is_empty() {
                    Vec::new()
                } else {
                    args_raw
                        .split('|')
                        .filter_map(|s| {
                            let s = s.trim();
                            if s.is_empty() { return None; }
                            if let Some((val, desc)) = s.split_once('=') {
                                Some(WorkflowArg {
                                    value: val.trim().to_string(),
                                    label: desc.trim().to_string(),
                                })
                            } else {
                                Some(WorkflowArg {
                                    value: s.to_string(),
                                    label: String::new(),
                                })
                            }
                        })
                        .collect()
                };

                let script_name = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();

                let command = format!("bash scripts/{}", script_name);

                let run = runs.get(&script_name);
                workflows.push(WorkflowInfo {
                    name,
                    description,
                    trigger,
                    steps,
                    script: script_name,
                    command,
                    args,
                    last_run: run.map(|r| r.timestamp.clone()),
                    last_status: run.map(|r| r.status.clone()),
                });
            }
        }
    }

    workflows.sort_by(|a, b| a.name.cmp(&b.name));
    workflows
}

pub fn launch_workflow(brain_path: &Path, script: &str, arg: Option<&str>) -> Result<String, String> {
    // Validate script name (prevent path traversal)
    if script.contains('/') || script.contains("..") {
        return Err("Invalid script name".to_string());
    }

    let script_path = brain_path.join("scripts").join(script);
    if !script_path.exists() {
        return Err(format!("Script not found: {}", script));
    }

    let mut cmd = std::process::Command::new("bash");
    cmd.arg(&script_path);
    if let Some(a) = arg {
        for part in a.split_whitespace() {
            cmd.arg(part);
        }
    }
    let output = cmd
        .current_dir(brain_path)
        .output()
        .map_err(|e| format!("Failed to execute: {}", e))?;

    let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let status = if output.status.success() { "ok" } else { "failed" };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let out_snippet = if stdout.is_empty() {
        stderr.chars().take(200).collect()
    } else {
        stdout.chars().take(200).collect()
    };

    let mut runs = load_workflow_runs(brain_path);
    runs.insert(
        script.to_string(),
        WorkflowRun {
            timestamp: now.clone(),
            status: status.to_string(),
            output: Some(out_snippet),
        },
    );
    save_workflow_runs(brain_path, &runs);

    if output.status.success() {
        Ok(format!("✅ {} — {}", script, now))
    } else {
        Err(format!("❌ {} failed — {}", script, stderr.chars().take(100).collect::<String>()))
    }
}

// ==================== Backlog ====================

#[derive(Serialize, Clone)]
pub struct BacklogMilestone {
    pub code: String,
    pub title: String,
    pub done: bool,
}

#[derive(Serialize, Clone)]
pub struct BacklogLinkedIntention {
    pub name: String,
    pub status: String,
}

#[derive(Serialize, Clone)]
pub struct BacklogSections {
    pub north_star: String,
    pub milestones_section: String,
    pub questions: String,
    pub rest: String,
}

#[derive(Serialize, Clone)]
pub struct BacklogItem {
    pub name: String,
    pub item_type: String,
    pub status: String,
    pub project: String,
    pub created: String,
    pub ttl: String,
    pub estimated_duration: String,
    pub milestones_done: usize,
    pub milestones_total: usize,
    pub milestones: Vec<BacklogMilestone>,
    pub intentions: Vec<BacklogLinkedIntention>,
    pub sections: BacklogSections,
    pub preview: String,
    pub content: String,
    pub path: String,
}

pub fn get_backlog(brain_path: &Path) -> Vec<BacklogItem> {
    let dir = brain_path.join("workspace/backlog");
    let mut items = Vec::new();

    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let entry_path = entry.path();

            if entry_path.is_dir() {
                let project = entry_path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                if let Ok(sub_entries) = fs::read_dir(&entry_path) {
                    for sub in sub_entries.flatten() {
                        let sub_path = sub.path();
                        if sub_path.extension().and_then(|e| e.to_str()) != Some("md") {
                            continue;
                        }
                        if let Ok(content) = fs::read_to_string(&sub_path) {
                            let fname = sub_path
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string();
                            items.push(parse_backlog_item(
                                &content,
                                &fname,
                                &project,
                                format!("{}/{}", project, fname),
                            ));
                        }
                    }
                }
            } else if entry_path.extension().and_then(|e| e.to_str()) == Some("md") {
                let fname = entry_path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                if let Ok(content) = fs::read_to_string(&entry_path) {
                    items.push(parse_backlog_item(&content, &fname, "", fname.clone()));
                }
            }
        }
    }

    // Cross-reference intentions by project
    let all_intentions = super::intentions::read_intentions(brain_path);
    for item in &mut items {
        if !item.project.is_empty() {
            item.intentions = all_intentions
                .iter()
                .filter(|i| i.project == item.project && !i.archived)
                .map(|i| BacklogLinkedIntention {
                    name: i.name.clone(),
                    status: i.status.clone(),
                })
                .collect();
        }
    }

    items.sort_by(|a, b| {
        let order = |t: &str| match t {
            "vision" => 0,
            "brief" => 1,
            "design" => 2,
            "spec" => 3,
            _ => 4,
        };
        order(&a.item_type)
            .cmp(&order(&b.item_type))
            .then(a.project.cmp(&b.project))
            .then(a.name.cmp(&b.name))
    });

    items
}

fn parse_backlog_item(raw: &str, filename: &str, project: &str, path: String) -> BacklogItem {
    let body = strip_frontmatter(raw);
    let name_field = super::parsers::frontmatter_field(raw, "name");
    let name = if name_field.is_empty() {
        filename.replace(".md", "")
    } else {
        name_field
    };
    let item_type = super::parsers::frontmatter_field(raw, "type");
    let status = super::parsers::frontmatter_field(raw, "status");
    let created = {
        let c = super::parsers::frontmatter_field(raw, "created");
        if c.is_empty() {
            super::parsers::frontmatter_field(raw, "opened")
        } else {
            c
        }
    };
    let ttl = super::parsers::frontmatter_field(raw, "ttl");
    let estimated_duration = super::parsers::frontmatter_field(raw, "estimated_duration");

    let mut done = 0usize;
    let mut total = 0usize;
    for line in body.lines() {
        let t = line.trim();
        if t.starts_with("- [ ]") {
            total += 1;
        } else if t.starts_with("- [x]") || t.starts_with("- [X]") {
            total += 1;
            done += 1;
        }
    }

    let milestones = parse_backlog_milestones(&body);
    let sections = parse_backlog_sections(&body);

    BacklogItem {
        name,
        item_type,
        status,
        project: project.to_string(),
        created,
        ttl,
        estimated_duration,
        milestones_done: done,
        milestones_total: total,
        milestones,
        intentions: Vec::new(), // filled in get_backlog after cross-ref
        sections,
        preview: first_content_line(&body),
        content: body,
        path,
    }
}

fn parse_backlog_milestones(body: &str) -> Vec<BacklogMilestone> {
    let mut milestones = Vec::new();
    let mut in_jalons = false;

    for line in body.lines() {
        let t = line.trim();
        if t.starts_with("## Jalons") || t.starts_with("## Milestones") {
            in_jalons = true;
            continue;
        }
        if in_jalons && t.starts_with("## ") && !t.starts_with("### ") {
            break;
        }
        if in_jalons && t.starts_with("### ") {
            let rest = &t[4..];
            let dash_pos = rest.find(" — ").or_else(|| rest.find(" - "));
            if let Some(pos) = dash_pos {
                let code = rest[..pos].trim().to_string();
                let sep_len = if rest[pos..].starts_with(" — ") { 5 } else { 3 };
                let title_raw = rest[pos + sep_len..].trim().to_string();
                let has_upper = code.chars().any(|c| c.is_ascii_uppercase());
                let has_digit = code.chars().any(|c| c.is_ascii_digit());
                let has_dash = code.contains('-');
                if has_upper && has_digit && has_dash {
                    let done = title_raw.contains('✅')
                        || title_raw.to_lowercase().contains("livr")
                        || title_raw.to_lowercase().contains("done")
                        || title_raw.to_lowercase().contains("complete");
                    let title = title_raw
                        .replace('✅', "")
                        .trim()
                        .to_string();
                    milestones.push(BacklogMilestone { code, title, done });
                }
            }
        }
    }
    milestones
}

fn parse_backlog_sections(body: &str) -> BacklogSections {
    let mut north_star = String::new();
    let mut milestones_section = String::new();
    let mut questions = String::new();
    let mut rest = String::new();
    let mut current = "rest";

    for line in body.lines() {
        let t = line.trim();
        if t.starts_with("## ") {
            let header = t[3..].to_lowercase();
            if header.contains("north star") || header.contains("ligne directrice")
                || header.contains("direction") || t.starts_with("## ⭐")
            {
                current = "north_star";
                continue;
            } else if header.contains("jalon") || header.contains("milestone") {
                current = "milestones";
                continue;
            } else if header.contains("question") {
                current = "questions";
                continue;
            } else {
                current = "rest";
            }
        }

        match current {
            "north_star" => {
                north_star.push_str(line);
                north_star.push('\n');
            }
            "milestones" => {
                milestones_section.push_str(line);
                milestones_section.push('\n');
            }
            "questions" => {
                questions.push_str(line);
                questions.push('\n');
            }
            _ => {
                rest.push_str(line);
                rest.push('\n');
            }
        }
    }

    BacklogSections {
        north_star: north_star.trim().to_string(),
        milestones_section: milestones_section.trim().to_string(),
        questions: questions.trim().to_string(),
        rest: rest.trim().to_string(),
    }
}

// ==================== Markdown reader ====================

pub fn read_brain_markdown(brain_path: &Path, relative: &str) -> Option<String> {
    let path = brain_path.join(relative);
    let content = fs::read_to_string(&path).ok()?;
    Some(strip_frontmatter(&content))
}
