use crate::config::AppSettings;
use crate::models::{BranchModel, CommitModel, RepoModel};
use crate::views::{branch_list::BranchListView, commit_list::CommitListView, sidebar::SidebarView};
use gpui::*;
use std::sync::Arc;

pub struct RootView {
    settings: Arc<AppSettings>,
    repo_model: Model<RepoModel>,
    branch_model: Model<BranchModel>,
    commit_model: Model<CommitModel>,
    sidebar_view: View<SidebarView>,
    branch_list_view: View<BranchListView>,
    commit_list_view: View<CommitListView>,
}

impl RootView {
    pub fn new(settings: AppSettings, cx: &mut ViewContext<Self>) -> Self {
        let settings = Arc::new(settings);

        // Create models
        let repo_model = cx.new_model(|_cx| {
            let mut model = RepoModel::new();
            // Load repositories from settings
            let paths = settings.all_repository_paths();
            model.load_repositories(paths);

            // Select the last selected repo if available
            if let Some(last_repo) = &settings.last_selected_repo {
                model.select_repository(last_repo);
            }

            model
        });

        let branch_model = cx.new_model(|_cx| BranchModel::new());
        let commit_model = cx.new_model(|_cx| CommitModel::new());

        // Create views
        let sidebar_view = cx.new_view(|cx| {
            SidebarView::new(repo_model.clone(), branch_model.clone(), commit_model.clone(), cx)
        });

        let branch_list_view = cx.new_view(|cx| {
            BranchListView::new(
                repo_model.clone(),
                branch_model.clone(),
                commit_model.clone(),
                cx,
            )
        });

        let commit_list_view = cx.new_view(|cx| CommitListView::new(commit_model.clone(), cx));

        // Load branches and commits for selected repository if any
        if let Some(selected_repo) = repo_model.read(cx).selected_repository() {
            let repo_path = selected_repo.path.clone();

            // Load branches
            branch_model.update(cx, |model, _cx| {
                if let Err(e) = model.load_branches(repo_path.clone()) {
                    log::error!("Failed to load branches: {}", e);
                    model.set_error(Some(format!("Failed to load branches: {}", e)));
                }
            });

            // Load commits
            commit_model.update(cx, |model, _cx| {
                if let Err(e) = model.load_commits(repo_path) {
                    log::error!("Failed to load commits: {}", e);
                    model.set_error(Some(format!("Failed to load commits: {}", e)));
                }
            });
        }

        Self {
            settings,
            repo_model,
            branch_model,
            commit_model,
            sidebar_view,
            branch_list_view,
            commit_list_view,
        }
    }
}

impl Render for RootView {
    fn render(&mut self, _cx: &mut ViewContext<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .size_full()
            .bg(rgb(0x1e1e1e))
            .text_color(rgb(0xcccccc))
            .child(
                // Sidebar (left panel)
                div()
                    .flex()
                    .flex_col()
                    .w(px(250.0))
                    .h_full()
                    .bg(rgb(0x252525))
                    .border_r_1()
                    .border_color(rgb(0x3e3e3e))
                    .child(self.sidebar_view.clone()),
            )
            .child(
                // Main content area (right side)
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .h_full()
                    .child(
                        // Branch list (middle panel)
                        div()
                            .flex()
                            .flex_col()
                            .w(px(300.0))
                            .h_full()
                            .bg(rgb(0x1e1e1e))
                            .border_r_1()
                            .border_color(rgb(0x3e3e3e))
                            .child(self.branch_list_view.clone()),
                    )
                    .child(
                        // Commit list (right panel)
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .h_full()
                            .bg(rgb(0x1e1e1e))
                            .child(self.commit_list_view.clone()),
                    ),
            )
    }
}
