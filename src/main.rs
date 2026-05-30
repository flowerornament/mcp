//! mcp - LLM-friendly wrapper for mcpproxy

use anyhow::{bail, Context, Result};
use serde_json::Value;

const HELP: &str = r#"mcp - LLM-friendly wrapper for mcpproxy

Usage: mcp <server:tool> [json_args]
       mcp list <server>
       mcp servers"#;

const GO_MAP_PREFIX: &str = "[map[text:";
const GO_MAP_SUFFIX: &str = "type:text]]";

fn run_mcpproxy(args: &[&str]) -> Result<String> {
    duct::cmd("mcpproxy", args)
        .unchecked()
        .stderr_to_stdout()
        .read()
        .context("mcpproxy not found. Install: brew tap smart-mcp-proxy/mcpproxy && brew install mcpproxy")
}

// --- JSON response unwrapping ---

fn extract_json(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    (start <= end).then(|| &text[start..=end])
}

fn extract_text(data: &Value) -> Option<&str> {
    data.get("content")?
        .as_array()?
        .first()?
        .get("text")?
        .as_str()
        .filter(|s| !s.is_empty())
}

fn strip_go_map(text: &str) -> &str {
    text.strip_prefix(GO_MAP_PREFIX)
        .and_then(|t| t.trim_end().strip_suffix(GO_MAP_SUFFIX))
        .map(|t| t.trim())
        .unwrap_or(text)
}

fn unwrap_content(data: &Value) -> String {
    if let Value::String(s) = data {
        return s.clone();
    }

    let Some(text) = extract_text(data) else {
        return serde_json::to_string_pretty(data).unwrap_or_default();
    };

    match serde_json::from_str::<Value>(text) {
        Ok(inner) => unwrap_content(&inner),
        Err(_) => text.to_string(),
    }
}

fn parse_response(output: &str) -> String {
    let Some(json_str) = extract_json(output) else {
        return output.trim().to_string();
    };
    let Ok(data) = serde_json::from_str::<Value>(json_str) else {
        return json_str.to_string();
    };
    let Some(text) = extract_text(&data) else {
        return serde_json::to_string_pretty(&data).unwrap_or_default();
    };

    let cleaned = strip_go_map(text);

    match serde_json::from_str::<Value>(cleaned) {
        Ok(inner) => unwrap_content(&inner),
        Err(_) => cleaned.to_string(),
    }
}

// --- Commands ---

fn cmd_servers() -> Result<()> {
    let output = run_mcpproxy(&["upstream", "list"])?;

    for line in output.lines() {
        if line.starts_with('✅') || line.starts_with('❌') {
            // e.g. "✅ clay    tools: 20 Connected"
            let parts: Vec<_> = line.split_whitespace().collect();
            if let [_, name, _, count, status, ..] = parts.as_slice() {
                println!("{name} {count} {status}");
            }
        }
    }
    Ok(())
}

fn cmd_list(server: &str) -> Result<()> {
    if server.is_empty() {
        bail!("usage: mcp list <server>");
    }

    let output = run_mcpproxy(&["tools", "list", &format!("--server={server}")])?;

    // Tool lines start with a lowercase name; skip headers, timestamps, ANSI noise
    for line in output.lines() {
        if line.starts_with(|c: char| c.is_ascii_lowercase()) {
            println!("{line}");
        }
    }
    Ok(())
}

fn cmd_call(tool: &str, args: &str) -> Result<()> {
    let output = run_mcpproxy(&[
        "call",
        "tool-read",
        &format!("--tool-name={tool}"),
        &format!("--json_args={args}"),
        "-o",
        "json",
    ])?;
    println!("{}", parse_response(&output));
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();

    match args.get(1).map(String::as_str) {
        None => {
            println!("{HELP}");
            bail!("no command specified");
        }
        Some("-h" | "--help") => {
            println!("{HELP}");
            Ok(())
        }
        Some("servers") => cmd_servers(),
        Some("list") => cmd_list(args.get(2).map(String::as_str).unwrap_or("")),
        Some(tool) => cmd_call(tool, args.get(2).map(String::as_str).unwrap_or("{}")),
    }
}
