use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut note = use_signal(String::new);
    rsx! {
    div { class: "example-stack w-full max-w-md",
     label { r#for: "garden-note", "Today's garden notes" }
     Textarea { id: "garden-note", name: "note", rows: 4, placeholder: "What changed today?", value: note(), variants: vec![TextareaVariant::Primary], class: "w-full",
      oninput: move |event: FormEvent| note.set(event.value()) }
     p { role: "status", "Note: {note}" }
    }
    }
}
