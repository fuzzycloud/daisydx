use crate::*;
use dioxus::prelude::*;

pub(crate) fn bounded(value: f64, max: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, max)
    } else {
        0.0
    }
}

/// Props for a native progress indicator.
#[derive(Props, Clone, PartialEq)]
pub struct ProgressProps {
    /// Accessible name for the task.
    pub label: String,
    /// Omit for indeterminate progress.
    pub value: Option<f64>,
    /// Positive finite maximum; invalid values become 100.
    #[props(default = 100.0)]
    pub max: f64,
    /// Typed DaisyUI progress colors.
    #[props(default)]
    pub variants: Vec<ProgressVariant>,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Native progress attributes.
    #[props(extends = GlobalAttributes, extends = progress)]
    pub attributes: Vec<Attribute>,
}

/// Native determinate or indeterminate progress with safe numeric bounds.
pub fn Progress(props: ProgressProps) -> Element {
    let max = if props.max.is_finite() && props.max > 0.0 {
        props.max
    } else {
        100.0
    };
    let value = props.value.map(|value| bounded(value, max));
    let class = crate::theme::class_list(
        "progress",
        props.variants.iter().map(|variant| variant.class()),
        &props.class,
    );
    rsx! { progress { class, max, value, "aria-label": props.label, ..props.attributes } }
}

/// Props for an accessible percentage ring.
#[derive(Props, Clone, PartialEq)]
pub struct RadialProgressProps {
    /// Accessible task label.
    pub label: String,
    /// Percentage, clamped to 0–100; nonfinite values become zero.
    pub value: f64,
    /// CSS diameter, for example 5rem.
    #[props(default = "5rem".into())]
    pub size: String,
    /// CSS ring thickness.
    #[props(default = "0.5rem".into())]
    pub thickness: String,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
}

/// Percentage ring with explicit accessible progress semantics.
pub fn RadialProgress(props: RadialProgressProps) -> Element {
    let value = bounded(props.value, 100.0);
    rsx! { div { class: "radial-progress {props.class}", role: "progressbar",
        "aria-label": props.label, "aria-valuemin": "0", "aria-valuemax": "100", "aria-valuenow": "{value}",
        style: "--value:{value};--size:{props.size};--thickness:{props.thickness};", "{value}%"
    } }
}

/// Props for a decorative animation with a textual loading status.
#[derive(Props, Clone, PartialEq)]
pub struct LoadingProps {
    /// Visible and accessible status text.
    pub label: String,
    /// Animation and size modifiers.
    #[props(default)]
    pub variants: Vec<LoadingVariant>,
    /// Additional animation classes.
    #[props(default)]
    pub class: String,
}

/// A polite loading status. The application owns when it appears.
pub fn Loading(props: LoadingProps) -> Element {
    let class = crate::theme::class_list(
        "loading",
        props.variants.iter().map(|variant| variant.class()),
        &props.class,
    );
    rsx! { span { role: "status", class: "inline-flex items-center gap-2",
        span { class, "aria-hidden": "true" } span { "{props.label}" }
    } }
}

/// Props for a colored dot paired with a textual label.
#[derive(Props, Clone, PartialEq)]
pub struct StatusProps {
    /// Visible status label; color never carries the meaning alone.
    pub label: String,
    /// Color and size modifiers.
    #[props(default)]
    pub variants: Vec<StatusVariant>,
    /// Additional dot classes.
    #[props(default)]
    pub class: String,
}

/// A decorative status dot with explicit textual meaning.
pub fn Status(props: StatusProps) -> Element {
    let class = crate::theme::class_list(
        "status",
        props.variants.iter().map(|variant| variant.class()),
        &props.class,
    );
    rsx! { span { class: "inline-flex items-center gap-2", span { class, "aria-hidden": "true" } "{props.label}" } }
}

/// Props for a bounded numeric display. This component never creates a timer.
#[derive(Props, Clone, PartialEq)]
pub struct CountdownProps {
    /// Number, clamped to the DaisyUI-supported range 0–999.
    pub value: u16,
    /// Accessible explanation of the number's unit.
    pub label: String,
    /// Additional classes.
    #[props(default)]
    pub class: String,
}

/// Number transition display; parent code owns timing and announcements.
pub fn Countdown(props: CountdownProps) -> Element {
    let value = props.value.min(999);
    rsx! { span { class: "countdown {props.class}", role: "img", "aria-label": "{value} {props.label}",
        span { style: "--value:{value};", "aria-hidden": "true", "{value}" }
    } }
}

/// Props for a decorative tilt wrapper.
#[derive(Props, Clone, PartialEq)]
pub struct Hover3dProps {
    /// One noninteractive content element; pointer zones cover its edges.
    pub children: Element,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Native wrapper attributes.
    #[props(extends = GlobalAttributes, extends = div)]
    pub attributes: Vec<Attribute>,
}

/// Adds DaisyUI's required eight decorative pointer zones around a direct child.
pub fn Hover3d(props: Hover3dProps) -> Element {
    rsx! { div { class: "hover-3d {props.class}", ..props.attributes,
        {props.children}
        for index in 0..8 { div { key: "{index}", "aria-hidden": "true" } }
    } }
}

/// Props for a short rotating phrase collection.
#[derive(Props, Clone, PartialEq)]
pub struct TextRotateProps {
    /// Complete accessible wording, including all essential information.
    pub label: String,
    /// At most six lines are displayed.
    pub lines: Vec<String>,
    /// Additional classes, including optional duration utilities.
    #[props(default)]
    pub class: String,
}

/// Decorative phrase rotation with stable accessible wording.
pub fn TextRotate(props: TextRotateProps) -> Element {
    rsx! { span { class: "text-rotate {props.class}", role: "img", "aria-label": props.label,
        span { "aria-hidden": "true",
            for (index, line) in props.lines.iter().take(6).enumerate() { span { key: "{index}", "{line}" } }
        }
    } }
}

/// Props for supplemental tooltip content.
#[derive(Props, Clone, PartialEq)]
pub struct TooltipProps {
    /// Stable unique ID for the tooltip text.
    pub id: String,
    /// Supplementary text. Put essential information in visible content.
    pub text: String,
    /// Focusable trigger. Reference id with aria-describedby as appropriate.
    pub children: Element,
    /// Position and color modifiers.
    #[props(default)]
    pub variants: Vec<TooltipVariant>,
    /// Additional wrapper classes.
    #[props(default)]
    pub class: String,
}

/// Keyboard-visible tooltip with Escape dismissal until focus or pointer leaves.
pub fn Tooltip(props: TooltipProps) -> Element {
    let mut dismissed = use_signal(|| false);
    let class = crate::theme::class_list(
        "tooltip",
        props.variants.iter().map(|variant| variant.class()),
        &props.class,
    );
    rsx! { div { class,
        onkeydown: move |event| { if event.key() == Key::Escape { dismissed.set(true); } },
        onmouseleave: move |_| dismissed.set(false), onfocusout: move |_| dismissed.set(false),
        span { id: props.id, class: "tooltip-content", role: "tooltip", hidden: dismissed(), "{props.text}" }
        {props.children}
    } }
}

#[cfg(test)]
mod tests {
    use super::bounded;
    #[test]
    fn numeric_progress_rejects_nonfinite_and_clamps() {
        assert_eq!(bounded(f64::NAN, 100.0), 0.0);
        assert_eq!(bounded(f64::INFINITY, 100.0), 0.0);
        assert_eq!(bounded(-2.0, 100.0), 0.0);
        assert_eq!(bounded(120.0, 100.0), 100.0);
    }
}
