use crate::{InputColor, InputSize, theme::classes};
use dioxus::prelude::*;

/// Props for a native text input.
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Semantic color.
    pub color: Option<InputColor>,
    /// Visual size.
    pub size: Option<InputSize>,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Fires on each native text edit.
    #[props(default)]
    pub oninput: EventHandler<FormEvent>,
    /// Fires when the native input commits its value.
    #[props(default)]
    pub onchange: EventHandler<FormEvent>,
    /// Native input attributes and events. Omit value for an uncontrolled input;
    /// pass value and oninput for a controlled input. Use a native label.
    #[props(extends = GlobalAttributes, extends = input)]
    pub attributes: Vec<Attribute>,
}

/// A DaisyUI input preserving native value, validation, and form semantics.
/// Intended for text-like types; use native checkboxes/radios for those controls.
pub fn Input(props: InputProps) -> Element {
    let class = classes(
        "input",
        &[
            props.color.map(InputColor::class),
            props.size.map(InputSize::class),
        ],
        &props.class,
    );
    rsx! { input { class,
        oninput: move |event| { props.oninput.call(event); },
        onchange: move |event| { props.onchange.call(event); },
        ..props.attributes
    } }
}
