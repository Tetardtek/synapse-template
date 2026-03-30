use serde::Serialize;
use std::fs;
use std::path::Path;

use super::intentions::{read_intentions, Intention};
use super::parsers::parse_yaml_list;
use super::todos::TodoItem;

/// Resolve a display name (from focus.md table) to the actual project slug (filename).
/// Matches case-insensitively against both the slug and the frontmatter name.
pub fn resolve_slug(brain_path: &Path, display_name: &str) -> String {
    let dir = brain_path.join("projets");
    let name_lower = display_name.to_lowercase();

    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let slug = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            if slug.starts_with('_') {
                continue;
            }

            // Direct slug match (case-insensitive)
            if slug.to_lowercase() == name_lower
                || slug.to_lowercase().replace('-', "") == name_lower.replace(['-', ' '], "")
            {
                return slug;
            }

            // Frontmatter name match
            if let Ok(content) = fs::read_to_string(&path) {
                for line in content.lines() {
                    let trimmed = line.trim();
                    if let Some(val) = trimmed.strip_prefix("name:") {
                        if val.trim().to_lowercase() == name_lower {
                            return slug;
                        }
                    }
                    if trimmed == "---" && !slug.is_empty() {
                        // Past second ---, stop scanning frontmatter
                        break;
                    }
                }
            }
        }
    }

    // Fallback: kebab-case the display name
    display_name.to_lowercase().replace(' ', "-")
}

#[derive(Serialize, Clone)]
pub struct ProjectDetail {
    pub name: String,
    pub status: String,
    pub context_tier: String,
    pub stack: Vec<String>,
    pub deploy: String,
    pub url: String,
    pub repo: String,
    pub intentions: Vec<Intention>,
    pub todos: Vec<TodoItem>,
    pub todo_open_count: usize,
    pub todo_done_count: usize,
    pub recent_commits: Vec<String>,
    pub state_summary: String,
    pub infra: Vec<(String, String)>,
}

#[derive(Serialize, Clone)]
pub struct ProjectSummary {
    pub slug: String,
    pub name: String,
    pub context_tier: String,
    pub status: String,
    pub stack: Vec<String>,
    pub deploy: String,
    pub active_intentions: usize,
    pub total_intentions: usize,
}

pub fn read_project_detail(brain_path: &Path, project_name: &str) -> Option<ProjectDetail> {
    let file = brain_path.join(format!("projets/{}.md", project_name));
    let content = fs::read_to_string(&file).ok()?;

    let (fm, url, repo, state_summary, infra) = parse_project_body(&content);

    // Get related intentions
    let all_intentions = read_intentions(brain_path);
    let project_intentions: Vec<Intention> = all_intentions
        .into_iter()
        .filter(|i| i.project == project_name)
        .collect();

    // Get recent commits mentioning this project
    let commits = std::process::Command::new("git")
        .args([
            "-C",
            &brain_path.to_string_lossy(),
            "log",
            "--oneline",
            "-5",
            "--all",
            "--grep",
            project_name,
        ])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.lines().map(|l| l.to_string()).collect::<Vec<_>>())
        .unwrap_or_default();

    // Get related todos from todo/<project>.md
    let todo_file = brain_path.join(format!("todo/{}.md", project_name));
    let mut todos = Vec::new();
    if let Ok(todo_content) = fs::read_to_string(&todo_file) {
        let body = super::parsers::strip_frontmatter(&todo_content);
        let mut current_section = String::new();
        for line in body.lines() {
            if line.starts_with("## ") {
                current_section = line.trim_start_matches("## ").to_string();
            }
            let trimmed = line.trim();
            if super::todos::is_open_todo_pub(trimmed) || super::todos::is_done_todo_pub(trimmed) {
                let done = super::todos::is_done_todo_pub(trimmed);
                let text = super::todos::strip_todo_prefix_pub(trimmed);
                todos.push(TodoItem {
                    text,
                    done,
                    section: current_section.clone(),
                });
            }
        }
    }
    let todo_open_count = todos.iter().filter(|t| !t.done).count();
    let todo_done_count = todos.iter().filter(|t| t.done).count();

    Some(ProjectDetail {
        name: fm.name.unwrap_or_else(|| project_name.to_string()),
        status: fm.status,
        context_tier: fm.context_tier,
        stack: fm.stack,
        deploy: fm.deploy,
        url,
        repo,
        intentions: project_intentions,
        todos,
        todo_open_count,
        todo_done_count,
        recent_commits: commits,
        state_summary: state_summary
            .lines()
            .take(5)
            .collect::<Vec<_>>()
            .join("\n"),
        infra,
    })
}

