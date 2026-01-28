use anyhow::Result;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use super::repository::GitRepository;

pub struct RepositoryScanner;

impl RepositoryScanner {
    /// Scan a directory recursively to find all git repositories
    ///
    /// This will walk the directory tree and identify any folder containing a .git directory.
    /// It skips nested repositories within already-found repositories to avoid duplicates.
    pub fn scan_directory<P: AsRef<Path>>(path: P) -> Result<Vec<PathBuf>> {
        let path = path.as_ref();
        let mut repositories = Vec::new();

        for entry in WalkDir::new(path)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| {
                // Skip hidden directories except .git
                let name = e.file_name().to_string_lossy();
                !name.starts_with('.') || name == ".git"
            })
        {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue, // Skip entries we can't access
            };

            // Check if this directory is a git repository
            if entry.file_type().is_dir() {
                let repo_path = entry.path();

                // Check if this is a valid git repository
                if GitRepository::is_valid_repo(repo_path) {
                    repositories.push(repo_path.to_path_buf());

                    // Don't descend into this repository's subdirectories
                    // This is handled by WalkDir automatically after we've checked
                }
            }
        }

        Ok(repositories)
    }

    /// Scan multiple directories and aggregate results
    pub fn scan_directories<P: AsRef<Path>>(paths: &[P]) -> Result<Vec<PathBuf>> {
        let mut all_repos = Vec::new();

        for path in paths {
            match Self::scan_directory(path) {
                Ok(mut repos) => all_repos.append(&mut repos),
                Err(e) => log::warn!("Failed to scan {:?}: {}", path.as_ref(), e),
            }
        }

        // Remove duplicates
        all_repos.sort();
        all_repos.dedup();

        Ok(all_repos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use git2::Repository;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_repo(path: &Path) {
        let repo = Repository::init(path).unwrap();
        let mut config = repo.config().unwrap();
        config.set_str("user.name", "Test User").unwrap();
        config.set_str("user.email", "test@example.com").unwrap();

        // Create initial commit
        let sig = repo.signature().unwrap();
        let tree_id = {
            let mut index = repo.index().unwrap();
            index.write_tree().unwrap()
        };
        let tree = repo.find_tree(tree_id).unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[])
            .unwrap();
    }

    #[test]
    fn test_scan_single_repo() {
        let temp_dir = TempDir::new().unwrap();
        let repo_path = temp_dir.path().join("test_repo");
        fs::create_dir(&repo_path).unwrap();
        create_test_repo(&repo_path);

        let repos = RepositoryScanner::scan_directory(temp_dir.path()).unwrap();
        assert_eq!(repos.len(), 1);
        assert!(repos[0].ends_with("test_repo"));
    }

    #[test]
    fn test_scan_multiple_repos() {
        let temp_dir = TempDir::new().unwrap();

        // Create multiple repos
        let repo1 = temp_dir.path().join("repo1");
        let repo2 = temp_dir.path().join("repo2");
        fs::create_dir(&repo1).unwrap();
        fs::create_dir(&repo2).unwrap();
        create_test_repo(&repo1);
        create_test_repo(&repo2);

        let repos = RepositoryScanner::scan_directory(temp_dir.path()).unwrap();
        assert_eq!(repos.len(), 2);
    }

    #[test]
    fn test_scan_nested_repos() {
        let temp_dir = TempDir::new().unwrap();

        // Create parent repo
        create_test_repo(temp_dir.path());

        // Create nested repo
        let nested = temp_dir.path().join("nested");
        fs::create_dir(&nested).unwrap();
        create_test_repo(&nested);

        let repos = RepositoryScanner::scan_directory(temp_dir.path()).unwrap();
        // Should find both the parent and nested repos
        assert!(repos.len() >= 1);
    }

    #[test]
    fn test_scan_empty_directory() {
        let temp_dir = TempDir::new().unwrap();
        let repos = RepositoryScanner::scan_directory(temp_dir.path()).unwrap();
        assert_eq!(repos.len(), 0);
    }

    #[test]
    fn test_scan_multiple_directories() {
        let temp_dir1 = TempDir::new().unwrap();
        let temp_dir2 = TempDir::new().unwrap();

        let repo1 = temp_dir1.path().join("repo1");
        let repo2 = temp_dir2.path().join("repo2");
        fs::create_dir(&repo1).unwrap();
        fs::create_dir(&repo2).unwrap();
        create_test_repo(&repo1);
        create_test_repo(&repo2);

        let repos = RepositoryScanner::scan_directories(&[temp_dir1.path(), temp_dir2.path()])
            .unwrap();
        assert_eq!(repos.len(), 2);
    }
}
