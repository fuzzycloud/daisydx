use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Timeline { variants: vec![TimelineVariant::Vertical],
     li { TimelineStart { "Monday" } TimelineMiddle { "●" } TimelineEnd { class: "timeline-box", "Seeds sown" } hr {} }
     li { hr {} TimelineStart { "Friday" } TimelineMiddle { "●" } TimelineEnd { class: "timeline-box", "First leaves" } }
    }
    }
}
