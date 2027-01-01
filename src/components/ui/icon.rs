//! Lucide icons (`icondata_lu`), rendered as inline SVG.
//!
//! `<Icon icon=LuPlus />` takes its size from the parent's
//! `[&_svg:not([class*='size-'])]:size-4` rule, or from `class="size-5"`.

use icondata_core::Icon as IconData;
use leptos::prelude::*;

pub use icondata_lu::*;

#[component]
pub fn Icon(icon: IconData, #[prop(into, optional)] class: Signal<String>) -> impl IntoView {
  view! {
    <svg
      xmlns="http://www.w3.org/2000/svg"
      class=move || class.get()
      width="24"
      height="24"
      viewBox=icon.view_box.unwrap_or("0 0 24 24")
      fill=icon.fill.unwrap_or("none")
      stroke=icon.stroke.unwrap_or("currentColor")
      stroke-width=icon.stroke_width.unwrap_or("2")
      stroke-linecap=icon.stroke_linecap.unwrap_or("round")
      stroke-linejoin=icon.stroke_linejoin.unwrap_or("round")
      aria-hidden="true"
      inner_html=icon.data
    ></svg>
  }
}
