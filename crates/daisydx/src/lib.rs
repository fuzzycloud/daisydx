//! Typed DaisyUI components for Dioxus.
//!
//! No renderer is enabled by default. Choose `web`, `desktop`, or `mobile`
//! for WebView interactions, and enable the matching renderer in your app.
//! Consumers must generate DaisyUI CSS and scan this crate's Rust sources.
#![warn(missing_docs)]
#![allow(non_snake_case)]

#[macro_use]
mod macros;

mod button;
mod calendar;
mod card;
mod controls;
mod feedback;
mod generated;
mod input;
mod navigation;
mod tabs;
mod theme;

#[cfg(feature = "webview")]
mod drawer;
#[cfg(feature = "webview")]
mod modal;
#[cfg(feature = "webview")]
mod platform;

pub use button::*;
pub use calendar::*;
pub use card::*;
pub use controls::*;
#[cfg(feature = "webview")]
pub use drawer::*;
pub use feedback::*;
pub use generated::*;
pub use input::*;
#[cfg(feature = "webview")]
pub use modal::*;
pub use navigation::*;
pub use tabs::*;
pub use theme::*;
