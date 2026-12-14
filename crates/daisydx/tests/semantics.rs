use daisydx::*;
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn native_choices_keep_group_names_and_optional_checked_state() {
    let html = render(|| {
        rsx! {
            fieldset {
                legend { "Location" }
                Radio { name: "location", value: "inside", "aria-label": "Inside" }
                Radio { name: "location", value: "outside", "aria-label": "Outside" }
                Toggle { name: "notifications", checked: false, disabled: true }
                Checkbox { id: "mixed", indeterminate: true, name: "beds" }
            }
        }
    });
    assert_eq!(html.matches("name=\"location\"").count(), 2);
    assert!(html.contains("type=\"radio\""));
    assert!(html.contains("type=\"checkbox\""));
    assert!(html.contains("aria-checked=\"mixed\""));
    assert!(!html.contains("checked=true"));
    assert!(html.contains("disabled"));
}

#[test]
fn progress_preserves_indeterminate_state_and_normalizes_invalid_numbers() {
    let html = render(|| rsx! { Progress { label: "Pending" } });
    assert!(html.contains("<progress"));
    assert!(!html.contains("value="));
    let html = render(|| rsx! { Progress { label: "Complete", max: -1.0, value: 500.0 } });
    assert!(html.contains("max=100"));
    assert!(html.contains("value=100"));
    let html = render(|| rsx! { RadialProgress { label: "Invalid", value: f64::NAN } });
    assert!(html.contains("aria-valuenow=\"0\""));
    assert!(!html.contains("NaN"));
}

#[test]
fn otp_supports_native_autofill_validation_and_clamped_lengths() {
    let html = render(|| rsx! { Otp { label: "Code", length: 255, name: "code", required: true } });
    assert_eq!(html.matches("<input").count(), 1);
    assert_eq!(html.matches("<span").count(), 8);
    assert!(html.contains("autocomplete=\"one-time-code\""));
    assert!(html.contains("inputmode=\"numeric\""));
    assert!(html.contains("maxlength=8"));
    assert!(html.contains("pattern=\"[0-9]{8}\""));
}

#[test]
fn ratings_are_named_radio_groups_and_read_only_prevents_edits() {
    let html = render(
        || rsx! { Rating { name: "rating", label: "Garden health", max: 255, value: 255, read_only: true } },
    );
    assert_eq!(html.matches("type=\"radio\"").count(), 10);
    assert!(html.contains("<legend>Garden health</legend>"));
    assert_eq!(html.matches("disabled=true").count(), 10);
    assert_eq!(html.matches("checked=true").count(), 1);
}

#[test]
fn disclosures_and_safe_links_have_real_native_semantics() {
    let html = render(|| {
        rsx! {
            Accordion { group: "guide", title: rsx! { "Planting" }, "After the frost" }
            daisydx::Link { href: "https://example.com", new_tab: true, "Reference" }
        }
    });
    assert!(html.contains("<details"));
    assert!(html.contains("name=\"guide\""));
    assert!(html.contains("<summary"));
    assert!(!html.contains(" open"));
    assert!(html.contains("rel=\"noopener noreferrer\""));
    assert!(html.contains("target=\"_blank\""));
}

#[test]
fn calendar_bounds_disable_days_and_selection_is_exposed_to_the_grid() {
    let html = render(|| {
        rsx! {
            Calendar { id: "dates", month: "2024-02", value: "2024-02-29", min: "2024-02-28", max: "2024-02-29",
                onmonthchange: |_| {}, onselect: |_| {} }
        }
    });
    assert!(html.contains("role=\"grid\""));
    assert!(html.contains("id=\"dates-2024-02-29\""));
    assert!(!html.contains("id=\"dates-2024-02-30\""));
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
    // 27 disallowed days and both out-of-bounds month-navigation controls.
    assert_eq!(html.matches("disabled=true").count(), 29);
}

#[cfg(feature = "webview")]
#[test]
fn closed_drawers_do_not_mount_fixed_overlays_that_can_intercept_pointer_events() {
    let html = render(|| {
        rsx! { Drawer { id: "tools", open: false, labelled_by: "heading", onclose: |_| {},
            h2 { id: "heading", "Tools" }
        } }
    });
    assert!(html.contains("<dialog"));
    assert!(!html.contains("drawer-overlay"));
    assert!(!html.contains("Tools"));
}
