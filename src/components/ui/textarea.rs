//! Textarea (rust-ui `textarea`, shadcn-svelte classes). Grows with its content.

use leptos::prelude::*;

use super::cn;

#[component]
pub fn Textarea(value: RwSignal<String>, #[prop(into, optional)] class: String) -> impl IntoView {
  let class = cn(
    "flex field-sizing-content max-h-96 min-h-16 w-full resize-none rounded-md border border-input bg-background dark:bg-input/40 px-3 py-2 text-base wrap-anywhere transition-[color,box-shadow] duration-200 outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/30 disabled:cursor-not-allowed disabled:opacity-50 md:text-sm",
    &class,
  );
  view! {
    <textarea
      data-slot="textarea"
      class=class
      spellcheck="false"
      autocomplete="off"
      autocapitalize="off"
      bind:value=value
    ></textarea>
  }
}
