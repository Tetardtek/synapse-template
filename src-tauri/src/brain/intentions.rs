use serde::Serialize;
use std::fs;
use std::path::Path;

use super::parsers::parse_yaml_list;

#[derive(Serialize, Clone)]
pub struct Intention {
    pub name: String,
    pub status: String,
    pub project: String,
    pub scope: String,
    pub domain: String,
    pub priority: String,
    pub created: String,
    pub updated: String,
    pub archived: bool,
}

#[derive(Serialize, Clone)]
pub struct IntentionDetail {
    pub name: String,
    pub status: String,
    pub project: String,
    pub scope: String,
    pub domain: String,
    pub priority: String,
    pub created: String,
    pub updated: String,
    pub depends_on: Vec<String>,
    pub blocks: Vec<String>,
    pub adrs: Vec<String>,
    pub agents: Vec<String>,
    pub tags: Vec<String>,
    pub vision: String,
    pub steps: Vec<IntentionStep>,
}

#[derive(Serialize, Clone)]
pub struct IntentionStep {
    pub text: String,
    pub done: bool,
}

/// Read all intentions from intentions/*.yml (including archive/).
pub fn read_intentions(brain_path: &Path) -> Vec<Intention> {
    let dir = brain_path.join("intentions");
    let mut intentions = Vec::new();

    let dirs_to_scan = vec![(dir.clone(), false), (dir.join("archive"), true)];
    for (scan_dir, is_archive) in dirs_to_scan {
        if let Ok(entries) = fs::read_dir(&scan_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("yml") {
                    continue;
                }
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Some(mut intention) = parse_intention_summary(&content) {
                        intention.archived = is_archive;
                        intentions.push(intention);
                    }
                }
            }
        }
    }

    // Sort: non-archived first, then by status, then by priority, then by name
    intentions.sort_by(|a, b| {
        let status_order = |s: &str| match s {
            "active" => 0,
            "identified" => 1,
            "done" => 2,
            _ => 3,
        };
        let priority_order = |p: &str| match p {
            "high" => 0,
            "medium" => 1,
            "low" => 2,
            _ => 3,
        };
        a.archived
            .cmp(&b.archived)
            .then(status_order(&a.status).cmp(&status_order(&b.status)))
            .then(priority_order(&a.priority).cmp(&priority_order(&b.priority)))
            .then(a.name.cmp(&b.name))
    });

    intentions
}

/// Read detailed intention from a specific file.
pub fn read_intention_detail(brain_path: &Path, intention_name: &str) -> Option<IntentionDetail> {
    let file = brain_path.join(format!("intentions/{}.yml", intention_name));
    let content = if file.exists() {
        fs::read_to_string(&file).ok()?
    } else {
        let archive = brain_path.join(format!("intentions/archive/{}.yml", intention_name));
        fs::read_to_string(&archive).ok()?
    };

    let mut name = intention_name.to_string();
    let mut status = String::new();
    let mut project = String::new();
    let mut scope = String::new();
    let mut domain = String::new();
    let mut priority = String::new();
    let mut created = String::new();
    let mut updated = String::new();
    let mut depends_on = Vec::new();
    let mut blocks = Vec::new();
    let mut adrs = Vec::new();
    let mut agents = Vec::new();
    let mut tags = Vec::new();
    let mut vision = String::new();
    let mut steps = Vec::new();

    let mut in_frontmatter = false;
    let mut section = "";

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed == "---" {
            in_frontmatter = !in_frontmatter;
            continue;
        }

        if in_frontmatter {
            parse_frontmatter_field(trimmed, "name:", &mut name);
            parse_frontmatter_field(trimmed, "status:", &mut status);
            parse_frontmatter_field(trimmed, "project:", &mut project);
            parse_frontmatter_field(trimmed, "scope:", &mut scope);
            parse_frontmatter_field(trimmed, "domain:", &mut domain);
            parse_frontmatter_field(trimmed, "priority:", &mut priority);
            parse_frontmatter_field(trimmed, "created:", &mut created);
            parse_frontmatter_field(trimmed, "updated:", &mut updated);
            parse_frontmatter_list(trimmed, "depends_on:", &mut depends_on);
            parse_frontmatter_list(trimmed, "blocks:", &mut blocks);
            parse_frontmatter_list(trimmed, "adrs:", &mut adrs);
            parse_frontmatter_list(trimmed, "agents:", &mut agents);
            parse_frontmatter_list(trimmed, "tags:", &mut tags);
            continue;
        }

        if trimmed.starts_with("## Vision") {
            section = "vision";
            continue;
        }
        if trimmed.starts_with("## Steps") || trimmed.starts_with("## steps") {
            section = "steps";
            continue;
        }
        if trimmed.starts_with("## ") {
            section = "";
            continue;
        }

        match section {
            "vision" => {
                if !trimmed.is_empty() && !trimmed.starts_with("<!--") {
                    if !vision.is_empty() {
                        vision.push('\n');
                    }
                    vision.push_str(trimmed);
                }
            }
            "steps" => {
                if trimmed.starts_with("- [x]") || trimmed.starts_with("- [X]") {
                    let text = trimmed
                        .trim_start_matches("- [x] ")
                        .trim_start_matches("- [X] ")
                        .to_string();
                    steps.push(IntentionStep { text, done: true });
                } else if trimmed.starts_with("- [ ]") {
                    let text = trimmed.trim_start_matches("- [ ] ").to_string();
                    steps.push(IntentionStep { text, done: false });
                }
            }
            _ => {}
        }
    }

    Some(IntentionDetail {
        name,
        status,
        project,
        scope,
        domain,
        priority,
        created,
        updated,
        depends_on,
        blocks,
        adrs,
        agents,
        tags,
        vision,
        steps,
    })
}

// --- Internal helpers ---

fn parse_frontmatter_field(line: &str, prefix: &str, target: &mut String) {
    if let Some(val) = line.strip_prefix(prefix) {
        *target = val.trim().to_string();
    }
}

fn parse_frontmatter_list(line: &str, prefix: &str, target: &mut Vec<String>) {
    if let Some(val) = line.strip_prefix(prefix) {
        let trimmed = val.trim();
        if !trimmed.is_empty() && trimmed != "[]" {
            *target = parse_yaml_list(trimmed);
        }
    }
}

fn parse_intention_summary(content: &str) -> Option<Intention> {
    let mut name = String::new();
    let mut status = String::new();
    let mut project = String::new();
    let mut scope = String::new();
    let mut domain = String::new();
    let mut priority = String::new();
    let mut created = String::new();
    let mut updated = String::new();

    let mut in_fm = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "---" {
            if in_fm { break; } // Stop after frontmatter — no need to scan body
            in_fm = true;
            continue;
        }
        if !in_fm {
            continue;
        }
        parse_frontmatter_field(trimmed, "name:", &mut name);
        parse_frontmatter_field(trimmed, "status:", &mut status);
        parse_frontmatter_field(trimmed, "project:", &mut project);
        parse_frontmatter_field(trimmed, "scope:", &mut scope);
        parse_frontmatter_field(trimmed, "domain:", &mut domain);
        parse_frontmatter_field(trimmed, "priority:", &mut priority);
        parse_frontmatter_field(trimmed, "created:", &mut created);
        parse_frontmatter_field(trimmed, "updated:", &mut updated);
    }

    if name.is_empty() {
        return None;
    }

    Some(Intention {
        name,
        status,
        project,
        scope,
        domain,
        priority,
        created,
        updated,
        archived: false, // Set by read_intentions based on file path
    })
}
