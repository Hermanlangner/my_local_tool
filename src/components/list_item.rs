use gpui::prelude::FluentBuilder;
use gpui::*;

pub struct ListItem {
    label: SharedString,
    sublabel: Option<SharedString>,
    is_selected: bool,
    on_click: Option<Box<dyn Fn(&MouseDownEvent, &mut WindowContext) + 'static>>,
}

impl ListItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            sublabel: None,
            is_selected: false,
            on_click: None,
        }
    }

    pub fn sublabel(mut self, sublabel: impl Into<SharedString>) -> Self {
        self.sublabel = Some(sublabel.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.is_selected = selected;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut WindowContext) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl IntoElement for ListItem {
    type Element = Div;

    fn into_element(self) -> Self::Element {
        let on_click = self.on_click;
        let bg_color = if self.is_selected {
            rgb(0x3e3e3e)
        } else {
            rgb(0x1e1e1e)
        };

        let element = div()
            .px_3()
            .py_2()
            .flex()
            .flex_col()
            .gap_1()
            .bg(bg_color)
            .hover(|this| this.bg(rgb(0x2e2e2e)))
            .cursor_pointer()
            .child(div().text_sm().child(self.label))
            .when_some(self.sublabel, |this: Div, sublabel| {
                this.child(div().text_xs().text_color(rgb(0x888888)).child(sublabel))
            });

        if let Some(handler) = on_click {
            element.on_mouse_down(gpui::MouseButton::Left, move |event, cx| handler(event, cx))
        } else {
            element
        }
    }
}
