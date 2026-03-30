use serde::Serialize;
use std::path::Path;

use super::parsers::{format_uptime, get_process_uptime};

#[derive(Serialize, Clone)]
pub struct ServiceInfo {
    pub name: String,
    pub status: String, // "running" | "stopped" | "unavailable" | "ready"
    pub pid: Option<u32>,
    pub uptime: Option<String>,
    pub can_start: bool,
    pub can_stop: bool,
    pub cron: Option<String>,
    pub managed_by: Option<String>, // "systemd" | null — indicates external service manager
}

pub fn detect_services_v2(brain_path: &Path) -> Vec<ServiceInfo> {
    let crons = read_crontab();
    let mut services = vec![
        detect_brain_engine(brain_path),
        detect_brain_mcp(brain_path),
        detect_ollama(),
        detect_embedding(brain_path),
        detect_cosmos(brain_path),
    ];

    for svc in &mut services {
        svc.cron = match svc.name.as_str() {
            "Brain Engine" | "Brain API" | "Brain MCP" => find_cron(&crons, "brain-engine"),
            "Embedding" => find_cron(&crons, "embed.py"),
            _ => None,
        };
    }

    services
}

// --- Internal detectors ---

fn read_crontab() -> Vec<String> {
    std::process::Command::new("crontab")
        .arg("-l")
        .output()
        .ok()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
                .map(|l| l.to_string())
                .collect()
        })
        .unwrap_or_default()
}

fn find_cron(crons: &[String], keyword: &str) -> Option<String> {
    crons
        .iter()
        .find(|line| line.contains(keyword))
        .and_then(|line| parse_cron_schedule(line))
}

fn parse_cron_schedule(line: &str) -> Option<String> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 5 {
        return None;
    }
    let (min, hour) = (parts[0], parts[1]);

    if hour.starts_with("*/") {
        let h = hour.trim_start_matches("*/");
        return Some(format!("every {}h", h));
    }
    if min.starts_with("*/") {
        let m = min.trim_start_matches("*/");
        return Some(format!("every {}m", m));
    }
    if hour != "*" && min != "*" {
        return Some(format!("daily {}:{}", hour, min));
    }

    Some("scheduled".to_string())
}

fn detect_brain_engine(brain_path: &Path) -> ServiceInfo {
    let has_script = brain_path.join("brain-engine/start.sh").exists();
    let pidfile = brain_path.join(".brain-engine.pid");

    if let Ok(pid_str) = std::fs::read_to_string(&pidfile) {
        if let Ok(pid) = pid_str.trim().parse::<u32>() {
            let alive = std::process::Command::new("kill")
                .args(["-0", &pid.to_string()])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
            if alive {
                let uptime = get_process_uptime(pid);
                return ServiceInfo {
                    name: "Brain Engine".to_string(),
                    status: "running".to_string(),
                    pid: Some(pid),
                    uptime,
                    can_start: false,
                    can_stop: true,
                    cron: None,
                    managed_by: None,
                };
            }
        }
    }

    ServiceInfo {
        name: "Brain Engine".to_string(),
        status: if has_script { "stopped" } else { "unavailable" }.to_string(),
        pid: None,
        uptime: None,
        can_start: has_script,
        can_stop: false,
        cron: None,
        managed_by: None,
    }
}

fn detect_brain_api(brain_path: &Path) -> ServiceInfo {
    let has_script = brain_path.join("brain-engine/server.py").exists();

    if let Some((pid, uptime)) = check_pgrep_exact("server.py", "mcp_server.py") {
        return ServiceInfo {
            name: "Brain API".to_string(),
            status: "running".to_string(),
            pid: Some(pid),
            uptime,
            can_start: false,
            can_stop: true,
            cron: None,
            managed_by: None,
        };
    }

    ServiceInfo {
        name: "Brain API".to_string(),
        status: if has_script { "stopped" } else { "unavailable" }.to_string(),
        pid: None,
        uptime: None,
        can_start: has_script,
        can_stop: false,
        cron: None,
        managed_by: None,
    }
}

fn detect_brain_mcp(brain_path: &Path) -> ServiceInfo {
    let has_script = brain_path.join("brain-engine/mcp_server.py").exists();

    if let Some((pid, uptime)) = check_pgrep("mcp_server.py") {
        return ServiceInfo {
            name: "Brain MCP".to_string(),
            status: "running".to_string(),
            pid: Some(pid),
            uptime,
            can_start: false,
            can_stop: true,
            cron: None,
            managed_by: None,
        };
    }

    ServiceInfo {
        name: "Brain MCP".to_string(),
        status: if has_script { "stopped" } else { "unavailable" }.to_string(),
        pid: None,
        uptime: None,
        can_start: has_script,
        can_stop: false,
        cron: None,
        managed_by: None,
    }
}

fn detect_ollama() -> ServiceInfo {
    let has_binary = std::process::Command::new("which")
        .arg("ollama")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if !has_binary {
        return ServiceInfo {
            name: "Ollama".to_string(),
            status: "unavailable".to_string(),
            pid: None,
            uptime: None,
            can_start: false,
            can_stop: false,
            cron: None,
            managed_by: None,
        };
    }

    let is_systemd = check_systemd_active("ollama");

    // Check HTTP endpoint
    let http_ok = std::process::Command::new("curl")
        .args([
            "-s",
            "-o",
            "/dev/null",
            "-w",
            "%{http_code}",
            "--connect-timeout",
            "2",
            "http://localhost:11434/api/tags",
        ])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "200")
        .unwrap_or(false);

    let managed_by = if is_systemd { Some("systemd".to_string()) } else { None };

    if http_ok {
        let (pid, uptime) = check_pgrep("ollama serve")
            .map(|(p, u)| (Some(p), u))
            .unwrap_or((None, None));
        return ServiceInfo {
            name: "Ollama".to_string(),
            status: "running".to_string(),
            pid,
            uptime,
            can_start: false,
            can_stop: !is_systemd,
            cron: None,
            managed_by,
        };
    }

    ServiceInfo {
        name: "Ollama".to_string(),
        status: "stopped".to_string(),
        pid: None,
        uptime: None,
        can_start: !is_systemd,
        can_stop: false,
        cron: None,
        managed_by,
    }
}

