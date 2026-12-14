use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut visible = use_signal(|| true);
    rsx! {
    div { class: "example-stack",
     Button { onclick: move |_| visible.set(true), "Show update" }
     if visible() {
      Toast { class: "!relative !inset-auto !z-0",
       Alert { variants: vec![AlertVariant::Success], span { "Garden notes saved." } Button { variant: ButtonStyle::Ghost, onclick: move |_| visible.set(false), "Dismiss" } }
      }
     }
    }
    }
}
