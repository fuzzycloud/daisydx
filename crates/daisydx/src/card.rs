use crate::{CardStyle, theme::classes};
use dioxus::prelude::*;

/// Props for the composable card container.
#[derive(Props, Clone, PartialEq)]
pub struct CardProps {
    /// Composed card contents.
    pub children: Element,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Optional border style.
    pub variant: Option<CardStyle>,
    /// Place image and body side by side.
    #[props(default)]
    pub side: bool,
    /// Standard div attributes.
    #[props(extends = GlobalAttributes, extends = div)]
    pub attributes: Vec<Attribute>,
}

/// A card composed of body, title, actions, and optional native elements.
pub fn Card(props: CardProps) -> Element {
    let class = classes(
        "card",
        &[
            props.variant.map(CardStyle::class),
            props.side.then_some("card-side"),
        ],
        &props.class,
    );
    rsx! { div { class, ..props.attributes, {props.children} } }
}

macro_rules! styled_component {
    ($name:ident, $props:ident, $tag:ident, $class:literal, $doc:literal) => {
        #[doc = $doc]
        #[derive(Props, Clone, PartialEq)]
        pub struct $props {
            /// Composed contents.
            pub children: Element,
            /// Additional CSS classes.
            #[props(default)]
            pub class: String,
            /// Native element attributes.
            #[props(extends = GlobalAttributes, extends = $tag)]
            pub attributes: Vec<Attribute>,
        }
        #[doc = $doc]
        pub fn $name(props: $props) -> Element {
            let class = classes($class, &[], &props.class);
            rsx! { $tag { class, ..props.attributes, {props.children} } }
        }
    };
}

styled_component!(
    CardBody,
    CardBodyProps,
    div,
    "card-body",
    "Card content region."
);
styled_component!(
    CardTitle,
    CardTitleProps,
    h3,
    "card-title",
    "Card heading. Use a native heading for another level."
);
styled_component!(
    CardActions,
    CardActionsProps,
    div,
    "card-actions",
    "Card action region."
);
