use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut enabled = use_signal(|| false);
    rsx! {
    div { class: "example-stack",
     Swap { label: "Enable garden reminders", checked: enabled(), variants: vec![SwapVariant::Rotate], class: "text-4xl",
      on: rsx! { "☀" }, off: rsx! { "☾" }, onchange: move |event: FormEvent| enabled.set(event.checked()) }
     p { role: "status", "Reminders enabled: {enabled}" }
    }
    }
}
