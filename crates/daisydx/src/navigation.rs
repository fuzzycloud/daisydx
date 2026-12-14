use crate::LinkVariant;
use dioxus::prelude::*;

/// Native disclosure marker treatment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisclosureStyle {
    /// Arrow indicator.
    Arrow,
    /// Plus/minus indicator.
    Plus,
}
impl DisclosureStyle {
    fn class(self) -> &'static str {
        match self {
            Self::Arrow => "collapse-arrow",
            Self::Plus => "collapse-plus",
        }
    }
}

/// Props for an exclusive native details disclosure.
#[derive(Props, Clone, PartialEq)]
pub struct AccordionProps {
    /// Unique group name shared only with related accordion siblings.
    pub group: String,
    /// Native summary contents; avoid nested interactive controls.
    pub title: Element,
    /// Expanded content.
    pub children: Element,
    /// Omit for native uncontrolled expansion.
    pub open: Option<bool>,
    /// Native toggle event; synchronize controlled open state as appropriate.
    #[props(default)]
    pub ontoggle: EventHandler<ToggleEvent>,
    /// Indicator treatment.
    pub variant: Option<DisclosureStyle>,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Native details attributes.
    #[props(extends = GlobalAttributes, extends = details)]
    pub attributes: Vec<Attribute>,
}

/// Exclusive accordion using details name grouping; no JavaScript is required.
pub fn Accordion(props: AccordionProps) -> Element {
    let class = crate::theme::classes(
        "collapse",
        &[props.variant.map(DisclosureStyle::class)],
        &props.class,
    );
    rsx! { details { class, "name": props.group, open: props.open,
        ontoggle: move |event| props.ontoggle.call(event), ..props.attributes,
        summary { class: "collapse-title", {props.title} }
        div { class: "collapse-content", {props.children} }
    } }
}

/// Props for a standalone native disclosure.
#[derive(Props, Clone, PartialEq)]
pub struct CollapseProps {
    /// Native summary contents.
    pub title: Element,
    /// Expanded content.
    pub children: Element,
    /// Omit for native uncontrolled expansion.
    pub open: Option<bool>,
    /// Native toggle event.
    #[props(default)]
    pub ontoggle: EventHandler<ToggleEvent>,
    /// Indicator treatment.
    pub variant: Option<DisclosureStyle>,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Native details attributes.
    #[props(extends = GlobalAttributes, extends = details)]
    pub attributes: Vec<Attribute>,
}

/// Native details/summary disclosure; callers can opt into controlled state.
pub fn Collapse(props: CollapseProps) -> Element {
    let class = crate::theme::classes(
        "collapse",
        &[props.variant.map(DisclosureStyle::class)],
        &props.class,
    );
    rsx! { details { class, open: props.open,
        ontoggle: move |event| props.ontoggle.call(event), ..props.attributes,
        summary { class: "collapse-title", {props.title} }
        div { class: "collapse-content", {props.children} }
    } }
}

/// Dropdown positioning choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropdownPosition {
    /// Below the trigger.
    Bottom,
    /// Above the trigger.
    Top,
    /// To the left.
    Left,
    /// To the right.
    Right,
    /// Align to the inline end.
    End,
    /// Center below the trigger.
    Center,
}
impl DropdownPosition {
    fn class(self) -> &'static str {
        match self {
            Self::Bottom => "dropdown-bottom",
            Self::Top => "dropdown-top",
            Self::Left => "dropdown-left",
            Self::Right => "dropdown-right",
            Self::End => "dropdown-end",
            Self::Center => "dropdown-center",
        }
    }
}

/// Props for a native disclosure-based dropdown.
#[derive(Props, Clone, PartialEq)]
pub struct DropdownProps {
    /// Stable unique ID used by Escape dismissal.
    pub id: String,
    /// Summary trigger contents.
    pub trigger: Element,
    /// Native links, buttons, or other popup content.
    pub children: Element,
    /// Optional controlled open state.
    pub open: Option<bool>,
    /// Native toggle event.
    #[props(default)]
    pub ontoggle: EventHandler<ToggleEvent>,
    /// Popup placement.
    pub position: Option<DropdownPosition>,
    /// Additional wrapper classes.
    #[props(default)]
    pub class: String,
    /// Additional popup-content classes.
    #[props(default = "bg-base-100 rounded-box p-3 shadow-sm min-w-48".into())]
    pub content_class: String,
}

