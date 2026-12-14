use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Dropdown { id: "garden-actions", trigger: rsx! { "Garden actions" },
     div { class: "flex flex-col gap-3",
      dioxus::prelude::Link { to: "/components/input", class: "link", "Edit garden name" }
      dioxus::prelude::Link { to: "/components/calendar", class: "link", "Choose a planting date" }
     }
    }
    }
}
