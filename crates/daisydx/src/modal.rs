use dioxus::prelude::*;

/// Props for a controlled native modal dialog.
#[derive(Props, Clone, PartialEq)]
pub struct ModalProps {
    /// Document-unique ID, stable for the lifetime of the component.
    pub id: String,
    /// Whether the dialog should be open.
    pub open: bool,
    /// ID of the visible heading used as its accessible name.
    pub labelled_by: String,
    /// Called when the browser closes the dialog (Escape or a dialog form).
    /// Update the owning open signal to false in this handler.
    pub onclose: EventHandler<()>,
    /// Dialog contents, typically including a heading and close button.
    pub children: Element,
    /// Additional classes for the inner modal box.
    #[props(default)]
    pub class: String,
}

/// Native dialog with modal focus containment, Escape, and focus restoration.
/// Available with the web, desktop, mobile, or webview feature. Requires an
/// HTML renderer supporting HTMLDialogElement.showModal and document evaluation.
pub fn Modal(props: ModalProps) -> Element {
    let state = use_reactive((&props.id, &props.open), move |(id, open)| {
        crate::platform::sync_dialog(id, open, props.onclose);
    });
    use_effect(state);
    rsx! {
        dialog {
            id: props.id,
            class: "modal",
            "aria-labelledby": props.labelled_by,
            div { class: "modal-box {props.class}", {props.children} }
        }
    }
}
