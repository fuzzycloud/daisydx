use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    div { class: "space-y-3 w-full",
     Alert { variants: vec![AlertVariant::Success], "Your garden notes were saved." }
     Alert { variants: vec![AlertVariant::Warning, AlertVariant::Outline], "Frost is forecast tonight. Move tender plants inside." }
    }
    }
}
