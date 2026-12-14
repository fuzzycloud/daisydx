use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Dock { class: "!relative !inset-auto !z-0 bg-base-100", "aria-label": "Garden destinations",
     dioxus::prelude::Link { to: "/", class: "dock-active", "aria-current": "page", span { "✿" } DockLabel { "Garden" } }
     dioxus::prelude::Link { to: "/components/calendar", span { "▦" } DockLabel { "Calendar" } }
     dioxus::prelude::Link { to: "/components/list", span { "☷" } DockLabel { "Notes" } }
    }
    }
}
