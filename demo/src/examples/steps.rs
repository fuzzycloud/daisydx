use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Steps { class: "w-full",
     Step { variants: vec![StepVariant::Primary], "Choose seeds" }
     Step { variants: vec![StepVariant::Primary], "Prepare soil" }
     Step { "aria-current": "step", "Plant" }
     Step { "Watch it grow" }
    }
    }
}
