pub mod coach;
pub mod cosmos;
pub mod focus;
pub mod intentions;
pub mod parsers;
pub mod projects;
pub mod services;
pub mod todos;
pub mod views;

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

// Re-export all public types for lib.rs (preserves existing API)
pub use coach::CoachData;
pub use cosmos::CosmosData;
pub use focus::FocusData;
pub use intentions::{Intention, IntentionDetail};
pub use projects::{ProjectDetail, ProjectSummary};
pub use services::ServiceInfo;
pub use todos::{TodoFile, TodoState};
pub use views::{
    AdrInfo, AgentInfo, BacklogItem, BrainAlert, BrainOverview, DocPage, HandoffFile, HealthStatus,
    HeatmapDay, HubExtras, SessionClaim, WikiPage, WorkflowInfo, WorkspaceItem,
};

// --- Identity (brain carte d'identité) ---

#[derive(Serialize, Clone)]
pub struct BrainIdentity {
    pub brain_name: String,
    pub kernel_version: String,
    pub machine: String,
    pub tier: String,
    pub mode: String,
    pub config_status: String,
    pub kerneluser: bool,
    pub brain_path: String,
    pub last_kernel_sync: String,
    pub feature_agents: String,
    pub feature_contexts: String,
    pub feature_distillation: bool,
    pub feature_expires_at: String,
    pub peers: Vec<PeerInfo>,
}

#[derive(Serialize, Clone)]
pub struct PeerInfo {
    pub name: String,
    pub url: String,
    pub active: bool,
}

pub fn read_identity(brain_path: &Path) -> BrainIdentity {
    let local = brain_path.join("brain-compose.local.yml");
    let compose = brain_path.join("brain-compose.yml");

    let local_content = fs::read_to_string(&local).unwrap_or_default();
    let compose_content = fs::read_to_string(&compose).unwrap_or_default();

    let brain_name = read_brain_name(brain_path);
    let kernel_version = read_kernel_version(brain_path);
    let tier = read_tier(brain_path);

    let machine = extract_yml_field(&local_content, "machine").unwrap_or_else(|| "unknown".into());
    let mode = extract_nested_yml_field(&local_content, "mode").unwrap_or_else(|| "prod".into());
    let config_status = extract_nested_yml_field(&local_content, "config_status").unwrap_or_default();
    let last_kernel_sync = extract_yml_field(&local_content, "last_kernel_sync").unwrap_or_default();

    let feature_agents = extract_feature_field(&local_content, "agents").unwrap_or_else(|| "*".into());
    let feature_contexts = extract_feature_field(&local_content, "contexts").unwrap_or_else(|| "*".into());
    let feature_distillation = extract_feature_field(&local_content, "distillation")
        .map(|v| v == "true")
        .unwrap_or(false);
    let feature_expires_at = extract_feature_field(&local_content, "expires_at").unwrap_or_else(|| "null".into());

    let kerneluser = extract_yml_field(&compose_content, "kerneluser")
        .map(|v| v == "true")
        .unwrap_or(true);

    let peers = parse_peers(&local_content);

    BrainIdentity {
        brain_name,
        kernel_version,
        machine,
        tier,
        mode,
        config_status,
        kerneluser,
        brain_path: brain_path.to_string_lossy().to_string(),
        last_kernel_sync,
        feature_agents,
        feature_contexts,
        feature_distillation,
        feature_expires_at,
        peers,
    }
}

