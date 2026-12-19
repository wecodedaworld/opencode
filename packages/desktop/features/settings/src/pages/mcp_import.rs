//! Turns what people paste or type into MCP server configs for `PATCH /api/experimental/config`
//! (`mcp.servers.<name>`): a command line or URL from the Add server form, or a JSON snippet in
//! any of the common shapes READMEs print (Claude/Cursor `mcpServers`, VS Code `servers`,
//! OpenCode `mcp.servers` or a bare `{ name: server }` map).

use serde_json::{Map, Value, json};

/// One server ready to save: its name and its OpenCode config.
pub type Entry = (String, Value);

/// A local server started by `command_line`, with `KEY=value` lines as its environment.
pub fn from_command(name: &str, command_line: &str, env: &str) -> Result<Entry, String> {
    let argv = split_command(command_line)?;
    if argv.is_empty() {
        return Err("Enter the command that starts the server.".into());
    }
    let name = resolve_name(name, || name_from_command(&argv))?;
    let mut server = json!({ "type": "local", "command": argv });
    let environment = pairs(env, '=')?;
    if !environment.is_empty() {
        server["environment"] = Value::Object(environment);
    }
    Ok((name, server))
}

/// A remote server at `url`, with `Key: value` lines as its headers.
pub fn from_url(name: &str, url: &str, headers: &str) -> Result<Entry, String> {
    let url = url.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Enter a URL that starts with https:// or http://.".into());
    }
    let name = resolve_name(name, || name_from_url(url))?;
    let mut server = json!({ "type": "remote", "url": url });
    let headers = pairs(headers, ':')?;
    if !headers.is_empty() {
        server["headers"] = Value::Object(headers);
    }
    Ok((name, server))
}

/// Every server in a pasted JSON snippet. A snippet holding a single server takes `name`.
pub fn from_json(name: &str, pasted: &str) -> Result<Vec<Entry>, String> {
    let root: Value = serde_json::from_str(pasted.trim())
        .map_err(|e| format!("That JSON has a mistake on line {}, near character {}. Check for a missing bracket, quote or comma.", e.line(), e.column()))?;
    let Value::Object(root) = root else {
        return Err("Paste a JSON object, like the one in the server's README.".into());
    };
    if is_server(&root) {
        let name = resolve_name(name, || guess_name(&root))?;
        return Ok(vec![(name.clone(), convert(&name, &root)?)]);
    }
    let map = servers_map(&root).ok_or("No MCP servers found in that JSON.")?;
    let entries = map
        .iter()
        .map(|(key, server)| {
            let Value::Object(server) = server else { return Err(format!("\"{key}\" isn't a server object.")) };
            let name = valid_name(key)?;
            Ok((name.clone(), convert(&name, server)?))
        })
        .collect::<Result<Vec<_>, String>>()?;
    if entries.is_empty() {
        return Err("No MCP servers found in that JSON.".into());
    }
    Ok(entries)
}

/// The server map inside a snippet's usual wrappers, or the snippet itself when every value is
/// a server.
fn servers_map(root: &Map<String, Value>) -> Option<&Map<String, Value>> {
    for key in ["mcpServers", "servers", "mcp_servers"] {
        if let Some(Value::Object(map)) = root.get(key) {
            return Some(map);
        }
    }
    if let Some(Value::Object(mcp)) = root.get("mcp") {
        if let Some(Value::Object(map)) = mcp.get("servers") {
            return Some(map);
        }
        return Some(mcp);
    }
    root.values().all(|v| v.as_object().is_some_and(is_server)).then_some(root)
}

fn is_server(v: &Map<String, Value>) -> bool {
    ["command", "url", "serverUrl", "httpUrl"].iter().any(|k| v.contains_key(*k))
}

/// One server in the shape OpenCode's config takes.
fn convert(name: &str, v: &Map<String, Value>) -> Result<Value, String> {
    let disabled = v.get("disabled").and_then(Value::as_bool).filter(|d| *d);
    let mut server = if let Some(url) = ["url", "serverUrl", "httpUrl"].iter().find_map(|k| v.get(*k).and_then(Value::as_str)) {
        let mut s = json!({ "type": "remote", "url": url });
        if let Some(Value::Object(h)) = v.get("headers") {
            s["headers"] = Value::Object(strings(h));
        }
        s
    } else {
        let mut argv = match v.get("command") {
            Some(Value::String(c)) => split_command(c)?,
            Some(Value::Array(parts)) => parts.iter().filter_map(Value::as_str).map(str::to_owned).collect(),
            _ => return Err(format!("\"{name}\" has no command or url.")),
        };
        if let Some(Value::Array(args)) = v.get("args") {
            argv.extend(args.iter().map(|a| a.as_str().map_or_else(|| a.to_string(), str::to_owned)));
        }
        if argv.is_empty() {
            return Err(format!("\"{name}\" has an empty command."));
        }
        let mut s = json!({ "type": "local", "command": argv });
        if let Some(Value::Object(env)) = v.get("env").or_else(|| v.get("environment")) {
            s["environment"] = Value::Object(strings(env));
        }
        if let Some(cwd) = v.get("cwd").and_then(Value::as_str) {
            s["cwd"] = json!(cwd);
        }
        s
    };
    if disabled.is_some() {
        server["disabled"] = json!(true);
    }
    Ok(server)
}

