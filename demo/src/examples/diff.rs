use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    div { class: "example-stack",
     Diff { class: "aspect-video max-w-lg w-full rounded-box", "aria-label": "Seedling growth comparison",
      DiffBefore { div { class: "bg-base-100 grid place-content-center text-3xl", "Before: seed" } }
      DiffAfter { div { class: "bg-primary text-primary-content grid place-content-center text-3xl", "After: sprout" } }
      DiffResizer {}
     }
     p { "Before planting, a seed is dormant. After germination, roots and leaves emerge." }
    }
    }
}
