use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut remaining = use_signal(|| 30u16);
    rsx! {
    div { class: "example-row",
     Countdown { value: remaining(), label: "seeds remaining", class: "font-mono text-4xl" }
     Button { onclick: move |_| remaining.set(remaining().saturating_sub(1)), "Plant one" }
    }
    }
}
