use crate::*;
use dioxus::prelude::*;

/// A native checkbox with optional mixed state.
#[derive(Props, Clone, PartialEq)]
pub struct CheckboxProps {
    /// Stable unique native input ID, also used for mixed-state synchronization.
    pub id: String,
    /// Omit for browser-owned checked state.
    pub checked: Option<bool>,
    /// Native mixed state; requires a WebView feature to set the DOM property.
    #[props(default)]
    pub indeterminate: bool,
    /// Native change callback; synchronize controlled checked state here.
    #[props(default)]
    pub onchange: EventHandler<FormEvent>,
    /// Independent DaisyUI modifiers.
    #[props(default)]
    pub variants: Vec<CheckboxVariant>,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Native input attributes, including name, value, disabled and required.
    #[props(extends = GlobalAttributes, extends = input)]
    pub attributes: Vec<Attribute>,
}

/// Native checkbox preserving form participation and optional controlled state.
pub fn Checkbox(props: CheckboxProps) -> Element {
    #[cfg(feature = "webview")]
    use_effect(use_reactive(
        (&props.id, &props.indeterminate),
        |(id, mixed)| {
            crate::platform::set_mixed(id, mixed);
        },
    ));
    let class = crate::theme::class_list(
        "checkbox",
        props.variants.iter().map(|variant| variant.class()),
        &props.class,
    );
    rsx! { input { id: props.id, class, r#type: "checkbox", checked: props.checked,
        "aria-checked": props.indeterminate.then_some("mixed"),
        onchange: move |event| props.onchange.call(event), ..props.attributes
    } }
}

/// Native select props. Omit value for browser-owned selection.
#[derive(Props, Clone, PartialEq)]
pub struct SelectProps {
    /// Stable unique native ID, used to synchronize selection after options mount.
    pub id: String,
    /// Native options and optgroups.
    pub children: Element,
    /// Optional controlled selection. In SSR-only output also mark the selected option.
    pub value: Option<String>,
    /// Native change callback.
    #[props(default)]
    pub onchange: EventHandler<FormEvent>,
    /// Typed styling modifiers.
    #[props(default)]
    pub variants: Vec<SelectVariant>,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Native select attributes.
    #[props(extends = GlobalAttributes, extends = select)]
    pub attributes: Vec<Attribute>,
}

/// Styled native select; the WebView adapter reapplies controlled values when options change.
pub fn Select(props: SelectProps) -> Element {
    #[cfg(feature = "webview")]
    use_effect(use_reactive(
        (&props.id, &props.value, &props.children),
        |(id, value, _)| {
            if let Some(value) = value {
                crate::platform::set_value(id, value);
            }
        },
    ));
    let class = crate::theme::class_list(
        "select",
        props.variants.iter().map(|variant| variant.class()),
        &props.class,
    );
    rsx! { select { id: props.id, class, value: props.value,
        onchange: move |event| props.onchange.call(event), ..props.attributes, {props.children}
    } }
}

/// Native multiline input props.
#[derive(Props, Clone, PartialEq)]
pub struct TextareaProps {
    /// Optional controlled text. Omit for browser-owned state.
    pub value: Option<String>,
    /// Native input callback.
    #[props(default)]
    pub oninput: EventHandler<FormEvent>,
    /// Native commit callback.
    #[props(default)]
    pub onchange: EventHandler<FormEvent>,
    /// Typed styling modifiers.
    #[props(default)]
    pub variants: Vec<TextareaVariant>,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Native textarea attributes including id, name, rows and required.
    #[props(extends = GlobalAttributes, extends = textarea)]
    pub attributes: Vec<Attribute>,
}

/// Native textarea with optional signal-owned text.
pub fn Textarea(props: TextareaProps) -> Element {
    let class = crate::theme::class_list(
        "textarea",
        props.variants.iter().map(|variant| variant.class()),
        &props.class,
    );
    rsx! { textarea { class, value: props.value,
        oninput: move |event| props.oninput.call(event),
        onchange: move |event| props.onchange.call(event), ..props.attributes
    } }
}

/// Props for an uncontrolled native file picker.
#[derive(Props, Clone, PartialEq)]
pub struct FileInputProps {
    /// Native file change event. The platform owns selection.
    #[props(default)]
    pub onchange: EventHandler<FormEvent>,
    /// Typed file-input modifiers.
    #[props(default)]
    pub variants: Vec<FileInputVariant>,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Native attributes such as accept, multiple, id, name and disabled.
    #[props(extends = GlobalAttributes, extends = input)]
    pub attributes: Vec<Attribute>,
}

