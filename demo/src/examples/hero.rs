use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Hero { class: "bg-base-100 rounded-box min-h-64",
     HeroContent { class: "text-center", div { h2 { "Make room for a little green." } p { class: "py-4", "Start with one pot and one seed." } dioxus::prelude::Link { class: "btn btn-primary", to: "/getting-started", "Start a garden" } } }
    }
    }
}
