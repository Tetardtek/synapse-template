use serde::Serialize;
use std::fs;
use std::path::Path;

use super::parsers::strip_frontmatter;
use super::projects::resolve_slug;

/// Simple focus string (Direction section, first 3 lines).
pub fn read_focus(brain_path: &Path) -> String {
    let focus_file = brain_path.join("focus.md");
    let content = match fs::read_to_string(&focus_file) {
        Ok(c) => c,
        Err(_) => return "focus.md not found".to_string(),
    };

    let mut in_direction = false;
    let mut lines = Vec::new();
    for line in content.lines() {
        if line.starts_with("## Direction") {
            in_direction = true;
            continue;
        }
        if in_direction && line.starts_with("## ") {
            break;
        }
        if in_direction {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with("---") && !trimmed.starts_with('>') {
                lines.push(trimmed.to_string());
            }
        }
    }
    if lines.is_empty() {
        "no focus".to_string()
    } else {
        lines.into_iter().take(3).collect::<Vec<_>>().join("\n")
    }
}

// --- Structured Focus (FocusView) ---

#[derive(Serialize, Clone)]
pub struct FocusData {
    pub instance: String,
    pub updated: String,
    pub direction: String,
    pub ecosystem: Vec<FocusEcosystemRow>,
    pub milestones: Vec<FocusMilestone>,
    pub projects: Vec<FocusProject>,
    pub frontiers: Vec<String>,
    pub intentions_high: Vec<String>,
    pub intentions_medium: Vec<String>,
    pub intentions_low: Vec<String>,
    pub blockers: Vec<String>,
}

#[derive(Serialize, Clone)]
pub struct FocusEcosystemRow {
    pub category: String,
    pub project: String,
    pub role: String,
}

#[derive(Serialize, Clone)]
pub struct FocusMilestone {
    pub title: String,
    pub detail: String,
    pub date: String,
}

#[derive(Serialize, Clone)]
pub struct FocusProject {
    pub slug: String,
    pub name: String,
    pub state: String,
    pub next_action: String,
}

pub fn get_focus_data(brain_path: &Path) -> FocusData {
    let focus_file = brain_path.join("focus.md");
    let content = fs::read_to_string(&focus_file).unwrap_or_default();
    let body = strip_frontmatter(&content);

    let mut data = FocusData {
        instance: String::new(),
        updated: String::new(),
        direction: String::new(),
        ecosystem: Vec::new(),
        milestones: Vec::new(),
        projects: Vec::new(),
        frontiers: Vec::new(),
        intentions_high: Vec::new(),
        intentions_medium: Vec::new(),
        intentions_low: Vec::new(),
        blockers: Vec::new(),
    };

    let mut current_section = String::new();
    let mut intention_priority = String::new();
    let mut direction_lines: Vec<String> = Vec::new();
    let mut in_table = false;

    for line in body.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("## ") {
            current_section = trimmed.trim_start_matches("## ").to_lowercase();
            in_table = false;
            intention_priority.clear();
            continue;
        }

        if trimmed.starts_with("> Instance") || trimmed.starts_with("> instance") {
            data.instance = trimmed.trim_start_matches("> ").to_string();
            continue;
        }
        if trimmed.starts_with("> Derniere") || trimmed.starts_with("> derniere") {
            data.updated = trimmed.split(':').last().unwrap_or("").trim().to_string();
            continue;
        }

        if trimmed == "---" || trimmed == ">" {
            continue;
        }
        if trimmed.starts_with("> *") || trimmed.starts_with("> Todos") {
            continue;
        }

        match current_section.as_str() {
            "direction" => {
                if trimmed.starts_with('|') && !trimmed.contains("---") {
                    let cols: Vec<&str> =
                        trimmed.split('|').filter(|s| !s.trim().is_empty()).collect();
                    if cols.len() >= 3 {
                        let cat = cols[0].trim().replace("**", "");
                        let proj = cols[1].trim().to_string();
                        let role = cols[2].trim().to_string();
                        if cat != "Categorie" {
                            data.ecosystem.push(FocusEcosystemRow {
                                category: cat,
                                project: proj,
                                role,
                            });
                        }
                    }
                    in_table = true;
                } else if !in_table || !trimmed.is_empty() {
                    if !trimmed.is_empty()
                        && !trimmed.starts_with("**Vision")
                        && !trimmed.starts_with("Regle")
                    {
                        direction_lines.push(trimmed.to_string());
                    }
                }
            }
            s if s.starts_with("milestones") => {
                if trimmed.starts_with("- **") {
                    let without_dash = trimmed.trim_start_matches("- ");
                    let parts: Vec<&str> = without_dash.splitn(2, " — ").collect();
                    let title = parts[0].replace("**", "");
                    let rest = parts.get(1).unwrap_or(&"");
                    let mut detail = rest.to_string();
                    let mut date = String::new();
                    if let Some(paren_start) = rest.rfind('(') {
                        if rest.ends_with(')') {
                            date = rest[paren_start + 1..rest.len() - 1].to_string();
                            detail = rest[..paren_start].trim().to_string();
                        }
                    }
                    data.milestones.push(FocusMilestone {
                        title,
                        detail,
                        date,
                    });
                }
            }
            s if s.starts_with("projets") => {
                if trimmed.starts_with('|') && !trimmed.contains("---") {
                    let cols: Vec<&str> =
                        trimmed.split('|').filter(|s| !s.trim().is_empty()).collect();
                    if cols.len() >= 3 {
                        let name = cols[0].trim().to_string();
                        if name != "Projet" {
                            let slug = resolve_slug(brain_path, &name);
                            data.projects.push(FocusProject {
                                slug,
                                name,
                                state: cols[1].trim().to_string(),
                                next_action: cols[2].trim().to_string(),
                            });
                        }
                    }
                }
            }
            s if s.starts_with("prochaine") => {
                if trimmed.starts_with("- ") {
                    data.frontiers
                        .push(trimmed.trim_start_matches("- ").to_string());
                }
            }
            s if s.starts_with("intentions") => {
                if trimmed.starts_with("**high") {
                    intention_priority = "high".to_string();
                    continue;
                }
                if trimmed.starts_with("**medium") {
                    intention_priority = "medium".to_string();
                    continue;
                }
                if trimmed.starts_with("**low") {
                    intention_priority = "low".to_string();
                    continue;
                }
                if trimmed.starts_with("- ") {
                    let item = trimmed.trim_start_matches("- ").to_string();
                    match intention_priority.as_str() {
                        "high" => data.intentions_high.push(item),
                        "medium" => data.intentions_medium.push(item),
                        "low" => data.intentions_low.push(item),
                        _ => data.intentions_medium.push(item),
                    }
                }
            }
            s if s.starts_with("blockers") => {
                if trimmed.starts_with("- ") {
                    data.blockers
                        .push(trimmed.trim_start_matches("- ").to_string());
                }
            }
            _ => {}
        }
    }

    data.direction = direction_lines.join(" ");
    data
}
