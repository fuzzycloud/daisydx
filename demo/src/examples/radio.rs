use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Fieldset { class: "bg-base-100 rounded-box p-4",
     FieldsetLegend { "Where will you plant?" }
     label { class: "flex gap-3 items-center", Radio { name: "plant-location", value: "inside", variants: vec![RadioVariant::Primary] } "Indoors" }
     label { class: "flex gap-3 items-center", Radio { name: "plant-location", value: "outside", variants: vec![RadioVariant::Primary] } "Outdoors" }
    }
    }
}
