use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    p { "Make room to " TextRotate { label: "sow, grow, and bloom", lines: vec!["sow".into(), "grow".into(), "bloom".into()], class: "font-bold text-primary" } }
    }
}
