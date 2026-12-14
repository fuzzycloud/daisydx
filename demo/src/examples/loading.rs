use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Loading { label: "Loading garden notes", variants: vec![LoadingVariant::Dots, LoadingVariant::Lg] }
    }
}
