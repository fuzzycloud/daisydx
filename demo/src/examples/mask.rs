use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    div { class: "example-row",
     Mask { variants: vec![MaskVariant::Squircle], class: "w-28 h-28 bg-primary text-primary-content grid place-content-center", "✿" }
     Mask { variants: vec![MaskVariant::Hexagon], class: "w-28 h-28 bg-warning grid place-content-center", "✿" }
    }
    }
}
