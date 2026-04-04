mod brain;
mod mcp;

use brain::{
    AdrInfo, AgentInfo, BacklogItem, BrainAlert, BrainIdentity, BrainOverview, BrainState,
    CoachData, CosmosData, DocPage, FocusData, HandoffFile, HealthStatus, HeatmapDay, HubExtras,
    IntentionDetail, ProjectDetail, ProjectSummary, ServiceInfo, SessionClaim, TodoFile, WikiPage,
    WorkflowInfo, WorkspaceItem,
};
use mcp::McpClient;
use std::path::PathBuf;

// ==================== MCP ====================

#[tauri::command]
async fn mcp_handshake(endpoint: String) -> Result<String, String> {
    let client = McpClient::new(&endpoint);
    client.handshake().await
}

#[tauri::command]
async fn mcp_call(endpoint: String, tool: String) -> Result<String, String> {
    let client = McpClient::new(&endpoint);
    client.call_tool(&tool, serde_json::json!({})).await
}

// ==================== Brain state ====================

#[tauri::command]
fn detect_brain() -> Option<String> {
    brain::detect_brain_path().map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
fn get_brain_state(brain_path: String) -> Result<BrainState, String> {
    let path = PathBuf::from(&brain_path);
    if !path.exists() {
        return Err(format!("Brain path not found: {}", brain_path));
    }
    Ok(brain::get_brain_state(&path))
}

#[tauri::command]
async fn get_health() -> HealthStatus {
    brain::views::check_health().await
}

// ==================== Read views ====================

#[tauri::command]
fn get_project_detail(brain_path: String, project: String) -> Result<ProjectDetail, String> {
    let path = PathBuf::from(&brain_path);
    brain::projects::read_project_detail(&path, &project)
        .ok_or_else(|| format!("Project '{}' not found", project))
}

#[tauri::command]
fn list_projects(brain_path: String) -> Result<Vec<ProjectSummary>, String> {
    let path = PathBuf::from(&brain_path);
    Ok(brain::projects::list_projects(&path))
}

#[tauri::command]
fn get_intention_detail(brain_path: String, name: String) -> Result<IntentionDetail, String> {
    let path = PathBuf::from(&brain_path);
    brain::intentions::read_intention_detail(&path, &name)
        .ok_or_else(|| format!("Intention '{}' not found", name))
}

#[tauri::command]
fn read_adr_content(brain_path: String, filename: String) -> Result<String, String> {
    let path = PathBuf::from(&brain_path)
        .join("profil/decisions")
        .join(format!("{}.md", filename));
    if !path.exists() {
        return Err(format!("ADR {} not found", filename));
    }
    let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    Ok(brain::parsers::strip_frontmatter(&content))
}

#[tauri::command]
fn get_agents(brain_path: String) -> Vec<AgentInfo> {
    brain::views::list_agents(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn get_adrs(brain_path: String) -> Vec<AdrInfo> {
    brain::views::list_adrs(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn get_sessions(brain_path: String, limit: Option<u32>) -> Vec<SessionClaim> {
    brain::views::list_sessions(&PathBuf::from(&brain_path), limit.unwrap_or(50))
}

#[tauri::command]
fn get_sessions_heatmap(brain_path: String, days: Option<u32>) -> Vec<HeatmapDay> {
    brain::views::get_sessions_heatmap(&PathBuf::from(&brain_path), days.unwrap_or(90))
}

#[tauri::command]
fn get_overview(brain_path: String) -> BrainOverview {
    brain::views::get_overview(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn get_cosmos(brain_path: String) -> CosmosData {
    brain::cosmos::get_cosmos_data(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn get_wiki(brain_path: String) -> Vec<WikiPage> {
    brain::views::list_wiki(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn read_wiki_page(brain_path: String, slug: String) -> Result<String, String> {
    brain::views::read_wiki_content(&PathBuf::from(&brain_path), &slug)
        .ok_or_else(|| format!("Wiki page '{}' not found", slug))
}

#[tauri::command]
fn get_hub_extras(brain_path: String) -> HubExtras {
    brain::views::get_hub_extras(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn read_brain_file(brain_path: String, relative: String) -> Result<String, String> {
    brain::views::read_brain_markdown(&PathBuf::from(&brain_path), &relative)
        .ok_or_else(|| format!("File '{}' not found", relative))
}

#[tauri::command]
fn get_coach_data(brain_path: String) -> CoachData {
    brain::coach::get_coach_data(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn get_todos_detail(brain_path: String) -> Vec<TodoFile> {
    brain::todos::get_todos_detail(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn get_handoffs(brain_path: String) -> Vec<HandoffFile> {
    brain::views::get_handoffs(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn get_focus_data(brain_path: String) -> FocusData {
    brain::focus::get_focus_data(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn get_workspace(brain_path: String) -> Vec<WorkspaceItem> {
    brain::views::get_workspace(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn get_backlog(brain_path: String) -> Vec<BacklogItem> {
    brain::views::get_backlog(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn get_workflows(brain_path: String) -> Vec<WorkflowInfo> {
    brain::views::get_workflows(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn launch_workflow(brain_path: String, script: String, arg: Option<String>) -> Result<String, String> {
    brain::views::launch_workflow(&PathBuf::from(&brain_path), &script, arg.as_deref())
}

#[tauri::command]
fn check_alerts(brain_path: String) -> Vec<BrainAlert> {
    brain::views::check_alerts(&PathBuf::from(&brain_path))
}

// ==================== Identity ====================

#[tauri::command]
fn get_identity(brain_path: String) -> BrainIdentity {
    brain::read_identity(&PathBuf::from(&brain_path))
}

// ==================== Docs ====================

#[tauri::command]
fn get_docs(brain_path: String) -> Vec<brain::views::DocPage> {
    brain::views::list_docs(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn read_doc_page(brain_path: String, slug: String) -> Result<String, String> {
    brain::views::read_doc_content(&PathBuf::from(&brain_path), &slug)
        .ok_or_else(|| format!("Doc '{}' not found", slug))
}

// ==================== Tier gate ====================

#[tauri::command]
fn get_tier(brain_path: String) -> String {
    brain::read_tier(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn get_api_key(brain_path: String) -> String {
    brain::read_api_key(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn save_api_key(brain_path: String, key: String) -> Result<String, String> {
    brain::write_api_key(&PathBuf::from(&brain_path), &key)?;
    // Run key-guardian to validate the key and update feature_set
    let script = PathBuf::from(&brain_path).join("scripts/key-guardian.sh");
    if script.exists() {
        let output = std::process::Command::new("bash")
            .arg(&script)
            .current_dir(&brain_path)
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            // key-guardian returns exit 0 even for free tier — non-zero = real error
            return Err(format!("key-guardian: {}", stderr.trim()));
        }
    }
    // Re-read the tier after validation
    Ok(brain::read_tier(&PathBuf::from(&brain_path)))
}

// ==================== App info ====================

#[tauri::command]
fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

// ==================== Settings ====================

#[tauri::command]
fn load_settings() -> serde_json::Value {
    let path = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("synapse/settings.json");
    if path.exists() {
        let content = std::fs::read_to_string(&path).unwrap_or_default();
        serde_json::from_str(&content).unwrap_or(default_settings())
    } else {
        default_settings()
    }
}

#[tauri::command]
fn save_settings(settings: serde_json::Value) -> Result<String, String> {
    let dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("synapse");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("settings.json");
    let content = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok("Settings saved".to_string())
}

fn default_settings() -> serde_json::Value {
    serde_json::json!({
        "notifications": {
            "enabled": true,
            "poll_interval_sec": 300,
            "claim_stale": { "enabled": true, "threshold_hours": 4 },
            "intention_stale": { "enabled": true, "threshold_days": 7 },
            "engine_down": { "enabled": true },
            "session_duration": { "enabled": true, "threshold_hours": 3 },
            "ratio_alert": { "enabled": true, "threshold": 0.5 }
        }
    })
}

// ==================== Write commands ====================

#[tauri::command]
fn add_todo(
    brain_path: String,
    text: String,
    target_file: Option<String>,
    section: Option<String>,
) -> Result<String, String> {
    let filename = target_file
        .filter(|f| !f.is_empty() && f != "all")
        .map(|f| format!("todo/{}.md", f))
        .unwrap_or_else(|| "todo/brain.md".to_string());
    let path = PathBuf::from(&brain_path).join(&filename);

    if !path.exists() {
        let header = "# Synapse Capture\n\n> Todos capturés depuis Synapse — Quick Capture\n\n";
        std::fs::write(&path, header).map_err(|e| e.to_string())?;
    }

    let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let new_line = format!("- [ ] {}", text.trim());
    let mut lines: Vec<&str> = content.lines().collect();

    let insert_pos = if let Some(ref sec) = section {
        // Find the target section, then insert after its last todo item
        let sec_clean = sec.trim();
        let mut in_section = false;
        let mut last_todo_in_section: Option<usize> = None;
        let mut section_start: Option<usize> = None;

        for (i, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("## ") {
                if in_section {
                    break; // We've passed our section — stop
                }
                // Check if this header contains our section title
                if trimmed.contains(sec_clean) || trimmed.trim_start_matches("## ").trim() == sec_clean {
                    in_section = true;
                    section_start = Some(i);
                }
            } else if in_section {
                if trimmed.starts_with("- [ ]") || trimmed.starts_with("- [x]")
                    || trimmed.starts_with("⬜") || trimmed.starts_with("✅")
                    || trimmed.starts_with("🔄") || trimmed.starts_with("⏸")
                    || trimmed.starts_with("⚠️")
                {
                    last_todo_in_section = Some(i);
                }
            }
        }

        if !in_section {
            // Section not found — create it at end of file
            let section_header = format!("\n## ⬜ {}\n", sec_clean);
            let owned_header: String = section_header;
            // We need to add the header first, then the todo after it
            let mut result_lines: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
            result_lines.push(owned_header);
            result_lines.push(new_line);
            let result = result_lines.join("\n") + "\n";
            std::fs::write(&path, result).map_err(|e| e.to_string())?;
            return Ok(format!("Todo added in new section '{}': {}", sec_clean, text.trim()));
        }

        // Insert after last todo in section, or right after section header
        last_todo_in_section
            .map(|i| i + 1)
            .or(section_start.map(|i| i + 1))
            .unwrap_or(lines.len())
    } else {
        // No section — insert after last open todo in file (original behavior)
        lines
            .iter()
            .rposition(|l| l.trim().starts_with("- [ ]") || l.trim().starts_with("⬜"))
            .map(|i| i + 1)
            .unwrap_or(lines.len())
    };

    lines.insert(insert_pos, &new_line);
    let result = lines.join("\n") + "\n";
    std::fs::write(&path, result).map_err(|e| e.to_string())?;

    Ok(format!("Todo added: {}", text.trim()))
}

#[tauri::command]
fn add_intention(
    brain_path: String,
    name: String,
    project: String,
) -> Result<String, String> {
    let slug = name
        .to_lowercase()
        .replace(' ', "-")
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-')
        .collect::<String>();

    let file_path = PathBuf::from(&brain_path).join(format!("intentions/{}.yml", slug));
    if file_path.exists() {
        return Err(format!("Intention '{}' already exists", slug));
    }

    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let content = format!(
        "---\nname: {}\nstatus: identified\nproject: {}\ncreated: {}\nupdated: {}\nsessions: []\nttl_days: 60\n---\n\n# {}\n\n## Vision\nTODO\n\n## Steps\n\n- [ ] TODO\n",
        slug,
        if project.is_empty() { "brain" } else { &project },
        today, today,
        name.trim()
    );

    std::fs::write(&file_path, content).map_err(|e| e.to_string())?;
    Ok(format!("Intention created: {}", slug))
}

#[tauri::command]
fn update_intention(
    brain_path: String,
    name: String,
    vision: String,
    steps: Vec<String>,
    done_steps: Vec<bool>,
    status: Option<String>,
    priority: Option<String>,
    project: Option<String>,
    tags: Option<Vec<String>>,
    depends_on: Option<Vec<String>>,
    blocks: Option<Vec<String>>,
) -> Result<String, String> {
    let path = PathBuf::from(&brain_path).join(format!("intentions/{}.yml", name));
    if !path.exists() {
        return Err(format!("Intention '{}' not found", name));
    }
    let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();

    // Rebuild: update frontmatter fields + replace body
    let mut result = String::new();
    let mut in_fm = false;
    let mut past_fm = false;
    for line in content.lines() {
        if line.trim() == "---" && !past_fm {
            in_fm = !in_fm;
            result.push_str(line);
            result.push('\n');
            if !in_fm {
                past_fm = true;
            }
            continue;
        }
        if in_fm && !past_fm {
            // Update frontmatter fields if provided
            if let Some(ref s) = status {
                if line.trim().starts_with("status:") {
                    result.push_str(&format!("status: {}\n", s));
                    continue;
                }
            }
            if let Some(ref p) = priority {
                if line.trim().starts_with("priority:") {
                    result.push_str(&format!("priority: {}\n", p));
                    continue;
                }
            }
            if let Some(ref proj) = project {
                if line.trim().starts_with("project:") {
                    result.push_str(&format!("project: {}\n", proj));
                    continue;
                }
            }
            if let Some(ref t) = tags {
                if line.trim().starts_with("tags:") {
                    result.push_str(&format!("tags: [{}]\n", t.join(", ")));
                    continue;
                }
            }
            if let Some(ref d) = depends_on {
                if line.trim().starts_with("depends_on:") {
                    result.push_str(&format!("depends_on: [{}]\n", d.join(", ")));
                    continue;
                }
            }
            if let Some(ref b) = blocks {
                if line.trim().starts_with("blocks:") {
                    result.push_str(&format!("blocks: [{}]\n", b.join(", ")));
                    continue;
                }
            }
            if line.trim().starts_with("updated:") {
                result.push_str(&format!("updated: {}\n", today));
                continue;
            }
            result.push_str(line);
            result.push('\n');
        } else if !past_fm {
            result.push_str(line);
            result.push('\n');
        }
    }

    result.push_str(&format!("\n# {}\n\n", name.replace('-', " ")));
    if !vision.trim().is_empty() {
        result.push_str(&format!("## Vision\n{}\n\n", vision.trim()));
    }
    if !steps.is_empty() {
        result.push_str("## Steps\n\n");
        for (i, step) in steps.iter().enumerate() {
            let done = done_steps.get(i).copied().unwrap_or(false);
            result.push_str(&format!(
                "- [{}] {}\n",
                if done { "x" } else { " " },
                step
            ));
        }
    }

    std::fs::write(&path, result).map_err(|e| e.to_string())?;
    Ok(format!("Intention '{}' updated", name))
}

#[tauri::command]
fn toggle_todo(brain_path: String, text: String) -> Result<String, String> {
    let todo_dir = PathBuf::from(&brain_path).join("todo");

    let open_patterns = vec![
        format!("- [ ] {}", text),
        format!("⬜ {}", text),
        format!("🔄 {}", text),
    ];
    let done_patterns = vec![
        format!("- [x] {}", text),
        format!("✅ {}", text),
    ];

    if let Ok(entries) = std::fs::read_dir(&todo_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            if path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .starts_with('_')
            {
                continue;
            }

            if let Ok(content) = std::fs::read_to_string(&path) {
                // Line-exact matching to avoid partial matches (e.g. "Test" matching "Test2")
                let lines: Vec<&str> = content.lines().collect();
                let mut found = false;
                let mut new_lines: Vec<String> = Vec::new();

                for line in &lines {
                    let trimmed = line.trim();
                    let mut replaced = false;
                    if !found {
                        for open_pat in &open_patterns {
                            if trimmed == open_pat.as_str() {
                                new_lines.push(format!("- [x] {}", text));
                                found = true;
                                replaced = true;
                                break;
                            }
                        }
                        if !replaced {
                            for done_pat in &done_patterns {
                                if trimmed == done_pat.as_str() {
                                    new_lines.push(format!("- [ ] {}", text));
                                    found = true;
                                    replaced = true;
                                    break;
                                }
                            }
                        }
                    }
                    if !replaced {
                        new_lines.push(line.to_string());
                    }
                }

                if found {
                    let result = new_lines.join("\n") + "\n";
                    std::fs::write(&path, result).map_err(|e| e.to_string())?;
                    return Ok(format!("Toggled: {}", text));
                }
            }
        }
    }
    Err("Todo not found".to_string())
}

#[tauri::command]
fn edit_todo(
    brain_path: String,
    old_text: String,
    new_text: String,
) -> Result<String, String> {
    let todo_dir = PathBuf::from(&brain_path).join("todo");

    if let Ok(entries) = std::fs::read_dir(&todo_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            if path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .starts_with('_')
            {
                continue;
            }

            if let Ok(content) = std::fs::read_to_string(&path) {
                let old_line = format!("- [ ] {}", old_text);
                if content.contains(&old_line) {
                    let new_line = format!("- [ ] {}", new_text.trim());
                    let updated = content.replace(&old_line, &new_line);
                    std::fs::write(&path, updated).map_err(|e| e.to_string())?;
                    return Ok(format!("Updated: {}", new_text.trim()));
                }
            }
        }
    }
    Err("Todo not found".to_string())
}

// ==================== Search ====================

#[tauri::command]
fn brain_search(brain_path: String, query: String) -> Result<Vec<SearchResult>, String> {
    let path = PathBuf::from(&brain_path);
    let query_lower = query.to_lowercase();
    let mut results = Vec::new();

    for dir in &[
        "projets",
        "intentions",
        "agents",
        "todo",
        "profil/decisions",
    ] {
        let search_dir = path.join(dir);
        if !search_dir.exists() {
            continue;
        }
        if let Ok(entries) = std::fs::read_dir(&search_dir) {
            for entry in entries.flatten() {
                let file_path = entry.path();
                let ext = file_path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("");
                if ext != "md" && ext != "yml" {
                    continue;
                }
                if let Ok(content) = std::fs::read_to_string(&file_path) {
                    if content.to_lowercase().contains(&query_lower) {
                        let matches: Vec<String> = content
                            .lines()
                            .filter(|l| l.to_lowercase().contains(&query_lower))
                            .take(3)
                            .map(|l| l.trim().to_string())
                            .collect();

                        let file_name = file_path
                            .strip_prefix(&path)
                            .unwrap_or(&file_path)
                            .to_string_lossy()
                            .to_string();

                        results.push(SearchResult {
                            file: file_name,
                            matches,
                        });
                    }
                }
            }
        }
    }

    // Also search focus.md
    let focus_path = path.join("focus.md");
    if let Ok(content) = std::fs::read_to_string(&focus_path) {
        if content.to_lowercase().contains(&query_lower) {
            let matches: Vec<String> = content
                .lines()
                .filter(|l| l.to_lowercase().contains(&query_lower))
                .take(3)
                .map(|l| l.trim().to_string())
                .collect();
            results.push(SearchResult {
                file: "focus.md".to_string(),
                matches,
            });
        }
    }

    results.truncate(20);
    Ok(results)
}

// ==================== Services ====================

#[tauri::command]
fn get_brain_services(brain_path: String) -> Result<BrainServices, String> {
    let path = PathBuf::from(&brain_path);
    if !path.exists() {
        return Err("Brain path not found".to_string());
    }
    Ok(detect_services_legacy(&path))
}

#[tauri::command]
fn get_services_v2(brain_path: String) -> Vec<ServiceInfo> {
    brain::services::detect_services_v2(&PathBuf::from(&brain_path))
}

#[tauri::command]
fn start_ollama() -> Result<String, String> {
    let mut child = std::process::Command::new("ollama")
        .arg("serve")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok("Ollama started".to_string())
}

#[tauri::command]
fn stop_ollama() -> Result<String, String> {
    pkill("ollama serve", "Ollama")
}

#[tauri::command]
fn start_embedding(brain_path: String) -> Result<String, String> {
    let embed_path = PathBuf::from(&brain_path).join("brain-engine/embed.py");
    if !embed_path.exists() {
        return Err("embed.py not found".to_string());
    }
    let mut child = std::process::Command::new("python3")
        .arg(&embed_path)
        .current_dir(&brain_path)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok("Embedding started".to_string())
}

#[tauri::command]
fn stop_embedding() -> Result<String, String> {
    pkill("embed.py", "Embedding")
}

#[tauri::command]
fn setup_brain(brain_name: String, brain_path: String) -> Result<String, String> {
    // 0. Resolve ~ to home directory
    let brain_path = if brain_path.starts_with("~/") {
        if let Some(home) = dirs::home_dir() {
            home.join(&brain_path[2..]).to_string_lossy().to_string()
        } else {
            brain_path
        }
    } else {
        brain_path
    };

    // 1. Check git
    if !std::process::Command::new("git").arg("--version").output().map(|o| o.status.success()).unwrap_or(false) {
        return Err("git not installed — sudo apt install git".to_string());
    }

    // 2. Write brain-path early for detection after setup
    if let Some(home) = dirs::home_dir() {
        let config_dir = home.join(".config");
        let _ = std::fs::create_dir_all(&config_dir);
        let _ = std::fs::write(config_dir.join("brain-path"), &brain_path);
    }

    // 3. Write progress file for frontend polling
    let progress_file = std::env::temp_dir().join("synapse-setup-progress");
    let pf = progress_file.clone();
    let _ = std::fs::write(&pf, "cloning");

    // 4. Spawn full setup in background thread
    let bp = brain_path.clone();
    let bn = brain_name.clone();
    std::thread::spawn(move || {
        let pf = std::env::temp_dir().join("synapse-setup-progress");

        // Clone template
        let tmp = std::path::PathBuf::from("/tmp/cortex-template");
        if tmp.exists() { let _ = std::fs::remove_dir_all(&tmp); }
        let clone = std::process::Command::new("git")
            .args(["clone", "--depth", "1", "https://github.com/Tetardtek/Cortex-template.git", "/tmp/cortex-template"])
            .output();
        if clone.map(|o| !o.status.success()).unwrap_or(true) {
            let _ = std::fs::write(&pf, "error:git clone failed");
            return;
        }

        // Run brain-setup.sh
        let _ = std::fs::write(&pf, "setting up");
        let setup = std::process::Command::new("bash")
            .args(["scripts/brain-setup.sh", &bn, &bp])
            .current_dir(&tmp)
            .output();
        if setup.as_ref().map(|o| !o.status.success()).unwrap_or(true) {
            let msg = setup.map(|o| String::from_utf8_lossy(&o.stderr).to_string()).unwrap_or_default();
            let _ = std::fs::write(&pf, format!("error:setup failed — {}", msg));
            let _ = std::fs::remove_dir_all(&tmp);
            return;
        }

        // Start brain-engine
        let _ = std::fs::write(&pf, "starting engine");
        let path = std::path::PathBuf::from(&bp);
        if path.join("brain-engine/start.sh").exists() {
            let _ = std::process::Command::new("bash")
                .args(["brain-engine/start.sh"])
                .current_dir(&path)
                .output();
        }

        // Cleanup
        let _ = std::fs::remove_dir_all(&tmp);
        let _ = std::fs::write(&pf, "done");
    });

    Ok("Setup started — cloning template...".to_string())
}

#[tauri::command]
fn setup_brain_progress() -> String {
    let pf = std::env::temp_dir().join("synapse-setup-progress");
    std::fs::read_to_string(&pf).unwrap_or_else(|_| "idle".to_string())
}

#[tauri::command]
fn build_cosmos(brain_path: String) -> Result<String, String> {
    let path = PathBuf::from(&brain_path);
    let umap_pos = path.join("brain-engine/umap-positions.py");
    let umap_edg = path.join("brain-engine/umap-edges.py");
    if !umap_pos.exists() || !umap_edg.exists() {
        return Err("umap-positions.py or umap-edges.py not found".to_string());
    }
    // Find python in venv or system
    let python = if path.join("brain-engine/.venv/bin/python3").exists() {
        path.join("brain-engine/.venv/bin/python3").to_string_lossy().to_string()
    } else {
        "python3".to_string()
    };
    // Run in background thread
    std::thread::spawn(move || {
        let _ = std::process::Command::new(&python)
            .arg(&umap_pos)
            .current_dir(&path)
            .output();
        let _ = std::process::Command::new(&python)
            .arg(&umap_edg)
            .current_dir(&path)
            .output();
    });
    Ok("Cosmos build started (UMAP positions + edges)".to_string())
}

#[tauri::command]
fn start_brain_engine(brain_path: String) -> Result<String, String> {
    let path = PathBuf::from(&brain_path);
    let script = path.join("brain-engine/start.sh");
    if !script.exists() {
        return Err("brain-engine/start.sh not found".to_string());
    }
    let mut child = std::process::Command::new("bash")
        .arg(&script)
        .current_dir(&path)
        .spawn()
        .map_err(|e| e.to_string())?;
    std::thread::spawn(move || { let _ = child.wait(); });
    Ok("Brain Engine starting (start.sh)".to_string())
}

#[tauri::command]
fn stop_brain_engine(brain_path: String) -> Result<String, String> {
    let path = PathBuf::from(&brain_path);
    let script = path.join("brain-engine/stop.sh");
    if script.exists() {
        let out = std::process::Command::new("bash")
            .arg(&script)
            .current_dir(&path)
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            return Ok("Brain Engine stopped".to_string());
        }
    }
    pkill("server.py", "Brain Engine")
}

#[tauri::command]
fn start_brain_api(brain_path: String) -> Result<String, String> {
    let path = PathBuf::from(&brain_path);
    let script_path = path.join("brain-engine/server.py");
    if !script_path.exists() {
        return Err("brain-engine/server.py not found".to_string());
    }
    let mut child = std::process::Command::new("python3")
        .arg(&script_path)
        .current_dir(&path)
        .spawn()
        .map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok("Brain API started (server.py :7700)".to_string())
}

#[tauri::command]
fn stop_brain_api() -> Result<String, String> {
    pkill_exact("server.py", "mcp_server.py", "Brain API")
}

#[tauri::command]
fn start_brain_mcp(brain_path: String) -> Result<String, String> {
    let path = PathBuf::from(&brain_path);
    let script_path = path.join("brain-engine/mcp_server.py");
    if !script_path.exists() {
        return Err("brain-engine/mcp_server.py not found".to_string());
    }
    let mut child = std::process::Command::new("python3")
        .arg(&script_path)
        .current_dir(&path)
        .spawn()
        .map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok("Brain MCP started (mcp_server.py :7701)".to_string())
}

#[tauri::command]
fn stop_brain_mcp() -> Result<String, String> {
    pkill("mcp_server.py", "Brain MCP")
}

#[tauri::command]
fn update_project(
    brain_path: String,
    slug: String,
    status: Option<String>,
    context_tier: Option<String>,
    deploy: Option<String>,
) -> Result<String, String> {
    let path = PathBuf::from(&brain_path).join(format!("projets/{}.md", slug));
    if !path.exists() {
        return Err(format!("Project '{}' not found", slug));
    }
    let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;

    let mut result = String::new();
    let mut in_fm = false;
    let mut past_fm = false;
    for line in content.lines() {
        if line.trim() == "---" && !past_fm {
            in_fm = !in_fm;
            result.push_str(line);
            result.push('\n');
            if !in_fm {
                past_fm = true;
            }
            continue;
        }
        if in_fm && !past_fm {
            if let Some(ref s) = status {
                if line.trim().starts_with("status:") {
                    result.push_str(&format!("status: {}\n", s));
                    continue;
                }
            }
            if let Some(ref t) = context_tier {
                if line.trim().starts_with("context_tier:") {
                    result.push_str(&format!("context_tier: {}\n", t));
                    continue;
                }
            }
            if let Some(ref d) = deploy {
                if line.trim().starts_with("deploy:") {
                    result.push_str(&format!("deploy: {}\n", d));
                    continue;
                }
            }
        }
        result.push_str(line);
        result.push('\n');
    }

    std::fs::write(&path, result).map_err(|e| e.to_string())?;
    Ok(format!("Project '{}' updated", slug))
}

// ==================== Internal helpers ====================

#[derive(serde::Serialize)]
pub struct SearchResult {
    pub file: String,
    pub matches: Vec<String>,
}

#[derive(serde::Serialize)]
pub struct BrainServices {
    pub engine_running: bool,
    pub engine_script: Option<String>,
    pub embedding_available: bool,
}

fn detect_services_legacy(brain_path: &std::path::Path) -> BrainServices {
    let engine_running = std::process::Command::new("pgrep")
        .args(["-f", "brain-engine"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    let engine_script = ["scripts/brain-engine.sh", "brain-engine/main.py"]
        .iter()
        .find(|s| brain_path.join(s).exists())
        .map(|s| s.to_string());

    let embedding_available = brain_path.join("scripts/embed.py").exists()
        || brain_path.join("brain-engine/embed.py").exists();

    BrainServices {
        engine_running,
        engine_script,
        embedding_available,
    }
}

fn pkill(pattern: &str, name: &str) -> Result<String, String> {
    let result = std::process::Command::new("pkill")
        .args(["-f", pattern])
        .output();
    match result {
        Ok(output) if output.status.success() => Ok(format!("{} stopped", name)),
        _ => Err(format!("Could not stop {}", name)),
    }
}

/// Kill processes matching `pattern` but NOT matching `exclude`
fn pkill_exact(pattern: &str, exclude: &str, name: &str) -> Result<String, String> {
    let output = std::process::Command::new("pgrep")
        .args(["-af", pattern])
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!("Could not stop {} (not running)", name));
    }
    let mut killed = false;
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if line.contains(exclude) {
            continue;
        }
        if let Some(pid_str) = line.split_whitespace().next() {
            if let Ok(pid) = pid_str.parse::<u32>() {
                let _ = std::process::Command::new("kill")
                    .arg(pid.to_string())
                    .output();
                killed = true;
            }
        }
    }
    if killed {
        Ok(format!("{} stopped", name))
    } else {
        Err(format!("Could not stop {} (no matching process)", name))
    }
}

// ==================== App entry ====================

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            mcp_handshake,
            mcp_call,
            detect_brain,
            get_app_version,
            get_brain_state,
            get_health,
            get_brain_services,
            get_services_v2,
            add_todo,
            add_intention,
            toggle_todo,
            edit_todo,
            brain_search,
            get_project_detail,
            list_projects,
            get_intention_detail,
            read_adr_content,
            get_agents,
            get_adrs,
            get_sessions,
            get_sessions_heatmap,
            get_overview,
            get_hub_extras,
            get_cosmos,
            get_wiki,
            read_wiki_page,
            read_brain_file,
            get_coach_data,
            update_intention,
            update_project,
            get_todos_detail,
            get_handoffs,
            get_focus_data,
            get_workspace,
            get_backlog,
            get_workflows,
            launch_workflow,
            check_alerts,
            load_settings,
            save_settings,
            setup_brain,
            setup_brain_progress,
            build_cosmos,
            start_brain_engine,
            stop_brain_engine,
            start_brain_api,
            stop_brain_api,
            start_brain_mcp,
            stop_brain_mcp,
            start_ollama,
            stop_ollama,
            start_embedding,
            stop_embedding,
            get_identity,
            get_docs,
            read_doc_page,
            get_tier,
            get_api_key,
            save_api_key,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
