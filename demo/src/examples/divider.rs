use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    div { class: "w-full max-w-md", p { "Planting notes" } Divider { "Next season" } p { "Plans for the spring beds" } }
    }
}
