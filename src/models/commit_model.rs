use crate::git::CommitInfo;
use chrono::{DateTime, Local, Utc};
use std::path::PathBuf;

pub struct CommitModel {
    pub repository_path: Option<PathBuf>,
    pub commits: Vec<CommitInfo>,
    pub loading: bool,
    pub error: Option<String>,
    pub limit: usize,
}

impl CommitModel {
    pub fn new() -> Self {
        Self {
            repository_path: None,
            commits: Vec::new(),
            loading: false,
            error: None,
            limit: 100,
        }
    }

    pub fn load_commits(&mut self, repo_path: PathBuf) -> anyhow::Result<()> {
        use crate::git::GitRepository;

        self.loading = true;
        self.error = None;
        self.repository_path = Some(repo_path.clone());

        let repo = GitRepository::open(&repo_path)?;
        self.commits = repo.get_commits(self.limit)?;

        self.loading = false;
        Ok(())
    }

    /// Clear the commit list
    pub fn clear(&mut self) {
        self.repository_path = None;
        self.commits.clear();
        self.error = None;
        self.loading = false;
    }

    /// Set the commit limit
    pub fn set_limit(&mut self, limit: usize) {
        self.limit = limit;
    }

    /// Get a commit by index
    pub fn get_commit(&self, index: usize) -> Option<&CommitInfo> {
        self.commits.get(index)
    }

    /// Format a commit timestamp as a relative time string
    pub fn format_relative_time(timestamp: &DateTime<Utc>) -> String {
        let now = Utc::now();
        let duration = now.signed_duration_since(*timestamp);

        if duration.num_seconds() < 60 {
            "just now".to_string()
        } else if duration.num_minutes() < 60 {
            let mins = duration.num_minutes();
            format!("{} minute{} ago", mins, if mins == 1 { "" } else { "s" })
        } else if duration.num_hours() < 24 {
            let hours = duration.num_hours();
            format!("{} hour{} ago", hours, if hours == 1 { "" } else { "s" })
        } else if duration.num_days() < 7 {
            let days = duration.num_days();
            format!("{} day{} ago", days, if days == 1 { "" } else { "s" })
        } else if duration.num_weeks() < 4 {
            let weeks = duration.num_weeks();
            format!("{} week{} ago", weeks, if weeks == 1 { "" } else { "s" })
        } else if duration.num_days() < 365 {
            let months = duration.num_days() / 30;
            format!("{} month{} ago", months, if months == 1 { "" } else { "s" })
        } else {
            let years = duration.num_days() / 365;
            format!("{} year{} ago", years, if years == 1 { "" } else { "s" })
        }
    }

    /// Format a commit timestamp as an absolute time string
    pub fn format_absolute_time(timestamp: &DateTime<Utc>) -> String {
        let local: DateTime<Local> = timestamp.with_timezone(&Local);
        local.format("%Y-%m-%d %H:%M:%S").to_string()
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

    /// Get commit count
    pub fn commit_count(&self) -> usize {
        self.commits.len()
    }

    /// Check if there are more commits to load
    pub fn has_more(&self) -> bool {
        self.commits.len() >= self.limit
    }
}

impl Default for CommitModel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn test_new_model() {
        let model = CommitModel::new();
        assert!(model.repository_path.is_none());
        assert!(model.commits.is_empty());
        assert!(!model.loading);
        assert_eq!(model.limit, 100);
    }

    #[test]
    fn test_clear() {
        let mut model = CommitModel::new();
        model.commits = vec![CommitInfo {
            hash: "abc123".to_string(),
            short_hash: "abc123".to_string(),
            message: "Test commit".to_string(),
            author: "Test Author".to_string(),
            timestamp: Utc::now(),
        }];

        model.clear();
        assert!(model.commits.is_empty());
        assert!(model.repository_path.is_none());
    }

    #[test]
    fn test_set_limit() {
        let mut model = CommitModel::new();
        model.set_limit(50);
        assert_eq!(model.limit, 50);
    }

    #[test]
    fn test_format_relative_time() {
        let now = Utc::now();

        // Just now
        let result = CommitModel::format_relative_time(&now);
        assert_eq!(result, "just now");

        // Minutes ago
        let minutes_ago = now - Duration::minutes(5);
        let result = CommitModel::format_relative_time(&minutes_ago);
        assert!(result.contains("minute"));

        // Hours ago
        let hours_ago = now - Duration::hours(3);
        let result = CommitModel::format_relative_time(&hours_ago);
        assert!(result.contains("hour"));

        // Days ago
        let days_ago = now - Duration::days(2);
        let result = CommitModel::format_relative_time(&days_ago);
        assert!(result.contains("day"));

        // Weeks ago
        let weeks_ago = now - Duration::weeks(2);
        let result = CommitModel::format_relative_time(&weeks_ago);
        assert!(result.contains("week"));
    }

    #[test]
    fn test_format_absolute_time() {
        let timestamp = Utc::now();
        let result = CommitModel::format_absolute_time(&timestamp);
        assert!(result.contains("-")); // Date separator
        assert!(result.contains(":")); // Time separator
    }

    #[test]
    fn test_get_commit() {
        let mut model = CommitModel::new();
        model.commits = vec![CommitInfo {
            hash: "abc123".to_string(),
            short_hash: "abc123".to_string(),
            message: "Test commit".to_string(),
            author: "Test Author".to_string(),
            timestamp: Utc::now(),
        }];

        let commit = model.get_commit(0);
        assert!(commit.is_some());
        assert_eq!(commit.unwrap().message, "Test commit");

        let no_commit = model.get_commit(1);
        assert!(no_commit.is_none());
    }

    #[test]
    fn test_commit_count() {
        let mut model = CommitModel::new();
        assert_eq!(model.commit_count(), 0);

        model.commits = vec![
            CommitInfo {
                hash: "abc123".to_string(),
                short_hash: "abc123".to_string(),
                message: "Test commit 1".to_string(),
                author: "Test Author".to_string(),
                timestamp: Utc::now(),
            },
            CommitInfo {
                hash: "def456".to_string(),
                short_hash: "def456".to_string(),
                message: "Test commit 2".to_string(),
                author: "Test Author".to_string(),
                timestamp: Utc::now(),
            },
        ];
        assert_eq!(model.commit_count(), 2);
    }

    #[test]
    fn test_has_more() {
        let mut model = CommitModel::new();
        model.set_limit(2);
        assert!(!model.has_more());

        model.commits = vec![
            CommitInfo {
                hash: "abc123".to_string(),
                short_hash: "abc123".to_string(),
                message: "Test commit 1".to_string(),
                author: "Test Author".to_string(),
                timestamp: Utc::now(),
            },
            CommitInfo {
                hash: "def456".to_string(),
                short_hash: "def456".to_string(),
                message: "Test commit 2".to_string(),
                author: "Test Author".to_string(),
                timestamp: Utc::now(),
            },
        ];
        assert!(model.has_more());
    }
}
