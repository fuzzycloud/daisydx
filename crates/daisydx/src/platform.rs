//! The only DOM-specific adapter. Uses Dioxus document evaluation, never web-sys.
//! Web, desktop, and mobile use the same HTML/WebView contract.

use dioxus::prelude::*;

pub(crate) fn sync_dialog(id: String, open: bool, onclose: EventHandler<()>) {
    let mut eval = document::eval(include_str!("scripts/dialog.js"));
    let _ = eval.send((id, open));
    if open {
        spawn(async move {
            if eval.recv::<()>().await.is_ok() {
                onclose.call(());
            }
        });
    }
}

pub(crate) fn focus(id: String) {
    let eval =
        document::eval("const id = await dioxus.recv(); document.getElementById(id)?.focus();");
    let _ = eval.send(id);
}

pub(crate) fn set_mixed(id: String, mixed: bool) {
    let eval = document::eval(
        "const [id, mixed] = await dioxus.recv(); const element = document.getElementById(id); if (element) element.indeterminate = mixed;",
    );
    let _ = eval.send((id, mixed));
}

pub(crate) fn set_value(id: String, value: String) {
    let eval = document::eval(
        "const [id, value] = await dioxus.recv(); const element = document.getElementById(id); if (element && element.value !== value) element.value = value;",
    );
    let _ = eval.send((id, value));
}

pub(crate) fn close_details(id: String) {
    let eval = document::eval(
        "const id = await dioxus.recv(); const element = document.getElementById(id); if (element?.open) { element.open = false; element.querySelector('summary')?.focus(); }",
    );
    let _ = eval.send(id);
}

pub(crate) fn close_dialog(id: String) {
    let eval =
        document::eval("const id = await dioxus.recv(); document.getElementById(id)?.close();");
    let _ = eval.send(id);
}
