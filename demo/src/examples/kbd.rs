use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    p { "Press " Kbd { "Ctrl" } " + " Kbd { "K" } " to open your app's command palette." }
    }
}
