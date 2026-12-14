use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Aura { variants: vec![AuraVariant::Gold], Card { class: "bg-base-100", CardBody { CardTitle { "First bloom" } p { "One highlight, reserved for something special." } } } }
    }
}
