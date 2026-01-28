use crate::components::{button::Button, list_item::ListItem};
use crate::models::{BranchModel, CommitModel, RepoModel};
use gpui::prelude::FluentBuilder;
use gpui::*;

pub struct SidebarView {
    repo_model: Model<RepoModel>,
    branch_model: Model<BranchModel>,
    commit_model: Model<CommitModel>,
}

impl SidebarView {
    pub fn new(
        repo_model: Model<RepoModel>,
        branch_model: Model<BranchModel>,
        commit_model: Model<CommitModel>,
        cx: &mut ViewContext<Self>,
    ) -> Self {
        // Subscribe to model changes
        cx.observe(&repo_model, |_, _, cx| cx.notify()).detach();

        Self {
            repo_model,
            branch_model,
            commit_model,
        }
    }

    fn select_repository(&mut self, index: usize, cx: &mut ViewContext<Self>) {
        self.repo_model.update(cx, |model, _cx| {
            model.select_by_index(index);
        });

        // Load branches and commits for the selected repository
        if let Some(selected_repo) = self.repo_model.read(cx).selected_repository() {
            let repo_path = selected_repo.path.clone();

            // Load branches
            self.branch_model.update(cx, |model, _cx| {
                model.set_loading(true);
                if let Err(e) = model.load_branches(repo_path.clone()) {
                    log::error!("Failed to load branches: {}", e);
                    model.set_error(Some(format!("Failed to load branches: {}", e)));
                }
            });

            // Load commits
            self.commit_model.update(cx, |model, _cx| {
                model.set_loading(true);
                if let Err(e) = model.load_commits(repo_path) {
                    log::error!("Failed to load commits: {}", e);
                    model.set_error(Some(format!("Failed to load commits: {}", e)));
                }
            });
        }

        cx.notify();
    }
}

impl Render for SidebarView {
    fn render(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let repo_model = self.repo_model.read(cx);
        let filtered_repos = repo_model.filtered_repositories();
        let selected_index = repo_model.selected_index;
        let is_empty = filtered_repos.is_empty();

        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                // Header
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .border_b_1()
                    .border_color(rgb(0x3e3e3e))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .child("Repositories"),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(Button::new("Add").on_click(|_event, _cx| {
                                log::info!("Add repository clicked");
                                // TODO: Implement file picker dialog
                            }))
                            .child(Button::new("Scan").on_click(|_event, _cx| {
                                log::info!("Scan directory clicked");
                                // TODO: Implement directory picker and scanning
                            })),
                    ),
            )
            .child(
                // Repository list
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .children(filtered_repos.into_iter().map(|(index, repo)| {
                        let is_selected = selected_index == Some(index);
                        let branch_label = repo
                            .current_branch
                            .as_ref()
                            .map(|b| format!("on {}", b))
                            .unwrap_or_else(|| "no branch".to_string());

                        ListItem::new(repo.name.clone())
                            .sublabel(branch_label)
                            .selected(is_selected)
                            .on_click(cx.listener(move |view, _event: &MouseDownEvent, cx| {
                                view.select_repository(index, cx);
                            }))
                    })),
            )
            .when(is_empty, |this| {
                this.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .p_4()
                        .text_sm()
                        .text_color(rgb(0x888888))
                        .child("No repositories found"),
                )
            })
    }
}
