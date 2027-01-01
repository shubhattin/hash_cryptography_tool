//! UI primitives: rust-ui components (https://leptos.rust-ui.com, added with
//! `ui add`, see `ui_config.toml`), with shadcn-svelte's class strings and
//! controlled state (signals and callbacks instead of inline `<script>`s).
//!
//! rust-ui's helper crates (`leptos_ui`, `icons`) need nightly Rust, so their
//! `clx!` macro is vendored in [`macros`] and icons come from `icondata_lu`
//! through [`icon::Icon`].

#[macro_use]
pub mod macros;

pub mod alert;
pub mod badge;
pub mod button;
pub mod card;
pub mod dropdown_menu;
pub mod field;
pub mod icon;
pub mod input;
pub mod label;
pub mod native_select;
pub mod segmented;
pub mod slider;
pub mod spinner;
pub mod switch;
pub mod tabs;
pub mod textarea;
pub mod tooltip;

/// Merge Tailwind classes; later classes win (`tw_merge`).
pub fn cn(base: &str, extra: &str) -> String {
  tw_merge::tw_merge!(base, extra)
}
