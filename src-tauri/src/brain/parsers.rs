use std::collections::HashMap;
use std::fs;

/// Strip YAML frontmatter (--- ... ---) from markdown content, return body only.
pub fn strip_frontmatter(content: &str) -> String {
    let mut lines = Vec::new();
    let mut in_fm = false;
    let mut past_fm = false;
    for line in content.lines() {
        if line.trim() == "---" && !past_fm {
            in_fm = !in_fm;
            if !in_fm {
                past_fm = true;
            }
            continue;
        }
        if past_fm {
            lines.push(line);
        }
    }
    // No frontmatter found — return full content
    if !past_fm {
        return content.trim().to_string();
    }
    lines.join("\n").trim().to_string()
}

/// Extract a single field value from YAML frontmatter.
pub fn frontmatter_field(content: &str, field: &str) -> String {
    let prefix = format!("{}:", field);
    let mut in_fm = false;
    let mut past_fm = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "---" && !past_fm {
            in_fm = !in_fm;
            if !in_fm {
                past_fm = true;
            }
            continue;
        }
        if in_fm && trimmed.starts_with(&prefix) {
            return trimmed[prefix.len()..].trim().to_string();
        }
    }
    String::new()
}

/// Parse full YAML frontmatter into a HashMap of key→value (flat, top-level only).
#[allow(dead_code)]
pub fn parse_frontmatter(content: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut in_fm = false;
    let mut past_fm = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "---" && !past_fm {
            in_fm = !in_fm;
            if !in_fm {
                past_fm = true;
            }
            continue;
        }
        if in_fm {
            if let Some((key, val)) = trimmed.split_once(':') {
                map.insert(key.trim().to_string(), val.trim().to_string());
            }
        }
    }
    map
}

/// Parse a YAML inline list: `[a, b, c]` → Vec<String>.
pub fn parse_yaml_list(raw: &str) -> Vec<String> {
    let inner = raw.trim().trim_start_matches('[').trim_end_matches(']');
    inner
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Parse markdown table rows (skip header + separator), return columns per row.
/// Each row is a Vec of trimmed cell values.
#[allow(dead_code)]
pub fn parse_table_rows(content: &str, section_header: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut in_section = false;
    let mut past_header = false;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("## ") {
            in_section = trimmed
                .trim_start_matches("## ")
                .to_lowercase()
                .contains(&section_header.to_lowercase());
            past_header = false;
            continue;
        }
        if !in_section {
            continue;
        }
        if trimmed.starts_with('|') {
            if trimmed.contains("---") {
                past_header = true;
                continue;
            }
            if !past_header {
                // Header row — skip
                past_header = false;
                continue;
            }
            let cols: Vec<String> = trimmed
                .split('|')
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.trim().to_string())
                .collect();
            if !cols.is_empty() {
                rows.push(cols);
            }
        } else if past_header && !trimmed.is_empty() && !trimmed.starts_with('|') {
            // End of table
            break;
        }
    }
    rows
}

/// Format seconds into human-readable uptime (e.g. "2d5h", "3h12m", "45m").
pub fn format_uptime(secs: u64) -> String {
    let days = secs / 86400;
    let hours = (secs % 86400) / 3600;
    let mins = (secs % 3600) / 60;
    if days > 0 {
        format!("{}d{}h", days, hours)
    } else if hours > 0 {
        format!("{}h{}m", hours, mins)
    } else {
        format!("{}m", mins)
    }
}

/// Get process uptime from /proc/<pid>/stat on Linux.
pub fn get_process_uptime(pid: u32) -> Option<String> {
    let stat = fs::read_to_string(format!("/proc/{}/stat", pid)).ok()?;
    let fields: Vec<&str> = stat.split_whitespace().collect();
    let start_ticks = fields.get(21)?.parse::<u64>().ok()?;
    let uptime_secs_str = fs::read_to_string("/proc/uptime").ok()?;
    let system_uptime: f64 = uptime_secs_str.split_whitespace().next()?.parse().ok()?;
    let clock_ticks: u64 = 100; // sysconf(_SC_CLK_TCK) default on Linux
    let process_start_secs = start_ticks / clock_ticks;
    let process_uptime = system_uptime as u64 - process_start_secs;
    Some(format_uptime(process_uptime))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_frontmatter_basic() {
        let input = "---\nname: test\ntype: doc\n---\n\n# Hello\n\nWorld";
        let result = strip_frontmatter(input);
        assert_eq!(result, "# Hello\n\nWorld");
    }

    #[test]
    fn strip_frontmatter_no_frontmatter() {
        let input = "# No frontmatter\n\nJust content";
        let result = strip_frontmatter(input);
        assert_eq!(result, "# No frontmatter\n\nJust content");
    }

    #[test]
    fn strip_frontmatter_empty() {
        let result = strip_frontmatter("");
        assert_eq!(result, "");
    }

    #[test]
    fn frontmatter_field_extracts_value() {
        let input = "---\nname: synapse\ntype: projet\nstatus: prod\n---\nContent";
        assert_eq!(frontmatter_field(input, "name"), "synapse");
        assert_eq!(frontmatter_field(input, "status"), "prod");
    }

    #[test]
    fn frontmatter_field_missing_returns_empty() {
        let input = "---\nname: test\n---\nContent";
        assert_eq!(frontmatter_field(input, "missing"), "");
    }

    #[test]
    fn parse_yaml_list_basic() {
        assert_eq!(parse_yaml_list("[a, b, c]"), vec!["a", "b", "c"]);
    }

    #[test]
    fn parse_yaml_list_empty() {
        assert_eq!(parse_yaml_list("[]"), Vec::<String>::new());
    }

    #[test]
    fn parse_yaml_list_single() {
        assert_eq!(parse_yaml_list("[hello]"), vec!["hello"]);
    }

    #[test]
    fn format_uptime_minutes() {
        assert_eq!(format_uptime(300), "5m");
    }

    #[test]
    fn format_uptime_hours() {
        assert_eq!(format_uptime(7380), "2h3m");
    }

    #[test]
    fn format_uptime_days() {
        assert_eq!(format_uptime(90000), "1d1h");
    }

    #[test]
    fn parse_frontmatter_map() {
        let input = "---\nname: test\ntype: doc\nstatus: active\n---\nContent";
        let map = parse_frontmatter(input);
        assert_eq!(map.get("name").unwrap(), "test");
        assert_eq!(map.get("type").unwrap(), "doc");
        assert_eq!(map.get("status").unwrap(), "active");
        assert_eq!(map.len(), 3);
    }

    #[test]
    fn parse_table_rows_basic() {
        let input = "## Intentions\n\n| Name | Status |\n|------|--------|\n| brain | active |\n| synapse | done |\n\n## Other";
        let rows = parse_table_rows(input, "intentions");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], vec!["brain", "active"]);
        assert_eq!(rows[1], vec!["synapse", "done"]);
    }
}