/// Native disclosure dropdown. It uses normal tab order rather than ARIA menu semantics.
pub fn Dropdown(props: DropdownProps) -> Element {
    let class = crate::theme::classes(
        "dropdown",
        &[props.position.map(DropdownPosition::class)],
        &props.class,
    );
    rsx! { details { id: props.id.clone(), class, open: props.open,
        ontoggle: move |event| props.ontoggle.call(event),
        onkeydown: move |event| {
            if event.key() == Key::Escape {
                #[cfg(feature = "webview")]
                { event.prevent_default(); crate::platform::close_details(props.id.clone()); }
            }
        },
        summary { class: "btn", {props.trigger} }
        div { class: "dropdown-content z-10 {props.content_class}", {props.children} }
    } }
}

/// Props for a styled native anchor.
#[derive(Props, Clone, PartialEq)]
pub struct LinkProps {
    /// Real navigation destination.
    pub href: String,
    /// Descriptive anchor contents.
    pub children: Element,
    /// Open in a new context with safe relationship attributes.
    #[props(default)]
    pub new_tab: bool,
    /// Typed link color and hover modifiers.
    #[props(default)]
    pub variants: Vec<LinkVariant>,
    /// Additional literal classes; use link-primary etc. for styling.
    #[props(default)]
    pub class: String,
    /// Native anchor attributes.
    #[props(extends = GlobalAttributes, extends = a)]
    pub attributes: Vec<Attribute>,
}

/// A real anchor; external new-tab links include noopener noreferrer.
pub fn Link(props: LinkProps) -> Element {
    let class = crate::theme::class_list(
        "link",
        props.variants.iter().map(|variant| variant.class()),
        &props.class,
    );
    rsx! { a { class, href: props.href,
        target: props.new_tab.then_some("_blank"), rel: props.new_tab.then_some("noopener noreferrer"),
        ..props.attributes, {props.children}
    } }
}

pub(crate) fn pages(page: usize, total: usize) -> Vec<Option<usize>> {
    let total = total.max(1);
    let page = page.clamp(1, total);
    let mut values = vec![1];
    values.extend(page.saturating_sub(2).max(1)..=page.saturating_add(2).min(total));
    values.push(total);
    values.sort_unstable();
    values.dedup();
    let mut result = Vec::new();
    let mut last: usize = 0;
    for value in values {
        if value > last.saturating_add(1) {
            result.push(None);
        }
        result.push(Some(value));
        last = value;
    }
    result
}

/// Props for bounded, controlled pagination.
#[derive(Props, Clone, PartialEq)]
pub struct PaginationProps {
    /// Current 1-based page; normalized to the valid range.
    pub page: usize,
    /// Page count; zero normalizes to one.
    pub total_pages: usize,
    /// Called with a requested valid page. Parent updates page.
    pub onchange: EventHandler<usize>,
    /// Accessible navigation name.
    #[props(default = "Pagination".into())]
    pub label: String,
    /// Additional classes.
    #[props(default)]
    pub class: String,
}

/// A bounded pagination group that stays small even for very large counts.
pub fn Pagination(props: PaginationProps) -> Element {
    let total = props.total_pages.max(1);
    let page = props.page.clamp(1, total);
    rsx! { nav { "aria-label": props.label, class: props.class,
        div { class: "join flex-wrap",
            button { class: "join-item btn", r#type: "button", disabled: page == 1,
                onclick: move |_| props.onchange.call(page.saturating_sub(1).max(1)), "Previous" }
            for (index, item) in pages(page, total).into_iter().enumerate() {
                if let Some(number) = item {
                    button { key: "{index}", class: if page == number { "join-item btn btn-active" } else { "join-item btn" },
                        r#type: "button", "aria-label": "Page {number}", "aria-current": (page == number).then_some("page"),
                        onclick: move |_| props.onchange.call(number), "{number}"
                    }
                } else { span { key: "{index}", class: "join-item btn btn-disabled", "aria-hidden": "true", "…" } }
            }
            button { class: "join-item btn", r#type: "button", disabled: page == total,
                onclick: move |_| props.onchange.call(page.saturating_add(1).min(total)), "Next" }
        }
    } }
}

#[cfg(test)]
mod tests {
    use super::pages;
    #[test]
    fn large_pagination_is_bounded_and_handles_integer_limits() {
        for page in [0, 1, 3, 50, usize::MAX] {
            let values = pages(page, usize::MAX);
            assert!(values.len() <= 9);
            assert_eq!(values.first(), Some(&Some(1)));
            assert_eq!(values.last(), Some(&Some(usize::MAX)));
        }
        assert_eq!(pages(0, 0), vec![Some(1)]);
        assert_eq!(pages(2, 3), vec![Some(1), Some(2), Some(3)]);
    }
}
