use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Carousel { class: "w-full max-w-md rounded-box gap-3", tabindex: 0, "aria-label": "Garden stages",
     for stage in ["Sow", "Sprout", "Bloom"] {
      CarouselItem { class: "w-60 min-h-36 items-center justify-center bg-base-100 rounded-box", p { "{stage}" } }
     }
    }
    }
}
