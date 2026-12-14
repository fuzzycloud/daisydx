use daisydx::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
    HoverGallery { class: "w-72 rounded-box aspect-square",
     img { src: asset!("/assets/seed.svg"), alt: "A seed resting in soil" }
     img { src: asset!("/assets/sprout.svg"), alt: "A seedling with two leaves" }
     img { src: asset!("/assets/flower.svg"), alt: "A flowering plant" }
    }
    }
}
