use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    List { class: "bg-base-100 rounded-box max-w-lg w-full",
     ListRow { span { "01" } div { h3 { "Basil" } p { "Water when the topsoil is dry." } } }
     ListRow { span { "02" } div { h3 { "Mint" } p { "Give it a pot of its own." } } }
    }
    }
}
