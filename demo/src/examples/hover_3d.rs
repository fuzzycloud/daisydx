use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Hover3d { div { class: "bg-base-100 rounded-box p-8", h3 { "First bloom" } p { "A decorative effect for a quiet moment." } } }
    }
}
