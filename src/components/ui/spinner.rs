//! Spinner (rust-ui `spinner`).

use leptos::prelude::*;

use super::cn;
use super::icon::{Icon, LuLoaderCircle};

#[component]
pub fn Spinner(#[prop(into, optional)] class: String) -> impl IntoView {
  view! {
    <span role="status" aria-label="Loading" class="contents">
      <Icon icon=LuLoaderCircle class=cn("size-4 animate-spin", &class) />
    </span>
  }
}
