use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Megamenu { class: "border border-base-300 rounded-box p-2 bg-base-100",
     button { r#type: "button", "popovertarget": "garden-mega-guides", "Guides" }
     MegamenuContent { id: "garden-mega-guides", "popover": "auto", class: "bg-base-100 rounded-box p-4",
      Menu { li { dioxus::prelude::Link { to: "/components/calendar", "Planting calendar" } } li { dioxus::prelude::Link { to: "/components/list", "Plant care notes" } } }
     }
     MegamenuIndicator {}
    }
    }
}
