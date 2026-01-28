use crate::components::button::Button;
use crate::models::{BranchModel, CommitModel, RepoModel};
use gpui::prelude::FluentBuilder;
use gpui::*;

pub struct BranchListView {
    repo_model: Model<RepoModel>,
    branch_model: Model<BranchModel>,
    commit_model: Model<CommitModel>,
}

impl BranchListView {
    pub fn new(
        repo_model: Model<RepoModel>,
        branch_model: Model<BranchModel>,
        commit_model: Model<CommitModel>,
        cx: &mut ViewContext<Self>,
    ) -> Self {
        // Subscribe to model changes
        cx.observe(&branch_model, |_, _, cx| cx.notify()).detach();
        cx.observe(&repo_model, |_, _, cx| cx.notify()).detach();

        Self {
            repo_model,
            branch_model,
            commit_model,
        }
    }

    fn checkout_branch(&mut self, branch_name: String, cx: &mut ViewContext<Self>) {
        let branch_model = self.branch_model.clone();
        let commit_model = self.commit_model.clone();
        let repo_model = self.repo_model.clone();

        cx.spawn(|_view, mut cx| async move {
            // Checkout the branch
            let result = branch_model.update(&mut cx, |model, _cx| {
                model.checkout_branch(&branch_name)
            });

            match result {
                Ok(_) => {
                    log::info!("Checked out branch: {}", branch_name);

                    // Reload commits for the new branch
                    if let Some(repo_path) = branch_model.read_with(&cx, |model, _cx| {
                        model.repository_path.clone()
                    }).ok().flatten() {
                        let _ = commit_model.update(&mut cx, |model, _cx| {
                            model.load_commits(repo_path)
                        });
                    }

                    // Update the current branch in the repo model
                    let _ = repo_model.update(&mut cx, |model, _cx| {
                        if let Some(selected_repo) = model.selected_repository_mut() {
                            let _ = selected_repo.refresh_branch();
                        }
                    });
                }
                Err(e) => {
                    log::error!("Failed to checkout branch {}: {}", branch_name, e);
                    let _ = branch_model.update(&mut cx, |model, _cx| {
                        model.set_error(Some(format!("Failed to checkout: {}", e)));
                    });
                }
            }
        })
        .detach();
    }
}

impl Render for BranchListView {
    fn render(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let branch_model = self.branch_model.read(cx);
        let filtered_branches = branch_model.filtered_branches();
        let current_branch = branch_model.current_branch.clone();
        let (local_count, remote_count) = branch_model.branch_counts();

        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                // Header
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_3()
                    .border_b_1()
                    .border_color(rgb(0x3e3e3e))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .child("Branches"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x888888))
                            .child(format!("{} local, {} remote", local_count, remote_count)),
                    ),
            )
            .child(
                // Branch list
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .when(branch_model.loading, |this: Div| {
                        this.child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .p_4()
                                .text_sm()
                                .text_color(rgb(0x888888))
                                .child("Loading branches..."),
                        )
                    })
                    .when(!branch_model.loading && filtered_branches.is_empty(), |this: Div| {
                        this.child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .p_4()
                                .text_sm()
                                .text_color(rgb(0x888888))
                                .child("No branches found"),
                        )
                    })
                    .children(filtered_branches.into_iter().map(|branch| {
                        let is_current = current_branch.as_ref() == Some(&branch.name);
                        let branch_type = if branch.is_remote { "remote" } else { "local" };
                        let branch_name = branch.name.clone();

                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .py_2()
                            .bg(if is_current {
                                rgb(0x3e3e3e)
                            } else {
                                rgb(0x1e1e1e)
                            })
                            .hover(|this| this.bg(rgb(0x2e2e2e)))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .flex_1()
                                    .child(
                                        div()
                                            .text_sm()
                                            .child(branch.name.clone())
                                            .when(is_current, |this: Div| {
                                                this.font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(0x4ec9b0))
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0x888888))
                                            .child(branch_type),
                                    ),
                            )
                            .when(!is_current && !branch.is_remote, |this: Div| {
                                this.child(Button::new("Checkout").on_click({
                                    let branch_name = branch_name.clone();
                                    move |_event, _cx| {
                                        log::info!("Checkout clicked for branch: {}", branch_name);
                                        // TODO: Implement checkout - need to access view context
                                    }
                                }))
                            })
                    })),
            )
            .when_some(branch_model.error.as_ref(), |this, error| {
                this.child(
                    div()
                        .p_3()
                        .bg(rgb(0x5a1e1e))
                        .border_t_1()
                        .border_color(rgb(0x8e3e3e))
                        .text_xs()
                        .text_color(rgb(0xf48771))
                        .child(error.clone()),
                )
            })
    }
}
