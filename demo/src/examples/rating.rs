use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut rating = use_signal(|| 3u8);
    rsx! {
    div { class: "example-stack",
     Rating { name: "garden-rating", label: "How is your garden doing?", value: rating(), onchange: move |value| rating.set(value) }
     p { role: "status", "Garden rating: {rating} of 5" }
    }
    }
}
