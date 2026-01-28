use crate::git::{BranchInfo, GitRepository};
use anyhow::Result;
use std::path::PathBuf;

pub struct BranchModel {
    pub repository_path: Option<PathBuf>,
    pub branches: Vec<BranchInfo>,
    pub current_branch: Option<String>,
    pub filter_query: String,
    pub loading: bool,
    pub error: Option<String>,
}

impl BranchModel {
    pub fn new() -> Self {
        Self {
            repository_path: None,
            branches: Vec::new(),
            current_branch: None,
            filter_query: String::new(),
            loading: false,
            error: None,
        }
    }

    /// Load branches for a repository
    pub fn load_branches(&mut self, repo_path: PathBuf) -> Result<()> {
        self.loading = true;
        self.error = None;
        self.repository_path = Some(repo_path.clone());

        let repo = GitRepository::open(&repo_path)?;
        self.branches = repo.get_branches()?;
        self.current_branch = repo.current_branch()?;

        self.sort_branches();
        self.loading = false;
        Ok(())
    }

    /// Clear the branch list
    pub fn clear(&mut self) {
        self.repository_path = None;
        self.branches.clear();
        self.current_branch = None;
        self.filter_query.clear();
        self.error = None;
        self.loading = false;
    }

    /// Get filtered branches based on filter query
    pub fn filtered_branches(&self) -> Vec<&BranchInfo> {
        if self.filter_query.is_empty() {
            return self.branches.iter().collect();
        }

        let query = self.filter_query.to_lowercase();
        self.branches
            .iter()
            .filter(|branch| branch.name.to_lowercase().contains(&query))
            .collect()
    }

    /// Set the filter query
    pub fn set_filter(&mut self, query: String) {
        self.filter_query = query;
    }

    /// Clear the filter
    pub fn clear_filter(&mut self) {
        self.filter_query.clear();
    }

    /// Checkout a branch
    pub fn checkout_branch(&mut self, branch_name: &str) -> Result<()> {
        if let Some(repo_path) = &self.repository_path {
            let repo = GitRepository::open(repo_path)?;
            repo.checkout_branch(branch_name)?;
            self.current_branch = Some(branch_name.to_string());
            Ok(())
        } else {
            Err(anyhow::anyhow!("No repository loaded"))
        }
    }

    /// Sort branches: current first, then local, then remote
    fn sort_branches(&mut self) {
        self.branches.sort_by(|a, b| {
            // Current branch first
            if let Some(current) = &self.current_branch {
                if &a.name == current {
                    return std::cmp::Ordering::Less;
                }
                if &b.name == current {
                    return std::cmp::Ordering::Greater;
                }
            }

            // Local before remote
            match (a.is_remote, b.is_remote) {
                (false, true) => std::cmp::Ordering::Less,
                (true, false) => std::cmp::Ordering::Greater,
                _ => a.name.cmp(&b.name),
            }
        });
    }

    /// Get the count of local and remote branches
    pub fn branch_counts(&self) -> (usize, usize) {
        let local = self.branches.iter().filter(|b| !b.is_remote).count();
        let remote = self.branches.iter().filter(|b| b.is_remote).count();
        (local, remote)
    }

    /// Set loading state
    pub fn set_loading(&mut self, loading: bool) {
        self.loading = loading;
    }

    /// Set error state
    pub fn set_error(&mut self, error: Option<String>) {
        if error.is_some() {
            self.loading = false;
        }
        self.error = error;
    }
}

impl Default for BranchModel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_branches() -> Vec<BranchInfo> {
        vec![
            BranchInfo {
                name: "main".to_string(),
                is_head: true,
                is_remote: false,
            },
            BranchInfo {
                name: "feature/test".to_string(),
                is_head: false,
                is_remote: false,
            },
            BranchInfo {
                name: "origin/main".to_string(),
                is_head: false,
                is_remote: true,
            },
        ]
    }

    #[test]
    fn test_new_model() {
        let model = BranchModel::new();
        assert!(model.repository_path.is_none());
        assert!(model.branches.is_empty());
        assert!(model.current_branch.is_none());
        assert!(!model.loading);
    }

    #[test]
    fn test_clear() {
        let mut model = BranchModel::new();
        model.branches = create_test_branches();
        model.current_branch = Some("main".to_string());

        model.clear();
        assert!(model.branches.is_empty());
        assert!(model.current_branch.is_none());
    }

    #[test]
    fn test_filter_branches() {
        let mut model = BranchModel::new();
        model.branches = create_test_branches();

        model.set_filter("feature".to_string());
        let filtered = model.filtered_branches();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].name, "feature/test");

        model.clear_filter();
        let all = model.filtered_branches();
        assert_eq!(all.len(), 3);
    }

    #[test]
    fn test_branch_counts() {
        let mut model = BranchModel::new();
        model.branches = create_test_branches();

        let (local, remote) = model.branch_counts();
        assert_eq!(local, 2);
        assert_eq!(remote, 1);
    }

    #[test]
    fn test_sort_branches() {
        let mut model = BranchModel::new();
        model.branches = vec![
            BranchInfo {
                name: "origin/main".to_string(),
                is_head: false,
                is_remote: true,
            },
            BranchInfo {
                name: "feature".to_string(),
                is_head: false,
                is_remote: false,
            },
            BranchInfo {
                name: "main".to_string(),
                is_head: true,
                is_remote: false,
            },
        ];
        model.current_branch = Some("main".to_string());
        model.sort_branches();

        // Current branch should be first
        assert_eq!(model.branches[0].name, "main");
        // Then local branches
        assert_eq!(model.branches[1].name, "feature");
        // Then remote branches
        assert_eq!(model.branches[2].name, "origin/main");
    }
}
