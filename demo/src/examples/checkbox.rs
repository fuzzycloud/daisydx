use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut selected = use_signal(|| false);
    let mut mixed = use_signal(|| true);
    rsx! {
    div { class: "example-stack",
     label { class: "flex items-center gap-3", r#for: "garden-checkbox",
      Checkbox { id: "garden-checkbox", name: "updates", checked: selected(), indeterminate: mixed(),
       variants: vec![CheckboxVariant::Primary],
       onchange: move |event: FormEvent| { selected.set(event.checked()); mixed.set(false); }
      }
      "Send garden reminders"
     }
     p { role: "status", "Reminders: {selected}. Mixed state: {mixed}." }
    }
    }
}
