use serde::Serialize;
use std::fs;
use std::path::Path;

use super::parsers::strip_frontmatter;

#[derive(Serialize, Clone)]
pub struct CoachData {
    pub level: String,
    pub ratio_alert: String,
    pub objectives: Vec<CoachObjective>,
    pub skills: Vec<SkillDomain>,
    pub milestones: MilestoneProgress,
    pub session_types: Vec<(String, usize)>,
    pub total_sessions: usize,
    pub recent_journal: Vec<JournalEntry>,
    pub patterns: Vec<PatternEntry>,
    pub metabolism: MetabolismSummary,
}

#[derive(Serialize, Clone)]
pub struct CoachObjective {
    pub name: String,
    pub domain: String,
    pub signal: String,
}

#[derive(Serialize, Clone)]
pub struct SkillDomain {
    pub domain: String,
    pub acquired: usize,
    pub in_progress: usize,
    pub not_started: usize,
    pub skills: Vec<SkillItem>,
}

#[derive(Serialize, Clone)]
pub struct SkillItem {
    pub name: String,
    pub level: String,
}

#[derive(Serialize, Clone)]
pub struct MilestoneProgress {
    pub done: usize,
    pub in_progress: usize,
    pub to_reach: usize,
}

#[derive(Serialize, Clone)]
pub struct JournalEntry {
    pub date: String,
    pub preview: String,
}

#[derive(Serialize, Clone)]
pub struct PatternEntry {
    pub date: String,
    pub pattern: String,
    pub resolved: bool,
}

#[derive(Serialize, Clone)]
pub struct MetabolismEntry {
    pub date: String,
    pub session: String,
    pub session_type: String,
    pub mode: String,
    pub health_score: Option<f64>,
    pub handoff: String,
    pub notes: String,
}

#[derive(Serialize, Clone)]
pub struct MetabolismSummary {
    pub entries: Vec<MetabolismEntry>,
    pub total_sessions: usize,
    pub use_brain_count: usize,
    pub build_brain_count: usize,
    pub ratio_7d: Option<f64>,
    pub avg_health: Option<f64>,
}

pub fn get_coach_data(brain_path: &Path) -> CoachData {
    let readme = fs::read_to_string(brain_path.join("progression/README.md")).unwrap_or_default();

    let level = readme
        .lines()
        .find(|l| l.contains("Full-stack") || l.contains("developer"))
        .map(|l| l.trim().trim_start_matches("> ").to_string())
        .unwrap_or_else(|| "Unknown".to_string());

    let ratio_alert = readme
        .lines()
        .find(|l| l.contains("ratio") || l.contains("🔴"))
        .map(|l| l.trim().to_string())
        .unwrap_or_else(|| "Ratio info unavailable".to_string());

    let objectives = parse_objectives(&readme);
    let skills = parse_skills(brain_path);
    let milestones = parse_milestones(brain_path);
    let (session_types, total_sessions) = get_session_stats(brain_path);
    let recent_journal = parse_journal(brain_path);
    let patterns = parse_patterns(brain_path);
    let metabolism = parse_metabolism(brain_path);

    CoachData {
        level,
        ratio_alert,
        objectives,
        skills,
        milestones,
        session_types,
        total_sessions,
        recent_journal,
        patterns,
        metabolism,
    }
}

// --- Internal parsers ---

fn parse_objectives(readme: &str) -> Vec<CoachObjective> {
    let mut objectives = Vec::new();
    let mut in_obj = false;
    let mut past_hdr = false;
    for line in readme.lines() {
        if line.contains("Objective") && line.contains("Domain") {
            in_obj = true;
            continue;
        }
        if in_obj && line.contains("---") && line.contains('|') {
            past_hdr = true;
            continue;
        }
        if in_obj && past_hdr && line.starts_with('|') {
            let cols: Vec<&str> = line.split('|').filter(|s| !s.trim().is_empty()).collect();
            if cols.len() >= 3 {
                objectives.push(CoachObjective {
                    name: cols[0].trim().to_string(),
                    domain: cols[1].trim().to_string(),
                    signal: cols[2].trim().to_string(),
                });
            }
        } else if in_obj && past_hdr && !line.starts_with('|') && !line.trim().is_empty() {
            in_obj = false;
        }
    }
    objectives
}

fn parse_skills(brain_path: &Path) -> Vec<SkillDomain> {
    let skills_dir = brain_path.join("progression/skills");
    let mut skill_files: Vec<(String, std::path::PathBuf)> = Vec::new();

    if let Ok(entries) = fs::read_dir(&skills_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            if stem.starts_with('_') || stem.is_empty() {
                continue;
            }
            // Capitalize first letter for display name
            let domain_name = format!(
                "{}{}",
                stem[..1].to_uppercase(),
                &stem[1..]
            );
            skill_files.push((domain_name, path));
        }
    }
    skill_files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut skills = Vec::new();
    for (domain, path) in &skill_files {
        let content = fs::read_to_string(path).unwrap_or_default();
        let mut acquired = 0usize;
        let mut in_progress = 0usize;
        let mut not_started = 0usize;
        let mut items = Vec::new();
        for line in content.lines() {
            if !line.starts_with('|') || line.contains("Compétence") || line.contains("---") {
                continue;
            }
            let cols: Vec<&str> = line.split('|').filter(|s| !s.trim().is_empty()).collect();
            if cols.len() >= 2 {
                let name = cols[0].trim().to_string();
                let lvl_str = cols[1].trim();
                let lvl = if lvl_str.contains("Acquis") {
                    acquired += 1;
                    "acquired"
                } else if lvl_str.contains("progression") {
                    in_progress += 1;
                    "in_progress"
                } else {
                    not_started += 1;
                    "not_started"
                };
                items.push(SkillItem {
                    name,
                    level: lvl.to_string(),
                });
            }
        }
        skills.push(SkillDomain {
            domain: domain.to_string(),
            acquired,
            in_progress,
            not_started,
            skills: items,
        });
    }
    skills
}

