use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Footer { class: "bg-base-100 rounded-box p-6",
     nav { FooterTitle { "Garden guides" } dioxus::prelude::Link { class: "link", to: "/components/calendar", "Calendar" } dioxus::prelude::Link { class: "link", to: "/getting-started", "Getting started" } }
     nav { FooterTitle { "About" } dioxus::prelude::Link { class: "link", to: "/platforms", "Platforms" } }
    }
    }
}
