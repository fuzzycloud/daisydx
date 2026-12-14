use dioxus::prelude::*;

/// Props for a controlled modal drawer. The main page stays outside this component.
#[derive(Props, Clone, PartialEq)]
pub struct DrawerProps {
    /// Stable document-unique dialog ID.
    pub id: String,
    /// Controlled visibility. Parent updates this in onclose.
    pub open: bool,
    /// ID of the visible panel heading.
    pub labelled_by: String,
    /// Called after native dismissal, including Escape and backdrop activation.
    pub onclose: EventHandler<()>,
    /// Panel content, including a visible close action. Mounted only while open.
    pub children: Element,
    /// Place the panel at the inline end instead of the start.
    #[props(default)]
    pub end: bool,
    /// Additional classes on the panel content.
    #[props(default = "bg-base-100 text-base-content p-6 w-80 min-h-full".into())]
    pub class: String,
}

/// Native modal dialog containing DaisyUI drawer structure for focus and inertness.
pub fn Drawer(props: DrawerProps) -> Element {
    use_effect(use_reactive((&props.id, &props.open), move |(id, open)| {
        crate::platform::sync_dialog(id, open, props.onclose);
    }));
    let close_id = props.id.clone();
    rsx! { dialog { id: props.id, class: "modal p-0", "aria-labelledby": props.labelled_by,
        if props.open {
        div { class: if props.end { "drawer drawer-end w-full h-full" } else { "drawer w-full h-full" },
            input { class: "drawer-toggle", r#type: "checkbox", checked: true, tabindex: -1, "aria-hidden": "true" }
            div { class: "drawer-side !visible !opacity-100 !pointer-events-auto",
                button { r#type: "button", class: "drawer-overlay", tabindex: -1, "aria-label": "Close drawer",
                    onclick: move |_| crate::platform::close_dialog(close_id.clone()) }
                div { class: props.class, {props.children} }
            }
        }
        }
    } }
}
