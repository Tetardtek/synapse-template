use serde::Serialize;
use std::fs;
use std::path::Path;

use super::parsers::strip_frontmatter;

/// Simple todo state for BrainState (dashboard summary).
#[derive(Serialize, Clone)]
pub struct TodoState {
    pub open: Vec<String>,
    pub done_count: usize,
    pub open_count: usize,
}

/// Detailed todo file for TodosView.
#[derive(Serialize, Clone)]
pub struct TodoFile {
    pub name: String,
    pub title: String,
    pub project_slug: String,
    pub items: Vec<TodoItem>,
    pub open_count: usize,
    pub done_count: usize,
}

#[derive(Serialize, Clone)]
pub struct TodoItem {
    pub text: String,
    pub done: bool,
    pub section: String,
}

/// Read simple todo summary (open items + counts) for dashboard.
pub fn read_todos(brain_path: &Path) -> TodoState {
    let todo_dir = brain_path.join("todo");
    let mut open = Vec::new();
    let mut done_count = 0;

    for (content, _) in iter_todo_files(&todo_dir) {
        for line in content.lines() {
            let trimmed = line.trim();
            if is_open_todo(trimmed) {
                open.push(strip_todo_prefix(trimmed));
            } else if is_done_todo(trimmed) {
                done_count += 1;
            }
        }
    }

    let open_count = open.len();
    TodoState {
        open: open.into_iter().take(10).collect(),
        done_count,
        open_count,
    }
}

/// Read detailed todos with sections for TodosView.
/// brain_path is used to validate project_slug against projets/*.md.
pub fn get_todos_detail(brain_path: &Path) -> Vec<TodoFile> {
    let todo_dir = brain_path.join("todo");
    let mut files = Vec::new();

    for (content, fname) in iter_todo_files(&todo_dir) {
        let body = strip_frontmatter(&content);
        let title = body
            .lines()
            .find(|l| l.starts_with("# "))
            .unwrap_or(&fname)
            .trim_start_matches("# ")
            .to_string();

        let mut items = Vec::new();
        let mut current_section = String::new();
        for line in body.lines() {
            if line.starts_with("## ") {
                current_section = line.trim_start_matches("## ").to_string();
            }
            let trimmed = line.trim();
            if is_open_todo(trimmed) || is_done_todo(trimmed) {
                let done = is_done_todo(trimmed);
                let text = strip_todo_prefix(trimmed);
                items.push(TodoItem {
                    text,
                    done,
                    section: current_section.clone(),
                });
            }
        }

        let open_count = items.iter().filter(|i| !i.done).count();
        let done_count = items.iter().filter(|i| i.done).count();

        if !items.is_empty() {
            let slug = fname.replace(".md", "");
            // Only set project_slug if a matching project file exists
            let project_slug = if brain_path
                .join(format!("projets/{}.md", slug))
                .exists()
            {
                slug.clone()
            } else {
                String::new()
            };
            files.push(TodoFile {
                name: slug,
                title,
                project_slug,
                items,
                open_count,
                done_count,
            });
        }
    }

    files.sort_by(|a, b| b.open_count.cmp(&a.open_count));
    files
}

// --- Internal helpers ---

fn iter_todo_files(todo_dir: &Path) -> Vec<(String, String)> {
    let mut results = Vec::new();
    if let Ok(entries) = fs::read_dir(todo_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let fname = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            if !fname.ends_with(".md")
                || fname.starts_with('_')
                || fname == "README.md"
                || fname == "brain-todo-header.md"
            {
                continue;
            }
            if let Ok(content) = fs::read_to_string(&path) {
                results.push((content, fname));
            }
        }
    }
    results
}

fn is_open_todo(line: &str) -> bool {
    line.starts_with("- [ ]") || line.starts_with("⬜") || line.starts_with("🔄")
}

fn is_done_todo(line: &str) -> bool {
    line.starts_with("- [x]") || line.starts_with("✅")
}

// Public wrappers for cross-module use (projects.rs)
pub fn is_open_todo_pub(line: &str) -> bool { is_open_todo(line) }
pub fn is_done_todo_pub(line: &str) -> bool { is_done_todo(line) }
pub fn strip_todo_prefix_pub(line: &str) -> String { strip_todo_prefix(line) }

fn strip_todo_prefix(line: &str) -> String {
    line.trim_start_matches("- [ ] ")
        .trim_start_matches("- [x] ")
        .trim_start_matches("⬜ ")
        .trim_start_matches("⬜")
        .trim_start_matches("✅ ")
        .trim_start_matches("✅")
        .trim_start_matches("🔄 ")
        .trim_start_matches("🔄")
        .to_string()
}
