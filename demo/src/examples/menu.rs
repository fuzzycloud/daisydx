use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Menu { class: "bg-base-100 rounded-box w-64", "aria-label": "Garden navigation",
     MenuTitle { "Your garden" }
     li { dioxus::prelude::Link { to: "/components/calendar", "Planting calendar" } }
     li { dioxus::prelude::Link { to: "/components/input", "Garden details" } }
     li { dioxus::prelude::Link { to: "/components/checkbox", "Reminders" } }
    }
    }
}
