use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    MockupBrowser { class: "border border-base-300 bg-base-100 w-full",
     MockupBrowserToolbar { div { class: "input", "garden.local" } }
     div { class: "border-t border-base-300 p-8 text-center", "A little room to grow." }
    }
    }
}
