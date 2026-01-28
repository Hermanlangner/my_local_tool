use gpui::prelude::FluentBuilder;
use gpui::*;

pub struct SearchBar {
    query: String,
}

impl SearchBar {
    pub fn new() -> Self {
        Self {
            query: String::new(),
        }
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn set_query(&mut self, query: String, cx: &mut ViewContext<Self>) {
        self.query = query;
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut ViewContext<Self>) {
        self.query.clear();
        cx.notify();
    }
}

impl Render for SearchBar {
    fn render(&mut self, _cx: &mut ViewContext<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_2()
            .p_2()
            .bg(rgb(0x2e2e2e))
            .rounded_md()
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x888888))
                    .child("🔍"),
            )
            .child(
                div()
                    .flex_1()
                    .text_sm()
                    .when(self.query.is_empty(), |this: Div| {
                        this.text_color(rgb(0x666666)).child("Search...")
                    })
                    .when(!self.query.is_empty(), |this: Div| {
                        this.child(self.query.clone())
                    }),
            )
    }
}

impl Default for SearchBar {
    fn default() -> Self {
        Self::new()
    }
}
