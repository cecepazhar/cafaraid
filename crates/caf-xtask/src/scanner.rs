// F1.4 Scanner for hardcoded strings and raw_sync_writes
// This file implements the scanner logic.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// Path of `path` below `root`, always with `/`. The ratchet baselines are written with `/`, so
/// building the key from the OS separator made every baselined entry look new on Windows.
fn rel_slash(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

pub fn check_hardcoded_strings(
    root: &Path,
    failures: &mut Vec<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let fe_src = root.join("frontend/src");
    if !fe_src.exists() {
        return Ok(());
    }

    let ratchet_file = root.join("guards/ratchet/hardcoded_strings.txt");
    let mut allowed_strings = HashSet::new();
    if ratchet_file.exists()
        && let Ok(content) = fs::read_to_string(&ratchet_file)
    {
        for line in content.lines() {
            let line = line.trim();
            // Format is path:line: content
            if !line.is_empty() && !line.starts_with('#') {
                let parts: Vec<&str> = line.split(':').collect();
                if parts.len() >= 2 {
                    let path = parts[0].trim();
                    let line_num = parts[1].trim();
                    allowed_strings.insert(format!("{}:{}", path, line_num));
                }
            }
        }
    }

    for entry in walkdir::WalkDir::new(&fe_src).into_iter().flatten() {
        let path = entry.path();
        if path.is_file()
            && path.extension().is_some_and(|e| e == "svelte")
            && let Ok(content) = fs::read_to_string(path)
        {
            let rel = rel_slash(root, path);

            if rel.contains("lib/generated/") {
                continue; // Skip generated files outside FE/lib/generated
            }

            for (i, line) in content.lines().enumerate() {
                let line_num = i + 1;
                let trimmed = line.trim();

                // Very basic implementation: look for text nodes not in {}
                // Real implementation would parse Svelte/HTML, this is an approximation for testing

                if (trimmed.contains("placeholder=\"") && !trimmed.contains("placeholder=\"{"))
                    || (trimmed.contains("title=\"") && !trimmed.contains("title=\"{"))
                    || (trimmed.contains("aria-label=\"") && !trimmed.contains("aria-label=\"{"))
                {
                    let loc = format!("{}:{}", rel, line_num);
                    if !allowed_strings.contains(&loc)
                        && !trimmed.contains("placeholder=\"\"")
                        && !trimmed.contains("placeholder=\"{$t")
                    {
                        failures.push(format!(
                            "hardcoded_strings: {}:{}: Found hardcoded string attribute",
                            rel, line_num
                        ));
                    }
                }
            }
        }
    }

    Ok(())
}

pub fn check_raw_sync_writes(
    root: &Path,
    failures: &mut Vec<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let core_src = root.join("crates/caf-core/src");
    if !core_src.exists() {
        return Ok(());
    }

    let ratchet_file = root.join("guards/ratchet/raw_sync_writes.txt");
    let mut allowed_writes = HashSet::new();
    if ratchet_file.exists()
        && let Ok(content) = fs::read_to_string(&ratchet_file)
    {
        for line in content.lines() {
            let line = line.trim();
            // Format is path:line: content
            if !line.is_empty() && !line.starts_with('#') {
                let parts: Vec<&str> = line.split(':').collect();
                if parts.len() >= 2 {
                    let path = parts[0].trim();
                    let line_num = parts[1].trim();
                    allowed_writes.insert(format!("{}:{}", path, line_num));
                }
            }
        }
    }

    for entry in walkdir::WalkDir::new(&core_src).into_iter().flatten() {
        let path = entry.path();
        if path.is_file() && path.extension().is_some_and(|e| e == "rs") {
            let rel = rel_slash(root, path);

            if rel.ends_with("sync.rs") || rel.contains("migrations") {
                continue; // Skip CORE/sync.rs and CORE/migrations/
            }

            if let Ok(content) = fs::read_to_string(path) {
                for (i, line) in content.lines().enumerate() {
                    let upper = line.to_uppercase();
                    if (upper.contains("INSERT INTO NOTES")
                        || upper.contains("UPDATE NOTES")
                        || upper.contains("DELETE FROM NOTES")
                        || upper.contains("INSERT INTO PROFILES")
                        || upper.contains("UPDATE PROFILES")
                        || upper.contains("DELETE FROM PROFILES"))
                        && !line.trim().starts_with("//")
                    {
                        let loc = format!("{}:{}", rel, i + 1);
                        if !allowed_writes.contains(&loc) {
                            failures.push(format!(
                                "raw_sync_writes: {}:{}: Direct SQL write on sync table outside sync.rs",
                                rel,
                                i + 1
                            ));
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn relative_path_uses_forward_slashes_with_the_native_separator() {
        let root = PathBuf::from("repo");
        let file = root
            .join("crates")
            .join("caf-core")
            .join("src")
            .join("notes.rs");
        assert_eq!(rel_slash(&root, &file), "crates/caf-core/src/notes.rs");
    }

    #[test]
    fn a_path_outside_the_root_is_kept_whole() {
        assert_eq!(
            rel_slash(Path::new("repo"), Path::new("other").join("a.rs").as_path()),
            "other/a.rs"
        );
    }
}
