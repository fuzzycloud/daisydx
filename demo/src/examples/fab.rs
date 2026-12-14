use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut action = use_signal(|| "Choose an action");
    rsx! {
    div { class: "example-stack",
     Fab { class: "!relative !inset-auto !z-0 min-h-48",
      button { tabindex: 0, r#type: "button", class: "btn btn-circle btn-primary", "aria-label": "Open quick actions", "+" }
      Button { onclick: move |_| action.set("New note selected"), "New note" }
      Button { onclick: move |_| action.set("Watering selected"), "Water plants" }
     }
     p { role: "status", "{action}" }
    }
    }
}
