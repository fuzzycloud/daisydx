use daisydx::{Button, ButtonColor, Card, CardActions, CardBody, CardStyle, CardTitle};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut saved = use_signal(|| false);
    rsx! {
        Card { variant: CardStyle::Border, class: "plant-card",
            CardBody {
                CardTitle { "A little room to grow" }
                p { "Compose your own content. Keep the familiar DaisyUI classes." }
                CardActions {
                    Button { color: ButtonColor::Primary, onclick: move |_| saved.toggle(),
                        if saved() { "Saved" } else { "Save to collection" }
                    }
                }
            }
        }
    }
}
