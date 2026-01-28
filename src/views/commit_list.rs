use crate::git::CommitInfo;
use crate::models::CommitModel;
use gpui::prelude::FluentBuilder;
use gpui::*;

pub struct CommitListView {
    commit_model: Model<CommitModel>,
}

impl CommitListView {
    pub fn new(commit_model: Model<CommitModel>, cx: &mut ViewContext<Self>) -> Self {
        // Subscribe to model changes
        cx.observe(&commit_model, |_, _, cx| cx.notify()).detach();

        Self { commit_model }
    }

    fn render_commit(&self, commit: &CommitInfo) -> impl IntoElement {
        let relative_time = CommitModel::format_relative_time(&commit.timestamp);

        div()
            .flex()
            .flex_col()
            .gap_1()
            .px_3()
            .py_2()
            .border_b_1()
            .border_color(rgb(0x2e2e2e))
            .hover(|this| this.bg(rgb(0x252525)))
            .child(
                // First line: commit message
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .child(commit.message.clone()),
            )
            .child(
                // Second line: author and time
                div()
                    .flex()
                    .gap_2()
                    .text_xs()
                    .text_color(rgb(0x888888))
                    .child(commit.author.clone())
                    .child("•")
                    .child(relative_time),
            )
            .child(
                // Third line: commit hash
                div()
                    .text_xs()
                    .text_color(rgb(0x666666))
                    .font_family("monospace")
                    .child(commit.short_hash.clone()),
            )
    }
}

impl Render for CommitListView {
    fn render(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let commit_model = self.commit_model.read(cx);
        let commits = &commit_model.commits;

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
                            .child("Commit History"),
                    )
                    .when(!commits.is_empty(), |this| {
                        this.child(
                            div()
                                .text_xs()
                                .text_color(rgb(0x888888))
                                .child(format!("{} commits", commits.len())),
                        )
                    }),
            )
            .child(
                // Commit list
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .when(commit_model.loading, |this: Div| {
                        this.child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .p_4()
                                .text_sm()
                                .text_color(rgb(0x888888))
                                .child("Loading commits..."),
                        )
                    })
                    .when(!commit_model.loading && commits.is_empty(), |this: Div| {
                        this.child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .p_4()
                                .text_sm()
                                .text_color(rgb(0x888888))
                                .child("No commits found"),
                        )
                    })
                    .children(commits.iter().map(|commit| self.render_commit(commit))),
            )
            .when_some(commit_model.error.as_ref(), |this, error| {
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
