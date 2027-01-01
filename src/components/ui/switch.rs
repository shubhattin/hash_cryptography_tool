//! Switch (rust-ui `switch`, shadcn-svelte classes). Controlled: `checked`
//! is the truth, `on_change` gets the requested new value.

use leptos::prelude::*;

use super::cn;

#[component]
pub fn Switch(
  #[prop(into)] checked: Signal<bool>,
  #[prop(into)] on_change: Callback<bool>,
  #[prop(into, optional)] disabled: Signal<bool>,
  #[prop(into, optional)] class: String,
  #[prop(into, optional)] aria_label: Option<Signal<String>>,
) -> impl IntoView {
  let state = move || {
    if checked.get() {
      "checked"
    } else {
      "unchecked"
    }
  };
  let class = cn(
    "peer group/switch relative inline-flex shrink-0 items-center rounded-full border-2 transition-all outline-none after:absolute after:-inset-x-3 after:-inset-y-2 focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/30 data-[size=default]:h-5 data-[size=default]:w-8 data-checked:border-primary data-checked:bg-primary data-unchecked:border-transparent data-unchecked:bg-input/90 data-disabled:cursor-not-allowed data-disabled:opacity-50 cursor-pointer",
    &class,
  );
  view! {
    <button
      type="button"
      role="switch"
      data-slot="switch"
      data-size="default"
      data-state=state
      data-disabled=move || disabled.get().then_some("")
      aria-checked=move || checked.get().to_string()
      aria-label=move || aria_label.map(|l| l.get())
      disabled=move || disabled.get()
      class=class
      on:click=move |ev| {
        ev.prevent_default();
        if !disabled.get_untracked() {
          on_change.run(!checked.get_untracked());
        }
      }
    >
      <span
        data-slot="switch-thumb"
        data-state=state
        class="pointer-events-none block size-4 rounded-full bg-background shadow-sm ring-0 transition-transform not-dark:bg-clip-padding data-checked:translate-x-[calc(100%-4px)] dark:data-checked:bg-primary-foreground data-unchecked:translate-x-0 dark:data-unchecked:bg-foreground"
      ></span>
    </button>
  }
}
