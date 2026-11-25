//! Skill discovery, agent visibility, and skills.sh output parsing.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::SystemTime;

use regex::Regex;

/// Global roots, then the agent folders of the directory the command runs in.
pub const ROOT_IDS: [&str; 8] = [
    "opencode",
    "agents",
    "claude",
    "codex",
    "proj-opencode",
    "proj-agents",
    "proj-claude",
    "proj-codex",
];

pub fn root_label(id: &str) -> &'static str {
    match id {
        "agents" => ".agents",
        "claude" => "claude",
        "codex" => "codex",
        "opencode" => "opencode",
        "proj-opencode" => "proj/opencode",
        "proj-agents" => "proj/.agents",
        "proj-claude" => "proj/claude",
        "proj-codex" => "proj/codex",
        _ => "?",
    }
}

pub fn root_path(id: &str) -> Option<PathBuf> {
    let sub = match id {
        "opencode" => ".config/opencode/skills",
        "agents" => ".agents/skills",
        "claude" => ".claude/skills",
        "codex" => ".codex/skills",
        "proj-opencode" => ".opencode/skills",
        "proj-agents" => ".agents/skills",
        "proj-claude" => ".claude/skills",
        "proj-codex" => ".codex/skills",
        _ => return None,
    };
    if id.starts_with("proj-") {
        // Project-scoped roots: relative to the directory the command runs in.
        let cwd = std::env::current_dir().ok()?;
        return Some(cwd.join(sub));
    }
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    Some(home.join(sub))
}

#[derive(Clone, Debug)]
pub struct Skill {
    pub name: String,
    pub path: PathBuf,
    pub root: String,
    pub description: String,
    pub mtime: SystemTime,
}

pub fn scan_roots() -> Vec<Skill> {
    let mut out = Vec::new();
    for id in ROOT_IDS {
        if let Some(dir) = root_path(id) {
            scan_dir(id, &dir, &mut out);
        }
    }
    out
}

/// Collect skills in one root. A skill is a subdirectory holding `SKILL.md`.
pub fn scan_dir(root: &str, dir: &Path, out: &mut Vec<Skill>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    entries.sort();
    for entry in entries {
        let md = entry.join("SKILL.md");
        if !entry.is_dir() || !md.is_file() {
            continue;
        }
        let text = std::fs::read(&md)
            .map(|bytes| String::from_utf8_lossy(&bytes[..bytes.len().min(4000)]).into_owned())
            .unwrap_or_default();
        let fm = frontmatter(&text);
        let name = fm
            .get("name")
            .filter(|n| !n.is_empty())
            .cloned()
            .or_else(|| entry.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_default();
        let description = fm.get("description").cloned().unwrap_or_default();
        let mtime = std::fs::metadata(&md)
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        out.push(Skill {
            name,
            path: entry,
            root: root.to_string(),
            description,
            mtime,
        });
    }
}

fn block_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)^\s*---\n(.*?)\n---").expect("static regex"))
}

fn field_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?m)^([A-Za-z_-]+):\s*(.+)$").expect("static regex"))
}

/// Flat `key: value` frontmatter only — same shortcut as the Python source.
pub fn frontmatter(text: &str) -> HashMap<String, String> {
    let Some(caps) = block_re().captures(text) else {
        return HashMap::new();
    };
    let body = caps.get(1).map(|m| m.as_str()).unwrap_or("");
    field_re()
        .captures_iter(body)
        .filter_map(|c| {
            let key = c.get(1)?.as_str();
            let value = c.get(2)?.as_str().trim();
            Some((key.to_string(), value.to_string()))
        })
        .collect()
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub negated: bool,
    pub re: Regex,
}

#[derive(Clone, Debug, Default)]
pub struct Agents {
    pub preset: String,
    pub names: Vec<String>,
    pub patterns: HashMap<String, Vec<Rule>>,
}

impl Agents {
    pub fn load() -> Agents {
        let Some(path) = std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|h| h.join(".config/opencode/oh-my-opencode-slim.json"))
        else {
            return Agents::default();
        };
        std::fs::read_to_string(path)
            .map(|text| Agents::from_json(&text))
            .unwrap_or_default()
    }

    pub fn from_json(text: &str) -> Agents {
        let Ok(data) = serde_json::from_str::<serde_json::Value>(text) else {
            return Agents::default();
        };
        let preset = data
            .get("preset")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let mut out = Agents {
            preset: preset.clone(),
            ..Agents::default()
        };
        let Some(preset_obj) = data
            .get("presets")
            .and_then(|p| p.get(&preset))
            .and_then(|p| p.as_object())
        else {
            return out;
        };
        for (agent, conf) in preset_obj {
            let Some(skills) = conf.get("skills") else {
                continue;
            };
            let list: Vec<String> = skills
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|s| s.as_str())
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            let rules = list.iter().map(|pat| compile_rule(pat)).collect::<Vec<_>>();
            out.names.push(agent.clone());
            out.patterns.insert(agent.clone(), rules);
        }
        out
    }

    /// gitignore-style ordered match: last matching pattern wins, `!name` excludes.
    pub fn visible(&self, agent: &str, skill: &str) -> bool {
        let mut matched = false;
        for rule in self.patterns.get(agent).into_iter().flatten() {
            if rule.re.is_match(skill) {
                matched = !rule.negated;
            }
        }
        matched
    }

    pub fn accessors(&self, skill: &str) -> Vec<String> {
        self.names
            .iter()
            .filter(|a| self.visible(a, skill))
            .cloned()
            .collect()
    }
}

