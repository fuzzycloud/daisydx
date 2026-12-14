use daisydx::{Button, ButtonColor, Modal};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        Button { color: ButtonColor::Primary, onclick: move |_| open.set(true), "Open garden notes" }
        Modal {
            id: "garden-dialog", labelled_by: "garden-dialog-title", open: open(),
            onclose: move |_| open.set(false),
            h2 { id: "garden-dialog-title", class: "text-xl font-bold", "Garden notes" }
            p { class: "py-4", "Your seedlings are doing well. Remember to turn them toward the light." }
            form { method: "dialog", Button { r#type: "submit", "Close notes" } }
        }
    }
}