/// List all projects with summary info.
/// Reads intentions once and shares across all projects (fixes N×M perf issue).
pub fn list_projects(brain_path: &Path) -> Vec<ProjectSummary> {
    let dir = brain_path.join("projets");
    let mut projects = Vec::new();

    // Read intentions once for all projects
    let all_intentions = read_intentions(brain_path);

    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let slug = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            if slug.starts_with('_') {
                continue;
            }

            if let Ok(content) = fs::read_to_string(&path) {
                let fm = parse_project_frontmatter(&content);

                let active_count = all_intentions
                    .iter()
                    .filter(|i| i.project == slug && i.status == "active")
                    .count();
                let total_count = all_intentions.iter().filter(|i| i.project == slug).count();

                projects.push(ProjectSummary {
                    name: fm.name.unwrap_or_else(|| slug.clone()),
                    slug,
                    context_tier: fm.context_tier,
                    status: fm.status,
                    stack: fm.stack,
                    deploy: fm.deploy,
                    active_intentions: active_count,
                    total_intentions: total_count,
                });
            }
        }
    }

    projects.sort_by(|a, b| {
        let order = |t: &str| match t {
            "warm" | "hot" => 0,
            "cold" => 2,
            _ => 1,
        };
        order(&a.context_tier)
            .cmp(&order(&b.context_tier))
            .then(a.name.cmp(&b.name))
    });

    projects
}

// --- Internal helpers ---

struct ProjectFrontmatter {
    name: Option<String>,
    context_tier: String,
    status: String,
    stack: Vec<String>,
    deploy: String,
}

fn parse_project_frontmatter(content: &str) -> ProjectFrontmatter {
    let mut fm = ProjectFrontmatter {
        name: None,
        context_tier: String::new(),
        status: String::new(),
        stack: Vec::new(),
        deploy: String::new(),
    };

    let mut in_fm = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "---" {
            if in_fm {
                break;
            }
            in_fm = true;
            continue;
        }
        if !in_fm {
            continue;
        }
        if let Some(val) = trimmed.strip_prefix("name:") {
            fm.name = Some(val.trim().to_string());
        } else if let Some(val) = trimmed.strip_prefix("context_tier:") {
            fm.context_tier = val.trim().to_string();
        } else if let Some(val) = trimmed.strip_prefix("status:") {
            fm.status = val.trim().to_string();
        } else if let Some(val) = trimmed.strip_prefix("deploy:") {
            fm.deploy = val.trim().to_string();
        } else if let Some(val) = trimmed.strip_prefix("stack:") {
            fm.stack = parse_yaml_list(val);
        }
    }
    fm
}

fn parse_project_body(
    content: &str,
) -> (
    ProjectFrontmatter,
    String,
    String,
    String,
    Vec<(String, String)>,
) {
    let fm = parse_project_frontmatter(content);
    let mut url = String::new();
    let mut repo = String::new();
    let mut state_summary = String::new();
    let mut infra = Vec::new();

    let mut in_frontmatter = false;
    let mut past_frontmatter = false;
    let mut in_section = "";

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed == "---" {
            if !past_frontmatter {
                in_frontmatter = !in_frontmatter;
                if !in_frontmatter {
                    past_frontmatter = true;
                }
                continue;
            }
        }
        if in_frontmatter {
            continue;
        }

        if trimmed.starts_with("## État courant") || trimmed.starts_with("## State") {
            in_section = "state";
            continue;
        }
        if trimmed.starts_with("## Infra") || trimmed.starts_with("## Opérationnel") {
            in_section = "infra";
            continue;
        }
        if trimmed.starts_with("## ") {
            in_section = "";
        }

        match in_section {
            "state" => {
                if !trimmed.is_empty()
                    && !trimmed.starts_with("<!--")
                    && !trimmed.starts_with("---")
                {
                    if !state_summary.is_empty() {
                        state_summary.push('\n');
                    }
                    state_summary.push_str(trimmed);
                }
            }
            "infra" => {
                if trimmed.starts_with('|')
                    && !trimmed.contains("---")
                    && !trimmed.contains("Info")
                {
                    let parts: Vec<&str> =
                        trimmed.split('|').filter(|s| !s.trim().is_empty()).collect();
                    if parts.len() >= 2 {
                        let key = parts[0].trim().to_string();
                        let val = parts[1].trim().to_string();
                        if key == "URL prod" || key == "URL" {
                            url = val.trim_matches('`').to_string();
                        } else if key == "Repo" {
                            repo = val.trim_matches('`').to_string();
                        }
                        infra.push((key, val));
                    }
                }
            }
            _ => {}
        }
    }

    (fm, url, repo, state_summary, infra)
}
