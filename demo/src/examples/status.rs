use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Status { label: "Garden sensor online", variants: vec![StatusVariant::Success, StatusVariant::Lg] }
    }
}