fn extract_yml_field(content: &str, field: &str) -> Option<String> {
    let prefix = format!("{}:", field);
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(val) = trimmed.strip_prefix(&prefix) {
            let v = val.trim().trim_matches('\'').trim_matches('"');
            if v != "null" && !v.is_empty() {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn extract_nested_yml_field(content: &str, field: &str) -> Option<String> {
    let prefix = format!("{}:", field);
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(val) = trimmed.strip_prefix(&prefix) {
            let v = val.trim().trim_matches('\'').trim_matches('"');
            if v != "null" && !v.is_empty() {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn extract_feature_field(content: &str, field: &str) -> Option<String> {
    let prefix = format!("{}:", field);
    let mut in_feature_set = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("feature_set:") {
            in_feature_set = true;
            continue;
        }
        if in_feature_set {
            if !line.starts_with(' ') && !line.starts_with('\t') {
                in_feature_set = false;
                continue;
            }
            if let Some(val) = trimmed.strip_prefix(&prefix) {
                let v = val.trim().trim_matches('\'').trim_matches('"');
                return Some(v.to_string());
            }
        }
    }
    None
}

fn parse_peers(content: &str) -> Vec<PeerInfo> {
    let mut peers = Vec::new();
    let mut in_peers = false;
    let mut current_name = String::new();
    let mut current_url = String::new();
    let mut current_active = false;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "peers:" {
            in_peers = true;
            continue;
        }
        if in_peers {
            if !line.starts_with(' ') && !line.starts_with('\t') && !trimmed.is_empty() {
                if !current_name.is_empty() {
                    peers.push(PeerInfo {
                        name: current_name.clone(),
                        url: current_url.clone(),
                        active: current_active,
                    });
                }
                in_peers = false;
                continue;
            }
            let indent_level = line.len() - line.trim_start().len();
            if indent_level == 2 && trimmed.ends_with(':') && !trimmed.contains(' ') {
                if !current_name.is_empty() {
                    peers.push(PeerInfo {
                        name: current_name.clone(),
                        url: current_url.clone(),
                        active: current_active,
                    });
                }
                current_name = trimmed.trim_end_matches(':').to_string();
                current_url = String::new();
                current_active = false;
            } else if let Some(val) = trimmed.strip_prefix("url:") {
                current_url = val.trim().trim_matches('"').to_string();
            } else if let Some(val) = trimmed.strip_prefix("active:") {
                current_active = val.trim() == "true";
            }
        }
    }
    if in_peers && !current_name.is_empty() {
        peers.push(PeerInfo {
            name: current_name,
            url: current_url,
            active: current_active,
        });
    }
    peers
}

// --- Core types (BrainState lives here as the root aggregator) ---

#[derive(Serialize, Clone)]
pub struct BrainState {
    pub focus: String,
    pub intentions: Vec<Intention>,
    pub todos: TodoState,
    pub session: Option<SessionInfo>,
    pub kernel_version: String,
    pub brain_name: String,
}

#[derive(Serialize, Clone)]
pub struct SessionInfo {
    pub id: String,
    pub duration: Option<String>,
}

// --- Core functions ---

/// Detect brain path from common locations.
/// Priority: env var > config file > CLAUDE.md parse > common paths
pub fn detect_brain_path() -> Option<PathBuf> {
    // 1. BRAIN_ROOT env var
    if let Ok(val) = std::env::var("BRAIN_ROOT") {
        let p = PathBuf::from(&val);
        if is_brain_dir(&p) {
            return Some(p);
        }
    }

    if let Some(home) = dirs::home_dir() {
        // 2. ~/.config/brain-path file (explicit user config)
        let brain_path_file = home.join(".config/brain-path");
        if let Ok(content) = fs::read_to_string(&brain_path_file) {
            let p = PathBuf::from(content.trim());
            if is_brain_dir(&p) {
                return Some(p);
            }
        }

        // 3. Parse ~/.claude/CLAUDE.md for brain_root (works for any template user)
        let claude_md = home.join(".claude/CLAUDE.md");
        if let Ok(content) = fs::read_to_string(&claude_md) {
            for line in content.lines() {
                let trimmed = line.trim();
                if let Some(val) = trimmed.strip_prefix("brain_root:") {
                    let p = PathBuf::from(val.trim());
                    if is_brain_dir(&p) {
                        return Some(p);
                    }
                }
            }
        }

        // 4. Common paths (broad scan)
        for relative in &[
            "Dev/Brain", "Brain", ".brain",
            "Documents/Brain", "Documents/brain",
            "brain", "Dev/brain",
        ] {
            let p = home.join(relative);
            if is_brain_dir(&p) {
                return Some(p);
            }
        }
    }

    None
}

/// Get full brain state (dashboard aggregator).
pub fn get_brain_state(brain_path: &Path) -> BrainState {
    BrainState {
        focus: focus::read_focus(brain_path),
        intentions: intentions::read_intentions(brain_path),
        todos: todos::read_todos(brain_path),
        session: read_session(),
        kernel_version: read_kernel_version(brain_path),
        brain_name: read_brain_name(brain_path),
    }
}

/// Read kernel version from brain-compose.local.yml (primary) or brain-compose.yml (fallback).
pub fn read_kernel_version(brain_path: &Path) -> String {
    let local = brain_path.join("brain-compose.local.yml");
    if let Ok(content) = fs::read_to_string(&local) {
        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(val) = trimmed.strip_prefix("kernel_version:") {
                return val.trim().trim_matches('"').to_string();
            }
        }
    }
    let compose = brain_path.join("brain-compose.yml");
    if let Ok(content) = fs::read_to_string(&compose) {
        for line in content.lines() {
            if let Some(val) = line.strip_prefix("version:") {
                return val.trim().trim_matches('"').to_string();
            }
        }
    }
    "?".to_string()
}

/// Read tier from brain-compose.local.yml feature_set.
pub fn read_tier(brain_path: &Path) -> String {
    let local = brain_path.join("brain-compose.local.yml");
    if let Ok(content) = fs::read_to_string(&local) {
        let mut in_feature_set = false;
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("feature_set:") {
                in_feature_set = true;
                continue;
            }
            if in_feature_set {
                if !line.starts_with(' ') && !line.starts_with('\t') {
                    in_feature_set = false;
                    continue;
                }
                if let Some(val) = trimmed.strip_prefix("tier:") {
                    return val.trim().trim_matches('\'').trim_matches('"').to_string();
                }
            }
        }
    }
    "free".to_string()
}

/// Read brain_api_key from brain-compose.local.yml.
pub fn read_api_key(brain_path: &Path) -> String {
    let local = brain_path.join("brain-compose.local.yml");
    if let Ok(content) = fs::read_to_string(&local) {
        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(val) = trimmed.strip_prefix("brain_api_key:") {
                let key = val.trim().trim_matches('\'').trim_matches('"');
                if key != "null" && !key.is_empty() {
                    return key.to_string();
                }
            }
        }
    }
    String::new()
}

/// Write brain_api_key in brain-compose.local.yml (replace existing or add under active instance).
pub fn write_api_key(brain_path: &Path, key: &str) -> Result<(), String> {
    let local = brain_path.join("brain-compose.local.yml");
    let content = fs::read_to_string(&local).map_err(|e| e.to_string())?;
    let mut result = String::new();
    let mut replaced = false;
    for line in content.lines() {
        if line.trim().starts_with("brain_api_key:") {
            result.push_str(&format!("    brain_api_key: {}\n", if key.is_empty() { "null" } else { key }));
            replaced = true;
        } else {
            result.push_str(line);
            result.push('\n');
        }
    }
    if !replaced {
        // Shouldn't happen with a hydrated local.yml but handle gracefully
        result.push_str(&format!("    brain_api_key: {}\n", if key.is_empty() { "null" } else { key }));
    }
    fs::write(&local, result).map_err(|e| e.to_string())
}

/// Read brain name from brain-compose.local.yml.
pub fn read_brain_name(brain_path: &Path) -> String {
    let compose = brain_path.join("brain-compose.local.yml");
    if let Ok(content) = fs::read_to_string(&compose) {
        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(val) = trimmed.strip_prefix("brain_name:") {
                return val.trim().to_string();
            }
        }
    }
    "unknown".to_string()
}

