#![allow(non_snake_case)]
use daisydx::{Button, ButtonStyle, Input};
use dioxus::prelude::*;
#[cfg(all(feature = "web", target_arch = "wasm32"))]
use dioxus::router::components::HistoryProvider;
mod catalog;
mod examples;
use catalog::ENTRIES;

const CATEGORIES: &[&str] = &[
    "Actions",
    "Data display",
    "Feedback",
    "Forms",
    "Navigation",
    "Layout",
    "Mockups",
];
const INSTALL: &str = r#"[dependencies]
daisydx = { path = "../daisydx/crates/daisydx", default-features = false, features = ["web"] }
dioxus = { version = "=0.7.10", features = ["web"] }"#;
const CSS: &str = r#"@import "tailwindcss";
@source "../src/**/*.rs";
@source "../../daisydx/crates/daisydx/src/**/*.rs";
@plugin "daisyui" { themes: light --default, dark --prefersdark; }"#;

#[derive(Clone, Routable, Debug, PartialEq)]
enum Route {
    #[layout(Shell)]
    #[route("/")]
    Home {},
    #[route("/getting-started")]
    GettingStarted {},
    #[route("/components")]
    ComponentIndex {},
    #[route("/components/:slug")]
    ComponentPage { slug: String },
    #[route("/platforms")]
    Platforms {},
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Stylesheet { href: asset!("/assets/output.css") }
        RoutedApp {}
    }
}

#[component]
fn RoutedApp() -> Element {
    // Hash history keeps refresh and deep links working on ordinary static hosts.
    // Desktop/mobile use their renderer-provided history instead.
    #[cfg(all(feature = "web", target_arch = "wasm32"))]
    return rsx! {
        HistoryProvider {
            history: |_| std::rc::Rc::new(dioxus::web::HashHistory::new(true)) as std::rc::Rc<dyn dioxus::history::History>,
            Router::<Route> {}
        }
    };
    #[cfg(not(all(feature = "web", target_arch = "wasm32")))]
    rsx! { Router::<Route> {} }
}

fn matches(entry: &catalog::Entry, query: &str) -> bool {
    query.split_whitespace().all(|term| {
        format!("{} {} {}", entry.name, entry.category, entry.description)
            .to_lowercase()
            .contains(term)
    })
}

