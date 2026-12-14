use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    MockupCode { class: "w-full", pre { "data-prefix": "$", code { "cargo check -p daisydx" } } pre { "data-prefix": ">", code { "Registry publication is still pending." } } }
    }
}
