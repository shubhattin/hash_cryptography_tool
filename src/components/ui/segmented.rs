//! Segmented control (shadcn `toggle-group` look) for picking one of a few
//! options. Native radio buttons underneath, so arrow keys and screen readers
//! work without extra code.

use leptos::prelude::*;

use super::cn;

#[component]
pub fn Segmented<T>(
  value: RwSignal<T>,
  options: &'static [(T, &'static str)],
  /// Radio group name, unique on the page.
  name: &'static str,
  /// Accessible name of the group.
  label: &'static str,
  #[prop(into, optional)] class: String,
) -> impl IntoView
where
  T: Copy + PartialEq + Send + Sync + 'static,
{
  view! {
    <div
      role="radiogroup"
      aria-label=label
      data-slot="segmented"
      class=cn("flex h-8 w-fit items-center rounded-lg bg-muted p-0.75", &class)
    >
      {options
        .iter()
        .map(|&(option, text)| {
          view! {
            <label class="relative inline-flex h-full flex-1 cursor-pointer items-center justify-center rounded-md border border-transparent px-3 text-sm font-medium whitespace-nowrap text-muted-foreground transition-colors select-none hover:text-foreground has-checked:bg-background has-checked:text-foreground has-checked:shadow-sm has-focus-visible:border-ring has-focus-visible:ring-3 has-focus-visible:ring-ring/30 dark:has-checked:bg-secondary">
              <input
                type="radio"
                name=name
                class="absolute inset-0 cursor-pointer appearance-none opacity-0"
                checked=value.get_untracked() == option
                prop:checked=move || value.get() == option
                on:change=move |_| value.set(option)
              />
              {text}
            </label>
          }
        })
        .collect_view()}
    </div>
  }
}
