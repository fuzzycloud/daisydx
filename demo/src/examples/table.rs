use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    div { class: "overflow-x-auto w-full",
     Table { variants: vec![TableVariant::Zebra],
      caption { class: "text-left mb-3", "This week's planting plan" }
      thead { tr { th { scope: "col", "Plant" } th { scope: "col", "Location" } th { scope: "col", "Seeds" } } }
      tbody { tr { th { scope: "row", "Basil" } td { "Windowsill" } td { "12" } } tr { th { scope: "row", "Marigold" } td { "Patio" } td { "24" } } }
     }
    }
    }
}