// --- SQLite helper (brain.db) ---

/// Execute a SQL query on brain.db and return rows as Vec<serde_json::Value>.
/// This is the single entry point for all DB reads in synapse-template.
pub fn sqlite_query(brain_path: &Path, sql: &str) -> Vec<serde_json::Value> {
    let db_path = brain_path.join("brain.db");
    if !db_path.exists() {
        return Vec::new();
    }
    let conn = match rusqlite::Connection::open_with_flags(
        &db_path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    let mut stmt = match conn.prepare(sql) {
        Ok(s) => s,
        Err(_) => return Vec::new(),
    };
    let col_names: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
    let rows = stmt.query_map([], |row| {
        let mut map = serde_json::Map::new();
        for (i, name) in col_names.iter().enumerate() {
            let val: rusqlite::Result<String> = row.get(i);
            match val {
                Ok(s) => { map.insert(name.clone(), serde_json::Value::String(s)); }
                Err(_) => {
                    // Try as i64, then f64, then null
                    if let Ok(n) = row.get::<_, i64>(i) {
                        map.insert(name.clone(), serde_json::json!(n));
                    } else if let Ok(f) = row.get::<_, f64>(i) {
                        map.insert(name.clone(), serde_json::json!(f));
                    } else {
                        map.insert(name.clone(), serde_json::Value::Null);
                    }
                }
            }
        }
        Ok(serde_json::Value::Object(map))
    });
    match rows {
        Ok(mapped) => mapped.filter_map(|r| r.ok()).collect(),
        Err(_) => Vec::new(),
    }
}

// --- Internal ---

fn is_brain_dir(p: &Path) -> bool {
    p.join("brain-compose.yml").exists() || p.join("brain-compose.local.yml").exists()
}

fn read_session() -> Option<SessionInfo> {
    let home = dirs::home_dir()?;
    let role_file = home.join(".claude/session-role");
    let id = fs::read_to_string(&role_file).ok()?.trim().to_string();

    if id.is_empty() {
        return None;
    }

    let pid_file = home.join(format!(".claude/sessions/{}.pid", id));
    let duration = if let Ok(meta) = fs::metadata(&pid_file) {
        if let Ok(created) = meta.modified() {
            if let Ok(elapsed) = created.elapsed() {
                let secs = elapsed.as_secs();
                let hours = secs / 3600;
                let mins = (secs % 3600) / 60;
                if hours > 0 {
                    Some(format!("{}h{}m", hours, mins))
                } else {
                    Some(format!("{}m", mins))
                }
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    Some(SessionInfo { id, duration })
}
