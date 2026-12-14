use daisydx::{Button, ButtonColor, ButtonStyle};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut count = use_signal(|| 0);
    rsx! {
        div { class: "example-stack",
            div { class: "example-row",
                Button { color: ButtonColor::Primary, onclick: move |_| count += 1, "Add a flower" }
                Button { variant: ButtonStyle::Outline, disabled: true, "Unavailable" }
                Button { variant: ButtonStyle::Ghost, "Just a button" }
            }
            p { role: "status", "Flowers planted: {count}" }
        }
    }
}
