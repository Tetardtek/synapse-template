use serde::Serialize;
use std::path::Path;

use super::sqlite_query;

#[derive(Serialize, Clone)]
pub struct CosmosPoint {
    pub chunk_id: String,
    pub filepath: String,
    pub title: String,
    pub category: String,
    pub scope: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Serialize, Clone)]
pub struct CosmosEdge {
    pub source_id: String,
    pub target_id: String,
    pub similarity: f64,
}

#[derive(Serialize, Clone)]
pub struct CosmosData {
    pub points: Vec<CosmosPoint>,
    pub edges: Vec<CosmosEdge>,
}

pub fn get_cosmos_data(brain_path: &Path) -> CosmosData {
    CosmosData {
        points: get_cosmos_points(brain_path),
        edges: get_cosmos_edges(brain_path),
    }
}

pub fn get_cosmos_edges(brain_path: &Path) -> Vec<CosmosEdge> {
    sqlite_query(brain_path, "SELECT source_id, target_id, similarity FROM cosmos_edges")
        .iter()
        .filter_map(|v| {
            Some(CosmosEdge {
                source_id: v["source_id"].as_str()?.to_string(),
                target_id: v["target_id"].as_str()?.to_string(),
                similarity: v["similarity"].as_f64()
                    .or_else(|| v["similarity"].as_str().and_then(|s| s.parse().ok()))
                    .unwrap_or(0.0),
            })
        })
        .collect()
}

pub fn get_cosmos_points(brain_path: &Path) -> Vec<CosmosPoint> {
    sqlite_query(
        brain_path,
        "SELECT chunk_id, filepath, COALESCE(title,'') as title, scope, x, y, z FROM embeddings WHERE x IS NOT NULL",
    )
    .iter()
    .map(|v| {
        let filepath = v["filepath"].as_str().unwrap_or("").to_string();
        let category = filepath_to_category(&filepath);
        let parse_f64 = |k: &str| -> f64 {
            v[k].as_f64()
                .or_else(|| v[k].as_str().and_then(|s| s.parse().ok()))
                .unwrap_or(0.0)
        };
        CosmosPoint {
            chunk_id: v["chunk_id"].as_str().unwrap_or("").to_string(),
            filepath,
            title: v["title"].as_str().unwrap_or("").to_string(),
            category,
            scope: v["scope"].as_str().unwrap_or("").to_string(),
            x: parse_f64("x"),
            y: parse_f64("y"),
            z: parse_f64("z"),
        }
    })
    .collect()
}

fn filepath_to_category(filepath: &str) -> String {
    let kernel_files = [
        "KERNEL.md",
        "PATHS.md",
        "BRAIN-INDEX.md",
        "brain-compose.yml",
        "focus.md",
    ];
    if kernel_files.iter().any(|k| filepath == *k) {
        return "kernel".to_string();
    }

    if filepath.starts_with("agents/") {
        "agents".to_string()
    } else if filepath.starts_with("wiki/") {
        "wiki".to_string()
    } else if filepath.starts_with("projets/") {
        "projets".to_string()
    } else if filepath.starts_with("profil/decisions/") {
        "adr".to_string()
    } else if filepath.starts_with("profil/") {
        "profil".to_string()
    } else if filepath.starts_with("intentions/") {
        "intentions".to_string()
    } else if filepath.starts_with("todo/") {
        "todo".to_string()
    } else if filepath.starts_with("contexts/") {
        "contexts".to_string()
    } else if filepath.starts_with("workspace/") {
        "workspace".to_string()
    } else if filepath.starts_with("toolkit/") {
        "toolkit".to_string()
    } else {
        "other".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_kernel_files() {
        assert_eq!(filepath_to_category("KERNEL.md"), "kernel");
        assert_eq!(filepath_to_category("PATHS.md"), "kernel");
        assert_eq!(filepath_to_category("brain-compose.yml"), "kernel");
        assert_eq!(filepath_to_category("focus.md"), "kernel");
    }

    #[test]
    fn category_directories() {
        assert_eq!(filepath_to_category("agents/coach.md"), "agents");
        assert_eq!(filepath_to_category("wiki/concepts.md"), "wiki");
        assert_eq!(filepath_to_category("projets/synapse.md"), "projets");
        assert_eq!(filepath_to_category("intentions/synapse-dashboard.yml"), "intentions");
        assert_eq!(filepath_to_category("todo/synapse.md"), "todo");
        assert_eq!(filepath_to_category("contexts/session-work.yml"), "contexts");
        assert_eq!(filepath_to_category("workspace/backlog/synapse/vision.md"), "workspace");
        assert_eq!(filepath_to_category("toolkit/brain/byoks.md"), "toolkit");
    }

    #[test]
    fn category_adr_vs_profil() {
        assert_eq!(filepath_to_category("profil/decisions/001-test.md"), "adr");
        assert_eq!(filepath_to_category("profil/collaboration.md"), "profil");
    }

    #[test]
    fn category_unknown() {
        assert_eq!(filepath_to_category("random/file.md"), "other");
        assert_eq!(filepath_to_category("README.md"), "other");
    }
}
