//! Text input (rust-ui `input`, shadcn-svelte classes).
//!
//! `value` is two-way bound; [`NumberInput`] binds a bounded integer. Other
//! attributes pass through: `<Input value=url attr:type="url" />`.

use leptos::prelude::*;

use super::cn;

pub const INPUT_CLASS: &str = "h-8 w-full min-w-0 rounded-md border border-input bg-background dark:bg-input/40 px-2.5 py-1 text-base transition-[color,box-shadow] duration-200 outline-none file:inline-flex file:h-6 file:border-0 file:bg-transparent file:text-sm file:font-medium file:text-foreground placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/30 disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 md:text-sm dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40";

#[component]
pub fn Input(value: RwSignal<String>, #[prop(into, optional)] class: String) -> impl IntoView {
  view! {
    <input
      data-slot="input"
      class=cn(INPUT_CLASS, &class)
      bind:value=value
    />
  }
}

/// Whole number between `min` and `max`. Half-typed values outside the range
/// are left alone until the field loses focus, then pulled into range.
#[component]
pub fn NumberInput(
  value: RwSignal<u32>,
  min: u32,
  max: u32,
  #[prop(into)] id: String,
  #[prop(into, optional)] class: String,
) -> impl IntoView {
  view! {
    <input
      type="number"
      inputmode="numeric"
      data-slot="input"
      id=id
      min=min
      max=max
      class=cn(INPUT_CLASS, &format!("tabular-nums {class}"))
      prop:value=move || value.get().to_string()
      on:input=move |ev| {
        if let Ok(n) = event_target_value(&ev).parse::<u32>() && (min..=max).contains(&n) {
          value.set(n);
        }
      }
      on:change=move |ev| {
        let n = event_target_value(&ev).parse().unwrap_or(value.get_untracked()).clamp(min, max);
        value.set(n);
        // `prop:value` skips unchanged values, which would leave junk in the field.
        event_target::<web_sys::HtmlInputElement>(&ev).set_value(&n.to_string());
      }
    />
  }
}
