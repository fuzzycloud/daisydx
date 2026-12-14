use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut selected = use_signal(|| "mint".to_string());
    rsx! {
    div { class: "example-stack",
     label { r#for: "herb-select", "Choose an herb" }
     Select { id: "herb-select", name: "herb", value: selected(), variants: vec![SelectVariant::Primary],
      onchange: move |event: FormEvent| selected.set(event.value()),
      option { value: "basil", "Basil" } option { value: "mint", "Mint" } option { value: "thyme", "Thyme" }
     }
     p { role: "status", "Selected herb: {selected}" }
     Button { onclick: move |_| selected.set("basil".to_string()), "Choose basil" }
    }
    }
}
