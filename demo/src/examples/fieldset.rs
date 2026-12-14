use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Fieldset { class: "bg-base-100 border border-base-300 rounded-box p-4",
     FieldsetLegend { "Garden details" }
     label { r#for: "fieldset-name", "Garden name" }
     Input { id: "fieldset-name", name: "name", placeholder: "Kitchen herbs" }
     FieldsetLabel { "Use a name you'll recognize." }
    }
    }
}
