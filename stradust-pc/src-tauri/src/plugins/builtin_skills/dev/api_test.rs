// API 测试技能 — 使用 async reqwest 客户端跨平台发送 HTTP 请求

use async_trait::async_trait;
use base64::Engine;
use std::time::{Duration, Instant};

use crate::models::chat::ToolDefinition;
use crate::plugins::plugin_trait::{PluginContext, PluginResult, ToolPlugin};

pub struct ApiTestPlugin { enabled: bool }

impl ApiTestPlugin {
    pub fn new() -> Self { ApiTestPlugin { enabled: true } }
}

#[async_trait]
impl ToolPlugin for ApiTestPlugin {
    fn name(&self) -> &str { "api_test" }
    fn description(&self) -> &str { "HTTP API测试与调试：发送请求、查看响应、自动格式化JSON/XML" }

    fn get_definition(&self) -> ToolDefinition {
        ToolDefinition {
            r#type: "function".to_string(),
            function: crate::models::chat::ToolFunction {
                name: "api_test".to_string(),
                description: "发送HTTP请求测试API接口，支持GET/POST/PUT/DELETE/PATCH等方法，可自定义Header和Body".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "url": {
                            "type": "string",
                            "description": "API 请求地址"
                        },
                        "method": {
                            "type": "string",
                            "enum": ["GET", "POST", "PUT", "DELETE", "PATCH", "HEAD", "OPTIONS"],
                            "description": "HTTP 方法（默认 GET）"
                        },
                        "headers": {
                            "type": "object",
                            "description": "请求头键值对（可选）"
                        },
                        "body": {
                            "type": "string",
                            "description": "请求体内容（JSON 或原始文本，可选）"
                        },
                        "timeout": {
                            "type": "integer",
                            "description": "超时毫秒数（默认 10000）"
                        },
                        "auth_type": {
                            "type": "string",
                            "enum": ["none", "bearer", "basic", "api_key"],
                            "description": "认证方式（默认 none）"
                        },
                        "auth_token": {
                            "type": "string",
                            "description": "认证令牌（与 auth_type 配合使用）"
                        }
                    },
                    "required": ["url"]
                }),
            },
        }
    }

    async fn execute(&self, arguments: &serde_json::Value, _context: &PluginContext) -> PluginResult {
        let url = arguments["url"].as_str().unwrap_or("");
        let method = arguments["method"].as_str().unwrap_or("GET").to_uppercase();
        let body = arguments["body"].as_str().unwrap_or("");
        let timeout = arguments["timeout"].as_i64().unwrap_or(10000);
        let auth_type = arguments["auth_type"].as_str().unwrap_or("none");
        let auth_token = arguments["auth_token"].as_str().unwrap_or("");

        tracing::info!("[api_test] {} {} timeout={}ms", method, url, timeout);

        // 参数校验
        if url.is_empty() {
            return PluginResult::err("URL 不能为空。请提供有效的 API 地址。");
        }

        // URL 基本格式校验
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return PluginResult::err(format!(
                "无效的 URL 格式: '{}'\nURL 必须以 http:// 或 https:// 开头。",
                url
            ));
        }

        // 使用 reqwest 客户端跨平台执行请求
        let req_method = match reqwest::Method::from_bytes(method.as_bytes()) {
            Ok(m) => m,
            Err(_) => return PluginResult::err(format!("不支持的 HTTP 方法: {}", method)),
        };

        let timeout_ms = timeout.clamp(500, 120_000) as u64;
        let client = match reqwest::Client::builder()
            .timeout(Duration::from_millis(timeout_ms))
            .build()
        {
            Ok(c) => c,
            Err(e) => return PluginResult::err(format!("初始化 HTTP 客户端失败: {}", e)),
        };

        let mut req_builder = client.request(req_method, url);

        // 认证头
        match auth_type {
            "bearer" => {
                if auth_token.is_empty() {
                    return PluginResult::err("bearer 认证需要提供 auth_token 参数。");
                }
                req_builder = req_builder.bearer_auth(auth_token);
            }
            "basic" => {
                if auth_token.is_empty() {
                    return PluginResult::err("basic 认证需要提供 auth_token 参数（格式: username:password）。");
                }
                let encoded = if auth_token.contains(':') {
                    base64::engine::general_purpose::STANDARD.encode(auth_token.as_bytes())
                } else {
                    auth_token.to_string()
                };
                req_builder = req_builder.header("Authorization", format!("Basic {}", encoded));
            }
            "api_key" => {
                if auth_token.is_empty() {
                    return PluginResult::err("api_key 认证需要提供 auth_token 参数。");
                }
                req_builder = req_builder.header("Authorization", auth_token);
            }
            _ => {}
        }

        // 自定义请求头
        if let Some(headers) = arguments["headers"].as_object() {
            for (key, value) in headers {
                if let Some(val_str) = value.as_str() {
                    req_builder = req_builder.header(key, val_str);
                }
            }
        }

        // 请求体（仅对非 GET/HEAD 方法）
        if !body.is_empty() && method != "GET" && method != "HEAD" {
            let trimmed = body.trim_start();
            if trimmed.starts_with('{') || trimmed.starts_with('[') {
                req_builder = req_builder.header("Content-Type", "application/json; charset=utf-8");
            }
            req_builder = req_builder.body(body.to_string());
        }

        let start = Instant::now();
        let resp_result = req_builder.send().await;
        let duration_ms = start.elapsed().as_millis() as i64;

        match resp_result {
            Ok(resp) => {
                let status_code = resp.status().as_u16() as i64;
                let ok = resp.status().is_success();
                let resp_body = resp.text().await.unwrap_or_default();

                if ok {
                    let content = format!(
                        "✅ API 请求完成 [耗时: {}ms]\n方法: {}\nURL: {}\n状态码: {}\n\n--- 响应体 ---\n{}",
                        duration_ms,
                        method,
                        url,
                        status_code,
                        format_json_response(&resp_body),
                    );
                    PluginResult::ok_with_data(content, serde_json::json!({
                        "status": "success",
                        "method": method,
                        "url": url,
                        "status_code": status_code,
                        "duration_ms": duration_ms,
                        "body": resp_body,
                    }))
                } else {
                    let content = format!(
                        "❌ API 请求返回错误状态码 {} [耗时: {}ms]\n方法: {}\nURL: {}\n\n--- 响应体 ---\n{}",
                        status_code,
                        duration_ms,
                        method,
                        url,
                        format_json_response(&resp_body),
                    );
                    PluginResult::ok_with_data(content, serde_json::json!({
                        "status": "failed",
                        "method": method,
                        "url": url,
                        "status_code": status_code,
                        "duration_ms": duration_ms,
                        "body": resp_body,
                    }))
                }
            }
            Err(e) => {
                tracing::error!("[api_test] 请求失败: {}", e);
                let content = format!(
                    "❌ API 请求失败 [耗时: {}ms]\n方法: {}\nURL: {}\n\n--- 错误信息 ---\n{}",
                    duration_ms, method, url, e
                );
                PluginResult::ok_with_data(content, serde_json::json!({
                    "status": "failed",
                    "method": method,
                    "url": url,
                    "error": e.to_string(),
                    "duration_ms": duration_ms,
                }))
            }
        }
    }

    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, enabled: bool) { self.enabled = enabled; }
}

/// 尝试美化格式化 JSON 响应，如果失败则原样返回
fn format_json_response(body: &str) -> String {
    // 如果已经是格式化的 JSON（包含换行），直接返回
    if body.contains('\n') {
        return body.to_string();
    }
    // 尝试解析并美化
    match serde_json::from_str::<serde_json::Value>(body) {
        Ok(v) => serde_json::to_string_pretty(&v).unwrap_or_else(|_| body.to_string()),
        Err(_) => body.to_string(),
    }
}
