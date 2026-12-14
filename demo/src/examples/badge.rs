use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    div { class: "example-row",
     Badge { variants: vec![BadgeVariant::Success], "Growing" }
     Badge { variants: vec![BadgeVariant::Warning, BadgeVariant::Outline], "Needs water" }
     Badge { variants: vec![BadgeVariant::Lg, BadgeVariant::Soft, BadgeVariant::Primary], "New variety" }
    }
    }
}
