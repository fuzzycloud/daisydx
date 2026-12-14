use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Indicator {
     IndicatorItem { variants: vec![IndicatorItemVariant::Top, IndicatorItemVariant::End], Badge { variants: vec![BadgeVariant::Primary], "3 new" } }
     div { class: "bg-base-100 rounded-box p-8", "Garden notes" }
    }
    }
}
