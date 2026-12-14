# DaisyDx

[![Checks](https://github.com/fuzzycloud/daisydx/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/fuzzycloud/daisydx/actions/workflows/ci.yml)

Typed DaisyUI components for Dioxus, with a complete **68-family catalog**, live
examples, and individual documentation pages. Independent of
[TailYew](https://github.com/fuzzycloud/tailyew), which inspired the project.

This is a development preview. Coverage means the documented DaisyDx API for
each DaisyUI 5.8.3 family; it does not mean every upstream variant, interaction,
or platform has identical behavior. The crate is not published.

- [Source repository](https://github.com/fuzzycloud/daisydx)
- [Live documentation and component catalog](https://fuzzycloud.github.io/daisydx/)
- [Local development guide](#documentation-and-local-development)
- [Report a bug or request a component improvement](https://github.com/fuzzycloud/daisydx/issues)
- [Build and test results](https://github.com/fuzzycloud/daisydx/actions/workflows/ci.yml)
- [Platform validation status](docs/STATUS.md)

The documentation is published through GitHub Pages at
[fuzzycloud.github.io/daisydx](https://fuzzycloud.github.io/daisydx/), with a
[static colophon](https://fuzzycloud.github.io/daisydx/colophon/).

## Choose your platform

The component library installs **no renderer by default**. Select an adapter
feature and enable the corresponding Dioxus renderer in your application:

| DaisyDx feature | Application renderer | Includes |
| --- | --- | --- |
| none | Your HTML renderer or SSR | Composition, native form controls, shared Rust behavior |
| `web` | `dioxus/web` | Shared WebView interaction adapter |
| `desktop` | `dioxus/desktop` | Same adapter for desktop WebViews |
| `mobile` | `dioxus/mobile` | Same adapter for Android/iOS WebViews |
| `webview` | Custom HTML/WebView renderer | Adapter without naming a platform |

Adapter features enable Modal and Drawer, managed focus, mixed checkbox state,
select synchronization, and dropdown Escape handling. They deliberately do not
install renderers or SDKs. All components require HTML/CSS; GPU-native and
terminal renderers need different primitives.

```toml
[dependencies]
daisydx = { path = "../daisydx/crates/daisydx", default-features = false, features = ["web"] }
dioxus = { version = "=0.7.10", features = ["web"] }
```

For desktop or mobile, replace `web` in both dependencies. Use the normal
Dioxus platform SDK setup. See [validation status](docs/STATUS.md) for the exact
builds and interactions checked; browser tests are not proof of device parity.

## Components

| Category | Families |
| --- | --- |
| Actions | Button, Dropdown, Fab, Modal, Swap, ThemeController |
| Data display | Accordion, Avatar, Badge, Card, Carousel, Chat, Collapse, Diff, HoverGallery, Kbd, List, Stats, Table, TextRotate, Timeline |
| Feedback | Alert, Countdown, Loading, Progress, RadialProgress, Skeleton, Status, Toast, Tooltip |
| Forms | Calendar, Checkbox, Fieldset, FileInput, Filter, Input, Label, Otp, Radio, Range, Rating, Select, Textarea, Toggle, Validator |
| Navigation | Breadcrumbs, Dock, Link, Megamenu, Menu, Navbar, Pagination, Tabs |
| Layout | Aura, Divider, Drawer, Footer, Hero, Hover3d, Indicator, Join, Mask, Stack |
| Mockups | MockupBrowser, MockupCode, MockupPhone, MockupWindow |

Composed parts include CardBody/Title/Actions, ChatBubble/Header/Footer/Image,
NavbarStart/Center/End, StatTitle/Value/Description, Step, Timeline regions,
fieldset legends, menu titles, and mockup parts. API tables document every part.

```rust
use daisydx::{Badge, BadgeVariant, Button, ButtonColor};
use dioxus::prelude::*;

#[component]
fn GardenActions() -> Element {
    rsx! {
        Badge { variants: vec![BadgeVariant::Success, BadgeVariant::Outline], "Growing" }
        Button { color: ButtonColor::Primary, onclick: |_| {}, "Save notes" }
    }
}
```

Simple composition components accept a typed `variants` list for independent
DaisyUI choices and `class` for application utilities. Specialized components
use focused props: Button has color/style/size, Tabs owns selection, and
Calendar uses controlled ISO dates and month navigation. Avoid contradictory
variant combinations. Native attributes pass through where listed; arbitrary
native listeners can be supplied in the attributes vector using Dioxus events.

## CSS on every platform

The crate ships literal class mappings, not compiled CSS. Install Tailwind CSS
4 and DaisyUI 5, then scan both your application and the DaisyDx sources.
Paths are relative to the stylesheet:

```css
@import "tailwindcss";
@source "../src/**/*.rs";
@source "../../daisydx/crates/daisydx/src/**/*.rs";
@plugin "daisyui" { themes: light --default, dark --prefersdark; }
```

Generate the output with the Tailwind CLI and load it through
`document::Stylesheet`. Desktop/mobile apps need the same local CSS asset.
Scanning only your app misses variant names stored in Rust enums. Installation
is currently path-based; registry-friendly CSS source distribution remains a
release task.

## Documentation and local development

Use Rust stable, Node.js 22+, `wasm32-unknown-unknown`, and Dioxus CLI **0.7.10**.
The lockfiles pin dependencies. RTK prefixes below follow this workspace's
command conventions; RTK is not a dependency of the library or generator.

```sh
rtk npm ci
rtk npm run generate
rtk npm run css
rtk cargo install dioxus-cli --version 0.7.10 --locked
cd demo
rtk dx serve --web
```

Run `rtk npm run css:watch` in another terminal for style changes. From `demo/`,
use `rtk dx serve --desktop`, `rtk dx serve --android`, or `rtk dx serve --ios`
with the corresponding SDK and device/simulator.
Android packaging requires a full JDK; this workspace was validated with JDK 21.
Set `JAVA_HOME` to that JDK rather than a runtime-only Java installation.

Every family has a route such as `/#/components/calendar`. Hash history makes
reload and direct links work on static hosts without server rewrites; native
renderers use their provided history. The site includes categorized search,
responsive navigation, themes, copyable compiled source, generated API/variant
tables, behavior notes, keyboard focus, and reduced-motion handling. The static
colophon is readable without JavaScript. Example illustrations are original,
local SVGs; no third-party image service or font CDN is required.

For the production Pages build, run `rtk npm run build:docs` at the workspace
root. It builds CSS, runs DX with `--base-path daisydx`, and verifies/finalizes
`target/dx/daisydx-demo/release/web/public/`. The output includes canonical
metadata, a stable `/colophon/` page, third-party notices, a sitemap, and
`.nojekyll`. To preview that production output, mount it at `/daisydx/` on an
HTTP server. Ordinary `dx serve --web` development keeps its default root path.

Like TailYew, GitHub Actions uploads the tested site artifact and deploys it in
a separate Pages job. Deployment runs on `main` after both library validation
and the web build pass. Pull requests validate the same production build
without publishing. The workflow also supports manual dispatch. GitHub Pages
must use the **GitHub Actions** publishing source, not a generated-output branch.

The optional WASM-only web-sys/Location dependency in the demo works around
Dioxus 0.7.10's minimal-feature history build. It stays outside the library.

## How the catalog stays consistent

`catalog/components.json` defines the family list, composition parts, native
roots, supported class variants, and behavior guidance. `npm run generate`
produces the shared Rust wrappers, compiled example dispatch, and API metadata.
It reads handwritten Props structs and shared macro props so the reference
reflects the actual source. Generated output is committed and checked for drift.
No TailYew checkout is required to build or regenerate DaisyDx.

Add/edit native composition in the schema. Put behavior in the focused Rust
modules and DOM-specific work in `platform.rs`. Add a real example under
`demo/src/examples/`; it must export an `Example` component. Regenerate, build
CSS, and compile the demo. Unsupported parser formats fail instead of silently
dropping props. Use `class` for ad hoc application styling rather than expanding
the component API for every utility.

## Checks

```sh
rtk cargo fmt --all --check
rtk cargo test -p daisydx --no-default-features --locked
rtk cargo test -p daisydx --all-features --locked
rtk cargo clippy -p daisydx --all-features --all-targets --locked -- -D warnings
rtk cargo doc -p daisydx --all-features --no-deps --locked
rtk npm run css
rtk npm run check:docs
```

Rust tests cover native form semantics, safe numeric bounds, Gregorian date
logic, keyboard destinations, bounded pagination, accessibility relationships,
and closed drawer overlays. Documentation checks verify all 68 families,
source-derived props/parts, compiled examples, variant CSS, routes, and credits.
The web build compiles every example. CI performs Rust checks, builds the
production docs, and deploys passing `main` builds to GitHub Pages; device SDK
testing remains separately tracked.

## Behavior boundaries

- Native controls retain form names, values, labels, validation, disabled state,
  and browser-owned state when controlled props are omitted. Supply values and
  matching handlers for signal-owned state. A file picker stays uncontrolled.
- Modal and Drawer require stable unique IDs and modern native dialog support.
  Update `open` in `onclose`. Escape, dialog forms, focus cycling, inert backdrop,
  and opener focus restoration are managed. Drawer content mounts while open.
- Accordion/Collapse use native details; exclusive accordion grouping depends on
  details-name support. Dropdown uses normal tab order, not an ARIA menu.
  Megamenu uses native popovers and requires a supporting WebView.
- Calendar uses Rust Gregorian date logic and native buttons, with no Cally or
  other calendar JavaScript. It accepts ISO dates, inclusive bounds, and a
  controlled visible month. Labels are English; weeks begin Sunday. Arrow keys,
  Home/End, and PageUp/PageDown move focus with an adapter enabled.
- Tabs are controlled, horizontal, and automatically activated. Disabled items
  are skipped; hidden panels remain mounted. Keep IDs and item ordering stable.
- Ratings currently use whole stars. HoverGallery and Diff are visual
  primitives requiring accessible alternatives; decorative Hover3d content
  should be noninteractive. Your app owns timers, toast queues, and dismissal.

Release licensing and final ownership are undecided; `publish = false` remains
intentional. TailYew Rust source and artwork were not copied. See
[third-party notices](THIRD_PARTY_NOTICES.md) and [status](docs/STATUS.md).
