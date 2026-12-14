use crate::{TabsStyle, theme::classes};
use dioxus::prelude::*;

/// A labelled tab and its panel. Labels are plain text for accessible naming.
#[derive(Clone, PartialEq)]
pub struct TabItem {
    /// Visible tab label.
    pub label: String,
    /// Panel contents; hidden panels remain mounted to preserve local state.
    pub content: Element,
    /// Disabled tabs are skipped during keyboard navigation.
    pub disabled: bool,
}

/// Props for controlled, horizontally oriented, automatically activated tabs.
#[derive(Props, Clone, PartialEq)]
pub struct TabsProps {
    /// Document-unique ID prefix, stable while mounted.
    pub id: String,
    /// Accessible name for the tablist.
    pub label: String,
    /// Tabs and their contents.
    pub items: Vec<TabItem>,
    /// Active tab index. An invalid or disabled index falls back to the first enabled tab.
    pub selected: usize,
    /// Called with the new index after pointer or keyboard selection.
    pub onselect: EventHandler<usize>,
    /// Strip treatment.
    pub variant: Option<TabsStyle>,
    /// Additional tab strip classes.
    #[props(default)]
    pub class: String,
}

fn active_index(items: &[TabItem], selected: usize) -> Option<usize> {
    items
        .get(selected)
        .filter(|item| !item.disabled)
        .map(|_| selected)
        .or_else(|| items.iter().position(|item| !item.disabled))
}

fn destination(items: &[TabItem], current: usize, key: &Key) -> Option<usize> {
    let enabled: Vec<_> = items
        .iter()
        .enumerate()
        .filter(|(_, item)| !item.disabled)
        .map(|(i, _)| i)
        .collect();
    let position = enabled.iter().position(|&i| i == current)?;
    match key {
        Key::ArrowRight => Some(enabled[(position + 1) % enabled.len()]),
        Key::ArrowLeft => Some(enabled[(position + enabled.len() - 1) % enabled.len()]),
        Key::Home => enabled.first().copied(),
        Key::End => enabled.last().copied(),
        _ => None,
    }
}

/// Linked tabs and panels with roving tabindex, ArrowLeft/Right, Home, and End.
/// Keyboard focus movement requires a WebView feature; semantics and pointer
/// selection remain available in renderer-neutral builds.
pub fn Tabs(props: TabsProps) -> Element {
    let active = active_index(&props.items, props.selected);
    let class = classes("tabs", &[props.variant.map(TabsStyle::class)], &props.class);
    rsx! {
        div {
            div { role: "tablist", "aria-label": props.label, "aria-orientation": "horizontal", class,
                for (index, item) in props.items.iter().enumerate() {
                    button {
                        key: "{index}",
                        id: "{props.id}-tab-{index}",
                        r#type: "button",
                        role: "tab",
                        class: if Some(index) == active { "tab tab-active" } else { "tab" },
                        "aria-selected": (Some(index) == active).to_string(),
                        "aria-controls": "{props.id}-panel-{index}",
                        disabled: item.disabled,
                        tabindex: if Some(index) == active { 0 } else { -1 },
                        onclick: move |_| props.onselect.call(index),
                        onkeydown: {
                            let items = props.items.clone();
                            #[cfg(feature = "webview")]
                            let id = props.id.clone();
                            move |event: KeyboardEvent| {
                                if let Some(next) = destination(&items, index, &event.key()) {
                                    event.prevent_default();
                                    props.onselect.call(next);
                                    #[cfg(feature = "webview")]
                                    crate::platform::focus(format!("{id}-tab-{next}"));
                                }
                            }
                        },
                        "{item.label}"
                    }
                }
            }
            for (index, item) in props.items.iter().enumerate() {
                div {
                    key: "{index}",
                    id: "{props.id}-panel-{index}",
                    role: "tabpanel",
                    "aria-labelledby": "{props.id}-tab-{index}",
                    hidden: Some(index) != active,
                    tabindex: 0,
                    {item.content.clone()}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn items() -> Vec<TabItem> {
        [false, true, false]
            .into_iter()
            .map(|disabled| TabItem {
                label: String::new(),
                content: rsx! {},
                disabled,
            })
            .collect()
    }
    #[test]
    fn keyboard_wraps_and_skips_disabled_tabs() {
        let items = items();
        assert_eq!(destination(&items, 0, &Key::ArrowRight), Some(2));
        assert_eq!(destination(&items, 0, &Key::ArrowLeft), Some(2));
        assert_eq!(destination(&items, 2, &Key::ArrowRight), Some(0));
        assert_eq!(destination(&items, 2, &Key::Home), Some(0));
        assert_eq!(destination(&items, 0, &Key::End), Some(2));
        assert_eq!(destination(&items, 0, &Key::Tab), None);
    }
    #[test]
    fn invalid_selection_and_empty_lists_are_safe() {
        assert_eq!(active_index(&items(), 1), Some(0));
        assert_eq!(active_index(&items(), usize::MAX), Some(0));
        assert_eq!(active_index(&[], 0), None);
        assert_eq!(destination(&[], 0, &Key::Home), None);
    }
}
