# Implementation status

Updated December 14, 2026. The five-family prototype has expanded into a
68-family DaisyUI 5.8.3 development catalog. This file and README describe the
current implementation. Source and CI are available at
[fuzzycloud/daisydx](https://github.com/fuzzycloud/daisydx).
Production documentation is configured at
[fuzzycloud.github.io/daisydx](https://fuzzycloud.github.io/daisydx/), using the
same tested-artifact Pages deployment pattern as TailYew.

## Implemented

- Renderer-neutral component crate; no renderer or operating-system SDK is
  installed by default. Separate web, desktop, mobile and custom-WebView adapter
  features. Modal and Drawer are gated behind an adapter feature.
- All 68 family entries with a compiled example and individual documentation
  route, source-derived prop/part reference, behavior guidance, and supported
  variant list. Coverage describes these APIs, not universal upstream parity.
- Shared typed composition/native-control macros and 338 generated variant
  choices, plus the original focused Button/Input/Card/Tabs styling enums.
- Native forms: checkbox/mixed state, radios, toggles, range, select, textarea,
  file input, OTP, whole-star rating, validators, fieldsets, labels, and filters.
- Managed modal/drawer focus containment, Escape, form closure, background
  inertness and opener focus restoration; dropdown Escape; tab roving focus.
- Rust Gregorian calendar, ISO values and bounds, controlled month navigation,
  and keyboard destinations. No Cally or calendar JavaScript dependency.
- Bounded pagination, finite progress normalization, labelled loading/status,
  tooltip Escape dismissal, and composable data/navigation/layout/mockup parts.
- Routed responsive docs with grouped search, category filters, working examples,
  actual example source, copy control, themes, visible focus, reduced motion,
  and a static JavaScript-independent colophon. Static-host-friendly hash history.
- A self-contained schema/generator, complete lockfiles, generated API JSON,
  CSS source scanning, drift checks and CI. Original local SVG illustrations.

## Validation completed

| Target | Evidence | Remaining boundary |
| --- | --- | --- |
| Core without adapter | 17 Rust tests with no default features | HTML renderer behavior beyond SSR needs its own integration checks |
| All adapter features | 19 Rust tests | Enabling a feature is not a device compatibility claim |
| Web debug | Full build and Chromium interaction suite | Firefox/Safari/assistive technology testing pending |
| Web production | Optimized bundle and complete browser suite, including /daisydx/ hosting | Cross-browser and assistive-technology checks pending |
| Linux desktop | DX bundle build and 15-second startup smoke run without startup errors | Full WebView interaction/accessibility suite pending |
| Android x86_64 | Normal DX Android build and debug APK assembly; API 36.1 emulator startup/rendering, real touch theme toggle and routed catalog navigation | Full control/focus/keyboard suite, ARM and physical devices pending |
| iOS / macOS / Windows | Platform features and shared code are present | Not built or run in this environment |

Clippy passes with warnings denied. Formatting, Rust API documentation, generated
catalog/API consistency, family/example coverage, variant CSS, and static
attribution checks pass.

The browser suite visits every one of the 68 routes at desktop and 375px phone
width. It verifies actual example source and prop references, no horizontal page
overflow, and no clipped live previews. Focused interaction checks cover:

- Button activation and disabled state; controlled input and preservation of
  uncontrolled text across rerenders.
- Mixed checkbox property, radio exclusivity, range input, native select and
  programmatic selection, textarea edits, file selection, OTP constraints,
  rating choices, and native validator validity.
- Modal/Drawer top-layer state, initial focus, repeated Tab cycling, Escape,
  dialog-form close, reopening, and opener focus restoration.
- Exclusive native accordions, dropdown Escape/focus restoration, native
  megamenu popover opening and Escape.
- Tab selection/focus/disabled skipping, pagination bounds, calendar arrow
  navigation/selection and month transitions.
- Catalog category/search filters, themes, direct-link reload, reduced motion,
  and JavaScript-disabled colophon access. No browser runtime errors.

Regression checks include a closed drawer not mounting an intercepting fixed
backdrop, Gregorian century/leap/date boundaries, reversed date bounds,
nonfinite progress, and integer-limit pagination counts.

## Local build artifacts and test evidence

- Web: `target/dx/daisydx-demo/release/web/public/`
- Linux desktop: `target/dx/daisydx-demo/debug/linux/app/`
- Android debug APK:
  `target/dx/daisydx-demo/debug/android/app/app/build/outputs/apk/debug/app-debug.apk`
- Temporary browser suite: `/tmp/playwright-test-daisydx-catalog.js`
- Temporary screenshots: `/tmp/daisydx-all-*.png` and
  `/tmp/daisydx-android*.png`

The Android test used an isolated read-only emulator session, which was closed
without saving emulator data. No physical device was modified. Local packaging
needed the exact Gradle 9.1.0 distribution cached after a wrapper download timeout,
and the full JDK 21 selected through JAVA_HOME instead of a runtime-only JDK 25
installation. These were environment fixes, not component-library changes.
Dioxus's generated Android project emits upstream Gradle deprecation warnings;
its debug APK still assembles successfully.

The browser check is parameterized with TARGET_URL and ran against both the
debug and release HTTP servers. CI currently runs Rust checks and builds the
production web docs, then publishes passing main builds through a separate
GitHub Pages deployment job. Pull requests do not deploy. The temporary browser
script and device checks are not CI coverage. Crate publication remains pending.

The production build uses `--base-path daisydx`. Finalization verifies bootstrap
asset paths and bundled WASM/CSS, adds canonical/structured metadata, publishes
the static colophon at `/daisydx/colophon/`, and includes dependency notices,
robots.txt and a sitemap. The Pages-style browser check also verifies assets,
all component routes, direct-link reload, and the JavaScript-disabled colophon.

## Remaining release work

1. Complete platform-specific interaction and accessibility validation, starting
   with Android dialog/drawer/tab/calendar behavior and desktop WebViews. Add
   browser-engine, native SDK and device runners where available. iOS remains
   unverified; do not claim platform parity.
2. Add richer behaviors only where intended: whole-star rating is the current
   API; decorative HoverGallery, Hover3d, Diff, Fab and other composition
   primitives leave important behavior and accessible alternatives to consumers.
   Calendar localization, Monday-first weeks, and ranges are future enhancements.
3. Confirm crate availability, final ownership wording, release
   licensing, transitive dependency notices, and registry-friendly CSS source
   distribution. Both packages intentionally remain publish=false.

TailYew remains a behavioral/project reference. Its Rust source license is
unverified; no Rust source, generated bundles, or artwork were copied. The
DaisyDx generator and build require no TailYew checkout.
