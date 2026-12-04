use std::collections::HashSet;
use std::io;
use std::path::Path;

use log::{error, info, warn};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Deny,
}

pub async fn check(username: &str) -> Verdict {
    check_with_paths(
        username,
        Path::new("blacklist.txt"),
        Path::new("whitelist.txt"),
    )
    .await
}

async fn check_with_paths(username: &str, blacklist_path: &Path, whitelist_path: &Path) -> Verdict {
    let name = username.to_lowercase();

    match load_list(blacklist_path).await {
        Ok(Some(blacklist)) => {
            if blacklist.contains(&name) {
                warn!("Player {username} denied by blacklist");
                return Verdict::Deny;
            }
        }
        Ok(None) => {}
        Err(err) => {
            error!(
                "Failed to read blacklist {}: {err}; denying player {username}",
                blacklist_path.display()
            );
            return Verdict::Deny;
        }
    }

    match load_list(whitelist_path).await {
        Ok(Some(whitelist)) => {
            if whitelist.contains(&name) {
                return Verdict::Allow;
            }
            warn!("Player {username} not on whitelist");
            return Verdict::Deny;
        }
        Ok(None) => {}
        Err(err) => {
            error!(
                "Failed to read whitelist {}: {err}; denying player {username}",
                whitelist_path.display()
            );
            return Verdict::Deny;
        }
    }

    Verdict::Allow
}

async fn load_list(path: &Path) -> io::Result<Option<HashSet<String>>> {
    let content = match tokio::fs::read_to_string(path).await {
        Ok(content) => content,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err),
    };
    let set: HashSet<String> = content
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim().to_lowercase())
        .filter(|l| !l.is_empty())
        .collect();
    info!("Loaded {} entries from {}", set.len(), path.display());
    Ok(Some(set))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TestDir {
        path: PathBuf,
    }

    impl TestDir {
        fn new(label: &str) -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "quiclime_acl_test_{}_{}_{}",
                std::process::id(),
                id,
                label
            ));
            std::fs::create_dir_all(&path).expect("create temp test dir");
            Self { path }
        }

        fn join(&self, name: &str) -> PathBuf {
            self.path.join(name)
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Ok(entries) = std::fs::read_dir(&self.path) {
                    for entry in entries.flatten() {
                        let _ = std::fs::set_permissions(
                            entry.path(),
                            std::fs::Permissions::from_mode(0o755),
                        );
                    }
                }
            }
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    #[tokio::test]
    async fn missing_files_allow_everyone() {
        let dir = TestDir::new("missing");
        let bl = dir.join("blacklist.txt");
        let wl = dir.join("whitelist.txt");

        assert_eq!(check_with_paths("Steve", &bl, &wl).await, Verdict::Allow);
    }

    #[tokio::test]
    async fn populated_blacklist_denies_listed_and_allows_others() {
        let dir = TestDir::new("blacklist");
        let bl = dir.join("blacklist.txt");
        let wl = dir.join("whitelist.txt");
        std::fs::write(&bl, "# banned players\nGriefer # inline comment\n\n").unwrap();

        assert_eq!(check_with_paths("griefer", &bl, &wl).await, Verdict::Deny);
        assert_eq!(check_with_paths("GRIEFER", &bl, &wl).await, Verdict::Deny);
        assert_eq!(check_with_paths("Steve", &bl, &wl).await, Verdict::Allow);
    }

    #[tokio::test]
    async fn empty_blacklist_allows_everyone() {
        let dir = TestDir::new("empty_blacklist");
        let bl = dir.join("blacklist.txt");
        let wl = dir.join("whitelist.txt");
        std::fs::write(&bl, "# no bans yet\n   \n").unwrap();

        assert_eq!(check_with_paths("Steve", &bl, &wl).await, Verdict::Allow);
    }

    #[tokio::test]
    async fn populated_whitelist_allows_only_listed() {
        let dir = TestDir::new("whitelist");
        let bl = dir.join("blacklist.txt");
        let wl = dir.join("whitelist.txt");
        std::fs::write(&wl, "# allowed\n  Alice  # friend\nBob\n").unwrap();

        assert_eq!(check_with_paths("alice", &bl, &wl).await, Verdict::Allow);
        assert_eq!(check_with_paths("BOB", &bl, &wl).await, Verdict::Allow);
        assert_eq!(check_with_paths("Eve", &bl, &wl).await, Verdict::Deny);
    }

    #[tokio::test]
    async fn blacklist_takes_precedence_over_whitelist() {
        let dir = TestDir::new("precedence");
        let bl = dir.join("blacklist.txt");
        let wl = dir.join("whitelist.txt");
        std::fs::write(&bl, "Alice\n").unwrap();
        std::fs::write(&wl, "Alice\nBob\n").unwrap();

        assert_eq!(check_with_paths("Alice", &bl, &wl).await, Verdict::Deny);
        assert_eq!(check_with_paths("Bob", &bl, &wl).await, Verdict::Allow);
    }

    #[tokio::test]
    async fn empty_whitelist_denies_everyone() {
        let dir = TestDir::new("empty_whitelist");
        let bl = dir.join("blacklist.txt");
        let wl = dir.join("whitelist.txt");
        std::fs::write(&wl, "").unwrap();

        assert_eq!(check_with_paths("Steve", &bl, &wl).await, Verdict::Deny);
    }

    #[tokio::test]
    async fn comment_only_whitelist_denies_everyone() {
        let dir = TestDir::new("comment_whitelist");
        let bl = dir.join("blacklist.txt");
        let wl = dir.join("whitelist.txt");
        std::fs::write(&wl, "# temporarily cleared\n   \n# another comment\n").unwrap();

        assert_eq!(check_with_paths("Steve", &bl, &wl).await, Verdict::Deny);
    }

    #[tokio::test]
    async fn unreadable_whitelist_fails_closed() {
        let dir = TestDir::new("unreadable_whitelist");
        let bl = dir.join("blacklist.txt");
        let wl = dir.join("whitelist.txt");
        // A directory at the file path triggers a non-NotFound I/O error even under root.
        std::fs::create_dir(&wl).unwrap();

        assert_eq!(check_with_paths("Steve", &bl, &wl).await, Verdict::Deny);
    }

    #[tokio::test]
    async fn unreadable_blacklist_fails_closed() {
        let dir = TestDir::new("unreadable_blacklist");
        let bl = dir.join("blacklist.txt");
        let wl = dir.join("whitelist.txt");
        std::fs::create_dir(&bl).unwrap();
        std::fs::write(&wl, "Steve\n").unwrap();

        assert_eq!(check_with_paths("Steve", &bl, &wl).await, Verdict::Deny);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn permission_denied_files_fail_closed() {
        use std::os::unix::fs::PermissionsExt;

        let dir = TestDir::new("perm_denied");
        let bl = dir.join("blacklist.txt");
        let wl = dir.join("whitelist.txt");

        std::fs::write(&wl, "Steve\n").unwrap();
        std::fs::set_permissions(&wl, std::fs::Permissions::from_mode(0o000)).unwrap();
        assert_eq!(check_with_paths("Steve", &bl, &wl).await, Verdict::Deny);

        // Restore whitelist to valid, then make blacklist unreadable.
        std::fs::set_permissions(&wl, std::fs::Permissions::from_mode(0o644)).unwrap();
        std::fs::write(&bl, "Griefer\n").unwrap();
        std::fs::set_permissions(&bl, std::fs::Permissions::from_mode(0o000)).unwrap();
        assert_eq!(check_with_paths("Steve", &bl, &wl).await, Verdict::Deny);
    }
}
