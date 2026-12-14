use crate::{ButtonColor, ButtonSize, ButtonStyle, theme::classes};
use dioxus::prelude::*;

/// A native button. Defaults to `type="button"` to avoid accidental submission.
/// Native button attributes and event handlers are forwarded unchanged.
#[derive(Props, Clone, PartialEq)]
pub struct ButtonProps {
    /// Button contents; supply an accessible label for icon-only buttons.
    pub children: Element,
    /// Semantic color.
    pub color: Option<ButtonColor>,
    /// Surface treatment.
    pub variant: Option<ButtonStyle>,
    /// Visual size.
    pub size: Option<ButtonSize>,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Native type (`button`, `submit`, or `reset`).
    #[props(default = "button".into())]
    pub r#type: String,
    /// Pointer and keyboard-generated native click events.
    #[props(default)]
    pub onclick: EventHandler<MouseEvent>,
    /// Native button attributes, including disabled, name, value, and events.
    #[props(extends = GlobalAttributes, extends = button)]
    pub attributes: Vec<Attribute>,
}

/// Render a typed DaisyUI button.
pub fn Button(props: ButtonProps) -> Element {
    let class = classes(
        "btn",
        &[
            props.color.map(ButtonColor::class),
            props.variant.map(ButtonStyle::class),
            props.size.map(ButtonSize::class),
        ],
        &props.class,
    );
    rsx! { button { class, r#type: props.r#type, onclick: move |event| { props.onclick.call(event); }, ..props.attributes, {props.children} } }
}
