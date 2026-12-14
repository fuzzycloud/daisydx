use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    div { class: "example-stack w-full max-w-md",
     label { "Planting progress" }
     Progress { label: "Planting progress", value: 65.0, variants: vec![ProgressVariant::Primary], class: "w-full" }
     p { "65 of 100 seeds planted" }
     Progress { label: "Preparing next bed", class: "w-full" }
    }
    }
}
