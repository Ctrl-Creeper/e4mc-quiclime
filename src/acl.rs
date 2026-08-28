use std::collections::HashSet;
use std::path::Path;

use log::{info, warn};

pub enum Verdict {
    Allow,
    Deny,
}

pub fn check(username: &str) -> Verdict {
    let name = username.to_lowercase();

    if let Some(blacklist) = load_list("blacklist.txt") {
        if blacklist.contains(&name) {
            warn!("Player {username} denied by blacklist");
            return Verdict::Deny;
        }
    }

    if let Some(whitelist) = load_list("whitelist.txt") {
        if whitelist.contains(&name) {
            return Verdict::Allow;
        }
        warn!("Player {username} not on whitelist");
        return Verdict::Deny;
    }

    // No whitelist file = allow everyone (blacklist-only mode)
    Verdict::Allow
}

fn load_list(filename: &str) -> Option<HashSet<String>> {
    let path = Path::new(filename);
    let content = std::fs::read_to_string(path).ok()?;
    let set: HashSet<String> = content
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim().to_lowercase())
        .filter(|l| !l.is_empty())
        .collect();
    if set.is_empty() {
        return None;
    }
    info!("Loaded {} entries from {filename}", set.len());
    Some(set)
}
