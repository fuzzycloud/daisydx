use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    div { class: "w-full space-y-2",
     Accordion { group: "growing-guide", variant: DisclosureStyle::Arrow, title: rsx! { "When should I plant?" }, class: "bg-base-100", p { "Sow after the last frost in your region." } }
     Accordion { group: "growing-guide", variant: DisclosureStyle::Arrow, title: rsx! { "How much water?" }, class: "bg-base-100", p { "Keep the soil moist, with room for drainage." } }
    }
    }
}