#[component]
fn Shell() -> Element {
    let mut query = use_signal(String::new);
    let mut dark = use_signal(|| false);
    let mut mobile_nav = use_signal(|| false);
    let route = use_route::<Route>();
    let term = query().to_lowercase();
    let count = ENTRIES.iter().filter(|entry| matches(entry, &term)).count();
    // Route changes return reading focus to main content, after its new DOM mounts.
    use_effect(use_reactive((&route,), move |_| {
        mobile_nav.set(false);
        let _ = document::eval("document.getElementById('main')?.focus({preventScroll:true});");
    }));
    rsx! {
        div { "data-theme": if dark() { "dark" } else { "light" }, class: "docs",
            a { href: "#main", class: "skip-link", onclick: move |event| {
                event.prevent_default();
                let _ = document::eval("document.getElementById('main')?.focus();");
            }, "Skip to content" }
            header { class: "site-header",
                Link { to: Route::Home {}, class: "brand", span { class: "daisy-mark", "aria-hidden": "true", "✿" } "DaisyDx" }
                span { class: "header-note", "DaisyUI, expressed in Rust." }
                Button { variant: ButtonStyle::Ghost, onclick: move |_| dark.toggle(),
                    if dark() { "Light theme" } else { "Dark theme" }
                }
            }
            div { class: "docs-layout",
                aside { class: "sidebar",
                    nav { "aria-label": "Documentation",
                        div { class: "primary-nav",
                            Link { to: Route::Home {}, active_class: "active", "Overview" }
                            Link { to: Route::GettingStarted {}, active_class: "active", "Getting started" }
                            Link { to: Route::ComponentIndex {}, active_class: "active", "All components" }
                            Link { to: Route::Platforms {}, active_class: "active", "Platforms & features" }
                        }
                        label { r#for: "component-search", "Find a component" }
                        Input { id: "component-search", r#type: "search", placeholder: "Search 68 families", value: query(),
                            oninput: move |event: FormEvent| { query.set(event.value()); mobile_nav.set(true); }
                        }
                        button { class: "mobile-nav-toggle btn btn-ghost", r#type: "button",
                            "aria-expanded": mobile_nav().to_string(), "aria-controls": "component-navigation",
                            onclick: move |_| mobile_nav.toggle(),
                            if mobile_nav() { "Hide component navigation" } else { "Browse 68 components" }
                        }
                        div { id: "component-navigation", class: if mobile_nav() { "sidebar-catalog" } else { "sidebar-catalog catalog-closed" },
                            p { class: "search-count", role: "status", "{count} components" }
                            for category in CATEGORIES {
                                if ENTRIES.iter().any(|entry| entry.category == *category && matches(entry, &term)) {
                                    div { class: "nav-category",
                                        p { class: "nav-caption", "{category}" }
                                        for entry in ENTRIES.iter().filter(|entry| entry.category == *category && matches(entry, &term)) {
                                            Link { to: Route::ComponentPage { slug: entry.slug.into() }, active_class: "active", "{entry.name}" }
                                        }
                                    }
                                }
                            }
                            if count == 0 { p { role: "status", "No matching components. Try a name or category." } }
                        }
                    }
                    p { class: "sidebar-foot", "0.1 development preview", br {} "68 families, with platform validation tracked separately." }
                }
                main { id: "main", tabindex: -1,
                    Outlet::<Route> {}
                    footer { class: "docs-footer",
                        p {
                            a { href: "https://github.com/fuzzycloud/daisydx", "Source on GitHub" }
                            " / "
                            a { href: "https://github.com/fuzzycloud/daisydx/issues", "Report an issue" }
                            " / "
                            a { href: "https://github.com/fuzzycloud/daisydx/actions/workflows/ci.yml", "Build status" }
                        }
                        p { "DaisyDx grows from the ideas in ", a { href: "https://github.com/fuzzycloud/tailyew", "TailYew" }, ". Built with Dioxus, DaisyUI, and Tailwind CSS." }
                        a { href: asset!("/assets/colophon.html"), "Colophon & credits" }
                    }
                }
            }
        }
    }
}

#[component]
fn Home() -> Element {
    rsx! {
        document::Title { "DaisyDx — DaisyUI for Dioxus" }
        section { class: "intro",
            div { class: "intro-copy",
                p { class: "preview-label", "A growing collection for Dioxus" }
                h1 { "Familiar components. A Rust kind of fit." }
                p { class: "lede", "68 DaisyUI families, with typed props, composable children, and native HTML behavior. Pick your platform. Bring your own app." }
                Link { to: Route::GettingStarted {}, class: "btn btn-primary", "Start building" }
            }
            div { class: "intro-specimen",
                div { class: "specimen-flower", "aria-hidden": "true", "✿" }
                p { "A small component. A real interaction." }
                examples::button::Example {}
            }
        }
        section { class: "collection-heading",
            h2 { "The component collection" }
            p { "From a native checkbox to a managed dialog. Each family has a working example, its actual source, and a complete prop reference." }
        }
        div { class: "category-grid",
            for category in CATEGORIES {
                div { class: "category-summary",
                    h3 { "{category}" }
                    p { "{ENTRIES.iter().filter(|entry| entry.category == *category).count()} families" }
                    div { class: "category-links",
                        for entry in ENTRIES.iter().filter(|entry| entry.category == *category) {
                            Link { to: Route::ComponentPage { slug: entry.slug.into() }, "{entry.name}" }
                        }
                    }
                }
            }
        }
        section { class: "guide-section",
            h2 { "Choose what your app needs" }
            p { "The component library installs no renderer by default. Choose web, desktop, or mobile for its WebView adapter, and enable the corresponding Dioxus renderer in your app." }
            Link { to: Route::Platforms {}, class: "link", "See features and platform validation" }
        }
    }
}

#[component]
fn GettingStarted() -> Element {
    rsx! {
        document::Title { "Getting started — DaisyDx" }
        div { class: "page-heading", h1 { "Getting started" } p { class: "lede", "Your Dioxus app. DaisyUI's vocabulary. A small Rust dependency." } }
        section { class: "guide-section",
            h2 { "Add the local crate" }
            p { "DaisyDx is a development preview and is not published to crates.io yet. Adjust the path for your checkout and choose your platform feature." }
            CodeBlock { source: INSTALL.to_string() }
            p { "For desktop or mobile, replace web in both dependencies with desktop or mobile. DaisyDx's feature enables its behavior adapter; the Dioxus feature installs the application renderer." }
            h2 { "Generate your CSS" }
            p { "Install the pinned style dependencies used by this preview:" }
            CodeBlock { source: "npm install -D tailwindcss@4.3.5 @tailwindcss/cli@4.3.5 daisyui@5.8.3".to_string() }
            p { "Scan both your app and DaisyDx. All paths in @source are relative to your stylesheet. Scanning only your app misses classes stored in Rust enums." }
            CodeBlock { source: CSS.to_string() }
            CodeBlock { source: "npx @tailwindcss/cli -i styles/tailwind.css -o assets/output.css --minify".to_string() }
            p { "Load the generated CSS using Dioxus document::Stylesheet. Desktop and mobile apps also need to bundle this local asset. The demo's styles and main file provide a complete working reference." }
            h2 { "Start with a component" }
            Source { source: include_str!("examples/button.rs").to_string() }
            h2 { "Keep native semantics" }
            p { "Buttons default to type=button. Form controls participate through native names and values. Omit controlled state props when the browser should own state; pair supplied values with an event handler when your signal owns them." }
            p { "Use visible labels, stable unique IDs, descriptive links, and meaningful error messages. The component pages explain where your app owns focus, timing, queueing, or validation." }
            h2 { "Run this documentation locally" }
            CodeBlock { source: "rtk npm ci\nrtk npm run generate\nrtk npm run css\ncd demo\nrtk dx serve --web".to_string() }
            p { "Use Rust stable, the wasm32-unknown-unknown target, Node.js 22+, and Dioxus CLI 0.7.10. Static web links use hash history, so direct component links and reload work without server rewrites." }
        }
    }
}

#[component]
fn ComponentIndex() -> Element {
    let mut query = use_signal(String::new);
    let mut category = use_signal(|| "All".to_string());
    let term = query().to_lowercase();
    let chosen = category();
    let entries: Vec<_> = ENTRIES
        .iter()
        .filter(|entry| (chosen == "All" || entry.category == chosen) && matches(entry, &term))
        .collect();
    rsx! {
        document::Title { "Component catalog — DaisyDx" }
        div { class: "page-heading", h1 { "Component catalog" } p { class: "lede", "68 families. Find the part that fits." } }
        label { r#for: "catalog-search", "Search by name, category, or purpose" }
        Input { id: "catalog-search", r#type: "search", class: "catalog-search", placeholder: "Try forms, navigation, or progress", value: query(), oninput: move |event: FormEvent| query.set(event.value()) }
        div { class: "category-filters", "aria-label": "Filter by category",
            for name in std::iter::once(&"All").chain(CATEGORIES.iter()) {
                button { r#type: "button", class: "btn btn-sm", "aria-pressed": (chosen == *name).to_string(), onclick: move |_| category.set(name.to_string()), "{name}" }
            }
        }
        p { role: "status", "{entries.len()} components" }
        div { class: "component-grid",
            for entry in entries {
                Link { to: Route::ComponentPage { slug: entry.slug.into() }, class: "component-card",
                    span { class: "component-category", "{entry.category}" }
                    h2 { "{entry.name}" } p { "{entry.description}" }
                }
            }
        }
    }
}

#[component]
fn ComponentPage(slug: String) -> Element {
    let entry = ENTRIES.iter().find(|entry| entry.slug == slug);
    let Some(entry) = entry else {
        return rsx! { MissingComponent {} };
    };
    rsx! {
        document::Title { "{entry.name} — DaisyDx" }
        div { class: "page-heading",
            Link { to: Route::ComponentIndex {}, class: "back-to-catalog", "Component catalog" }
            p { class: "component-category", "{entry.category}" }
            h1 { "{entry.name}" }
            p { class: "lede", "{entry.description}" }
        }
        section { id: entry.slug, class: "component-section", "aria-label": "{entry.name} example",
            div { class: "example-frame", div { class: "live-preview", key: entry.slug, {(entry.render)()} }
                Source { key: "source-{entry.slug}", source: entry.source.to_string() }
            }
        }
        section { class: "behavior-section", h2 { "Behavior & accessibility" } p { "{entry.behavior}" } }
        if !entry.variants.is_empty() {
            details { class: "api-details", summary { "Typed variants ({entry.variants.len()})" }
                div { class: "table-scroll", table { class: "api-table",
                    thead { tr { th { scope: "col", "Rust variant" } th { scope: "col", "DaisyUI class" } } }
                    tbody { for (variant, class) in entry.variants { tr { td { code { "{variant}" } } td { code { "{class}" } } } } }
                } }
            }
        }
        section { class: "props-section", h2 { "Props" }
            p { "Generated from the component source. Native attributes pass through where listed. Defaults and behavior are documented in Rust API docs and the example above." }
            for api in entry.apis {
                h3 { "{api.name}" }
                div { class: "table-scroll", table { class: "api-table",
                    caption { class: "sr-only", "{api.name} props" }
                    thead { tr { th { scope: "col", "Prop" } th { scope: "col", "Type / purpose" } } }
                    tbody { for (name, description) in api.props { tr { td { code { "{name}" } } td { "{description}" } } } }
                } }
            }
        }
        p { class: "platform-note", "HTML/CSS targets: web, desktop WebView, and mobile WebView. Browser validation does not establish device parity. ", Link { to: Route::Platforms {}, class: "link", "Platform status" } }
    }
}

#[component]
fn Platforms() -> Element {
    rsx! {
        document::Title { "Platforms & features — DaisyDx" }
        div { class: "page-heading", h1 { "One library. Choose your renderer." } }
        p { class: "lede", "Install the renderer your application needs, with a shared set of typed components." }
        div { class: "table-scroll", table { class: "api-table",
            thead { tr { th { "DaisyDx feature" } th { "App feature" } th { "Purpose" } } }
            tbody {
                tr { td { code { "(none)" } } td { "Your renderer or SSR" } td { "Native composition and form controls; no DOM adapter" } }
                tr { td { code { "web" } } td { code { "dioxus/web" } } td { "Browser HTML and WebView interactions" } }
                tr { td { code { "desktop" } } td { code { "dioxus/desktop" } } td { "Desktop WebView interactions" } }
                tr { td { code { "mobile" } } td { code { "dioxus/mobile" } } td { "iOS and Android WebView interactions" } }
                tr { td { code { "webview" } } td { "Custom HTML renderer" } td { "Shared adapter without naming a platform" } }
            }
        } }
        section { class: "guide-section",
            h2 { "What needs an adapter?" }
            p { "Modal and Drawer are exported only with a WebView feature. Managed focus movement, mixed checkbox state, select value synchronization, and dropdown Escape handling use Dioxus document evaluation through a single adapter. Native disclosures, form behavior, composition, and Rust date logic remain shared." }
            h2 { "Platform validation" }
            p { "Debug and production web builds pass the complete 68-page Chromium sweep. A Linux desktop bundle builds and passes a startup smoke check. An Android x86_64 debug APK builds and runs on an API 36.1 emulator, with rendering, touch theme switching, and catalog navigation checked. Full desktop/mobile interaction suites, physical devices, other desktop operating systems, and iOS still need validation. No full platform parity claim is made." }
            p { "DaisyUI is an HTML/CSS library. GPU-native and terminal renderers need different primitives. Popover-based navigation requires Popover API support; modal surfaces require HTMLDialogElement.showModal. Older WebViews need feature checks or simpler UI alternatives." }
            h2 { "Run another platform" }
            CodeBlock { source: "cd demo\nrtk dx serve --desktop\n# Or, with the appropriate SDK/device:\nrtk dx serve --android\nrtk dx serve --ios".to_string() }
            p { "Your renderer installs its operating-system dependencies and SDKs. DaisyDx does not install alternate renderers or SDKs. Generate and bundle your CSS for every platform." }
            h2 { "Preview status" }
            p { "The catalog covers all 68 DaisyUI 5.8.3 families at the documented API level. Some families are composition primitives where your app owns behavior. The source and CI workflow are on GitHub, and documentation deployment is managed by GitHub Pages. Release licensing, final ownership, and crate publication remain pending." }
        }
    }
}

#[component]
fn MissingComponent() -> Element {
    rsx! { div { class: "page-heading", h1 { "Component not found" } p { "Choose a component from the catalog or search the navigation." } Link { to: Route::ComponentIndex {}, class: "btn btn-primary", "Open the catalog" } } }
}

#[component]
fn NotFound(segments: Vec<String>) -> Element {
    let _ = segments;
    rsx! { document::Title { "Page not found — DaisyDx" } MissingComponent {} }
}

#[component]
fn CodeBlock(source: String) -> Element {
    rsx! { pre { code { "{source}" } } }
}

#[component]
fn Source(source: String) -> Element {
    let mut status = use_signal(|| "Copy source");
    rsx! { details { class: "source-details",
        summary { "Example source" }
        Button { class: "copy-button", variant: ButtonStyle::Ghost,
            onclick: {
                let source = source.clone();
                move |_| {
                    let source = source.clone();
                    async move {
                        let eval = document::eval("const text = await dioxus.recv(); try { await navigator.clipboard.writeText(text); return true; } catch { return false; }");
                        let _ = eval.send(source);
                        let copied = eval.await.ok().and_then(|value| value.as_bool()).unwrap_or(false);
                        status.set(if copied { "Copied" } else { "Select text to copy" });
                    }
                }
            }, "{status}"
        }
        pre { code { "{source}" } }
    } }
}
