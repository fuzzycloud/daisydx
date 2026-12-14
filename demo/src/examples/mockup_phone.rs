use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    MockupPhone {
     MockupPhoneCamera {}
     MockupPhoneDisplay { div { class: "bg-base-100 text-base-content h-full grid place-content-center p-6", h3 { "Your garden, wherever you are." } } }
    }
    }
}
