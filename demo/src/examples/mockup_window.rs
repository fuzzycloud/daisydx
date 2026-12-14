use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    MockupWindow { class: "border border-base-300 bg-base-100 w-full", div { class: "border-t border-base-300 p-8 text-center", "Garden notes" } }
    }
}
