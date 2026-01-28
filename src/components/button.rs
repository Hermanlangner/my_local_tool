use gpui::*;

pub struct Button {
    label: SharedString,
    on_click: Option<Box<dyn Fn(&MouseDownEvent, &mut WindowContext) + 'static>>,
}

impl Button {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            on_click: None,
        }
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut WindowContext) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl IntoElement for Button {
    type Element = Div;

    fn into_element(self) -> Self::Element {
        let on_click = self.on_click;

        let element = div()
            .px_3()
            .py_1()
            .rounded_md()
            .bg(rgb(0x3e3e3e))
            .hover(|this| this.bg(rgb(0x4e4e4e)))
            .cursor_pointer()
            .child(div().text_sm().child(self.label));

        if let Some(handler) = on_click {
            element.on_mouse_down(gpui::MouseButton::Left, move |event, cx| handler(event, cx))
        } else {
            element
        }
    }
}