fn detect_embedding(brain_path: &Path) -> ServiceInfo {
    let embed_script = brain_path.join("brain-engine/embed.py");
    if !embed_script.exists() {
        return ServiceInfo {
            name: "Embedding".to_string(),
            status: "unavailable".to_string(),
            pid: None,
            uptime: None,
            can_start: false,
            can_stop: false,
            cron: None,
            managed_by: None,
        };
    }

    if let Some((pid, _)) = check_pgrep("embed.py") {
        return ServiceInfo {
            name: "Embedding".to_string(),
            status: "running".to_string(),
            pid: Some(pid),
            uptime: None,
            can_start: false,
            can_stop: true,
            cron: None,
            managed_by: None,
        };
    }

    // Get last embed info from brain.db (SQLite)
    let rows = super::sqlite_query(
        brain_path,
        "SELECT COUNT(*) as total, SUM(CASE WHEN indexed=1 THEN 1 ELSE 0 END) as indexed, MAX(updated_at) as last_update FROM embeddings",
    );
    let uptime = rows.first().and_then(|row| {
        let total = row["total"].as_i64().unwrap_or(0);
        let indexed = row["indexed"].as_i64().unwrap_or(0);
        let date = row["last_update"].as_str().unwrap_or("?");
        let short_date = if date.len() >= 10 { &date[..10] } else { date };
        if total > 0 {
            if indexed == 0 {
                Some(format!("{} chunks · 0 vectorized — Ollama required", total))
            } else if indexed < total {
                Some(format!("{}/{} vectorized · {}", indexed, total, short_date))
            } else {
                Some(format!("{} chunks · {}", total, short_date))
            }
        } else {
            None
        }
    });

    ServiceInfo {
        name: "Embedding".to_string(),
        status: "stopped".to_string(),
        pid: None,
        uptime,
        can_start: true,
        can_stop: false,
        cron: None,
        managed_by: None,
    }
}

fn detect_cosmos(brain_path: &Path) -> ServiceInfo {
    let has_scripts = brain_path.join("brain-engine/umap-positions.py").exists()
        && brain_path.join("brain-engine/umap-edges.py").exists();

    if !has_scripts {
        return ServiceInfo {
            name: "Cosmos".to_string(),
            status: "unavailable".to_string(),
            pid: None,
            uptime: None,
            can_start: false,
            can_stop: false,
            cron: None,
            managed_by: None,
        };
    }

    // Check if positions exist in brain.db
    let rows = super::sqlite_query(
        brain_path,
        "SELECT COUNT(*) as cnt FROM embeddings WHERE x IS NOT NULL",
    );
    let positioned = rows.first()
        .and_then(|r| r["cnt"].as_i64())
        .unwrap_or(0);

    let uptime = if positioned > 0 {
        Some(format!("{} points", positioned))
    } else {
        Some("not computed".to_string())
    };

    ServiceInfo {
        name: "Cosmos".to_string(),
        status: if positioned > 0 { "ready" } else { "stopped" }.to_string(),
        pid: None,
        uptime,
        can_start: positioned == 0,
        can_stop: false,
        cron: None,
        managed_by: None,
    }
}

// --- Shared helpers ---

/// Check if a systemd service is active (loaded + running or enabled)
fn check_systemd_active(service: &str) -> bool {
    std::process::Command::new("systemctl")
        .args(["is-active", service])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn check_pm2(name: &str) -> Option<(String, Option<u32>, Option<String>)> {
    let output = std::process::Command::new("pm2")
        .args(["jlist"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let procs: Vec<serde_json::Value> = serde_json::from_str(&stdout).ok()?;
    let p = procs
        .iter()
        .find(|p| p["name"].as_str().unwrap_or("").contains(name))?;

    let status = p["pm2_env"]["status"]
        .as_str()
        .unwrap_or("stopped")
        .to_string();
    let pid = p["pid"].as_u64().map(|v| v as u32);
    let uptime = p["pm2_env"]["pm_uptime"].as_u64().map(|ms| {
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let secs = now_ms.saturating_sub(ms) / 1000;
        format_uptime(secs)
    });
    Some((status, pid, uptime))
}

/// pgrep for `pattern` but exclude lines matching `exclude`
fn check_pgrep_exact(pattern: &str, exclude: &str) -> Option<(u32, Option<String>)> {
    let output = std::process::Command::new("pgrep")
        .args(["-af", pattern])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let pid = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|l| !l.contains(exclude))
        .next()
        .and_then(|l| l.split_whitespace().next())
        .and_then(|s| s.trim().parse::<u32>().ok())?;
    let uptime = get_process_uptime(pid);
    Some((pid, uptime))
}

fn check_pgrep(pattern: &str) -> Option<(u32, Option<String>)> {
    let output = std::process::Command::new("pgrep")
        .args(["-f", pattern])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let pid = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .and_then(|l| l.trim().parse::<u32>().ok())?;
    let uptime = get_process_uptime(pid);
    Some((pid, uptime))
}
