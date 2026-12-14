use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut page = use_signal(|| 1usize);
    rsx! {
    div { class: "example-stack",
     Pagination { page: page(), total_pages: 20, onchange: move |value| page.set(value), label: "Garden note pages" }
     p { role: "status", "Current page: {page}" }
    }
    }
}
