use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Breadcrumbs { "aria-label": "Breadcrumb", ol {
     li { dioxus::prelude::Link { to: "/", "Home" } }
     li { dioxus::prelude::Link { to: "/components/card", "Components" } }
     li { span { "aria-current": "page", "Breadcrumbs" } }
    } }
    }
}