fn strings(map: &Map<String, Value>) -> Map<String, Value> {
    map.iter()
        .map(|(k, v)| (k.clone(), Value::String(v.as_str().map_or_else(|| v.to_string(), str::to_owned))))
        .collect()
}

/// `KEY=value` (or `Key: value`) lines; blank lines are skipped.
fn pairs(text: &str, sep: char) -> Result<Map<String, Value>, String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (k, v) = line
                .split_once(sep)
                .or_else(|| line.split_once('='))
                .ok_or_else(|| format!("\"{line}\" needs a {sep} between the name and the value."))?;
            Ok((k.trim().to_owned(), Value::String(v.trim().to_owned())))
        })
        .collect()
}

/// Splits a command line like a shell does for quotes and backslashes, without expanding
/// anything.
pub fn split_command(line: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut quote: Option<char> = None;
    let mut chars = line.trim().chars();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some('"'), '\\') => word.extend(chars.next()),
            (Some(_), c) => word.push(c),
            (None, '"' | '\'') => {
                quote = Some(c);
                in_word = true;
            }
            (None, '\\') => {
                word.extend(chars.next());
                in_word = true;
            }
            (None, c) if c.is_whitespace() => {
                if in_word {
                    out.push(std::mem::take(&mut word));
                    in_word = false;
                }
            }
            (None, c) => {
                word.push(c);
                in_word = true;
            }
        }
    }
    if quote.is_some() {
        return Err("The command has an unclosed quote.".into());
    }
    if in_word {
        out.push(word);
    }
    Ok(out)
}

fn resolve_name(typed: &str, guess: impl FnOnce() -> Option<String>) -> Result<String, String> {
    let typed = typed.trim();
    if !typed.is_empty() {
        return valid_name(typed);
    }
    guess().map(|g| slug(&g)).filter(|g| !g.is_empty()).ok_or_else(|| "Give the server a name.".into())
}

fn valid_name(name: &str) -> Result<String, String> {
    let ok = !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    if ok {
        return Ok(name.to_owned());
    }
    Err(format!("\"{name}\" can't be a server name. Use letters, numbers, - and _."))
}

/// `npx -y @modelcontextprotocol/server-github` → `github`; `uvx mcp-server-fetch` → `fetch`.
fn name_from_command(argv: &[String]) -> Option<String> {
    let runners = ["npx", "bunx", "pnpm", "dlx", "uvx", "uv", "run", "node", "python", "python3", "docker", "deno"];
    let pick = argv
        .iter()
        .find(|a| !a.starts_with('-') && !runners.contains(&a.as_str()) && !a.contains('='))
        .or_else(|| argv.first())?;
    let base = pick.rsplit(['/', '\\']).next().unwrap_or(pick);
    let base = base.split('@').next().filter(|b| !b.is_empty()).unwrap_or(base);
    let base = base.trim_end_matches(".js").trim_end_matches(".py");
    let stripped = ["mcp-server-", "server-", "mcp-"].iter().find_map(|p| base.strip_prefix(p)).unwrap_or(base);
    let stripped = ["-mcp-server", "-mcp", "-server"].iter().find_map(|p| stripped.strip_suffix(p)).unwrap_or(stripped);
    Some(stripped.to_owned())
}

/// `https://mcp.notion.com/mcp` → `notion`.
fn name_from_url(url: &str) -> Option<String> {
    let host = url.split("://").nth(1)?.split(['/', ':', '?']).next()?;
    let parts: Vec<&str> = host.split('.').filter(|p| !matches!(*p, "www" | "mcp" | "api")).collect();
    let pick = if parts.len() >= 2 { parts[parts.len() - 2] } else { parts.first()? };
    Some(pick.to_owned())
}

fn guess_name(v: &Map<String, Value>) -> Option<String> {
    if let Some(name) = v.get("name").and_then(Value::as_str) {
        return Some(name.to_owned());
    }
    if let Some(url) = ["url", "serverUrl", "httpUrl"].iter().find_map(|k| v.get(*k).and_then(Value::as_str)) {
        return name_from_url(url);
    }
    let mut argv = match v.get("command") {
        Some(Value::String(c)) => split_command(c).ok()?,
        Some(Value::Array(parts)) => parts.iter().filter_map(Value::as_str).map(str::to_owned).collect(),
        _ => Vec::new(),
    };
    if let Some(Value::Array(args)) = v.get("args") {
        argv.extend(args.iter().filter_map(Value::as_str).map(str::to_owned));
    }
    name_from_command(&argv)
}

fn slug(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for c in raw.chars() {
        if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_owned()
}
