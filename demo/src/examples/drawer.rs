use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
    div {
     Button { color: ButtonColor::Primary, onclick: move |_| open.set(true), "Open garden drawer" }
     Drawer { id: "garden-drawer", open: open(), labelled_by: "garden-drawer-heading", onclose: move |_| open.set(false),
      h2 { id: "garden-drawer-heading", "Garden tools" }
      p { "A modal side panel. The rest of the page stays inert while this is open." }
      Menu { li { dioxus::prelude::Link { to: "/components/calendar", "Planting calendar" } } li { dioxus::prelude::Link { to: "/components/checkbox", "Reminders" } } }
      form { method: "dialog", Button { r#type: "submit", "Close drawer" } }
     }
    }
    }
}
