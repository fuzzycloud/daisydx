//! Shared visual vocabulary. Literal class names keep Tailwind scanning reliable.

macro_rules! variants {
    ($name:ident, $doc:literal, {$($variant:ident => $class:literal),+ $(,)?}) => {
        #[doc = $doc]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $(#[doc = $class] $variant),+ }
        impl $name {
            /// The literal DaisyUI class name.
            pub const fn class(self) -> &'static str {
                match self { $(Self::$variant => $class),+ }
            }
        }
    };
}

variants!(ButtonColor, "Semantic button color.", {
    Neutral => "btn-neutral", Primary => "btn-primary", Secondary => "btn-secondary",
    Accent => "btn-accent", Info => "btn-info", Success => "btn-success",
    Warning => "btn-warning", Error => "btn-error"
});
variants!(ButtonStyle, "Button surface treatment, independent of color.", {
    Outline => "btn-outline", Dash => "btn-dash", Soft => "btn-soft",
    Ghost => "btn-ghost", Link => "btn-link"
});
variants!(ButtonSize, "Button size.", {
    Xs => "btn-xs", Sm => "btn-sm", Md => "btn-md", Lg => "btn-lg", Xl => "btn-xl"
});
variants!(InputColor, "Semantic input color.", {
    Neutral => "input-neutral", Primary => "input-primary", Secondary => "input-secondary",
    Accent => "input-accent", Info => "input-info", Success => "input-success",
    Warning => "input-warning", Error => "input-error"
});
variants!(InputSize, "Input size.", {
    Xs => "input-xs", Sm => "input-sm", Md => "input-md", Lg => "input-lg", Xl => "input-xl"
});
variants!(CardStyle, "Card border treatment.", { Border => "card-border", Dash => "card-dash" });
variants!(TabsStyle, "Tab strip treatment.", { Border => "tabs-border", Box => "tabs-box", Lift => "tabs-lift" });

pub(crate) fn classes(base: &str, variants: &[Option<&str>], custom: &str) -> String {
    std::iter::once(base)
        .chain(variants.iter().flatten().copied())
        .chain(std::iter::once(custom))
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn class_list<'a>(
    base: &'a str,
    variants: impl Iterator<Item = &'a str>,
    custom: &'a str,
) -> String {
    std::iter::once(base)
        .chain(variants)
        .chain(std::iter::once(custom))
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
