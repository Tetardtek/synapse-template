use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub struct McpClient {
    endpoint: String,
    http: Client,
}

#[derive(Serialize)]
struct JsonRpcRequest {
    jsonrpc: &'static str,
    id: u64,
    method: String,
    params: Value,
}

#[derive(Deserialize)]
struct JsonRpcResponse {
    #[allow(dead_code)]
    jsonrpc: String,
    #[allow(dead_code)]
    id: Option<u64>,
    result: Option<Value>,
    error: Option<JsonRpcError>,
}

#[derive(Deserialize)]
struct JsonRpcError {
    #[allow(dead_code)]
    code: i64,
    message: String,
}

impl McpClient {
    pub fn new(endpoint: &str) -> Self {
        Self {
            endpoint: endpoint.trim_end_matches('/').to_string(),
            http: Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .unwrap(),
        }
    }

    pub async fn handshake(&self) -> Result<String, String> {
        let request = JsonRpcRequest {
            jsonrpc: "2.0",
            id: 1,
            method: "initialize".to_string(),
            params: serde_json::json!({
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": {
                    "name": "Synapse",
                    "version": "0.1.0"
                }
            }),
        };

        let response = self
            .http
            .post(&self.endpoint)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("Connection failed: {}", e))?;

        let status = response.status();
        if !status.is_success() {
            return Err(format!("Server returned {}", status));
        }

        let body: JsonRpcResponse = response
            .json()
            .await
            .map_err(|e| format!("Invalid response: {}", e))?;

        if let Some(err) = body.error {
            return Err(format!("MCP error: {}", err.message));
        }

        match body.result {
            Some(result) => Ok(serde_json::to_string_pretty(&result)
                .unwrap_or_else(|_| "connected".to_string())),
            None => Ok("connected".to_string()),
        }
    }

    pub async fn call_tool(&self, tool_name: &str, arguments: Value) -> Result<String, String> {
        let request = JsonRpcRequest {
            jsonrpc: "2.0",
            id: 2,
            method: "tools/call".to_string(),
            params: serde_json::json!({
                "name": tool_name,
                "arguments": arguments
            }),
        };

        let response = self
            .http
            .post(&self.endpoint)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("MCP call failed: {}", e))?;

        let status = response.status();
        if !status.is_success() {
            return Err(format!("Server returned {}", status));
        }

        let body: JsonRpcResponse = response
            .json()
            .await
            .map_err(|e| format!("Invalid response: {}", e))?;

        if let Some(err) = body.error {
            return Err(format!("Tool error: {}", err.message));
        }

        match body.result {
            Some(result) => {
                // MCP tool results have a "content" array — extract text
                if let Some(content) = result.get("content") {
                    if let Some(arr) = content.as_array() {
                        let texts: Vec<String> = arr
                            .iter()
                            .filter_map(|c| c.get("text").and_then(|t| t.as_str()))
                            .map(|s| s.to_string())
                            .collect();
                        return Ok(texts.join("\n"));
                    }
                }
                Ok(serde_json::to_string_pretty(&result)
                    .unwrap_or_else(|_| "no data".to_string()))
            }
            None => Ok("no data".to_string()),
        }
    }
}
