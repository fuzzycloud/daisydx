use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Collapse { variant: DisclosureStyle::Plus, title: rsx! { "What is companion planting?" }, class: "bg-base-100",
     p { "Grow plants together when their needs and habits complement each other." }
    }
    }
}
