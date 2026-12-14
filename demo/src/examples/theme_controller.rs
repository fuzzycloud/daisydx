use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut dark = use_signal(|| false);
    rsx! {
    div { "data-theme": if dark() { "dark" } else { "light" }, class: "bg-base-100 text-base-content rounded-box p-6",
     label { class: "flex items-center gap-3",
      ThemeController { value: "dark", checked: dark(), onchange: move |event: FormEvent| dark.set(event.checked()) }
      "Dark theme for this preview"
     }
     p { "A native checkbox, with application-owned scoped theme state." }
    }
    }
}
