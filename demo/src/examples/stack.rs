use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Stack { class: "w-64",
     div { class: "bg-primary text-primary-content rounded-box p-8", "Garden notes" }
     div { class: "bg-secondary rounded-box p-8", "Earlier notes" }
     div { class: "bg-accent rounded-box p-8", "Archived notes" }
    }
    }
}
