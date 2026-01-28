use crate::git::{GitRepository, RepositoryScanner};
use anyhow::Result;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub struct RepositoryEntry {
    pub path: PathBuf,
    pub name: String,
    pub current_branch: Option<String>,
}

impl RepositoryEntry {
    pub fn new(path: PathBuf) -> Self {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Unknown")
            .to_string();

        let current_branch = GitRepository::open(&path)
            .ok()
            .and_then(|repo| repo.current_branch().ok().flatten());

        Self {
            path,
            name,
            current_branch,
        }
    }

    pub fn refresh_branch(&mut self) -> Result<()> {
        let repo = GitRepository::open(&self.path)?;
        self.current_branch = repo.current_branch()?;
        Ok(())
    }
}

pub struct RepoModel {
    pub repositories: Vec<RepositoryEntry>,
    pub selected_index: Option<usize>,
    pub filter_query: String,
    pub loading: bool,
}

impl RepoModel {
    pub fn new() -> Self {
        Self {
            repositories: Vec::new(),
            selected_index: None,
            filter_query: String::new(),
            loading: false,
        }
    }

    /// Add a repository to the list
    pub fn add_repository(&mut self, path: PathBuf) {
        // Check if already exists
        if self.repositories.iter().any(|r| r.path == path) {
            return;
        }

        self.repositories.push(RepositoryEntry::new(path));
        self.sort_repositories();
    }

    /// Remove a repository from the list
    pub fn remove_repository(&mut self, path: &PathBuf) {
        self.repositories.retain(|r| &r.path != path);
        // Adjust selection if needed
        if let Some(idx) = self.selected_index {
            if idx >= self.repositories.len() {
                self.selected_index = if self.repositories.is_empty() {
                    None
                } else {
                    Some(self.repositories.len() - 1)
                };
            }
        }
    }

    /// Scan directories for repositories
    pub fn scan_directories(&mut self, directories: &[PathBuf]) -> Result<()> {
        let found_repos = RepositoryScanner::scan_directories(directories)?;

        for repo_path in found_repos {
            self.add_repository(repo_path);
        }

        Ok(())
    }

    /// Get the currently selected repository
    pub fn selected_repository(&self) -> Option<&RepositoryEntry> {
        self.selected_index
            .and_then(|idx| self.repositories.get(idx))
    }

    /// Get the currently selected repository mutably
    pub fn selected_repository_mut(&mut self) -> Option<&mut RepositoryEntry> {
        self.selected_index
            .and_then(|idx| self.repositories.get_mut(idx))
    }

    /// Set the selected repository by path
    pub fn select_repository(&mut self, path: &PathBuf) {
        self.selected_index = self.repositories.iter().position(|r| &r.path == path);
    }

    /// Set the selected repository by index
    pub fn select_by_index(&mut self, index: usize) {
        if index < self.repositories.len() {
            self.selected_index = Some(index);
        }
    }

    /// Clear selection
    pub fn clear_selection(&mut self) {
        self.selected_index = None;
    }

    /// Get filtered repositories based on filter query
    pub fn filtered_repositories(&self) -> Vec<(usize, &RepositoryEntry)> {
        if self.filter_query.is_empty() {
            return self
                .repositories
                .iter()
                .enumerate()
                .collect();
        }

        let query = self.filter_query.to_lowercase();
        self.repositories
            .iter()
            .enumerate()
            .filter(|(_, repo)| {
                repo.name.to_lowercase().contains(&query)
                    || repo
                        .path
                        .to_string_lossy()
                        .to_lowercase()
                        .contains(&query)
            })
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

    /// Sort repositories alphabetically by name
    fn sort_repositories(&mut self) {
        self.repositories.sort_by(|a, b| a.name.cmp(&b.name));
    }

    /// Refresh the current branch for all repositories
    pub fn refresh_all_branches(&mut self) {
        for repo in &mut self.repositories {
            let _ = repo.refresh_branch();
        }
    }

    /// Load repositories from paths
    pub fn load_repositories(&mut self, paths: Vec<PathBuf>) {
        for path in paths {
            if GitRepository::is_valid_repo(&path) {
                self.add_repository(path);
            }
        }
    }
}

impl Default for RepoModel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_model() {
        let model = RepoModel::new();
        assert!(model.repositories.is_empty());
        assert!(model.selected_index.is_none());
        assert_eq!(model.filter_query, "");
        assert!(!model.loading);
    }

    #[test]
    fn test_add_repository() {
        let mut model = RepoModel::new();
        let path = PathBuf::from("/test/repo");
        model.add_repository(path.clone());

        assert_eq!(model.repositories.len(), 1);
        assert_eq!(model.repositories[0].path, path);
    }

    #[test]
    fn test_add_duplicate_repository() {
        let mut model = RepoModel::new();
        let path = PathBuf::from("/test/repo");
        model.add_repository(path.clone());
        model.add_repository(path.clone());

        assert_eq!(model.repositories.len(), 1);
    }

    #[test]
    fn test_remove_repository() {
        let mut model = RepoModel::new();
        let path = PathBuf::from("/test/repo");
        model.add_repository(path.clone());
        assert_eq!(model.repositories.len(), 1);

        model.remove_repository(&path);
        assert_eq!(model.repositories.len(), 0);
    }

    #[test]
    fn test_select_repository() {
        let mut model = RepoModel::new();
        let path1 = PathBuf::from("/test/repo1");
        let path2 = PathBuf::from("/test/repo2");
        model.add_repository(path1.clone());
        model.add_repository(path2.clone());

        model.select_repository(&path1);
        assert!(model.selected_index.is_some());
        assert_eq!(model.selected_repository().unwrap().path, path1);
    }

    #[test]
    fn test_filter_repositories() {
        let mut model = RepoModel::new();
        model.add_repository(PathBuf::from("/test/repo1"));
        model.add_repository(PathBuf::from("/test/another"));

        model.set_filter("repo".to_string());
        let filtered = model.filtered_repositories();
        assert_eq!(filtered.len(), 1);

        model.clear_filter();
        let all = model.filtered_repositories();
        assert_eq!(all.len(), 2);
    }
}
