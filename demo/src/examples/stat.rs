use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    Stats { variants: vec![StatsVariant::Vertical], class: "sm:stats-horizontal w-full max-w-full bg-base-100 rounded-box",
     Stat { StatTitle { "Seeds planted" } StatValue { "128" } StatDescription { "24 more than last season" } }
     Stat { StatTitle { "Varieties" } StatValue { "12" } StatDescription { "Herbs, flowers, and vegetables" } }
    }
    }
}
