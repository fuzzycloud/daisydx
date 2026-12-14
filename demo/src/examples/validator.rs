use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    div { class: "example-stack",
     label { r#for: "garden-handle", "Garden handle" }
     Validator { id: "garden-handle", name: "handle", described_by: "garden-handle-help", required: true, pattern: "[a-z][a-z][a-z]+", placeholder: "mygarden" }
     ValidatorHint { id: "garden-handle-help", "Use at least three lowercase letters." }
    }
    }
}
