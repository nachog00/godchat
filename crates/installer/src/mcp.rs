use std::fs;

use serde_json::{Map, Value, json};

use crate::backup;
use crate::paths::Paths;
use crate::Step;

const SERVER_KEY: &str = "godchat";

fn server_entry() -> Value {
    json!({
        "command": "godchat",
        "args": ["mcp"]
    })
}

pub fn install(paths: &Paths) -> Result<Vec<Step>, crate::Error> {
    let path = paths.mcp_json();
    let mut root = read_or_init(&path)?;

    let servers = mcp_servers_mut(&mut root)?;

    if servers.contains_key(SERVER_KEY) {
        return Ok(vec![Step::AlreadyExists(path.display().to_string())]);
    }

    let mut steps = Vec::new();
    steps.extend(backup::create(&path)?);

    servers.insert(SERVER_KEY.to_string(), server_entry());
    write_json(&path, &root)?;
    steps.push(Step::Modified(path.display().to_string()));
    Ok(steps)
}

pub fn uninstall(paths: &Paths) -> Result<Vec<Step>, crate::Error> {
    let path = paths.mcp_json();

    if !path.exists() {
        return Ok(vec![Step::NotPresent(path.display().to_string())]);
    }

    let mut root = read_or_init(&path)?;
    let servers = mcp_servers_mut(&mut root)?;

    if servers.remove(SERVER_KEY).is_none() {
        return Ok(vec![Step::NotPresent(SERVER_KEY.to_string())]);
    }

    let mut steps = Vec::new();
    steps.extend(backup::create(&path)?);

    write_json(&path, &root)?;
    steps.push(Step::Removed(path.display().to_string()));
    Ok(steps)
}

fn read_or_init(path: &std::path::Path) -> Result<Value, crate::Error> {
    if !path.exists() {
        return Ok(json!({ "mcpServers": {} }));
    }
    let content = fs::read_to_string(path)?;
    serde_json::from_str(&content).map_err(|e| crate::Error::InvalidJson {
        path: path.display().to_string(),
        source: e,
    })
}

fn mcp_servers_mut(root: &mut Value) -> Result<&mut Map<String, Value>, crate::Error> {
    root.get_mut("mcpServers")
        .and_then(Value::as_object_mut)
        .ok_or(crate::Error::MalformedMcpJson)
}

fn write_json(path: &std::path::Path, value: &Value) -> Result<(), crate::Error> {
    let content = serde_json::to_string_pretty(value)?;
    fs::write(path, format!("{content}\n"))?;
    Ok(())
}
