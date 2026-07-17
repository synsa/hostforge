use std::collections::HashMap;
use std::path::Path;

use crate::AppError;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct HostEntry {
    pub ip: String,
    pub hostnames: Vec<String>,
    pub comment: Option<String>,
    pub raw_line: String,
}

#[derive(Debug, Clone)]
pub struct ParsedHosts {
    pub system_entries: Vec<HostEntry>,
    #[allow(dead_code)]
    pub enabled_block_names: Vec<String>,
}

pub fn parse_hosts_file(path: &Path) -> Result<ParsedHosts, AppError> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| AppError::Io(format!("Failed to read hosts file: {e}")))?;
    parse_hosts_content(&content)
}

pub fn parse_hosts_content(content: &str) -> Result<ParsedHosts, AppError> {
    let mut system_entries: Vec<HostEntry> = Vec::new();
    let mut enabled_block_names: Vec<String> = Vec::new();

    let mut in_hostforge_block = false;
    let mut current_block_name: Option<String> = None;
    let mut block_entries: HashMap<String, Vec<HostEntry>> = HashMap::new();

    for raw_line in content.lines() {
        let trimmed = raw_line.trim();

        if let Some(rest) = trimmed.strip_prefix("# HostForge: BEGIN ") {
            let block_name = rest
                .split(" [id:")
                .next()
                .unwrap_or(rest)
                .trim()
                .to_string();
            in_hostforge_block = true;
            current_block_name = Some(block_name.clone());
            block_entries.entry(block_name).or_default();
            continue;
        }

        if trimmed.starts_with("# HostForge: END ") {
            if let Some(name) = current_block_name.take() {
                enabled_block_names.push(name);
            }
            in_hostforge_block = false;
            continue;
        }

        if in_hostforge_block {
            if let Some(name) = &current_block_name {
                let entry = parse_line(raw_line);
                block_entries.entry(name.clone()).or_default().push(entry);
            }
            continue;
        }

        system_entries.push(parse_line(raw_line));
    }

    Ok(ParsedHosts {
        system_entries,
        enabled_block_names,
    })
}

fn parse_line(raw_line: &str) -> HostEntry {
    let trimmed = raw_line.trim();

    if trimmed.is_empty() || trimmed.starts_with('#') {
        return HostEntry {
            ip: String::new(),
            hostnames: Vec::new(),
            comment: if trimmed.starts_with('#') {
                Some(trimmed[1..].trim().to_string())
            } else {
                None
            },
            raw_line: raw_line.to_string(),
        };
    }

    let (code_part, comment) = if let Some(idx) = trimmed.find('#') {
        (
            trimmed[..idx].trim(),
            Some(trimmed[idx + 1..].trim().to_string()),
        )
    } else {
        (trimmed, None)
    };

    let mut parts = code_part.split_whitespace();
    let ip = parts.next().unwrap_or("").to_string();
    let hostnames: Vec<String> = parts.map(|s| s.to_string()).collect();

    HostEntry {
        ip,
        hostnames,
        comment,
        raw_line: raw_line.to_string(),
    }
}
