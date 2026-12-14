use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Join { div { class: "join-item bg-base-100 p-3", "Bed A" } div { class: "join-item bg-base-100 p-3 border-x border-base-300", "Bed B" } div { class: "join-item bg-base-100 p-3", "Bed C" } }
    }
}
