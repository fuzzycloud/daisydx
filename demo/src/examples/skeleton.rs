use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    div { class: "example-stack", "aria-busy": "true", "aria-label": "Loading plant card",
     Skeleton { class: "h-28 w-60" } Skeleton { class: "h-4 w-40" } Skeleton { class: "h-4 w-56" }
     span { class: "sr-only", "Loading plant card" }
    }
    }
}
