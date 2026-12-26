//! Deterministic diagnostics for a UTF-8 manifest of tracked paths.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::{fs, io};

type Index = BTreeMap<String, String>;

/// Compare every path component, including directories with distinct children.
pub fn collisions(paths: &[String]) -> Vec<String> {
    let mut seen = Index::new();
    let mut issues = BTreeSet::new();
    for path in paths {
        let mut prefix = String::new();
        for component in path.split('/') {
            if !prefix.is_empty() {
                prefix.push('/');
            }
            prefix.push_str(component);
            let old = seen
                .entry(prefix.to_lowercase())
                .or_insert_with(|| prefix.clone());
            if old != &prefix {
                issues.insert(format!("case collision: {old} vs {prefix}"));
            }
        }
    }
    issues.into_iter().collect()
}

fn guid(s: &str) -> Option<String> {
    let value = s
        .trim_start()
        .split(|c: char| !c.is_ascii_hexdigit())
        .next()?;
    (value.len() == 32).then(|| value.to_ascii_lowercase())
}

fn relative(file: &str, link: &str) -> Option<String> {
    let link = link.split(['?', '#']).next()?;
    if link.is_empty() || link.starts_with('/') || link.contains(':') || link.contains('{') {
        return None;
    }
    let mut parts: Vec<_> = file.split('/').collect();
    parts.pop();
    for part in link.split('/') {
        match part {
            "." | "" => (),
            ".." => {
                parts.pop()?;
            }
            x => parts.push(x),
        }
    }
    Some(parts.join("/"))
}

/// Inspect tracked worktree files in a Git directory. Paths outside the scan are excluded.
pub fn scan(root: &Path, strict: bool) -> io::Result<Vec<String>> {
    let out = std::process::Command::new("git")
        .current_dir(root)
        .args(["ls-files", "-z", "--cached", "--", "."])
        .output()?;
    if !out.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&out.stderr).to_string(),
        ));
    }
    let manifest = String::from_utf8(out.stdout).map_err(io::Error::other)?;
    let paths: Vec<String> = manifest.split_terminator('\0').map(str::to_owned).collect();
    let mut issues = collisions(&paths);
    let names: Index = paths
        .iter()
        .map(|p| (p.to_lowercase(), p.clone()))
        .collect();
    let mut ids = Index::new();
    let mut refs = Vec::new();
    let base = root.canonicalize()?;
    for file in &paths {
        let path = base.join(file);
        if !path.exists() {
            issues.push(format!("missing tracked file: {file}"));
            continue;
        }
        if path.is_symlink() || !path.is_file() || !path.canonicalize()?.starts_with(&base) {
            continue;
        }
        let ext = file.rsplit('.').next().unwrap_or("");
        if !matches!(
            ext,
            "meta" | "prefab" | "unity" | "asset" | "mat" | "ui" | "html" | "css"
        ) {
            continue;
        }
        let bytes = fs::read(&path)?;
        let Ok(text) = std::str::from_utf8(&bytes) else {
            continue;
        };
        if ext == "meta" {
            let id = text
                .lines()
                .find_map(|line| line.strip_prefix("guid:").and_then(guid));
            match id {
                None => issues.push(format!("invalid GUID: {file}")),
                Some(id) => {
                    if let Some(old) = ids.insert(id.clone(), file.clone()) {
                        issues.push(format!("duplicate GUID {id}: {old} and {file}"));
                    }
                }
            }
        } else if matches!(ext, "ui" | "html" | "css") {
            for (line_no, line) in text.lines().enumerate() {
                for start in ["src=\"", "src='", "url(\"", "url('"] {
                    for rest in line.split(start).skip(1) {
                        let Some((raw, _)) =
                            rest.split_once(if start.ends_with('"') { '"' } else { '\'' })
                        else {
                            continue;
                        };
                        if let Some(wanted) = relative(file, raw) {
                            let location = format!("{file}:{}", line_no + 1);
                            match names.get(&wanted.to_lowercase()) {
                                Some(actual) if actual != &wanted => issues.push(format!(
                                    "{location}: case mismatch: {wanted} -> {actual}"
                                )),
                                None => issues.push(format!("{location}: missing asset: {wanted}")),
                                _ => (),
                            }
                        }
                    }
                }
            }
        } else if strict {
            for (i, line) in text.lines().enumerate() {
                for id in line.split("guid:").skip(1).filter_map(guid) {
                    if !matches!(
                        id.as_str(),
                        "00000000000000000000000000000000"
                            | "0000000000000000e000000000000000"
                            | "0000000000000000f000000000000000"
                    ) {
                        refs.push((id, file, i + 1));
                    }
                }
            }
        }
    }
    for (id, file, line) in refs {
        if !ids.contains_key(&id) {
            issues.push(format!("{file}:{line}: unresolved GUID {id}"));
        }
    }
    issues.sort();
    issues.dedup();
    Ok(issues)
}
