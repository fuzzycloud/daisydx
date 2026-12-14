use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut message = use_signal(|| "No file selected".to_string());
    rsx! {
    div { class: "example-stack",
     label { r#for: "garden-photo", "Add a garden photo" }
     FileInput { id: "garden-photo", name: "photo", accept: "image/*", variants: vec![FileInputVariant::Primary],
      onchange: move |event: FormEvent| message.set(format!("Selected: {}", event.value()))
     }
     p { role: "status", "{message}" }
    }
    }
}
