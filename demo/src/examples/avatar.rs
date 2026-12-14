use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    div { class: "flex items-center gap-6",
     Avatar { variants: vec![AvatarVariant::Placeholder, AvatarVariant::Online],
      div { class: "bg-primary text-primary-content w-16 rounded-full", span { class: "text-xl", "KD" } }
     }
     p { "Kunjan is online" }
    }
    }
}
