use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut month = use_signal(|| "2026-12".to_string());
    let mut selected = use_signal(|| "2026-12-14".to_string());
    rsx! {
    div { class: "example-stack",
     Calendar { id: "planting-calendar", month: month(), value: selected(),
      min: "2026-11-01", max: "2027-02-28",
      onmonthchange: move |value| month.set(value), onselect: move |value| selected.set(value)
     }
     p { role: "status", "Planting date: {selected}" }
    }
    }
}
