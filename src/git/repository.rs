use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use git2::{BranchType, Repository, Sort};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct BranchInfo {
    pub name: String,
    pub is_head: bool,
    pub is_remote: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CommitInfo {
    pub hash: String,
    pub short_hash: String,
    pub message: String,
    pub author: String,
    pub timestamp: DateTime<Utc>,
}

pub struct GitRepository {
    repo: Repository,
    path: PathBuf,
}

impl GitRepository {
    /// Open a git repository at the specified path
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let repo = Repository::open(&path)
            .with_context(|| format!("Failed to open git repository at {:?}", path))?;

        Ok(Self { repo, path })
    }

    /// Get the repository path
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Get all branches (local and remote)
    pub fn get_branches(&self) -> Result<Vec<BranchInfo>> {
        let mut branches = Vec::new();

        // Get local branches
        for branch in self.repo.branches(Some(BranchType::Local))? {
            let (branch, _) = branch?;
            if let Some(name) = branch.name()? {
                branches.push(BranchInfo {
                    name: name.to_string(),
                    is_head: branch.is_head(),
                    is_remote: false,
                });
            }
        }

        // Get remote branches
        for branch in self.repo.branches(Some(BranchType::Remote))? {
            let (branch, _) = branch?;
            if let Some(name) = branch.name()? {
                branches.push(BranchInfo {
                    name: name.to_string(),
                    is_head: false,
                    is_remote: true,
                });
            }
        }

        Ok(branches)
    }

    /// Get the current branch name
    pub fn current_branch(&self) -> Result<Option<String>> {
        let head = match self.repo.head() {
            Ok(head) => head,
            Err(e) if e.code() == git2::ErrorCode::UnbornBranch => return Ok(None),
            Err(e) => return Err(e.into()),
        };

        if head.is_branch() {
            Ok(head.shorthand().map(|s| s.to_string()))
        } else {
            Ok(None)
        }
    }

    /// Get commit history for the current branch
    pub fn get_commits(&self, limit: usize) -> Result<Vec<CommitInfo>> {
        let mut revwalk = self.repo.revwalk()?;
        revwalk.set_sorting(Sort::TIME)?;
        revwalk.push_head()?;

        let mut commits = Vec::new();
        for oid in revwalk.take(limit) {
            let oid = oid?;
            let commit = self.repo.find_commit(oid)?;

            let hash = oid.to_string();
            let short_hash = format!("{:.7}", hash);
            let message = commit.message().unwrap_or("").trim().to_string();
            let author = commit.author().name().unwrap_or("Unknown").to_string();
            let timestamp = DateTime::from_timestamp(commit.time().seconds(), 0)
                .unwrap_or_else(|| DateTime::default());

            commits.push(CommitInfo {
                hash,
                short_hash,
                message,
                author,
                timestamp,
            });
        }

        Ok(commits)
    }

    /// Checkout a branch
    pub fn checkout_branch(&self, branch_name: &str) -> Result<()> {
        // Find the branch
        let branch = self
            .repo
            .find_branch(branch_name, BranchType::Local)
            .with_context(|| format!("Branch '{}' not found", branch_name))?;

        // Get the reference name
        let reference = branch.get().name().context("Invalid branch reference")?;

        // Get the tree
        let commit = branch.get().peel_to_commit()?;
        let tree = commit.tree()?;

        // Checkout the tree
        self.repo.checkout_tree(tree.as_object(), None)?;

        // Set HEAD to the branch
        self.repo.set_head(reference)?;

        Ok(())
    }

    /// Validate if a path contains a git repository
    pub fn is_valid_repo<P: AsRef<Path>>(path: P) -> bool {
        Repository::open(path).is_ok()
    }

    /// Get the repository name (last component of path)
    pub fn name(&self) -> String {
        self.path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Unknown")
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_repo() -> (TempDir, GitRepository) {
        let temp_dir = TempDir::new().unwrap();
        let repo_path = temp_dir.path();

        // Initialize a new repository
        let repo = Repository::init(repo_path).unwrap();

        // Configure user for commits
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

        let git_repo = GitRepository::open(repo_path).unwrap();
        (temp_dir, git_repo)
    }

    #[test]
    fn test_open_repository() {
        let (_temp, repo) = create_test_repo();
        assert!(repo.path().exists());
    }

    #[test]
    fn test_get_branches() {
        let (_temp, repo) = create_test_repo();
        let branches = repo.get_branches().unwrap();
        assert!(!branches.is_empty());
        assert!(branches.iter().any(|b| b.name == "main" || b.name == "master"));
    }

    #[test]
    fn test_current_branch() {
        let (_temp, repo) = create_test_repo();
        let current = repo.current_branch().unwrap();
        assert!(current.is_some());
    }

    #[test]
    fn test_get_commits() {
        let (_temp, repo) = create_test_repo();
        let commits = repo.get_commits(10).unwrap();
        assert_eq!(commits.len(), 1);
        assert_eq!(commits[0].message, "Initial commit");
        assert_eq!(commits[0].author, "Test User");
    }

    #[test]
    fn test_is_valid_repo() {
        let (_temp, repo) = create_test_repo();
        assert!(GitRepository::is_valid_repo(repo.path()));
    }

    #[test]
    fn test_invalid_repo() {
        let temp_dir = TempDir::new().unwrap();
        assert!(!GitRepository::is_valid_repo(temp_dir.path()));
    }
}
