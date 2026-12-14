use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Navbar { class: "bg-base-100 rounded-box",
     NavbarStart { strong { "Garden" } }
     NavbarCenter { dioxus::prelude::Link { class: "link", to: "/components/calendar", "Calendar" } }
     NavbarEnd { Button { variant: ButtonStyle::Outline, "Account" } }
    }
    }
}
