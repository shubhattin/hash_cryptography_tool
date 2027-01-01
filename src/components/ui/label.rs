//! Form label (rust-ui `label`, shadcn-svelte classes).

use leptos::prelude::*;

use super::cn;

#[component]
pub fn Label(
  /// Id of the labelled control.
  #[prop(into, optional)]
  html_for: Option<String>,
  #[prop(into, optional)] class: String,
  children: Children,
) -> impl IntoView {
  let class = cn(
    "flex items-center gap-2 text-sm leading-none font-medium select-none group-data-[disabled=true]:pointer-events-none group-data-[disabled=true]:opacity-50 peer-disabled:cursor-not-allowed peer-disabled:opacity-50",
    &class,
  );
  view! {
    <label data-slot="label" for=html_for class=class>
      {children()}
    </label>
  }
}
