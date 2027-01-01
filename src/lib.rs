//! Hash Tool: hashing, encoding, password-hashing and encryption tools that run
//! entirely in the browser.
//!
//! - [`app`]: HTML shell, root component, routes.
//! - [`pages`], [`components`]: the UI (rust-ui based primitives in
//!   [`components::ui`]).
//! - [`utils`]: the crypto, and small browser helpers.

#![recursion_limit = "256"]

pub mod app;
pub mod components;
pub mod pages;
pub mod utils;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
  console_error_panic_hook::set_once();
  leptos::mount::hydrate_body(app::App);
}
