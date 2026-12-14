const [id, open] = await dioxus.recv();
const dialog = document.getElementById(id);
if (!dialog || !dialog.isConnected) return;
if (open && !dialog.open) {
    dialog.__daisydxReturnFocus = document.activeElement;
    const containTab = (event) => {
        if (event.key !== "Tab") return;
        const focusable = [...dialog.querySelectorAll(
            'a[href], button, input, select, textarea, [tabindex], [contenteditable="true"]'
        )].filter(element => !element.disabled && element.tabIndex >= 0 && element.getClientRects().length > 0);
        const first = focusable[0];
        const last = focusable.at(-1);
        if (!first) {
            event.preventDefault();
            dialog.focus();
        } else if (event.shiftKey && (document.activeElement === first || document.activeElement === dialog)) {
            event.preventDefault();
            last.focus();
        } else if (!event.shiftKey && (document.activeElement === last || document.activeElement === dialog)) {
            event.preventDefault();
            first.focus();
        }
    };
    dialog.addEventListener("keydown", containTab);
    dialog.addEventListener("close", () => {
        dialog.removeEventListener("keydown", containTab);
        const target = dialog.__daisydxReturnFocus;
        if (target?.isConnected) target.focus();
        dioxus.send(null);
    }, { once: true });
    dialog.showModal();
} else if (!open && dialog.open) {
    dialog.close();
}
