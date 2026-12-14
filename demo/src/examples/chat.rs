use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    div { class: "w-full",
     Chat { variants: vec![ChatVariant::Start], ChatHeader { "Maya" } ChatBubble { "The first seedling is here!" } ChatFooter { "09:12" } }
     Chat { variants: vec![ChatVariant::End], ChatHeader { "You" } ChatBubble { variants: vec![ChatBubbleVariant::Primary], "Let's find it a sunny spot." } }
    }
    }
}
