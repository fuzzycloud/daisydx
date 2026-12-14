use daisydx::{Input, InputColor};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut name = use_signal(String::new);
    rsx! {
        div { class: "example-stack",
            label { r#for: "garden-name", "Name your garden" }
            Input {
                id: "garden-name", name: "garden", color: InputColor::Primary,
                placeholder: "Windowsill garden", value: name(),
                oninput: move |event: FormEvent| name.set(event.value()),
                "aria-describedby": "garden-help"
            }
            p { id: "garden-help", "A native input, with a value owned by your signal." }
            p { role: "status", "Garden name: {name}" }
            label { r#for: "garden-email", "Updates by email (uncontrolled)" }
            Input { id: "garden-email", name: "email", r#type: "email", placeholder: "you@example.com" }
        }
    }
}
