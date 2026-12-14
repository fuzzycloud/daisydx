use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut enabled = use_signal(|| true);
    rsx! {
    label { class: "flex items-center gap-3",
     Toggle { name: "daily-reminder", checked: enabled(), variants: vec![ToggleVariant::Primary], role: "switch", onchange: move |event: FormEvent| enabled.set(event.checked()) }
     "Daily watering reminder"
    }
    }
}
