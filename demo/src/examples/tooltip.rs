use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Tooltip { id: "garden-save-hint", text: "Save these notes to your garden", variants: vec![TooltipVariant::Bottom],
     Button { "aria-describedby": "garden-save-hint", "Save notes" }
    }
    }
}