fn parse_milestones(brain_path: &Path) -> MilestoneProgress {
    let content =
        fs::read_to_string(brain_path.join("progression/milestones/junior-to-mid.md"))
            .unwrap_or_default();
    MilestoneProgress {
        done: count_section_rows(&content, "franchis"),
        in_progress: count_section_rows(&content, "En cours"),
        to_reach: count_section_rows(&content, "atteindre"),
    }
}

fn count_section_rows(content: &str, marker: &str) -> usize {
    let mut in_section = false;
    let mut past_hdr = false;
    let mut count = 0;
    for line in content.lines() {
        if line.contains(marker) && line.starts_with('#') {
            in_section = true;
            past_hdr = false;
            continue;
        }
        if in_section && line.contains("---") && line.contains('|') {
            past_hdr = true;
            continue;
        }
        if in_section && past_hdr {
            if line.starts_with('|') {
                count += 1;
            } else if line.starts_with('#') {
                break;
            }
        }
    }
    count
}

fn parse_journal(brain_path: &Path) -> Vec<JournalEntry> {
    let mut entries = Vec::new();
    let journal_dir = brain_path.join("progression/journal");
    if let Ok(dir_entries) = fs::read_dir(&journal_dir) {
        let mut files: Vec<_> = dir_entries
            .flatten()
            .filter(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                name.ends_with(".md") && name.starts_with("2026")
            })
            .collect();
        files.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
        for entry in files.into_iter() {
            let fname = entry.file_name().to_string_lossy().replace(".md", "");
            let content = fs::read_to_string(entry.path()).unwrap_or_default();
            let body = strip_frontmatter(&content);
            let preview = body
                .lines()
                .find(|l| l.starts_with("> "))
                .unwrap_or("")
                .trim_start_matches("> ")
                .to_string();
            entries.push(JournalEntry {
                date: fname,
                preview,
            });
        }
    }
    entries
}

fn parse_patterns(brain_path: &Path) -> Vec<PatternEntry> {
    let mut patterns = Vec::new();
    let content =
        fs::read_to_string(brain_path.join("workspace/pattern-log.md")).unwrap_or_default();
    for line in content.lines() {
        if !line.starts_with('|') || line.contains("Date") || line.contains("---") {
            continue;
        }
        let cols: Vec<&str> = line.split('|').filter(|s| !s.trim().is_empty()).collect();
        if cols.len() >= 5 {
            patterns.push(PatternEntry {
                date: cols[0].trim().to_string(),
                pattern: cols[1].trim().to_string(),
                resolved: cols[4].contains("✅"),
            });
        }
    }
    patterns
}

fn parse_metabolism(brain_path: &Path) -> MetabolismSummary {
    let content =
        fs::read_to_string(brain_path.join("progression/metabolism/README.md")).unwrap_or_default();

    let mut entries = Vec::new();
    for line in content.lines() {
        if !line.starts_with("| 20") {
            continue;
        }
        let cols: Vec<&str> = line.split('|').filter(|s| !s.trim().is_empty()).collect();
        if cols.len() >= 7 {
            let score_str = cols[4].trim();
            let health_score = score_str.parse::<f64>().ok();
            entries.push(MetabolismEntry {
                date: cols[0].trim().to_string(),
                session: cols[1].trim().to_string(),
                session_type: cols[2].trim().to_string(),
                mode: cols[3].trim().to_string(),
                health_score,
                handoff: cols[5].trim().to_string(),
                notes: if cols.len() > 7 { cols[7].trim().to_string() } else { String::new() },
            });
        }
    }

    let total = entries.len();
    let use_brain = entries.iter().filter(|e| e.session_type == "use-brain").count();
    let build_brain = entries.iter().filter(|e| e.session_type == "build-brain").count();

    // Ratio 7d — last 10 sessions as proxy
    let recent = &entries[entries.len().saturating_sub(10)..];
    let recent_use = recent.iter().filter(|e| e.session_type == "use-brain").count();
    let recent_total = recent.len();
    let ratio_7d = if recent_total > 0 {
        Some(recent_use as f64 / recent_total as f64)
    } else {
        None
    };

    // Average health score (only scored sessions)
    let scored: Vec<f64> = entries.iter().filter_map(|e| e.health_score).collect();
    let avg_health = if scored.is_empty() {
        None
    } else {
        Some(scored.iter().sum::<f64>() / scored.len() as f64)
    };

    MetabolismSummary {
        entries,
        total_sessions: total,
        use_brain_count: use_brain,
        build_brain_count: build_brain,
        ratio_7d,
        avg_health,
    }
}

pub fn get_session_stats(brain_path: &Path) -> (Vec<(String, usize)>, usize) {
    let rows = super::sqlite_query(
        brain_path,
        "SELECT type, COUNT(*) as cnt FROM claims WHERE type IS NOT NULL GROUP BY type ORDER BY cnt DESC",
    );
    let types: Vec<(String, usize)> = rows
        .iter()
        .filter_map(|item| {
            let t = item["type"].as_str()?.to_string();
            let c = item["cnt"].as_i64().unwrap_or(0) as usize;
            Some((t, c))
        })
        .collect();
    let total: usize = types.iter().map(|(_, c)| c).sum();
    (types, total)
}
