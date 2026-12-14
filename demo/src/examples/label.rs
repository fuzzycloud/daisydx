use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    div { class: "example-stack",
     Label { r#for: "label-name", "Garden name" }
     Input { id: "label-name", placeholder: "Patio pots" }
     FloatingLabel { span { "Plant nickname" } Input { placeholder: "Plant nickname", "aria-label": "Plant nickname" } }
    }
    }
}
