use daisydx::{TabItem, Tabs, TabsStyle};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut selected = use_signal(|| 0);
    rsx! {
        Tabs {
            id: "garden-tabs", label: "Garden guide", variant: TabsStyle::Border,
            selected: selected(), onselect: move |index| selected.set(index),
            items: vec![
                TabItem { label: "Plant".into(), disabled: false, content: rsx! { p { "Sow seeds just below the surface." } } },
                TabItem { label: "Grow".into(), disabled: false, content: rsx! { p { "Water gently and find a sunny spot." } } },
                TabItem { label: "Harvest".into(), disabled: true, content: rsx! { p { "Coming with the next season." } } },
            ]
        }
    }
}