fn compile_rule(pattern: &str) -> Rule {
    // shortcut: minimal gitignore globs (`*`, `?`, `[!..]`); exotic classes simply never match.
    let pat = pattern.trim();
    let (negated, glob) = match pat.strip_prefix('!') {
        Some(rest) => (true, rest),
        None => (false, pat),
    };
    Rule {
        negated,
        re: glob_regex(glob),
    }
}

fn glob_regex(glob: &str) -> Regex {
    let mut out = String::from("(?s)^");
    let mut chars = glob.chars();
    while let Some(c) = chars.next() {
        match c {
            '*' => out.push_str(".*"),
            '?' => out.push('.'),
            '[' => {
                out.push('[');
                let mut first = true;
                for c2 in chars.by_ref() {
                    if c2 == ']' && !first {
                        out.push(']');
                        break;
                    }
                    first = false;
                    match c2 {
                        '!' if out.ends_with('[') => out.push('^'),
                        '\\' => out.push_str("\\\\"),
                        _ => out.push(c2),
                    }
                }
            }
            _ => out.push_str(&regex::escape(&c.to_string())),
        }
    }
    out.push('$');
    Regex::new(&out).unwrap_or_else(|_| Regex::new("$^").expect("anchor regex"))
}

pub fn duplicates<'a>(skill: &Skill, all: &'a [Skill]) -> Vec<&'a Skill> {
    all.iter()
        .filter(|s| s.name == skill.name && s.path != skill.path)
        .collect()
}

#[derive(Clone, Debug)]
pub struct FindResult {
    pub pkg: String,
    pub installs: String,
    pub url: String,
}

fn find_row_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^(\S+@\S+)\s+(\S+)\s+installs$").expect("static regex"))
}

fn find_url_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^└\s+(https://\S+)$").expect("static regex"))
}

/// Parse `npx skills find` output: `owner/repo@skill  N installs` then `└ url`.
pub fn parse_find_output(text: &str) -> Vec<FindResult> {
    let mut out = Vec::new();
    let mut pkg = String::new();
    let mut installs = String::new();
    for line in text.lines().map(|l| l.trim_end_matches('\r')) {
        if let Some(caps) = find_row_re().captures(line) {
            pkg = caps.get(1).map(|m| m.as_str()).unwrap_or("").to_string();
            installs = caps.get(2).map(|m| m.as_str()).unwrap_or("").to_string();
            continue;
        }
        if let Some(caps) = find_url_re().captures(line.trim())
            && !pkg.is_empty()
        {
            out.push(FindResult {
                pkg: std::mem::take(&mut pkg),
                installs: std::mem::take(&mut installs),
                url: caps.get(1).map(|m| m.as_str()).unwrap_or("").to_string(),
            });
        }
    }
    out
}

pub fn strip_ansi(text: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"\x1b\[[0-9;]*[A-Za-z]").expect("static regex"));
    re.replace_all(text, "").into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontmatter_flat_fields() {
        let fm = frontmatter("---\nname: alpha\ndescription: Does things\n---\nbody\n");
        assert_eq!(fm.get("name").map(String::as_str), Some("alpha"));
        assert_eq!(
            fm.get("description").map(String::as_str),
            Some("Does things")
        );
        assert!(frontmatter("no frontmatter").is_empty());
    }

    #[test]
    fn visibility_ordered_last_match_wins() {
        let json = r#"{"preset":"p","presets":{"p":{
            "build":{"skills":["*","!danger*"]},
            "review":{"skills":["alpha*"]},
            "quiet":{"skills":[]}
        }}}"#;
        let agents = Agents::from_json(json);
        assert_eq!(agents.preset, "p");
        assert_eq!(agents.names, vec!["build", "review", "quiet"]);
        assert!(agents.visible("build", "alpha"));
        assert!(!agents.visible("build", "danger-one"));
        assert!(agents.visible("review", "alpha-two"));
        assert!(!agents.visible("review", "beta"));
        assert!(!agents.visible("quiet", "alpha"));
    }

    #[test]
    fn find_output_pairs_rows_with_urls() {
        let text = "owner/repo@alpha  31.7K installs\n└ https://skills.sh/owner/repo/alpha\n\
                    owner/repo@beta  2 installs\n└ https://skills.sh/owner/repo/beta\n";
        let rows = parse_find_output(text);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].pkg, "owner/repo@alpha");
        assert_eq!(rows[0].installs, "31.7K");
        assert_eq!(rows[1].url, "https://skills.sh/owner/repo/beta");
    }

    #[test]
    fn ansi_is_stripped() {
        assert_eq!(strip_ansi("\x1b[1;32mok\x1b[0m"), "ok");
    }
}
