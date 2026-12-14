//! Consistent native composition primitives. Variant lists contain only literal
//! class names so both Rust and Tailwind can see the public styling vocabulary.

macro_rules! variant_enum {
    ($name:ident { $($variant:ident => $class:literal),* $(,)? }) => {
        #[doc = concat!("Supported DaisyUI classes for `", stringify!($name), "`. Combine independent choices through the variants prop.")]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $(#[doc = $class] $variant),* }
        impl $name {
            /// Literal DaisyUI class used by this variant.
            pub const fn class(self) -> &'static str {
                match self { $(Self::$variant => $class),* }
            }
        }
    };
}

macro_rules! composition {
    ($name:ident, $props:ident, $variant_type:ident, $tag:ident, $base:literal,
     { $($variant:ident => $class:literal),* $(,)? }, { $($key:tt : $value:expr),* $(,)? }) => {
        variant_enum!($variant_type { $($variant => $class),* });
        #[doc = concat!("Props for [`", stringify!($name), "`]. Native attributes are forwarded to the `", stringify!($tag), "` element.")]
        #[derive(Props, Clone, PartialEq)]
        pub struct $props {
            /// Composed native elements and component children.
            pub children: Element,
            /// Independent typed DaisyUI modifiers. Avoid contradictory choices.
            #[props(default)]
            pub variants: Vec<$variant_type>,
            /// Additional literal classes from your application's CSS build.
            #[props(default)]
            pub class: String,
            /// Native attributes. Supply native event attributes in this vector.
            #[props(extends = GlobalAttributes, extends = $tag)]
            pub attributes: Vec<Attribute>,
        }
        #[doc = concat!("Composable `", $base, "` primitive, rendered as a native `", stringify!($tag), "`. Application code owns behavior beyond native semantics.")]
        pub fn $name(props: $props) -> Element {
            let class = crate::theme::class_list($base, props.variants.iter().map(|variant| variant.class()), &props.class);
            rsx! { $tag { class, $($key: $value,)* ..props.attributes, {props.children} } }
        }
    };
}

macro_rules! native_control {
    ($name:ident, $props:ident, $variant_type:ident, $base:literal, $type:literal,
     { $($variant:ident => $class:literal),* $(,)? }) => {
        variant_enum!($variant_type { $($variant => $class),* });
        #[doc = concat!("Native input props for [`", stringify!($name), "`]. Omit checked/value for browser-owned state.")]
        #[derive(Props, Clone, PartialEq)]
        pub struct $props {
            /// Optional controlled checked state. Synchronize it in onchange.
            pub checked: Option<bool>,
            /// Native form value; range values may be controlled through oninput.
            pub value: Option<String>,
            /// Typed styling modifiers.
            #[props(default)]
            pub variants: Vec<$variant_type>,
            /// Additional CSS classes.
            #[props(default)]
            pub class: String,
            /// Native input event.
            #[props(default)]
            pub oninput: EventHandler<FormEvent>,
            /// Native change event.
            #[props(default)]
            pub onchange: EventHandler<FormEvent>,
            /// Native attributes, including name, id, disabled and constraints.
            #[props(extends = GlobalAttributes, extends = input)]
            pub attributes: Vec<Attribute>,
        }
        #[doc = concat!("Native `", $type, "` input with DaisyUI `", $base, "` styling. Associate a visible label and preserve native form semantics.")]
        pub fn $name(props: $props) -> Element {
            let class = crate::theme::class_list($base, props.variants.iter().map(|variant| variant.class()), &props.class);
            rsx! { input { class, r#type: $type, checked: props.checked, value: props.value,
                oninput: move |event| props.oninput.call(event),
                onchange: move |event| props.onchange.call(event),
                ..props.attributes
            } }
        }
    };
}
