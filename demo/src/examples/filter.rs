use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Filter { class: "flex gap-2", "aria-label": "Plant type",
     input { class: "btn filter-reset", r#type: "reset", value: "All" }
     input { class: "btn", r#type: "radio", name: "plant-type", value: "herbs", "aria-label": "Herbs" }
     input { class: "btn", r#type: "radio", name: "plant-type", value: "flowers", "aria-label": "Flowers" }
    }
    }
}
