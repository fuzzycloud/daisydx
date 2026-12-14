use daisydx::*;
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn button_preserves_native_form_semantics_and_custom_attributes() {
    let html = render(|| {
        rsx! {
            Button { color: ButtonColor::Primary, variant: ButtonStyle::Outline,
                size: ButtonSize::Sm, class: "consumer-class", disabled: true,
                name: "intent", value: "save", "aria-label": "Save draft", "Save"
            }
        }
    });
    for expected in [
        "btn-primary",
        "btn-outline",
        "btn-sm",
        "consumer-class",
        "type=\"button\"",
        "disabled",
        "name=\"intent\"",
        "value=\"save\"",
        "aria-label=\"Save draft\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    let html = render(|| rsx! { Button { r#type: "submit", "Send" } });
    assert!(html.contains("type=\"submit\""));
}

#[test]
fn input_forwards_values_labels_validation_and_uncontrolled_state() {
    let html = render(|| {
        rsx! {
            Input { id: "email", name: "email", r#type: "email", value: "a&b@example.com",
                required: true, readonly: true, "aria-describedby": "help", color: InputColor::Error }
        }
    });
    for expected in [
        "id=\"email\"",
        "type=\"email\"",
        "value=\"a&#38;b@example.com\"",
        "required",
        "readonly",
        "aria-describedby=\"help\"",
        "input-error",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    let html = render(|| rsx! { Input { name: "uncontrolled" } });
    assert!(!html.contains("value="));
}

#[test]
fn cards_compose_without_losing_attributes() {
    let html = render(|| {
        rsx! {
            Card { variant: CardStyle::Dash, side: true, id: "card",
                CardBody { CardTitle { "Plant" } CardActions { Button { "Save" } } }
            }
        }
    });
    for expected in [
        "card-dash",
        "card-side",
        "id=\"card\"",
        "card-body",
        "card-title",
        "card-actions",
        "Plant",
    ] {
        assert!(html.contains(expected));
    }
}

#[test]
fn tabs_link_buttons_to_panels_and_keep_inactive_panels_hidden() {
    let html = render(|| {
        rsx! {
            Tabs { id: "guide", label: "Guide", selected: 99, onselect: |_| {}, items: vec![
                TabItem { label: "First".into(), disabled: false, content: rsx! { "First content" } },
                TabItem { label: "Later".into(), disabled: true, content: rsx! { "Later content" } },
            ] }
        }
    });
    for expected in [
        "role=\"tablist\"",
        "aria-controls=\"guide-panel-0\"",
        "aria-labelledby=\"guide-tab-0\"",
        "aria-selected=\"true\"",
        "tabindex=0",
        "tabindex=-1",
        "hidden",
        "Later content",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}

#[cfg(feature = "webview")]
#[test]
fn modal_starts_closed_on_server_and_has_an_accessible_name() {
    let html = render(|| {
        rsx! {
            Modal { id: "notes", open: true, labelled_by: "title", onclose: |_| {}, h2 { id: "title", "Notes" } }
        }
    });
    assert!(html.contains("<dialog"));
    assert!(html.contains("aria-labelledby=\"title\""));
    assert!(
        !html.contains(" open"),
        "Only the mounted adapter may open the native dialog"
    );
}
