use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    RadialProgress { label: "Seeds planted", value: 75.0, class: "text-primary", size: "7rem", thickness: "0.6rem" }
    }
}
