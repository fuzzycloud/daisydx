use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    daisydx::Link { href: "https://dioxuslabs.com/", new_tab: true, class: "link-primary", "Read the Dioxus documentation" }
    }
}
