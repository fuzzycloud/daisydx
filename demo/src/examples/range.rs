use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut amount = use_signal(|| "50".to_string());
    rsx! {
    div { class: "example-stack w-full max-w-md",
     label { r#for: "water-range", "Watering amount" }
     Range { id: "water-range", min: "0", max: "100", step: "5", value: amount(), variants: vec![RangeVariant::Primary],
      oninput: move |event: FormEvent| amount.set(event.value()) }
     output { "for": "water-range", "{amount}%" }
    }
    }
}