/// Native file input. No value prop is exposed because files cannot be set programmatically.
pub fn FileInput(props: FileInputProps) -> Element {
    let class = crate::theme::class_list(
        "file-input",
        props.variants.iter().map(|variant| variant.class()),
        &props.class,
    );
    rsx! { input { class, r#type: "file", onchange: move |event| props.onchange.call(event), ..props.attributes } }
}

/// Props for a paste-friendly one-time-code input.
#[derive(Props, Clone, PartialEq)]
pub struct OtpProps {
    /// Native input's accessible name.
    pub label: String,
    /// Number of ASCII digits; clamped to 4–8.
    #[props(default = 6)]
    pub length: u8,
    /// Optional controlled code.
    pub value: Option<String>,
    /// Native input event with the entire code (paste is preserved).
    #[props(default)]
    pub oninput: EventHandler<FormEvent>,
    /// Typed OTP modifiers.
    #[props(default)]
    pub variants: Vec<OtpVariant>,
    /// Additional wrapper CSS classes.
    #[props(default)]
    pub class: String,
    /// Native input attributes including name, id and required.
    #[props(extends = GlobalAttributes, extends = input)]
    pub attributes: Vec<Attribute>,
}

/// One native input with visual digit slots and platform one-time-code autofill.
pub fn Otp(props: OtpProps) -> Element {
    let length = props.length.clamp(4, 8);
    let class = crate::theme::class_list(
        "otp",
        props.variants.iter().map(|variant| variant.class()),
        &props.class,
    );
    rsx! { label { class,
        for index in 0..length { span { key: "{index}", "aria-hidden": "true" } }
        input { r#type: "text", autocomplete: "one-time-code", inputmode: "numeric",
            maxlength: length as i64, pattern: "[0-9]{{{length}}}", "aria-label": props.label,
            value: props.value, oninput: move |event| props.oninput.call(event), ..props.attributes
        }
    } }
}

/// Props for a labelled native rating radio group.
#[derive(Props, Clone, PartialEq)]
pub struct RatingProps {
    /// Document-unique native radio group name.
    pub name: String,
    /// Visible fieldset legend.
    pub label: String,
    /// Maximum rating, clamped to 1–10.
    #[props(default = 5)]
    pub max: u8,
    /// Optional controlled rating. Omit for native radio state.
    pub value: Option<u8>,
    /// Called when an enabled rating is selected.
    #[props(default)]
    pub onchange: EventHandler<u8>,
    /// Disable all choices and omit them from form submission.
    #[props(default)]
    pub disabled: bool,
    /// Display a fixed value without allowing changes.
    #[props(default)]
    pub read_only: bool,
    /// Typed rating modifiers. Half-star presentation is not supported by this group.
    #[props(default)]
    pub variants: Vec<RatingVariant>,
    /// Additional CSS classes for the radio strip.
    #[props(default)]
    pub class: String,
}

/// A native radio-based rating; each choice has its own accessible name.
pub fn Rating(props: RatingProps) -> Element {
    let max = props.max.clamp(1, 10);
    let value = props.value.map(|value| value.min(max));
    let class = crate::theme::class_list(
        "rating",
        props.variants.iter().map(|variant| variant.class()),
        &props.class,
    );
    rsx! { fieldset { disabled: props.disabled,
        legend { "{props.label}" }
        div { class,
            for index in 1..=max {
                input { key: "{index}", r#type: "radio", name: props.name.clone(), value: "{index}",
                    class: "mask mask-star-2 bg-warning", "aria-label": "{index} of {max}",
                    checked: value.map(|value| value == index), disabled: props.read_only,
                    onchange: move |_| { if !props.disabled && !props.read_only { props.onchange.call(index); } }
                }
            }
        }
    } }
}

/// Props for a native checkbox with two decorative visual faces.
#[derive(Props, Clone, PartialEq)]
pub struct SwapProps {
    /// Accessible checkbox label describing the action.
    pub label: String,
    /// Visual content when checked.
    pub on: Element,
    /// Visual content when unchecked.
    pub off: Element,
    /// Optional controlled checked state.
    pub checked: Option<bool>,
    /// Native change callback.
    #[props(default)]
    pub onchange: EventHandler<FormEvent>,
    /// Rotate/flip visual modifiers.
    #[props(default)]
    pub variants: Vec<SwapVariant>,
    /// Additional wrapper classes.
    #[props(default)]
    pub class: String,
    /// Native checkbox attributes, including disabled and name.
    #[props(extends = GlobalAttributes, extends = input)]
    pub attributes: Vec<Attribute>,
}

/// Accessible checkbox-backed visual swap.
pub fn Swap(props: SwapProps) -> Element {
    let class = crate::theme::class_list(
        "swap",
        props.variants.iter().map(|variant| variant.class()),
        &props.class,
    );
    rsx! { label { class,
        input { r#type: "checkbox", "aria-label": props.label, checked: props.checked,
            onchange: move |event| props.onchange.call(event), ..props.attributes }
        span { class: "swap-on", "aria-hidden": "true", {props.on} }
        span { class: "swap-off", "aria-hidden": "true", {props.off} }
    } }
}

/// Props for native validity styling on a text-like input.
#[derive(Props, Clone, PartialEq)]
pub struct ValidatorProps {
    /// ID of the associated visible ValidatorHint.
    pub described_by: String,
    /// Optional controlled value.
    pub value: Option<String>,
    /// Native input callback.
    #[props(default)]
    pub oninput: EventHandler<FormEvent>,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Native constraints such as required, type, pattern, minlength and maxlength.
    #[props(extends = GlobalAttributes, extends = input)]
    pub attributes: Vec<Attribute>,
}

/// DaisyUI validator styling driven entirely by native browser constraints.
pub fn Validator(props: ValidatorProps) -> Element {
    rsx! { input { class: "input validator {props.class}", value: props.value,
        "aria-describedby": props.described_by, oninput: move |event| props.oninput.call(event), ..props.attributes
    } }
}
